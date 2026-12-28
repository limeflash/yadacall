//! Mapping between the UI's [`Settings`] and the engine's [`yc_engine::Settings`], plus the few
//! app-level preferences the engine has no place for (`app-prefs.json`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use yc_engine::settings as es;

use crate::api::{
    DictationSettings, KeepAudio, KeysSet, McpAccess, Settings, SettingsPatch, SummaryMode,
    SummarySettings, ThemeChoice, UiLanguage, UserTerm,
};
use crate::bookmark_screenshot::BookmarkScreenshot;
use crate::paths;

/// What we learned about the system-audio permission, for when macOS cannot be asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SystemAudioKnown {
    #[default]
    Unknown,
    Granted,
    Denied,
}

/// App-level preferences stored next to the index in `app-prefs.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppPrefs {
    pub onboarded: bool,
    pub mini_player: bool,
    pub system_audio: SystemAudioKnown,
    /// The default text-embedding model was installed, or the user removed or cancelled it: the app
    /// does not queue it again by itself.
    pub embedder_settled: bool,
    /// Live bookmark capture preference. Kept at its default for old app-prefs files.
    #[serde(default)]
    pub bookmark_screenshot: BookmarkScreenshot,
    pub calls: bool,
    /// `None` until the first-run screen of a version with dictation was answered.
    pub dictation: Option<DictationSettings>,
    pub dock_icon: bool,
    /// Installs from before the switch existed keep the read access they had.
    #[serde(default = "read_access")]
    pub mcp: McpAccess,
}

fn read_access() -> McpAccess {
    McpAccess::Read
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            onboarded: false,
            mini_player: true,
            system_audio: SystemAudioKnown::Unknown,
            embedder_settled: false,
            bookmark_screenshot: BookmarkScreenshot::Window,
            calls: true,
            dictation: None,
            dock_icon: true,
            mcp: McpAccess::Off,
        }
    }
}

impl AppPrefs {
    /// Reads the file; defaults when missing or damaged.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Writes the file atomically (errors are only logged: these are conveniences).
    pub fn save(&self, path: &Path) {
        let tmp = path.with_extension("json.tmp");
        let ok = serde_json::to_vec_pretty(self)
            .map_err(|e| e.to_string())
            .and_then(|b| std::fs::write(&tmp, b).map_err(|e| e.to_string()))
            .and_then(|()| std::fs::rename(&tmp, path).map_err(|e| e.to_string()));
        if let Err(e) = ok {
            tracing::warn!("could not save {}: {e}", path.display());
        }
    }
}

/// Settings written the first time the app runs (the engine's own defaults suit tests, not the UI).
pub fn first_run(s: &mut es::Settings, library: &Path, russian: bool) {
    s.ui_language = if russian { "ru" } else { "en" }.to_owned();
    s.meeting_language = if russian {
        es::MeetingLanguage::Ru
    } else {
        es::MeetingLanguage::Auto
    };
    s.theme = es::Theme::Dark;
    s.accent = "#7dd3a0".to_owned();
    s.hotkeys.toggle_recording = "Alt+Shift+R".to_owned();
    s.hotkeys.bookmark = "Alt+Shift+M".to_owned();
    s.library_dir = Some(library.to_path_buf());
    s.summary_provider =
        serde_json::to_value(SummaryMode::default()).unwrap_or(serde_json::Value::Null);
}

/// Engine settings -> UI settings.
pub fn to_api(
    s: &es::Settings,
    effective_library: &Path,
    app: &AppPrefs,
    mode: &SummaryMode,
    keys_set: KeysSet,
) -> Settings {
    Settings {
        theme: match s.theme {
            es::Theme::System => ThemeChoice::System,
            es::Theme::Light => ThemeChoice::Light,
            es::Theme::Dark => ThemeChoice::Dark,
        },
        accent: s.accent.clone(),
        ui_language: if s.russian() {
            UiLanguage::Ru
        } else {
            UiLanguage::En
        },
        meeting_language: s.meeting_language.code().to_owned(),
        keep_audio: match s.keep_audio {
            es::KeepAudio::None => KeepAudio::None,
            es::KeepAudio::Days7 => KeepAudio::Days7,
            es::KeepAudio::Days30 => KeepAudio::Days30,
            es::KeepAudio::Forever => KeepAudio::Forever,
        },
        library_dir: paths::collapse_home(s.library_dir.as_deref().unwrap_or(effective_library)),
        hotkey_record: s.hotkeys.toggle_recording.clone(),
        hotkey_bookmark: s.hotkeys.bookmark.clone(),
        bookmark_screenshot: app.bookmark_screenshot,
        launch_at_login: s.launch_at_login,
        recording_reminder: s.recording_reminder,
        recognize_voices: s.recognise_voices,
        mini_player: app.mini_player,
        terms: s.terms.clone(),
        summary_language: s.summary_language.code().to_owned(),
        mic_device: s.mic_device.clone(),
        calls: app.calls,
        dictation: app.dictation.clone().unwrap_or_default(),
        dock_icon: app.dock_icon,
        mcp: app.mcp,
        summaries: SummarySettings {
            mode: mode.clone(),
            keys_set,
        },
        onboarded: app.onboarded && app.dictation.is_some(),
    }
}

