//! What the assistant remembers of the person: it learns from their questions and from nothing else.

use std::sync::Arc;
use std::time::Duration;

use yc_core::memory::Memo;
use yc_core::{Error, Result};
use yc_memory::{Action, Change, Code, ModelReply, Notebook, Tokens};

use super::EngineBackend;
use crate::api::{MemoryAction, MemoryChange, MemoryNote, MemoryView};

const PATIENCE: Duration = Duration::from_secs(60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

impl EngineBackend {
    /// Runs `work` with the notes on a thread that may wait for the disk.
    pub(super) async fn with_notes<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Notebook) -> T + Send + 'static,
    ) -> Result<T> {
        let notes = self
            .notes
            .clone()
            .ok_or_else(|| Error::Storage("the memory could not be opened".into()))?;
        tokio::task::spawn_blocking(move || work(&notes))
            .await
            .map_err(|error| Error::Storage(error.to_string()))
    }

    /// Whether the question itself asks to remember or to forget.
    pub(super) async fn asks_to_remember(&self, question: &str) -> bool {
        let question = question.to_owned();
        self.with_notes(move |notes| notes.asks(&question))
            .await
            .unwrap_or(false)
    }

    /// What to tell the model beside the question.
    pub(super) async fn memo(&self, question: &str, asked: Option<bool>) -> Memo {
        let question = question.to_owned();
        let notes = self
            .with_notes(move |notes| notes.recall(&question))
            .await
            .unwrap_or_default();
        Memo { notes, asked }
    }

    /// Learns from the question; a failure only means that nothing was remembered.
    pub(super) async fn learn(&self, question: &str) -> Vec<MemoryChange> {
        self.try_to_learn(question).await.unwrap_or_else(|error| {
            tracing::warn!("nothing was remembered: {error}");
            Vec::new()
        })
    }

    async fn try_to_learn(&self, question: &str) -> Result<Vec<MemoryChange>> {
        let (message, from) = (question.to_owned(), uuid::Uuid::now_v7().to_string());
        let Some(learning) = self
            .with_notes(move |notes| notes.learn(message, from))
            .await?
        else {
            return Ok(Vec::new());
        };
        let request = learning.request();
        let asked = self
            .llm
            .fill_form(&request.system, &request.user, &request.schema);
        let (reply, code) = match tokio::time::timeout(PATIENCE, asked).await {
            Ok(Ok(reply)) => (Ok(reply), Code::Model),
            Ok(Err(error)) => (Err(error), Code::Model),
            Err(_) => (Err(Error::Llm("no answer in time".into())), Code::Timeout),
        };
        let (result, failure) = self
            .with_notes(move |_| match reply {
                Ok(reply) => {
                    let tokens = Tokens {
                        input: reply.usage.input_tokens.unwrap_or(0),
                        output: reply.usage.output_tokens.unwrap_or(0),
                    };
                    let text = reply.text;
                    (learning.apply(ModelReply { text, tokens }), None)
                }
                Err(error) => (learning.failed(code, Tokens::default()), Some(error)),
            })
            .await?;
        if let Some(error) = failure {
            return Err(error);
        }
        if let Some(error) = result.error {
            return Err(Error::Llm(error.to_string()));
        }
        Ok(result.changes.into_iter().map(change).collect())
    }

    pub(super) async fn memory_view(&self) -> Result<MemoryView> {
        self.with_notes(|notes| {
            let list = notes.notes()?.into_iter().map(|note| MemoryNote {
                id: note.id,
                text: note.text,
            });
            Ok(MemoryView {
                enabled: notes.enabled()?,
                notes: list.collect(),
            })
        })
        .await?
    }
}

/// Erases what was removed long enough ago, at the start and then every day.
pub(super) async fn keep_clean(notes: Arc<Notebook>) {
    loop {
        let notebook = Arc::clone(&notes);
        match tokio::task::spawn_blocking(move || notebook.purge()).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!("removed notes are not erased yet: {error}"),
            Err(_) => return,
        }
        tokio::time::sleep(DAY).await;
    }
}

fn change(change: Change) -> MemoryChange {
    MemoryChange {
        number: change.n,
        text: change.text,
        action: match change.action {
            Action::Replace => MemoryAction::Replaced,
            Action::Remove => MemoryAction::Removed,
            _ => MemoryAction::Added,
        },
    }
}
