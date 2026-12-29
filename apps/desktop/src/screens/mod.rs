mod ask;
mod calendar;
mod calls;
mod dictation;
mod meeting;
mod recording;
mod settings;
mod welcome;

use std::time::Duration;

use rune::{Cx, El, TextEdit, el};
use yc_app::api::{PendingRecovery, Source, ThemeChoice};
use yc_core::meeting::MeetingId;

use crate::components::shell::shell;
use crate::components::toast::{Place, toast};
use crate::state::{LibraryView, Line, Mark, MeetingTab, Phase, Search, SettingsTab, State};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Calls,
    Ask,
    Calendar,
    Meeting,
    Recording,
    Dictation,
    Settings,
}

impl Route {
    /// Whether the header offers to start a recording.
    pub fn can_record(self) -> bool {
        self.section() == Route::Calls && self != Route::Recording
    }

    /// The header tab a screen belongs to.
    pub fn section(self) -> Route {
        match self {
            Route::Calls | Route::Ask | Route::Calendar | Route::Meeting | Route::Recording => {
                Route::Calls
            }
            other => other,
        }
    }
}

/// The meeting the design boards show.
const DEMO_MEETING: &str = "0199d0a0-0000-7000-8000-000000000002";
const DEMO_PROCESSING: &str = "0199d0a0-0000-7000-8000-000000000003";

type Scene = (&'static str, fn(&mut State));

pub const SCENES: &[Scene] = &[
    ("calls", |_| {}),
    ("calendar", |s| s.stage(|s| s.go(Route::Calendar))),
    ("new-recording", |s| s.stage(State::open_recording)),
    ("recording", |s| {
        s.stage(|s| {
            s.recorder.title = TextEdit::new("Ревью дизайна личного кабинета");
            s.start_from_form();
            s.stage(mid_call);
        });
    }),
    ("calls-recording", |s| {
        s.stage(|s| {
            s.start_from_form();
            s.stage(|s| s.go(Route::Calls));
        });
    }),
    ("meeting", |s| s.stage(open_first)),
    ("transcript", |s| {
        s.stage(|s| {
            open_first(s);
            s.meeting.tab = MeetingTab::Transcript;
        });
    }),
    ("meeting-menu", |s| {
        s.stage(|s| {
            open_first(s);
            s.meeting.menu.open();
        });
    }),
    ("meeting-names", |s| {
        s.stage(|s| {
            open_first(s);
            s.stage(State::open_naming);
        });
    }),
    ("meeting-search", |s| {
        s.stage(|s| {
            open_first(s);
            s.meeting.tab = MeetingTab::Transcript;
            s.meeting.people_open = true;
            let query = TextEdit::new("экран");
            s.meeting.search = Some(Search {
                query,
                ..Search::default()
            });
        });
    }),
    ("meeting-delete", |s| {
        s.stage(|s| {
            open_first(s);
            s.meeting.confirm_delete = true;
            s.meeting.people_open = true;
            s.say("Сохранено в Markdown");
        });
    }),
    ("settings", |s| {
        s.stage(|s| s.open_settings(SettingsTab::General))
    }),
    ("settings-calls", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Calls))
    }),
    ("settings-memory", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Memory))
    }),
    ("settings-dictation", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Dictation))
    }),
    ("settings-dictation-no-words", |s| {
        s.stage(|s| {
            s.open_settings(SettingsTab::Dictation);
            s.stage(|s| {
                let models = s.models.overview.iter_mut().flat_map(|all| &mut all.models);
                for model in models.filter(|model| model.family == "GigaAM") {
                    model.installed = true;
                    s.settings.dictation.model = Some(model.id.clone());
                }
            });
        })
    }),
    ("settings-models", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Models))
    }),
    ("settings-connections", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Connections))
    }),
    ("settings-accounts", |s| {
        s.stage(|s| s.open_settings(SettingsTab::Accounts))
    }),
    ("calls-off", |s| {
        s.stage(|s| {
            s.open_settings(SettingsTab::General);
            s.use_calls(false);
        });
    }),
    ("welcome", |s| s.stage(State::open_welcome)),
    ("welcome-dictation", |s| {
        s.stage(|s| {
            s.open_welcome();
            s.welcome_calls();
        });
    }),
    ("dictation-only", |s| {
        s.stage(|s| {
            s.use_calls(false);
            s.open_dictation();
        });
    }),
    ("dictation", |s| s.stage(State::open_dictation)),
    ("dictation-locked", |s| {
        s.stage(|s| {
            s.open_dictation();
            s.dictation.locked = true;
        });
    }),
    ("dictation-lavender", |s| {
        s.stage(|s| {
            s.pick_accent("#b8acf2");
            s.open_dictation();
        });
    }),
    ("dictation-listening", |s| {
        s.stage(|s| {
            s.open_dictation();
            s.dictation.wave.live.set([3.1, 1.0, 0.8, 0.0]);
            s.dictation.phase = Phase::Listening { hands_free: false };
            s.dictation.words = "Привет! Макеты настроек залил, посмотри,".into();
        });
    }),
    ("processing", |s| {
        s.stage(|s| s.open_meeting(DEMO_PROCESSING, None))
    }),
    ("tasks", |s| {
        s.stage(|s| s.library.view = LibraryView::Tasks)
    }),
    ("light", |s| s.stage(lights_on)),
    ("light-meeting", |s| {
        s.stage(|s| {
            lights_on(s);
            open_first(s);
            s.meeting.tab = MeetingTab::Transcript;
        });
    }),
    ("light-models", |s| {
        s.stage(|s| {
            lights_on(s);
            s.open_settings(SettingsTab::Models);
        });
    }),
    ("light-dictation", |s| {
        s.stage(|s| {
            lights_on(s);
            s.open_dictation();
        });
    }),
    ("light-calendar", |s| {
        s.stage(|s| {
            lights_on(s);
            s.go(Route::Calendar);
        });
    }),
    ("unfinished", |s| {
        s.stage(|s| {
            s.library.unfinished = vec![PendingRecovery {
                id: MeetingId::new(),
                title: "Ревью релиза".into(),
                started_at: s.now - chrono::Duration::hours(3),
                source: Source::Recording,
                audio_ms: 25 * 60_000,
                live_segments: 140,
            }];
        });
    }),
    ("tray", |s| s.stage(State::toggle_panel)),
    ("later", |s| {
        s.stage(|s| {
            s.calendar
                .events
                .retain(|e| e.start > s.now + chrono::Duration::minutes(15));
        });
    }),
    ("soon", |s| {
        s.stage(|s| {
            if let Some(call) = s.calendar.events.iter_mut().find(|e| e.start > s.now) {
                call.start = s.now + chrono::Duration::seconds(112);
            }
        });
    }),
    ("ask", |s| {
        s.stage(|s| {
            s.ask.question = TextEdit::new("Что мы решили про экран разрешений?");
            s.ask();
        });
    }),
];

