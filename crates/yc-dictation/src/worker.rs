use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use yc_audio::Microphone;
use yc_audio::meter::LevelMeter;
use yc_core::Result;
use yc_text::TermDictionary;

use crate::gesture::{Action, Gesture, Key};
use crate::insert::{Inserter, Placement, before_cursor, front_app};
use crate::polish::{capitalized, polish};
use crate::speech::{Heard, Speech};
use crate::{AppKind, Config, Entry, Event, EventSink, History, LoadSpeech, Outcome, Problem};

/// How often the microphone is emptied.
const TICK: Duration = Duration::from_millis(20);
const IDLE: Duration = Duration::from_secs(60);
/// The model leaves memory after this long without dictation.
const UNLOAD_AFTER: Duration = Duration::from_secs(10 * 60);
/// The key goes up a little before the last sound ends.
const TAIL: Duration = Duration::from_millis(180);
/// Hands-free is easy to forget about.
const LONGEST: Duration = Duration::from_secs(10 * 60);
const QUIET_AFTER: Duration = Duration::from_secs(4);
const LEVELS: u32 = 25;
/// Peaks below this are the room, not a voice.
const VOICE: f32 = 0.012;
/// Below this even a voice held down by a call app is not there.
const FAINT: f32 = 0.003;
/// What a shout reaches, so that ordinary speech fills the waves.
const LOUD: f32 = 0.18;

pub enum Command {
    Key(Key, Instant),
    Toggle,
    Cancel,
    PasteAgain,
    Configure(Box<Config>),
    ReloadSpeech,
}

/// What is being said right now.
struct Take {
    microphone: Microphone,
    heard: Vec<f32>,
    meter: LevelMeter,
    started: Instant,
    shown: bool,
    /// When a voice was last there.
    voice: Instant,
    quiet: bool,
    peak: f32,
}

pub struct Worker {
    config: Config,
    terms: TermDictionary,
    load: LoadSpeech,
    speech: Option<Box<dyn Speech>>,
    used: Instant,
    history: Arc<Mutex<History>>,
    events: EventSink,
    gesture: Gesture,
    take: Option<Take>,
    inserter: Inserter,
}

impl Worker {
    pub fn new(
        config: Config,
        load: LoadSpeech,
        history: Arc<Mutex<History>>,
        events: EventSink,
    ) -> Self {
        Self {
            gesture: Gesture::new(config.press, config.lone.is_some()),
            terms: TermDictionary::with_user_terms(config.terms.clone()),
            config,
            load,
            speech: None,
            used: Instant::now(),
            history,
            events,
            take: None,
            inserter: Inserter::default(),
        }
    }

    pub fn run(mut self, commands: &Receiver<Command>) {
        self.warm_up();
        loop {
            match commands.recv_timeout(self.patience()) {
                Ok(command) => self.on_command(command),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.listen();
            if self.is_overlong() {
                self.gesture.reset();
                self.finish();
            }
            if let Some(action) = self.gesture.on_time(Instant::now()) {
                self.act(action);
            }
            if self.take.is_none() && self.used.elapsed() > UNLOAD_AFTER {
                self.speech = None;
            }
        }
    }

    fn patience(&self) -> Duration {
        let most = if self.take.is_some() { TICK } else { IDLE };
        self.gesture.deadline().map_or(most, |deadline| {
            deadline.saturating_duration_since(Instant::now()).min(most)
        })
    }

    fn on_command(&mut self, command: Command) {
        match command {
            Command::Key(key, at) => {
                if let Some(action) = self.gesture.on_time(at) {
                    self.act(action);
                }
                if let Some(action) = self.gesture.on_key(key, at) {
                    self.act(action);
                }
            }
            Command::Toggle if self.take.is_some() => self.act(Action::Finish),
            Command::Toggle => {
                self.gesture.free();
                self.act(Action::HandsFree);
            }
            Command::Cancel => {
                if self.take.is_some() {
                    self.drop_take();
                    self.report(Outcome::Cancelled);
                }
                self.gesture.reset();
            }
            Command::PasteAgain => self.paste_again(),
            Command::Configure(config) => {
                if self.take.is_none() {
                    self.gesture = Gesture::new(config.press, config.lone.is_some());
                }
                if config.terms != self.config.terms {
                    self.terms = TermDictionary::with_user_terms(config.terms.clone());
                    self.speech = self.speech.take().filter(|_| self.take.is_some());
                }
                self.config = *config;
            }
            Command::ReloadSpeech => {
                self.speech = self.speech.take().filter(|_| self.take.is_some());
                self.warm_up();
            }
        }
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Open => self.open(),
            Action::Show => self.show(false),
            Action::HandsFree => {
                if self.take.is_none() {
                    self.open();
                }
                self.show(true);
            }
            Action::Drop => {
                let shown = self.take.as_ref().is_some_and(|take| take.shown);
                self.drop_take();
                if shown {
                    self.report(Outcome::Cancelled);
                }
            }
            Action::Finish => self.finish(),
        }
    }

