use rune::{Key, KeyEvent, Modifier, Shortcut, ShortcutModifier, TextEdit, Tx};
use rune_headless::SelectState;
use yc_app::api::{DictationSettings, McpAccess, SettingsPatch, UserTerm};

use super::State;
use super::memory::Memory;
use super::summaries::Summaries;
use crate::screens::Route;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    General,
    Calls,
    /// Opened from the settings of calls.
    Memory,
    Dictation,
    Models,
    Connections,
    Accounts,
}

/// A shortcut the user can set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    Record,
    Bookmark,
    Dictate,
    PasteAgain,
}

/// What the settings screens keep between frames.
#[derive(Default)]
pub struct SettingsPage {
    pub tab: SettingsTab,
    pub accent: TextEdit,
    pub word: TextEdit,
    /// The shortcut that takes the next keys pressed.
    pub capture: Option<Hotkey>,
    pub menus: Menus,
    pub summaries: Summaries,
    pub memory: Memory,
    writes: u64,
}

#[derive(Default)]
pub struct Menus {
    pub microphone: SelectState,
    pub summaries: SelectState,
    pub summary_model: SelectState,
    pub summary_language: SelectState,
    pub keep_audio: SelectState,
    pub screenshot: SelectState,
    pub history: SelectState,
    pub dictation_model: SelectState,
}