/// Applies the plain (non-summary) fields of a patch to the engine settings and the app prefs.
pub fn apply_patch(s: &mut es::Settings, onboarded: bool, p: &SettingsPatch) {
    // During onboarding the language picked there also decides which recogniser gets downloaded
    // (GigaAM for Russian, Parakeet otherwise), unless the meeting language is set explicitly.
    if !onboarded
        && p.meeting_language.is_none()
        && let Some(lang) = p.ui_language
    {
        s.meeting_language = match lang {
            UiLanguage::Ru => es::MeetingLanguage::Ru,
            UiLanguage::En => es::MeetingLanguage::Auto,
        };
    }
    if let Some(v) = p.theme {
        s.theme = match v {
            ThemeChoice::System => es::Theme::System,
            ThemeChoice::Light => es::Theme::Light,
            ThemeChoice::Dark => es::Theme::Dark,
        };
    }
    if let Some(v) = &p.accent {
        s.accent = v.clone();
    }
    if let Some(v) = p.ui_language {
        s.ui_language = match v {
            UiLanguage::Ru => "ru",
            UiLanguage::En => "en",
        }
        .to_owned();
    }
    if let Some(v) = &p.meeting_language {
        s.meeting_language = language(v);
    }
    if let Some(v) = &p.summary_language {
        s.summary_language = language(v);
    }
    if let Some(v) = &p.mic_device {
        s.mic_device.clone_from(v);
    }
    if let Some(v) = p.keep_audio {
        s.keep_audio = match v {
            KeepAudio::None => es::KeepAudio::None,
            KeepAudio::Days7 => es::KeepAudio::Days7,
            KeepAudio::Days30 => es::KeepAudio::Days30,
            KeepAudio::Forever => es::KeepAudio::Forever,
        };
    }
    if let Some(v) = &p.library_dir
        && !v.trim().is_empty()
    {
        s.library_dir = Some(paths::expand_tilde(v));
    }
    if let Some(v) = &p.hotkey_record {
        s.hotkeys.toggle_recording = v.clone();
    }
    if let Some(v) = &p.hotkey_bookmark {
        s.hotkeys.bookmark = v.clone();
    }
    if let Some(v) = p.launch_at_login {
        s.launch_at_login = v;
    }
    if let Some(v) = p.recording_reminder {
        s.recording_reminder = v;
    }
    if let Some(v) = p.recognize_voices {
        s.recognise_voices = v;
    }
    if let Some(v) = &p.terms {
        s.terms = clean_terms(v);
    }
}

pub fn apply_app_patch(app: &mut AppPrefs, p: &SettingsPatch) {
    if let Some(v) = p.mini_player {
        app.mini_player = v;
    }
    if let Some(v) = p.bookmark_screenshot {
        app.bookmark_screenshot = v;
    }
    if let Some(v) = p.calls {
        app.calls = v;
    }
    if let Some(v) = &p.dictation {
        app.dictation = Some(v.clone());
    }
    if let Some(v) = p.dock_icon {
        app.dock_icon = v;
    }
    if let Some(v) = p.mcp {
        app.mcp = v;
    }
    if let Some(v) = p.onboarded {
        app.onboarded = v;
        if v {
            app.dictation.get_or_insert_default();
        }
    }
}

fn language(code: &str) -> es::MeetingLanguage {
    match code {
        "ru" => es::MeetingLanguage::Ru,
        "en" => es::MeetingLanguage::En,
        _ => es::MeetingLanguage::Auto,
    }
}

/// Normalises a mode coming from the UI (trims names and URLs).
pub fn clean_mode(mode: &SummaryMode) -> SummaryMode {
    match mode {
        SummaryMode::Off => SummaryMode::Off,
        SummaryMode::Local { model } => SummaryMode::Local {
            model: model.trim().to_owned(),
        },
        SummaryMode::Ollama { base, model } => SummaryMode::Ollama {
            base: *base,
            model: model.trim().to_owned(),
        },
        SummaryMode::Api {
            provider,
            model,
            base_url,
        } => SummaryMode::Api {
            provider: *provider,
            model: model.trim().to_owned(),
            base_url: base_url
                .as_deref()
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(str::to_owned),
        },
    }
}

