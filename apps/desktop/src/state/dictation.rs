use std::time::{Duration, Instant};

use rune::{TextEdit, Tx};
use yc_app::dictation::{
    self, Access, Chime, Config, Dictation, Entry, Event, History, Outcome, Problem, SharedHistory,
};

use super::State;
use super::clock::Clock;
use super::wave::Wave;
use crate::overlays::pill::{self, Pill, Shown};
use crate::platform::Global;
use crate::screens::Route;

const TAP: Duration = Duration::from_millis(300);
const RESULT: Duration = Duration::from_millis(1300);
const PROBLEM: Duration = Duration::from_millis(2600);
const COPIED: Duration = Duration::from_secs(2);
const ACCESS: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Listening {
        hands_free: bool,
    },
    Thinking,
}

/// Dictation as the window sees it.
#[derive(Default)]
pub struct Dictating {
    engine: Option<(Dictation, Config)>,
    history: Option<SharedHistory>,
    pub phase: Phase,
    /// What has been heard so far.
    pub words: String,
    pub entries: Vec<Entry>,
    pub search: Option<TextEdit>,
    /// The key was only tapped, so the screen explains how to use it.
    pub tapped: bool,
    pub copied: Option<String>,
    /// The system does not let the app put text into other programs.
    pub locked: bool,
    /// Switched off in the tray until switched on again.
    pub paused: bool,
    pub wave: Wave,
    clock: Clock,
    pressed: Option<Instant>,
    pill_turn: u64,
}

impl Dictating {
    pub fn is_listening(&self) -> bool {
        matches!(self.phase, Phase::Listening { .. })
    }

    /// The key went down or up, in the system or on the screen.
    pub fn key(&self, down: bool) {
        if let Some((engine, _)) = &self.engine {
            engine.key(down);
        }
    }

    pub fn cancel(&self) {
        if let Some((engine, _)) = &self.engine {
            engine.cancel();
        }
    }

    pub fn paste_again(&self) {
        if let Some((engine, _)) = &self.engine {
            engine.paste_again();
        }
    }

    pub fn reload_speech(&self) {
        if let Some((engine, _)) = &self.engine {
            engine.reload_speech();
        }
    }

    /// The texts the search finds, or all of them.
    pub fn found(&self) -> Vec<usize> {
        let query = self
            .search
            .as_ref()
            .map(|q| q.text.trim().to_lowercase())
            .unwrap_or_default();
        let hit = |entry: &Entry| {
            query.is_empty()
                || entry.text.to_lowercase().contains(&query)
                || entry
                    .app
                    .as_ref()
                    .is_some_and(|app| app.to_lowercase().contains(&query))
        };
        (0..self.entries.len())
            .filter(|&i| hit(&self.entries[i]))
            .collect()
    }

    /// Changes the saved texts, or only the shown ones when nothing is saved, as in the demo.
    fn change_history<T>(
        &mut self,
        saved: impl FnOnce(&mut History) -> T,
        shown: impl FnOnce(&mut Vec<Entry>) -> T,
    ) -> T {
        let Some(history) = &self.history else {
            return shown(&mut self.entries);
        };
        let changed = saved(&mut history.lock().unwrap_or_else(|e| e.into_inner()));
        self.read_history();
        changed
    }

    fn read_history(&mut self) {
        if let Some(history) = &self.history {
            let history = history.lock().unwrap_or_else(|e| e.into_inner());
            self.entries = history.entries().to_vec();
        }
    }
}

impl State {
    /// Starts, changes or stops the dictation as the settings say.
    pub(super) fn follow_dictation(&mut self) {
        let Some(services) = self.services.clone() else {
            return;
        };
        if !self.settings.dictation.enabled || !self.settings.onboarded || self.dictation.paused {
            self.dictation.engine = None;
            self.dictation.phase = Phase::Idle;
            self.pill.hide();
            return;
        }
        let mut config = dictation::config(&self.settings);
        if self.page.capture.is_some() {
            config.lone = None;
        }
        match &mut self.dictation.engine {
            Some((_, current)) if *current == config => return,
            Some((engine, current)) => {
                engine.configure(config.clone());
                *current = config;
            }
            None => {
                let (wave, handle) = (self.dictation.wave.clone(), self.handle.clone());
                let events = std::sync::Arc::new(move |event| match event {
                    Event::Level(level) => wave.hear(level),
                    event => handle.update(move |s, tx| s.on_dictation(event, tx)),
                });
                let engine = services.start_dictation(
                    &self.settings,
                    self.dictation.history.clone(),
                    events,
                );
                self.dictation.history = engine.as_ref().map(Dictation::history);
                self.dictation.engine = engine.map(|engine| (engine, config));
            }
        }
        if crate::services::is_demo() && self.dictation.entries.is_empty() {
            self.dictation.entries = yc_app::demo::dictations();
        }
        self.dictation.read_history();
    }

