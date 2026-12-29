use std::time::Duration;

use yc_app::api::{PermissionKind, PermissionState, Permissions, SettingsPatch};
use yc_app::dictation::{self, Access};
use yc_app::permissions::open_system_settings;

use super::State;
use crate::screens::Route;

const RECHECK: Duration = Duration::from_secs(1);

/// The first run: what the app is for and what the system has to allow.
pub struct Welcome {
    pub open: bool,
    pub calls: bool,
    pub dictation: bool,
    pub permissions: Option<Permissions>,
    /// The system lets the app put text into other programs.
    pub can_paste: bool,
    pub asking: Option<PermissionKind>,
}

impl Default for Welcome {
    fn default() -> Self {
        Self {
            open: false,
            calls: true,
            dictation: true,
            permissions: None,
            can_paste: false,
            asking: None,
        }
    }
}

impl State {
    pub fn open_welcome(&mut self) {
        self.welcome.open = true;
        self.check_permissions();
    }

    pub fn welcome_calls(&mut self) {
        self.welcome.calls = !self.welcome.calls;
        self.welcome.dictation |= !self.welcome.calls;
    }

    pub fn welcome_dictation(&mut self) {
        self.welcome.dictation = !self.welcome.dictation;
        self.welcome.calls |= !self.welcome.dictation;
    }

    /// Follows what the user allows in the system settings while the screen is open.
    fn check_permissions(&mut self) {
        self.welcome.can_paste = dictation::access() == Access::Granted;
        self.request(
            |api| async move { api.backend.permissions().await },
            |s, permissions, _| {
                s.welcome.permissions = Some(permissions);
                if s.welcome.open && !rune::is_headless() {
                    s.later(RECHECK, |s, _| {
                        s.check_permissions();
                        false
                    });
                }
            },
        );
    }

    /// The system asks only once; after a refusal the way is through its settings.
    pub fn allow(&mut self, kind: PermissionKind) {
        let refused = self.welcome.permissions.is_some_and(|given| {
            let state = match kind {
                PermissionKind::Microphone => given.microphone,
                PermissionKind::SystemAudio => given.system_audio,
                PermissionKind::ScreenRecording => given.screen_recording,
            };
            state == PermissionState::Denied
        });
        if refused {
            open_system_settings(kind);
            if kind == PermissionKind::Microphone {
                return;
            }
        }
        self.welcome.asking = Some(kind);
        self.request(
            move |api| async move { Ok(api.backend.request_permission(kind).await) },
            |s, answer, _| {
                s.welcome.asking = None;
                match answer {
                    Ok(permissions) => s.welcome.permissions = Some(permissions),
                    Err(error) => s.fail(&error),
                }
            },
        );
    }

    pub fn finish_welcome(&mut self) {
        self.welcome.open = false;
        let mut dictation = self.settings.dictation.clone();
        dictation.enabled = self.welcome.dictation;
        self.change(SettingsPatch {
            calls: Some(self.welcome.calls),
            dictation: Some(dictation),
            onboarded: Some(true),
            ..Default::default()
        });
        if self.welcome.calls {
            self.go(Route::Calls);
        } else {
            self.open_dictation();
        }
    }
}
