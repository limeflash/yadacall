//! What the app shows outside its window: the tray icon, its panel and the mini player.

use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use rune::{Tx, WindowPlacement};

use super::places::{Place, Places};
use super::{SettingsTab, State};
use crate::format;
use crate::overlays::mini::{self, MiniWindow};
use crate::overlays::panel::PanelWindow;
use crate::platform::tray::{Choice, Glance, Line, TrayHandle};
use crate::screens::Route;

const TITLE: usize = 18;
const SHORTEST: Duration = Duration::from_millis(100);
const SECOND: Duration = Duration::from_secs(1);
/// The press that closes the panel by taking the focus away does not open it again.
const SAME_PRESS: Duration = Duration::from_millis(300);
const LANDED: Duration = Duration::from_millis(250);

pub struct Desk {
    panel: PanelWindow,
    mini: MiniWindow,
    tray: Option<TrayHandle>,
    tray_turn: u64,
    pub panel_open: bool,
    panel_closed: Option<Instant>,
    mini_open: bool,
    mini_turn: u64,
    /// The main window is the one in use.
    pub in_front: bool,
    /// The user joined a call without recording it; it should be over by then.
    pub unrecorded_until: Option<DateTime<Utc>>,
    places: Places,
}

impl Desk {
    pub fn new(panel: PanelWindow, mini: MiniWindow, places: Places) -> Self {
        Self {
            panel,
            mini,
            tray: None,
            tray_turn: 0,
            panel_open: false,
            panel_closed: None,
            mini_open: false,
            mini_turn: 0,
            in_front: false,
            unrecorded_until: None,
            places,
        }
    }
}

impl Desk {
    pub(super) fn save_places_now(&self) {
        if !rune::is_headless() {
            self.places.save();
        }
    }
}

impl State {
    pub(super) fn put_in_tray(&mut self) {
        if rune::is_headless() {
            return;
        }
        match TrayHandle::new(&self.handle) {
            Ok(tray) => self.desk.tray = Some(tray),
            Err(error) => tracing::warn!(%error, "no tray icon"),
        }
    }

    pub fn open_window(&mut self) {
        self.close_panel();
        self.handle.open();
    }

    /// Brings the tray icon and the mini player in line with what is going on.
    pub(super) fn follow_desk(&mut self) {
        self.follow_tray();
        self.follow_mini();
    }

    fn follow_tray(&mut self) {
        let Some(mut tray) = self.desk.tray.take() else {
            return;
        };
        self.desk.tray_turn += 1;
        let turn = self.desk.tray_turn;
        let (glance, words) = self.glance();
        tray.show(glance, words);
        tray.set_menu(self.tray_menu());
        self.desk.tray = Some(tray);
        if glance != Glance::Recording || self.recorder.is_paused() {
            return;
        }
        let part = Duration::from_nanos(self.recorder.elapsed().subsec_nanos().into());
        let wait = SECOND.saturating_sub(part).max(SHORTEST);
        self.later(wait, move |s, _| {
            if s.desk.tray_turn == turn {
                s.follow_tray();
            }
            false
        });
    }

    fn glance(&self) -> (Glance, String) {
        if self.recorder.is_active() {
            let mut words = format::clock(self.recorder.elapsed());
            if self.recorder.is_paused() {
                words = format!("{} {words}", self.tr("пауза", "paused"));
            }
            return (Glance::Recording, words);
        }
        if self.dictation.is_listening() {
            return (Glance::Listening, String::new());
        }
        if self.library.is_working() {
            return (Glance::Working, self.tr("итоги", "summary").to_owned());
        }
        if self
            .desk
            .unrecorded_until
            .is_some_and(|until| until > self.now)
        {
            let words = self.tr("звонок без записи", "call not recorded");
            return (Glance::Unrecorded, words.to_owned());
        }
        let soon = self
            .settings
            .calls
            .then(|| self.calendar.soon(self.now))
            .flatten();
        let words = soon.filter(|call| call.start > self.now).map(|call| {
            let mut title: String = call.title.chars().take(TITLE).collect();
            if title.len() < call.title.len() {
                title = format!("{}…", title.trim_end());
            }
            format!(
                "{title} {}",
                format::left(call.start, self.now, self.settings.ui_language)
            )
        });
        (Glance::Waiting, words.unwrap_or_default())
    }