    fn emit(&self, event: Event) {
        (self.events)(event);
    }

    fn report(&self, outcome: Outcome) {
        self.emit(Event::Finished(outcome));
    }

    fn fail(&mut self, problem: Problem) {
        tracing::warn!("dictation: {problem:?}");
        self.drop_take();
        self.gesture.reset();
        self.report(Outcome::Failed(problem));
    }

    /// Gets the model ready before it is needed; a missing one is reported when someone speaks.
    fn warm_up(&mut self) {
        if let Err(error) = self.speech() {
            tracing::info!("dictation has no model yet: {error}");
        }
    }

    fn speech(&mut self) -> Result<&mut Box<dyn Speech>> {
        self.used = Instant::now();
        match &mut self.speech {
            Some(speech) => Ok(speech),
            empty => Ok(empty.insert((self.load)()?)),
        }
    }

    /// The microphone goes first: what is said while the model loads waits in its buffer.
    fn open(&mut self) {
        match Microphone::open(self.config.microphone.clone(), true) {
            Ok(microphone) => {
                let now = Instant::now();
                self.take = Some(Take {
                    microphone,
                    heard: Vec::new(),
                    meter: LevelMeter::new(LEVELS),
                    started: now,
                    shown: false,
                    voice: now,
                    quiet: false,
                    peak: 0.0,
                });
            }
            Err(error) => return self.fail(Problem::Microphone(error.to_string())),
        }
        if let Err(error) = self.speech().and_then(|speech| speech.begin()) {
            self.speech = None;
            self.fail(Problem::Speech(error.to_string()));
        }
    }

    fn show(&mut self, hands_free: bool) {
        if let Some(take) = &mut self.take {
            take.shown = true;
            self.emit(Event::Listening { hands_free });
        }
    }

    fn drop_take(&mut self) {
        if self.take.take().is_some()
            && let Some(speech) = &mut self.speech
        {
            speech.cancel();
        }
    }

    fn listen(&mut self) {
        let Some(take) = &mut self.take else {
            return;
        };
        take.heard.clear();
        if take.microphone.failed() || take.microphone.read(&mut take.heard).is_err() {
            return self.fail(Problem::Microphone("the microphone went away".into()));
        }
        self.hear();
    }

    fn is_overlong(&self) -> bool {
        self.take
            .as_ref()
            .is_some_and(|take| take.shown && take.started.elapsed() > LONGEST)
    }

    /// Passes the new sound to the recogniser and the waves.
    fn hear(&mut self) {
        let Some(take) = &mut self.take else {
            return;
        };
        let now = Instant::now();
        let mut levels = Vec::new();
        let (voice, peak) = (&mut take.voice, &mut take.peak);
        take.meter.push(&take.heard, |level| {
            *peak = peak.max(level.peak);
            if level.peak > VOICE {
                *voice = now;
            }
            levels.push((level.rms / LOUD).sqrt().min(1.0));
        });
        let quiet = now - take.voice > QUIET_AFTER;
        let changed = quiet != take.quiet;
        take.quiet = quiet;
        if take.shown {
            for level in levels {
                (self.events)(Event::Level(level));
            }
            if changed {
                (self.events)(Event::Quiet(quiet));
            }
        }
        if !take.heard.is_empty()
            && let Some(speech) = &mut self.speech
            && let Err(error) = speech.audio(&take.heard)
        {
            self.speech = None;
            return self.fail(Problem::Speech(error.to_string()));
        }
        if self.take.as_ref().is_some_and(|take| take.shown)
            && let Some(words) = self.speech.as_mut().and_then(|speech| speech.words())
        {
            self.emit(Event::Words(words));
        }
    }