/// The catalog id an on-device model choice of the UI ("gemma-4-e4b") stands for: an exact id, else the
/// first catalog id that continues it ("gemma-4-e4b-q4-0").
pub fn local_model_choice(ids: &[&str], value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let prefix = format!("{value}-");
    ids.iter()
        .find(|id| **id == value)
        .or_else(|| ids.iter().find(|id| id.starts_with(&prefix)))
        .map(|id| (*id).to_owned())
}

/// Location of the app prefs file.
pub fn prefs_path(data_dir: &Path) -> PathBuf {
    data_dir.join("app-prefs.json")
}

/// Trims the user's words, drops empty and duplicate ones (case-insensitively) and caps the list.
fn clean_terms(raw: &[UserTerm]) -> Vec<UserTerm> {
    let trim = |text: &str| -> String { text.trim().chars().take(60).collect() };
    let mut out: Vec<UserTerm> = Vec::new();
    for term in raw {
        let word = trim(&term.word);
        let heard = term
            .heard
            .as_deref()
            .map(trim)
            .filter(|heard| !heard.is_empty());
        let known = |t: &UserTerm| t.word.eq_ignore_ascii_case(&word) && t.heard == heard;
        if word.is_empty() || out.iter().any(known) {
            continue;
        }
        out.push(UserTerm { word, heard });
        if out.len() >= 200 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_choice_matches_catalog_ids() {
        let ids = ["gemma-4-e2b-q4-0", "gemma-4-e4b-q4-0", "gemma-4-e4b-q8-0"];
        assert_eq!(
            local_model_choice(&ids, "gemma-4-e4b").as_deref(),
            Some("gemma-4-e4b-q4-0")
        );
        assert_eq!(
            local_model_choice(&ids, "gemma-4-e4b-q8-0").as_deref(),
            Some("gemma-4-e4b-q8-0")
        );
        assert_eq!(local_model_choice(&ids, "llama").as_deref(), None);
    }

    #[test]
    fn onboarding_language_picks_the_meeting_language() {
        let mut s = es::Settings::default();
        let mut app = AppPrefs::default();
        let patch = SettingsPatch {
            ui_language: Some(UiLanguage::En),
            ..Default::default()
        };
        apply_patch(&mut s, app.onboarded, &patch);
        assert_eq!(s.ui_language, "en");
        assert_eq!(s.meeting_language, es::MeetingLanguage::Auto);
        // After onboarding the meeting language is left alone.
        app.onboarded = true;
        apply_patch(
            &mut s,
            app.onboarded,
            &SettingsPatch {
                ui_language: Some(UiLanguage::Ru),
                ..Default::default()
            },
        );
        assert_eq!(s.meeting_language, es::MeetingLanguage::Auto);
    }

    #[test]
    fn first_run_and_back() {
        let mut s = es::Settings::default();
        first_run(&mut s, Path::new("/tmp/lib"), false);
        let mode = crate::adapters::parse_summary_mode(&s.summary_provider).unwrap();
        let api = to_api(
            &s,
            Path::new("/tmp/lib"),
            &AppPrefs::default(),
            &mode,
            KeysSet::default(),
        );
        assert_eq!(api.ui_language, UiLanguage::En);
        assert_eq!(api.meeting_language, "auto");
        assert_eq!(api.summaries.mode, SummaryMode::default());
        assert!(!api.onboarded);
        let json = serde_json::to_value(&api.summaries).unwrap();
        assert_eq!(json["mode"], "local");
        assert_eq!(json["keysSet"]["ollamaCloud"], false);
    }

    #[test]
    fn ui_modes_are_trimmed() {
        let m = clean_mode(&SummaryMode::Api {
            provider: crate::api::ApiProvider::OpenAiCompatible,
            model: " gpt-4o ".into(),
            base_url: Some("  ".into()),
        });
        assert_eq!(
            m,
            SummaryMode::Api {
                provider: crate::api::ApiProvider::OpenAiCompatible,
                model: "gpt-4o".into(),
                base_url: None
            }
        );
    }

    #[test]
    fn user_terms_are_trimmed_and_deduplicated() {
        let raw = vec![" Kafka ".into(), "kafka".into(), "".into(), "SLA".into()];
        assert_eq!(
            clean_terms(&raw),
            vec![UserTerm::from("Kafka"), UserTerm::from("SLA")]
        );
    }
}