    fn tray_menu(&self) -> Vec<Line> {
        let line = |choice, name: &str, keys: &str| Line {
            choice,
            name: name.to_owned(),
            keys: keys.to_owned(),
        };
        let mut lines = Vec::new();
        if self.settings.calls {
            let name = if self.recorder.is_active() {
                self.tr("Завершить запись", "Finish the recording")
            } else {
                self.tr("Записать звонок", "Record a call")
            };
            lines.push(line(Choice::Record, name, &self.settings.hotkey_record));
        }
        lines.push(line(
            Choice::Open,
            self.tr("Открыть YadaCall", "Open YadaCall"),
            "",
        ));
        if self.settings.calls && !self.library.meetings.is_empty() {
            lines.push(line(
                Choice::LastCall,
                self.tr("Последний звонок", "Last call"),
                "",
            ));
        }
        lines.push(line(Choice::Settings, self.tr("Настройки", "Settings"), ""));
        if self.updates.is_ready() {
            lines.push(line(
                Choice::Update,
                self.tr("Перезапустить и обновить", "Restart to update"),
                "",
            ));
        }
        lines.push(line(Choice::Quit, self.tr("Выйти", "Quit"), ""));
        lines
    }

    pub fn choose(&mut self, choice: Choice, tx: &mut Tx) {
        match choice {
            Choice::Record => {
                self.close_panel();
                self.toggle_recording();
            }
            Choice::Open => self.open_window(),
            Choice::LastCall => {
                if let Some(id) = self.library.meetings.first().map(|call| call.id.clone()) {
                    self.open_meeting(&id, None);
                }
                self.open_window();
            }
            Choice::Settings => {
                if !self.welcome.open {
                    self.open_settings(SettingsTab::General);
                }
                self.open_window();
            }
            Choice::Update => {
                self.close_panel();
                self.install_update();
            }
            Choice::Quit => tx.request_quit(),
        }
    }

    pub fn toggle_panel(&mut self) {
        if self.desk.panel_open {
            self.close_panel();
        } else if self.welcome.open || cfg!(target_os = "linux") {
            self.open_window();
        } else if self
            .desk
            .panel_closed
            .is_none_or(|at| at.elapsed() > SAME_PRESS)
        {
            self.desk.panel_open = true;
            self.keep_time();
            self.desk
                .panel
                .show(self.desk.tray.as_ref().and_then(TrayHandle::rect));
        }
    }

    pub fn close_panel(&mut self) {
        if std::mem::replace(&mut self.desk.panel_open, false) {
            self.desk.panel_closed = Some(Instant::now());
            self.desk.panel.hide();
        }
    }

    pub fn open_calendar_from_panel(&mut self) {
        self.go(Route::Calendar);
        self.open_window();
    }

    /// The user came to the main window or left it.
    pub fn main_focused(&mut self, focused: bool) {
        self.desk.in_front = focused;
        self.follow_mini();
        self.follow_shortcuts();
    }

    fn follow_mini(&mut self) {
        let wanted = self.recorder.is_active() && self.settings.mini_player && !self.desk.in_front;
        if self.desk.mini_open == wanted || rune::is_headless() {
            return;
        }
        self.desk.mini_open = wanted;
        if wanted {
            self.desk.mini.show(self.desk.places.mini);
        } else {
            self.desk.mini.hide();
        }
    }

    /// Once a drag is over, the player sticks to a near edge and its place is remembered.
    pub fn mini_moved(&mut self, placement: &WindowPlacement) {
        if !self.desk.mini_open {
            return;
        }
        self.desk.mini_turn += 1;
        let turn = self.desk.mini_turn;
        let moved_to = placement.logical_position();
        let place = mini::stuck(placement);
        self.later(LANDED, move |s, _| {
            if s.desk.mini_turn == turn {
                if place != moved_to {
                    s.desk.mini.move_to(place);
                }
                s.desk.places.mini = Some(place);
                s.save_places();
            }
            false
        });
    }

    pub fn main_moved(&mut self, placement: &WindowPlacement) {
        if !placement.minimized && !placement.full_screen {
            self.desk.places.main = Some(Place::from(placement));
        }
    }

    fn save_places(&self) {
        let places = self.desk.places;
        if let Some(services) = &self.services {
            services.spawn_blocking(move || places.save());
        }
    }
}
