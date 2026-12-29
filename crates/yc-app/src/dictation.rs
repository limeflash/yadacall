//! Dictation set up from the app's settings, with the models the user has.

use std::path::Path;
use std::sync::{Arc, Mutex};

use yc_audio::DeviceSel;
use yc_dictation::{LoadSpeech, Press, Speech, TinySpeech, WholeSpeech};
use yc_hub::catalog::ModelEngine;

use crate::adapters::hub::ModelHub;
use crate::adapters::ml::asr_loader;
use crate::adapters::{SharedPrefs, read_prefs};
use crate::api::{DictationPress, Settings};

pub use yc_audio::Chime;
pub use yc_dictation::{
    Access, Config, Dictation, Entry, Event, EventSink, History, Lone, Outcome, Problem,
    SharedHistory, access, refresh_layout,
};

/// Puts the app on the system's list and shows that list: the system's own question does not come
/// when it already knows an earlier build.
pub fn request_access() {
    yc_dictation::request_access();
    crate::permissions::open_accessibility_settings();
}

const HISTORY: &str = "dictation.json";

pub fn config(settings: &Settings) -> Config {
    let dictation = &settings.dictation;
    Config {
        lone: dictation.key.parse().ok(),
        press: match dictation.press {
            DictationPress::Hold => Press::Hold,
            DictationPress::Toggle => Press::Toggle,
        },
        polish: dictation.polish,
        adapt: dictation.adapt,
        microphone: settings
            .mic_device
            .clone()
            .map_or(DeviceSel::Default, DeviceSel::Named),
        terms: settings.terms.clone(),
        keep_days: dictation.history.days(),
    }
}

/// `history` is the one already open, if any.
pub(crate) fn start(
    data_dir: &Path,
    settings: &Settings,
    history: Option<SharedHistory>,
    load: LoadSpeech,
    events: EventSink,
) -> Dictation {
    let config = config(settings);
    let history = history.unwrap_or_else(|| {
        let file = data_dir.join(HISTORY);
        Arc::new(Mutex::new(History::open(file, config.keep_days)))
    });
    Dictation::start(history, config, load, events)
}

/// The model chosen for dictation, else the one for calls, else the built-in one.
pub(crate) fn loader(hub: Arc<ModelHub>, prefs: SharedPrefs) -> LoadSpeech {
    Arc::new(move || {
        let prefs = read_prefs(&prefs);
        let chosen = [&prefs.dictation, &prefs.asr]
            .into_iter()
            .flatten()
            .filter_map(|id| hub.spec(id).ok())
            .find(|spec| hub.is_installed(spec))
            .filter(|spec| spec.engine != Some(ModelEngine::TinyAsr));
        let speech: Box<dyn Speech> = match chosen {
            Some(spec) => Box::new(WholeSpeech::new(asr_loader(&hub, spec, prefs.words)?()?)),
            None => Box::new(TinySpeech::start(
                hub.tinyasr()?,
                hub.tinyasr_packs(),
                prefs.words,
            )?),
        };
        Ok(speech)
    })
}