    fn finish(&mut self) {
        let target = front_app();
        std::thread::sleep(TAIL);
        self.listen();
        let Some(take) = self.take.take() else {
            return;
        };
        self.emit(Event::Thinking);
        let mut rest = Vec::new();
        let _ = take.microphone.finish(&mut rest);
        let Some(speech) = &mut self.speech else {
            return self.report(Outcome::Failed(Problem::Speech("no model".into())));
        };
        if take.peak < FAINT {
            speech.cancel();
            let outcome = if take.peak == 0.0 {
                Outcome::Failed(Problem::Microphone("no sound at all".into()))
            } else {
                Outcome::Silence
            };
            return self.report(outcome);
        }
        let heard = speech.audio(&rest).and_then(|()| speech.finish());
        self.used = Instant::now();
        match heard {
            Ok(heard) => self.place(&heard, target.as_ref()),
            Err(error) => {
                self.speech = None;
                self.report(Outcome::Failed(Problem::Speech(error.to_string())));
            }
        }
    }

    /// The text goes to the app the person spoke to; when another one is in front by now, it waits
    /// on the clipboard.
    fn place(&mut self, heard: &Heard, target: Option<&AppKind>) {
        let text = self.written(heard, target);
        if text.is_empty() {
            return self.report(Outcome::Silence);
        }
        let spaced = match before_cursor() {
            Some(before) if !before.is_whitespace() && !"([{«\"'/@#".contains(before) => {
                format!(" {text}")
            }
            _ => text.clone(),
        };
        let stays = front_app().map(|app| app.id).as_ref() == target.map(|app| &app.id);
        let entry = Entry::new(text, target.filter(|_| stays));
        self.lock_history(|history| history.add(entry.clone()));
        let placed = if stays {
            self.inserter.insert(&spaced)
        } else {
            self.inserter.keep(&entry.text)
        };
        let outcome = match placed {
            Ok(Placement::Inserted) => Outcome::Inserted(entry),
            Ok(Placement::Copied) => Outcome::Copied(Entry { app: None, ..entry }),
            Err(error) => {
                tracing::warn!("the text was not pasted: {error}");
                Outcome::Copied(Entry { app: None, ..entry })
            }
        };
        self.report(outcome);
    }

    fn written(&self, heard: &Heard, app: Option<&AppKind>) -> String {
        let adapt = |is: fn(&AppKind) -> bool| self.config.adapt && app.is_some_and(is);
        let verbatim = adapt(AppKind::is_editor) || adapt(AppKind::is_terminal);
        let (mut text, _) = self.terms.correct(heard.text.trim());
        if self.config.polish && !verbatim {
            text = capitalized(&polish(&text, heard.language.as_deref()));
        }
        if app.is_some_and(AppKind::is_terminal) {
            text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        if adapt(AppKind::is_messenger) && text.ends_with('.') && !text.ends_with("..") {
            text.pop();
        }
        text
    }

    fn paste_again(&mut self) {
        let mut last = None;
        self.lock_history(|history| last = history.last().map(str::to_owned));
        let Some(text) = last.filter(|_| self.take.is_none()) else {
            return;
        };
        match self.inserter.insert(&text) {
            Ok(Placement::Inserted) => {}
            Ok(Placement::Copied) => self.report(Outcome::Copied(Entry::new(text, None))),
            Err(error) => tracing::warn!("the text was not pasted: {error}"),
        }
    }

    fn lock_history(&self, work: impl FnOnce(&mut History)) {
        work(&mut self.history.lock().unwrap_or_else(|e| e.into_inner()));
    }
}
