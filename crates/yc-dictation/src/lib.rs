//! Speaking instead of typing in any app: the key is held, the words land under the cursor.
//!
//! [`Dictation`] owns one worker thread. It gets the key's presses, listens to the microphone, feeds
//! the recogniser while the person speaks, cleans the text up, pastes it and keeps the history. What
//! happens is reported through [`Event`]s. The sound never leaves memory.

mod app;
mod gesture;
mod history;
mod insert;
mod keys;
mod polish;
mod speech;
mod worker;

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use yc_audio::DeviceSel;
use yc_core::Result;
use yc_text::UserTerm;

pub use app::AppKind;
pub use gesture::Press;
pub use history::{Entry, History};
pub use insert::{Access, access, refresh_layout, request_access};
pub use keys::Lone;
pub use speech::{Heard, Speech, TinySpeech, WholeSpeech};

use gesture::Key;
use worker::{Command, Worker};

/// How dictation behaves; a change applies to the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// A modifier that works alone. `None`: the app registers the shortcut and calls
    /// [`Dictation::key`] itself.
    pub lone: Option<Lone>,
    pub press: Press,
    pub polish: bool,
    pub adapt: bool,
    pub microphone: DeviceSel,
    pub terms: Vec<UserTerm>,
    /// Days the texts are kept, `None` for forever.
    pub keep_days: Option<u32>,
}

/// Loads the recogniser; called on the worker thread when it is first needed.
pub type LoadSpeech = Arc<dyn Fn() -> Result<Box<dyn Speech>> + Send + Sync>;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The microphone is on.
    Listening {
        hands_free: bool,
    },
    /// Loudness, 0 to 1, about 25 times a second.
    Level(f32),
    /// What has been heard so far, from models that recognise as the words come.
    Words(String),
    /// Nothing is heard for a while, or the voice is back.
    Quiet(bool),
    /// The speech is over, the last words are being recognised.
    Thinking,
    Finished(Outcome),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The text is in the app.
    Inserted(Entry),
    /// There was nowhere to put the text, so it is on the clipboard.
    Copied(Entry),
    Cancelled,
    Silence,
    Failed(Problem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The microphone cannot be opened or gives no sound at all.
    Microphone(String),
    /// The model is missing or broke down.
    Speech(String),
}

pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

/// The texts outlive the dictation, so they can be read and deleted while it is off.
pub type SharedHistory = Arc<Mutex<History>>;

/// The running dictation; dropping it stops the thread and the key listener.
pub struct Dictation {
    commands: Sender<Command>,
    history: SharedHistory,
    watcher: Mutex<Option<keys::Watcher>>,
}

impl Dictation {
    pub fn start(
        history: SharedHistory,
        config: Config,
        load: LoadSpeech,
        events: EventSink,
    ) -> Self {
        let (commands, received) = channel();
        let worker = Worker::new(config.clone(), load, Arc::clone(&history), events);
        if let Err(error) = std::thread::Builder::new()
            .name("yc-dictation".into())
            .spawn(move || worker.run(&received))
        {
            tracing::error!("dictation cannot start: {error}");
        }
        let this = Self {
            commands,
            history,
            watcher: Mutex::new(None),
        };
        this.watch(config.lone);
        this
    }

    pub fn configure(&self, config: Config) {
        self.watch(config.lone);
        self.history
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .keep(config.keep_days);
        self.send(Command::Configure(Box::new(config)));
    }

    /// Another model was chosen, downloaded or removed.
    pub fn reload_speech(&self) {
        self.send(Command::ReloadSpeech);
    }

    /// The shortcut went down or up.
    pub fn key(&self, down: bool) {
        let key = if down { Key::Down } else { Key::Up };
        self.send(Command::Key(key, Instant::now()));
    }

    /// Starts hands-free, or ends what is being said.
    pub fn toggle(&self) {
        self.send(Command::Toggle);
    }

    pub fn cancel(&self) {
        self.send(Command::Cancel);
    }

    /// Puts the last text in once more.
    pub fn paste_again(&self) {
        self.send(Command::PasteAgain);
    }

    pub fn history(&self) -> SharedHistory {
        Arc::clone(&self.history)
    }

    fn watch(&self, lone: Option<Lone>) {
        let mut watcher = self.watcher.lock().unwrap_or_else(|e| e.into_inner());
        if watcher.as_ref().map(keys::Watcher::key) == lone {
            return;
        }
        *watcher = None;
        *watcher = lone.map(|lone| {
            let commands = self.commands.clone();
            keys::Watcher::start(lone, move |key| {
                let _ = commands.send(Command::Key(key, Instant::now()));
            })
        });
    }

    fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}
