use std::sync::Arc;

use rune::TextEdit;
use yc_app::api::{AskEvent, AskSink, Citation, MemoryChange};

use super::State;
use crate::screens::Route;

#[derive(Default)]
pub struct Ask {
    /// The one meeting the question is about; `None` asks across all of them.
    pub about: Option<About>,
    pub question: TextEdit,
    pub asked: String,
    pub answer: String,
    pub citations: Vec<Citation>,
    pub progress: Progress,
    /// What the question changed in the memory.
    pub remembered: Vec<MemoryChange>,
    /// The source picked in the answer, highlighted in the list.
    pub picked: Option<u32>,
    turn: u64,
}

#[derive(Clone)]
pub struct About {
    pub id: String,
    pub title: String,
}

#[derive(Default, PartialEq)]
pub enum Progress {
    #[default]
    Idle,
    Thinking,
    /// `provider` is `None` when nothing left this computer.
    Done {
        generated: bool,
        provider: Option<String>,
        /// Notes about the user went there too.
        notes: bool,
    },
    Failed(String),
}

const LOCAL_PROVIDER: &str = "local";

impl State {
    pub fn ask(&mut self) {
        let question = self.ask.question.text.trim().to_owned();
        if question.is_empty() {
            return;
        }
        let about = match (self.route, &self.meeting.detail) {
            (Route::Meeting, Some(detail)) => Some(About {
                id: self.meeting.id.clone(),
                title: detail.meeting.title.clone(),
            }),
            (Route::Ask, _) => self.ask.about.take(),
            _ => None,
        };
        let meeting_id = about.as_ref().map(|about| about.id.clone());
        let turn = self.ask.turn + 1;
        self.ask = Ask {
            about,
            asked: question.clone(),
            progress: Progress::Thinking,
            turn,
            ..Ask::default()
        };
        self.go(Route::Ask);
        let handle = self.handle.clone();
        let sink: AskSink = Arc::new(move |event| {
            handle.update_if(move |s, _| s.ask.turn == turn && s.ask.hear(event));
        });
        self.request(
            move |api| async move {
                api.backend
                    .ask(&question, meeting_id.as_deref(), sink)
                    .await
            },
            |_, (), _| {},
        );
    }
}

impl Ask {
    fn hear(&mut self, event: AskEvent) -> bool {
        match event {
            AskEvent::Token { text } => self.answer.push_str(&text),
            AskEvent::Citations { items } => self.citations = items,
            AskEvent::Done { sent, generated } => {
                self.progress = Progress::Done {
                    generated,
                    notes: sent.notes > 0,
                    provider: (sent.provider != LOCAL_PROVIDER).then_some(sent.provider),
                };
            }
            AskEvent::Remembered { changes } => self.remembered = changes,
            AskEvent::Error { message } => self.progress = Progress::Failed(message),
        }
        true
    }
}
