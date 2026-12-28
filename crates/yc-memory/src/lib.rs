//! Notes about the person, made from what they write to the assistant and never from calls: other
//! people speak there.
//!
//! [`Notebook`] is `quipu-embed` with the rules of this app over a database of its own. Its calls
//! read and write the disk.

mod store;

use std::path::Path;
use std::sync::{Arc, mpsc};

use quipu_embed::{Group, Job, LearnInput, Limits, Memory, Options, Prepared, Rules, UserMemory};
use yc_core::{Error, Result};

pub use quipu_embed::{Action, Asked, Change, Code, Learning, ModelReply, Note, Tokens};

use store::SqliteStore;

const PERSON: &str = "me";
/// Characters of notes a model is given at once; a small model on this computer loses its way in more.
const BLOCK: usize = 1500;

/// One for the whole program: two over one database would not know what the other forgot.
pub struct Notebook {
    memory: Memory,
    person: UserMemory,
}

impl Notebook {
    pub fn open(path: &Path) -> Result<Self> {
        let store = SqliteStore::open(path).map_err(|error| Error::Storage(error.to_string()))?;
        let (jobs, queue) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("memory".into())
            .spawn(move || queue.into_iter().for_each(|job| job()))?;
        let memory = Memory::new(
            store,
            Options {
                limits: Limits {
                    block: BLOCK,
                    ..Limits::default()
                },
                background: Some(Arc::new(move |job| {
                    let _ = jobs.send(job);
                })),
                ..Options::default()
            },
        );
        let person = memory.user(PERSON).map_err(failed)?;
        Ok(Self { memory, person })
    }

    /// Whether the person directly asks to remember or to forget something.
    pub fn asks(&self, message: &str) -> bool {
        self.memory.asks(message).is_some()
    }

    /// The notes that help to answer the message.
    pub fn recall(&self, message: &str) -> Vec<String> {
        let recalled = self.person.recall(message);
        if let Some(error) = recalled.error {
            tracing::warn!("answering without the notes: {error}");
        }
        recalled.used.into_iter().map(|note| note.text).collect()
    }

    /// Begins to learn from a message; `None` when memory is off.
    pub fn learn(&self, message: String, from: String) -> Option<Learning> {
        let russian = message.chars().any(|c| ('а'..='я').contains(&c));
        let input = LearnInput {
            message,
            from,
            ..LearnInput::default()
        };
        let person = self.memory.with_rules(&rules(russian)).user(PERSON);
        let error = match person.map(|person| person.prepare_learn(input)) {
            Ok(Prepared::Ask(learning)) => return Some(learning),
            Ok(Prepared::Done(result)) => result.error,
            Err(error) => Some(error),
        };
        if let Some(error) = error {
            tracing::warn!("nothing was remembered: {error}");
        }
        None
    }

    pub fn undo(&self, numbers: &[u64]) -> Result<()> {
        let result = self.person.undo(numbers).map_err(failed)?;
        match result.refused.first() {
            Some(refusal) => Err(Error::NotFound(format!("change: {}", refusal.reason))),
            None => Ok(()),
        }
    }

    /// The latest first.
    pub fn notes(&self) -> Result<Vec<Note>> {
        let mut notes = self.person.notes().list().map_err(failed)?;
        notes.sort_by_key(|note| std::cmp::Reverse(note.changed));
        Ok(notes)
    }

    pub fn remove(&self, id: u64) -> Result<()> {
        self.person
            .notes()
            .remove(id)
            .map(drop)
            .map_err(|error| match error.code() {
                Code::Id => Error::NotFound("note".into()),
                _ => failed(error),
            })
    }

    pub fn clear(&self) -> Result<()> {
        self.person.notes().clear().map_err(failed)
    }

    pub fn enabled(&self) -> Result<bool> {
        self.person.enabled().map_err(failed)
    }

    pub fn enable(&self, on: bool) -> Result<()> {
        self.person.set_enabled(on, false).map_err(failed)
    }

    /// Erases the texts that were removed more than a day ago.
    pub fn purge(&self) -> Result<()> {
        loop {
            let purged = self.memory.purge(0).map_err(failed)?;
            if purged.failed > 0 {
                tracing::warn!(failed = purged.failed, "removed notes are not erased yet");
            }
            if !purged.more || purged.cleaned == 0 {
                return Ok(());
            }
        }
    }
}

/// In the language of the message: a small model writes its notes in the language of the rules.
fn rules(russian: bool) -> Rules {
    let tr = |ru: &str, en: &str| if russian { ru } else { en }.to_owned();
    let group = |id: &str, about: String| Group {
        id: id.into(),
        about,
    };
    Rules {
        remember: tr(
            "Кто этот человек и чем занимается, как ему отвечать, кто те люди, с которыми он говорит, \
             что значат его проекты, продукты и термины.",
            "Who the person is and what they do, how they want to be answered, who the people they \
             talk with are, what their projects, products and terms mean.",
        ),
        skip: tr(
            "Что он ищет в звонках, что говорили на звонках и пожелания только к этому ответу.",
            "What they are looking for in their calls, what was said in the calls, and wishes that \
             concern only the present answer.",
        ),
        wording: tr(
            "Пиши заметки по-русски. Один факт в одной заметке: два факта — два изменения.",
            "Write the notes in the language of the message. One fact in one note; two facts are \
             two changes.",
        ),
        groups: vec![
            group(
                "person",
                tr(
                    "сам человек: имя, работа, роль, привычки",
                    "the person: name, work, role, habits",
                ),
            ),
            group(
                "answers",
                tr(
                    "как ему отвечать: язык, длина, вид",
                    "how to answer them: language, length, form",
                ),
            ),
            group(
                "people",
                tr(
                    "люди, которых он знает: кто есть кто, прозвища",
                    "people they know: who is who, nicknames",
                ),
            ),
            group(
                "work",
                tr(
                    "проекты, компании, продукты, термины",
                    "projects, companies, products, terms",
                ),
            ),
        ],
        fallback: "person".into(),
    }
}

fn failed(error: quipu_embed::Error) -> Error {
    Error::Storage(error.to_string())
}
