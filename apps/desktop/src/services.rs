//! The engine and the calendar integrations, reachable from the window's thread.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use rune::{AppHandle, Tx};
use yc_app::api::{Backend, EventSink, Settings};
use yc_app::backend::{BackendConfig, EngineBackend};
use yc_app::demo::DemoBackend;
use yc_app::dictation::{self, Dictation, SharedHistory};
use yc_app::integrations::demo::DemoIntegrations;
use yc_app::integrations::real::{AutoRecord, OpenUrl, RealIntegrations};
use yc_app::integrations::{IntegrationSink, Integrations};
use yc_app::paths;
use yc_core::events::{EngineEvent, RecorderState};

use crate::state::{Meters, State};

const APP_DIR: &str = "app.yadacall.desktop";
/// Quieter than this the other side of a call counts as silent.
const HEARD: f32 = 0.01;

type Calendar = Arc<OnceLock<Arc<RealIntegrations>>>;

pub struct Services {
    pub backend: Arc<dyn Backend>,
    pub integrations: Arc<dyn Integrations>,
    /// Where long work reports its progress.
    pub events: EventSink,
    engine: Option<Arc<EngineBackend>>,
    calendar: Option<Arc<RealIntegrations>>,
    runtime: tokio::runtime::Runtime,
}

impl Services {
    pub fn start(handle: &AppHandle<State>, meters: &Meters) -> Result<Arc<Self>, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .thread_name("yadacall-engine")
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let listener = Calendar::default();
        let engine_events = engine_sink(handle.clone(), meters.clone(), Arc::clone(&listener));
        let calendar_events = integration_sink(handle.clone());
        if is_demo() {
            let backend = DemoBackend::new(engine_events.clone());
            let integrations = DemoIntegrations::new(calendar_events);
            if !rune::is_headless() {
                runtime.spawn(Arc::clone(&backend).run());
                runtime.spawn(Arc::clone(&integrations).run());
            }
            return Ok(Arc::new(Self {
                backend,
                integrations,
                events: engine_events,
                engine: None,
                calendar: None,
                runtime,
            }));
        }

        let data_dir = data_dir();
        let mut config = BackendConfig::new(&data_dir, engine_events.clone());
        config.tinyasr = tinyasr_dir();
        config.library_dir = std::env::var_os("YADACALL_LIBRARY_DIR").map(PathBuf::from);
        let engine = runtime
            .block_on(EngineBackend::open(config))
            .map_err(|e| e.to_string())?;
        let browser = handle.clone();
        let open: OpenUrl = Arc::new(move |url: &str| {
            let url = url.to_owned();
            browser.update_if(move |_, tx| {
                if tx.open_url_redacted(&url).is_err() {
                    tracing::warn!("could not open the browser");
                }
                false
            });
        });
        let _guard = runtime.enter();
        let calendar =
            RealIntegrations::open(&data_dir, calendar_events, open).map_err(|e| e.to_string())?;
        let _ = listener.set(Arc::clone(&calendar));
        let recorder = handle.clone();
        let auto_record: AutoRecord = Arc::new(move |outcome| {
            recorder.update(move |s, tx| s.join_call(outcome, tx));
        });
        runtime.spawn(Arc::clone(&calendar).run(auto_record));
        drop(_guard);
        Ok(Arc::new(Self {
            backend: Arc::clone(&engine) as Arc<dyn Backend>,
            integrations: Arc::clone(&calendar) as Arc<dyn Integrations>,
            events: engine_events,
            engine: Some(engine),
            calendar: Some(calendar),
            runtime,
        }))
    }

    /// Starts listening for the dictation key; the demo has nothing to listen with.
    pub fn start_dictation(
        &self,
        settings: &Settings,
        history: Option<SharedHistory>,
        events: dictation::EventSink,
    ) -> Option<Dictation> {
        self.engine
            .as_ref()
            .map(|engine| engine.start_dictation(settings, history, events))
    }

    /// Remembers that this meeting is the recording of that calendar event.
    pub fn note_meeting(&self, event: &str, meeting: &str) {
        if let Some(calendar) = &self.calendar {
            calendar.note_meeting(event, meeting);
        }
    }

    pub fn spawn(&self, work: impl Future<Output = ()> + Send + 'static) {
        self.runtime.spawn(work);
    }

    pub fn spawn_blocking(&self, work: impl FnOnce() + Send + 'static) {
        self.runtime.spawn_blocking(work);
    }

    /// Stops background work; an unfinished recording stays recoverable on disk.
    pub fn shutdown(&self) {
        if let Some(calendar) = &self.calendar {
            calendar.stop();
        }
        if let Some(engine) = &self.engine {
            self.runtime.block_on(engine.shutdown());
        }
    }
}

/// The folder with TinyASR next to the app; a debug build uses what `scripts/tinyasr.sh` made.
fn tinyasr_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("YADACALL_TINYASR_DIR") {
        return Some(dir.into());
    }
    let executable = std::env::current_exe().ok()?;
    let beside = executable.parent()?;
    let bundled = if cfg!(target_os = "macos") {
        beside.parent()?.join("Resources/tinyasr")
    } else if cfg!(windows) {
        beside.join("tinyasr")
    } else {
        beside.parent()?.join("share/yadacall-desktop/tinyasr")
    };
    let built = cfg!(debug_assertions).then(|| {
        PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tools/tinyasr-helper/dist"
        ))
    });
    [Some(bundled), built]
        .into_iter()
        .flatten()
        .find(|dir| dir.is_dir())
}

pub fn is_demo() -> bool {
    std::env::var_os("YADACALL_DEMO").is_some_and(|v| v != "0" && !v.is_empty())
}

/// The data live in a folder of their own, so the system the app runs in is left alone.
pub fn is_set_apart() -> bool {
    is_demo() || std::env::var_os("YADACALL_DATA_DIR").is_some()
}

pub fn data_dir() -> PathBuf {
    paths::data_dir(|| {
        let home = paths::home_dir();
        if cfg!(target_os = "macos") {
            home.join("Library/Application Support")
        } else if cfg!(windows) {
            std::env::var_os("APPDATA").map_or_else(|| home.join("AppData/Roaming"), PathBuf::from)
        } else {
            std::env::var_os("XDG_DATA_HOME")
                .map_or_else(|| home.join(".local/share"), PathBuf::from)
        }
        .join(APP_DIR)
    })
}

/// The calendar hears about recordings too: it has to tell the app's microphone from a call's
/// and to know when the other side fell silent.
fn engine_sink(handle: AppHandle<State>, meters: Meters, calendar: Calendar) -> EventSink {
    Arc::new(move |event| {
        match &event {
            EngineEvent::Levels { mic, system } => {
                meters.set(*mic, *system);
                if system.peak > HEARD
                    && let Some(calendar) = calendar.get()
                {
                    calendar.note_sound();
                }
                return;
            }
            EngineEvent::Recorder { state, .. } => {
                if let Some(calendar) = calendar.get() {
                    let on = matches!(state, RecorderState::Recording | RecorderState::Paused);
                    calendar.set_recording(on);
                }
            }
            _ => {}
        }
        handle.update_if(move |s, tx: &mut Tx| s.on_engine_event(event, tx));
    })
}

fn integration_sink(handle: AppHandle<State>) -> IntegrationSink {
    Arc::new(move |event| handle.update_if(move |s, tx: &mut Tx| s.on_integration_event(event, tx)))
}
