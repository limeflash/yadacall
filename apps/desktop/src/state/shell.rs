use super::{Hotkey, State};
use crate::format;
use crate::platform::{Global, autostart};

impl State {
    /// Takes the shortcuts the settings ask for; none while a new one is being set.
    pub(super) fn follow_shortcuts(&mut self) {
        if rune::is_headless() || crate::services::is_demo() || self.services.is_none() {
            return;
        }
        let mut wanted = Vec::new();
        if self.page.capture.is_none() && self.settings.onboarded {
            let mut ask = |hotkey| {
                let keys = self.hotkey(hotkey);
                if !keys.is_empty() {
                    wanted.push((Global::Set(hotkey), keys.to_owned()));
                }
            };
            if self.settings.calls {
                ask(Hotkey::Record);
                ask(Hotkey::Bookmark);
            }
            if self.settings.dictation.enabled && !self.dictation.paused {
                ask(Hotkey::PasteAgain);
                if !self.dictates_with_modifier() {
                    ask(Hotkey::Dictate);
                }
            }
            wanted.extend(self.dictation_shortcuts());
        }
        let taken = self.hotkeys.follow(&self.handle, &wanted);
        if let Some(keys) = taken.first().filter(|keys| *keys != "Escape") {
            let keys = format::keycaps(keys).join(if cfg!(target_os = "macos") { "" } else { "+" });
            self.say(match self.settings.ui_language {
                yc_app::api::UiLanguage::Ru => {
                    format!("{keys} занято другой программой. Поменяй сочетание в настройках")
                }
                yc_app::api::UiLanguage::En => {
                    format!("{keys} belongs to another program. Change it in the settings")
                }
            });
        }
    }

    /// The Dock and the login items follow the settings.
    pub(super) fn follow_system(&mut self) {
        let settings = &self.settings;
        let wanted = (settings.dock_icon, settings.launch_at_login);
        let is_apart = rune::is_headless() || crate::services::is_set_apart();
        let before = self.system.replace(wanted);
        if is_apart || before == Some(wanted) {
            return;
        }
        let (dock_icon, at_login) = wanted;
        if before.is_none_or(|(dock, _)| dock != dock_icon) {
            self.handle.set_dock_icon(dock_icon);
        }
        if before.is_none_or(|(_, login)| login != at_login)
            && let Some(services) = &self.services
        {
            autostart::want(at_login);
            services.spawn_blocking(|| {
                if let Err(error) = autostart::apply() {
                    tracing::warn!(error, "could not change what opens at login");
                }
            });
        }
    }

    /// The dictation key is a modifier on its own, which the system has no shortcuts for.
    fn dictates_with_modifier(&self) -> bool {
        self.settings
            .dictation
            .key
            .parse::<yc_app::dictation::Lone>()
            .is_ok()
    }
}