    pub fn pause_dictation(&mut self, paused: bool) {
        self.dictation.paused = paused;
        self.settings_changed();
        self.check_access();
    }

    pub fn open_dictation(&mut self) {
        self.go(Route::Dictation);
        self.dictation.tapped = false;
        self.refresh_tasks();
        self.check_access();
    }

    /// Notices on its own when the user lets the app in from the system settings.
    pub fn check_access(&mut self) {
        let locked = self.dictation.engine.is_some() && dictation::access() == Access::Missing;
        self.dictation.locked = locked;
        if locked && self.route == Route::Dictation {
            self.later(ACCESS, |s, _| {
                s.check_access();
                !s.dictation.locked
            });
        }
    }

    pub(super) fn follow_wave(&self) {
        let window = self.handle.clone();
        let motion = self.dictation.wave.follow(
            self.route == Route::Dictation,
            self.dictation.is_listening(),
            move || window.is_visible(),
        );
        if let (Some(motion), Some(services)) = (motion, &self.services)
            && !rune::is_headless()
        {
            services.spawn(motion);
        }
    }

    fn on_dictation(&mut self, event: Event, tx: &mut Tx) {
        match event {
            Event::Listening { hands_free } => {
                if !self.dictation.is_listening() {
                    self.listen();
                }
                self.dictation.phase = Phase::Listening { hands_free };
                self.follow_shortcuts();
                self.show_pill(Shown::Listening { hands_free }, None);
            }
            Event::Level(_) => {}
            Event::Words(words) => {
                self.dictation.words = words;
                self.pill.say(self.pill_words().to_owned());
            }
            Event::Quiet(quiet) => {
                if let Phase::Listening { hands_free } = self.dictation.phase {
                    let shown = match quiet {
                        true if self.pill_words().is_empty() => Shown::Deaf,
                        true => Shown::Paused { hands_free },
                        false => Shown::Listening { hands_free },
                    };
                    self.show_pill(shown, None);
                }
            }
            Event::Thinking => {
                let hands_free = self.dictation.phase == Phase::Listening { hands_free: true };
                self.dictation.phase = Phase::Thinking;
                self.chime(Chime::End);
                self.show_pill(Shown::Thinking { hands_free }, None);
                self.follow_shortcuts();
            }
            Event::Finished(outcome) => {
                self.dictation.phase = Phase::Idle;
                self.dictation.words.clear();
                self.follow_shortcuts();
                self.finish_dictation(outcome, tx);
            }
        }
        self.follow_wave();
        self.follow_desk();
    }

    fn listen(&mut self) {
        dictation::refresh_layout();
        self.dictation.words.clear();
        self.dictation.tapped = false;
        self.chime(Chime::Start);
        let ticking = self.dictation.clock.run_from(Duration::ZERO);
        if let Some(services) = &self.services {
            services.spawn(ticking);
        }
    }

    fn finish_dictation(&mut self, outcome: Outcome, tx: &mut Tx) {
        self.dictation.clock.show(Duration::ZERO);
        let seen = self.route == Route::Dictation;
        match outcome {
            Outcome::Inserted(entry) => {
                self.show_pill(Shown::Inserted, Some(RESULT));
                if seen && let Some(app) = entry.app {
                    self.say(match self.settings.ui_language {
                        yc_app::api::UiLanguage::Ru => format!("Вставлено в {app}"),
                        yc_app::api::UiLanguage::En => format!("Inserted into {app}"),
                    });
                }
            }
            Outcome::Copied(entry) => {
                if !cfg!(any(target_os = "macos", windows)) {
                    tx.copy(entry.text);
                }
                self.show_pill(Shown::Copied, Some(RESULT));
            }
            Outcome::Cancelled => self.pill.hide(),
            Outcome::Silence => self.show_pill(Shown::Deaf, Some(RESULT)),
            Outcome::Failed(problem) => {
                tracing::warn!(?problem, "dictation failed");
                self.show_pill(Shown::Deaf, Some(PROBLEM));
                self.say(match problem {
                    Problem::Microphone(_) => self.tr(
                        "Микрофон молчит. Проверь вход в настройках",
                        "The microphone is silent. Check the input in the settings",
                    ),
                    Problem::Speech(_) => self.tr(
                        "Не получилось распознать. Попробуй ещё раз",
                        "Could not recognise the speech. Try again",
                    ),
                });
            }
        }
        self.dictation.read_history();
    }

