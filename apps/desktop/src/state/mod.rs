mod ask;
mod calendar;
mod clock;
mod connections;
mod desk;
mod dictation;
mod events;
mod library;
mod meeting;
mod memory;
mod meters;
mod models;
mod places;
mod playback;
mod recorder;
mod reminders;
mod settings;
mod shell;
mod summaries;
mod toast;
mod updates;
mod wave;
mod welcome;

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use rune::{AppHandle, Cx, Tx};
use yc_app::api::{Settings, UiLanguage};
use yc_app::messages::friendly;

use crate::overlays::pill::PillWindow;
use crate::platform::Hotkeys;
use crate::screens::Route;
use crate::services::Services;
use crate::theme::Ui;

pub use ask::{About, Ask, Progress};
pub use calendar::{CLOSE, Calendar};
pub use connections::Connections;
pub use desk::Desk;
pub use dictation::{Dictating, Phase};
pub use library::{Library, LibraryView};
pub use meeting::{
    MeetingTab, Naming, OpenMeeting, RowKind, SEARCH_FIELD, Search, TITLE_FIELD, Voice,
    speaker_name, speaker_slot,
};
pub use meters::{BARS, Meters};
pub use models::{Models, hears_live, is_built_in};
pub use places::Places;
pub use playback::{BARS as WAVE_BARS, Playback};
pub use recorder::{Finished, Line, Mark, Recorder};
pub use settings::{Hotkey, SettingsPage, SettingsTab};
pub use summaries::{CLAUDE_MODELS, Trial, Writer};
pub use toast::Toast;
pub use updates::{Update, Updates};
pub use welcome::Welcome;

pub struct State {
    handle: AppHandle<State>,
    services: Option<Arc<Services>>,
    in_flight: usize,
    scene: Option<fn(&mut State)>,
    clock_turn: u64,
    /// The time the screens show, kept fresh by [`State::keep_time`].
    pub now: DateTime<Utc>,
    pub route: Route,
    pub settings: Settings,
    pub page: SettingsPage,
    pub models: Models,
    pub connections: Connections,
    pub library: Library,
    pub calendar: Calendar,
    pub meeting: OpenMeeting,
    pub ask: Ask,
    pub recorder: Recorder,
    pub meters: Meters,
    pub dictation: Dictating,
    pub toast: Option<Toast>,
    pub welcome: Welcome,
    pub desk: Desk,
    pub updates: Updates,
    /// The settings have been read; nothing is drawn before that.
    pub ready: bool,
    hotkeys: Hotkeys,
    pill: PillWindow,
    /// The Dock icon and the login item as they were set last.
    system: Option<(bool, bool)>,
}

impl State {
    pub fn new(handle: AppHandle<State>, pill: PillWindow, desk: Desk) -> Self {
        Self {
            handle,
            services: None,
            in_flight: 1,
            scene: None,
            clock_turn: 0,
            now: Utc::now(),
            route: Route::Calls,
            settings: Settings::default(),
            page: SettingsPage::default(),
            models: Models::default(),
            connections: Connections::default(),
            library: Library::default(),
            calendar: Calendar::default(),
            meeting: OpenMeeting::default(),
            ask: Ask::default(),
            recorder: Recorder::default(),
            meters: Meters::default(),
            dictation: Dictating::default(),
            toast: None,
            welcome: Welcome::default(),
            desk,
            updates: Updates::default(),
            ready: false,
            hotkeys: Hotkeys::default(),
            pill,
            system: None,
        }
    }

    pub fn ui(&self, cx: &Cx<State>) -> Ui {
        Ui::new(&self.settings, cx.system_dark())
    }

    pub fn tr(&self, ru: &'static str, en: &'static str) -> &'static str {
        match self.settings.ui_language {
            UiLanguage::Ru => ru,
            UiLanguage::En => en,
        }
    }

    /// Opens a screen; a recording being listened to stops when its screen is left.
    pub fn go(&mut self, route: Route) {
        if route != Route::Meeting {
            self.pause_playback();
        }
        self.route = route;
        if matches!(route, Route::Calls | Route::Calendar) {
            self.keep_time();
        }
        self.follow_wave();
    }

    pub fn fail(&mut self, error: &yc_core::Error) {
        tracing::warn!(%error, "request failed");
        self.say(friendly(error));
    }

    /// Runs `work` on the window's thread after a while; it says whether anything changed.
    fn later(
        &self,
        wait: Duration,
        work: impl FnOnce(&mut State, &mut Tx) -> bool + Send + 'static,
    ) {
        let Some(services) = &self.services else {
            return;
        };
        let handle = self.handle.clone();
        services.spawn(async move {
            tokio::time::sleep(wait).await;
            handle.update_if(work);
        });
    }

    /// Nothing is loading: a headless render waits for this before it draws.
    pub fn is_settled(&self) -> bool {
        self.in_flight == 0
    }

    pub fn start(&mut self) {
        self.put_in_tray();
        let (handle, meters) = (self.handle.clone(), self.meters.clone());
        let started = rune::task::spawn("start engine", move || {
            let services = Services::start(&handle, &meters);
            handle.update(move |s, _| {
                s.in_flight -= 1;
                match services {
                    Ok(services) => {
                        s.services = Some(services);
                        s.load();
                        s.start_updates();
                        rune::handoff::signal_ready();
                    }
                    Err(error) => {
                        tracing::error!(%error, "could not start the engine");
                        s.ready = true;
                        s.say(error);
                    }
                }
            });
        });
        if let Err(error) = started {
            tracing::error!(%error, "could not start the engine thread");
        }
    }

    /// Runs `scene` once nothing is loading: a named state for headless renders.
    pub fn stage(&mut self, scene: fn(&mut State)) {
        self.scene = Some(scene);
    }

    pub fn stop(&mut self) {
        self.desk.save_places_now();
        if let Some(services) = self.services.take() {
            services.shutdown();
        }
        self.updates.quitting();
    }

    fn next_scene(&mut self) {
        if self.is_settled()
            && let Some(scene) = self.scene.take()
        {
            scene(self);
        }
    }

    fn load(&mut self) {
        self.request(
            |api| async move { api.backend.get_settings().await },
            |s, settings, tx| {
                s.settings = settings;
                s.ready = true;
                s.settings_changed();
                if !s.settings.onboarded {
                    s.open_welcome();
                } else if !s.settings.calls {
                    s.open_dictation();
                }
                tx.instant();
            },
        );
        self.refresh_library();
        self.refresh_agenda();
        self.refresh_recorder();
    }

    /// Runs `work` on the engine's threads and hands its result to `land` on the window's thread.
    pub fn request<T, F>(
        &mut self,
        work: impl FnOnce(Arc<Services>) -> F,
        land: impl FnOnce(&mut State, T, &mut Tx) + Send + 'static,
    ) where
        T: Send + 'static,
        F: Future<Output = yc_core::Result<T>> + Send + 'static,
    {
        let Some(services) = self.services.clone() else {
            return;
        };
        self.in_flight += 1;
        let handle = self.handle.clone();
        let work = work(Arc::clone(&services));
        services.spawn(async move {
            let result = work.await;
            handle.update(move |s, tx| {
                s.in_flight -= 1;
                match result {
                    Ok(value) => land(s, value, tx),
                    Err(error) => s.fail(&error),
                }
                s.next_scene();
            });
        });
    }
}