fn mid_call(s: &mut State) {
    let mut snapshot = s.recorder.snapshot.clone();
    snapshot.elapsed_ms = 772_000;
    s.set_recorder(snapshot);
    s.recorder.marks = [194, 598]
        .map(|at| Mark {
            at: Duration::from_secs(at),
            label: None,
        })
        .into();
    s.recorder.live = [
        (false, "А на мобильной кнопка не уезжает под клавиатуру?"),
        (
            true,
            "Проверю на айфоне, но по макету она должна оставаться на месте.",
        ),
    ]
    .map(|(mine, text)| Line {
        mine,
        text: text.into(),
    })
    .into();
    s.meters.ring.set([0.75, 0.35, 3.1, 1.0]);
}

fn lights_on(s: &mut State) {
    s.settings.theme = ThemeChoice::Light;
}

fn open_first(s: &mut State) {
    s.open_meeting(DEMO_MEETING, None);
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let ui = s.ui(cx);
    cx.foreground(ui.c.text);
    cx.focus_ring(2.0, 2.0, ui.c.focus);
    if !s.ready {
        return el().w_full().h_full().fill(ui.c.bg);
    }
    if s.welcome.open {
        return welcome::view(s, ui, cx).children(
            s.toast
                .as_ref()
                .map(|shown| toast(ui, shown, Place::Bottom(24.0))),
        );
    }
    let mut layer = Vec::new();
    let screen = match s.route {
        Route::Calls => calls::view(s, ui, &mut layer),
        Route::Ask => ask::view(s, ui),
        Route::Calendar => calendar::view(s, ui),
        Route::Recording => recording::view(s, ui, &mut layer),
        Route::Meeting => meeting::view(s, ui, &mut layer),
        Route::Settings => settings::view(s, ui, &mut layer),
        Route::Dictation => dictation::view(s, ui),
    };
    let place = match s.route {
        Route::Meeting => Place::Bottom(134.0),
        Route::Recording => Place::Top(54.0),
        _ => Place::Bottom(84.0),
    };
    shell(s, ui, cx, screen)
        .children(s.toast.as_ref().map(|shown| toast(ui, shown, place)))
        .children(layer)
}