    /// The words for the pill; none when they are switched off.
    fn pill_words(&self) -> &str {
        if self.settings.dictation.words {
            &self.dictation.words
        } else {
            ""
        }
    }

    fn chime(&self, chime: Chime) {
        if self.settings.dictation.sounds {
            chime.play();
        }
    }

    /// Shows how it goes over all windows, for a while or until told otherwise.
    fn show_pill(&mut self, shown: Shown, wait: Option<Duration>) {
        self.dictation.pill_turn += 1;
        let turn = self.dictation.pill_turn;
        self.pill.show(Pill {
            settings: pill::Look::of(&self.settings),
            shown: Some(shown),
            words: self.pill_words().to_owned(),
            corrected: None,
            wave: self.dictation.wave.live.clone(),
            clock: self.dictation.clock.text.clone(),
        });
        if let Some(wait) = wait {
            self.later(wait, move |s, _| {
                if s.dictation.pill_turn == turn {
                    s.pill.hide();
                }
                false
            });
        }
    }

    pub(super) fn dictation_shortcuts(&self) -> Vec<(Global, String)> {
        let running = self.dictation.phase != Phase::Idle;
        running
            .then(|| (Global::CancelDictation, "Escape".to_owned()))
            .into_iter()
            .collect()
    }

    /// The key drawn on the screen works like the real one.
    pub fn press_drawn_key(&mut self, down: bool) {
        if down && self.dictation.pressed.is_some() {
            return;
        }
        self.dictation.key(down);
        if down {
            self.dictation.pressed = Some(Instant::now());
        } else if let Some(pressed) = self.dictation.pressed.take() {
            let hold = self.settings.dictation.press == yc_app::api::DictationPress::Hold;
            self.dictation.tapped =
                hold && pressed.elapsed() < TAP && self.dictation.phase == Phase::Idle;
        }
    }

    pub fn toggle_dictation_search(&mut self, tx: &mut Tx) {
        if self.dictation.search.take().is_none() {
            self.dictation.search = Some(TextEdit::default());
            tx.focus("find-dictation", false);
        }
    }

    pub fn copy_dictated(&mut self, id: &str, tx: &mut Tx) {
        let Some(entry) = self.dictation.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        tx.copy(entry.text.clone());
        self.dictation.copied = Some(id.to_owned());
        self.say(self.tr("Скопировано", "Copied"));
        let id = id.to_owned();
        self.later(COPIED, move |s, _| {
            let shown = s.dictation.copied.as_ref() == Some(&id);
            if shown {
                s.dictation.copied = None;
            }
            shown
        });
    }

    pub fn forget_dictated(&mut self, id: &str) {
        let removed = self.dictation.change_history(
            |history| history.remove(id),
            |entries| entries.extract_if(.., |entry| entry.id == id).collect(),
        );
        self.offer_back(self.tr("Удалено", "Deleted"), removed);
    }

    pub fn clear_dictated(&mut self) {
        let removed = self
            .dictation
            .change_history(History::clear, std::mem::take);
        self.offer_back(self.tr("История очищена", "History cleared"), removed);
    }

    fn offer_back(&mut self, done: &'static str, removed: Vec<Entry>) {
        self.offer(done, self.tr("Вернуть", "Undo"), move |s, _| {
            let shown = removed.clone();
            s.dictation.change_history(
                |history| history.put_back(removed),
                |entries| {
                    entries.extend(shown);
                    entries.sort_by_key(|entry| std::cmp::Reverse(entry.at));
                },
            );
        });
    }

    pub fn is_task(&self, id: &str) -> bool {
        self.library.tasks.iter().any(|task| task.meeting_id == id)
    }

    /// Puts the text among the user's tasks, or takes it back out.
    pub fn toggle_dictated_task(&mut self, id: &str) {
        let remove = self.is_task(id);
        let Some(entry) = self
            .dictation
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .cloned()
        else {
            return;
        };
        let source = entry
            .app
            .unwrap_or_else(|| self.tr("Диктовка", "Dictation").to_owned());
        self.request(
            move |api| async move {
                if remove {
                    api.backend.remove_task(&entry.id).await
                } else {
                    api.backend.add_task(&entry.id, &entry.text, &source).await
                }
            },
            move |s, (), _| {
                s.refresh_tasks();
                s.say(if remove {
                    s.tr("Убрано из задач", "Removed from tasks")
                } else {
                    s.tr("Добавлено в «Мои задачи»", "Added to My tasks")
                });
            },
        );
    }
}