impl State {
    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.go(Route::Settings);
        self.page.tab = tab;
        self.page.capture = None;
        match tab {
            SettingsTab::General => {
                self.page.accent = TextEdit::new(self.settings.accent.trim_start_matches('#'));
                self.refresh_devices();
            }
            SettingsTab::Calls => {
                self.refresh_models();
                self.refresh_reminders();
                self.open_summaries();
                self.refresh_memory();
            }
            SettingsTab::Memory => self.refresh_memory(),
            SettingsTab::Models | SettingsTab::Dictation => self.refresh_models(),
            SettingsTab::Connections | SettingsTab::Accounts => self.refresh_connections(),
        }
    }

    /// Shows the change at once and saves it; the saved settings come back normalised.
    pub fn change(&mut self, patch: SettingsPatch) {
        let model = self.settings.dictation.model.clone();
        self.settings = std::mem::take(&mut self.settings).apply(patch.clone());
        let other_model = self.settings.dictation.model != model;
        self.settings_changed();
        self.page.writes += 1;
        let write = self.page.writes;
        self.request(
            move |api| async move {
                match api.backend.update_settings(patch).await {
                    Ok(saved) => Ok((saved, None)),
                    Err(error) => Ok((api.backend.get_settings().await?, Some(error))),
                }
            },
            move |s, (saved, error), _| {
                if s.page.writes == write {
                    s.settings = saved;
                    s.settings_changed();
                }
                if other_model {
                    s.dictation.reload_speech();
                }
                if let Some(error) = error {
                    s.fail(&error);
                }
            },
        );
    }

    pub fn change_dictation(&mut self, edit: impl FnOnce(&mut DictationSettings)) {
        let mut dictation = self.settings.dictation.clone();
        edit(&mut dictation);
        self.change(SettingsPatch {
            dictation: Some(dictation),
            ..Default::default()
        });
    }

    /// At least one of the two halves of the app stays on.
    pub fn use_calls(&mut self, on: bool) {
        let mut dictation = self.settings.dictation.clone();
        dictation.enabled |= !on;
        self.change(SettingsPatch {
            calls: Some(on),
            dictation: Some(dictation),
            ..Default::default()
        });
    }

    pub fn use_dictation(&mut self, on: bool) {
        let mut dictation = self.settings.dictation.clone();
        dictation.enabled = on;
        self.change(SettingsPatch {
            calls: Some(self.settings.calls || !on),
            dictation: Some(dictation),
            ..Default::default()
        });
    }

    pub fn pick_accent(&mut self, hex: &str) {
        self.page.accent = TextEdit::new(hex.trim_start_matches('#'));
        self.change(SettingsPatch {
            accent: Some(hex.to_owned()),
            ..Default::default()
        });
    }

    /// Takes the typed colour once it is a whole one.
    pub fn type_accent(&mut self) {
        let digits = self
            .page
            .accent
            .text
            .trim()
            .trim_start_matches('#')
            .to_lowercase();
        if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            let accent = Some(format!("#{digits}"));
            self.change(SettingsPatch {
                accent,
                ..Default::default()
            });
        }
    }

    /// Adds the typed word: "Jira", or "джира → Jira" to fix how it is heard.
    pub fn add_word(&mut self) {
        let typed = std::mem::take(&mut self.page.word).text.clone();
        let split = ["→", "->", "="]
            .iter()
            .find_map(|arrow| typed.split_once(arrow));
        let term = match split {
            Some((heard, word)) => UserTerm {
                word: word.trim().to_owned(),
                heard: Some(heard.trim().to_owned()).filter(|heard| !heard.is_empty()),
            },
            None => UserTerm {
                word: typed.trim().to_owned(),
                heard: None,
            },
        };
        if term.word.is_empty() {
            return;
        }
        let mut terms = self.settings.terms.clone();
        terms.push(term);
        self.change(SettingsPatch {
            terms: Some(terms),
            ..Default::default()
        });
    }

    pub fn remove_word(&mut self, index: usize) {
        let mut terms = self.settings.terms.clone();
        if index < terms.len() {
            terms.remove(index);
            self.change(SettingsPatch {
                terms: Some(terms),
                ..Default::default()
            });
        }
    }

    pub fn allow_programs(&mut self, access: McpAccess) {
        self.change(SettingsPatch {
            mcp: Some(access),
            ..Default::default()
        });
    }

    pub fn capture_hotkey(&mut self, hotkey: Option<Hotkey>) {
        self.page.capture = hotkey;
        self.settings_changed();
    }

    /// Hears a key while a shortcut is being set; `true` when the key is taken.
    pub fn capture_key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(hotkey) = self.page.capture else {
            return false;
        };
        if event.key == Key::Escape {
            self.capture_hotkey(None);
            return true;
        }
        if matches!(event.key, Key::Modifier { .. }) {
            return true;
        }
        let shortcut = tx
            .physical_key()
            .and_then(|key| Shortcut::from_physical_key(key, event.mods).ok())
            .filter(|shortcut| shortcut.require_modifier().is_ok());
        match shortcut {
            Some(shortcut) => self.set_hotkey(hotkey, shortcut.to_string()),
            None => self.say(self.tr(
                "Добавь ⌘, ⌃ или ⌥, иначе клавиша перестанет печатать",
                "Add a modifier, or the key will stop typing",
            )),
        }
        true
    }

    /// A modifier let go on its own is a shortcut of its own for dictation.
    pub fn capture_modifier(&mut self, event: &KeyEvent, _: &mut Tx) -> bool {
        if self.page.capture != Some(Hotkey::Dictate) || !cfg!(any(target_os = "macos", windows)) {
            return false;
        }
        let Key::Modifier { modifier, .. } = event.key else {
            return false;
        };
        let name = match modifier {
            Modifier::Fn => Some("Fn".to_owned()),
            other => ShortcutModifier::from_modifier(other)
                .filter(|m| {
                    !matches!(
                        m,
                        ShortcutModifier::LeftShift | ShortcutModifier::RightShift
                    )
                })
                .map(|modifier| modifier.to_string()),
        };
        if let Some(name) = name {
            self.set_hotkey(Hotkey::Dictate, name);
        }
        true
    }

    fn set_hotkey(&mut self, hotkey: Hotkey, keys: String) {
        self.page.capture = None;
        let taken = [
            Hotkey::Record,
            Hotkey::Bookmark,
            Hotkey::Dictate,
            Hotkey::PasteAgain,
        ]
        .into_iter()
        .any(|other| other != hotkey && self.hotkey(other).eq_ignore_ascii_case(&keys));
        if taken {
            self.say(self.tr(
                "Это сочетание уже занято",
                "This shortcut is already in use",
            ));
            self.settings_changed();
            return;
        }
        match hotkey {
            Hotkey::Record => {
                self.change(SettingsPatch {
                    hotkey_record: Some(keys),
                    ..Default::default()
                });
            }
            Hotkey::Bookmark => {
                self.change(SettingsPatch {
                    hotkey_bookmark: Some(keys),
                    ..Default::default()
                });
            }
            Hotkey::Dictate => self.change_dictation(|d| d.key = keys),
            Hotkey::PasteAgain => self.change_dictation(|d| d.paste_again = keys),
        }
    }

    pub fn hotkey(&self, hotkey: Hotkey) -> &str {
        match hotkey {
            Hotkey::Record => &self.settings.hotkey_record,
            Hotkey::Bookmark => &self.settings.hotkey_bookmark,
            Hotkey::Dictate => &self.settings.dictation.key,
            Hotkey::PasteAgain => &self.settings.dictation.paste_again,
        }
    }

    /// Opens the folder with the recordings in the file manager.
    pub fn open_library(&mut self, tx: &mut Tx) {
        let folder = yc_app::paths::expand_tilde(&self.settings.library_dir);
        if let Err(error) = std::fs::create_dir_all(&folder) {
            tracing::warn!(%error, "could not create the library folder");
        }
        if let Err(error) = tx.open_path(&folder) {
            tracing::warn!(%error, "could not open the library folder");
            self.say(self.tr("Не получилось открыть папку", "Could not open the folder"));
        }
    }

    /// The screens and the system follow the settings.
    pub(super) fn settings_changed(&mut self) {
        let hidden = |section| match section {
            Route::Calls => !self.settings.calls,
            Route::Dictation => !self.settings.dictation.enabled,
            _ => false,
        };
        if hidden(self.route.section()) {
            let other = if self.settings.calls {
                Route::Calls
            } else {
                Route::Dictation
            };
            self.go(other);
        }
        self.follow_shortcuts();
        self.follow_dictation();
        self.follow_system();
        self.follow_desk();
    }
}
