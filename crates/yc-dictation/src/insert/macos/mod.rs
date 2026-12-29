mod clipboard;
mod focus;
mod keyboard;

use std::thread;
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2_app_kit::NSWorkspace;
use yc_core::Result;

use super::{Access, Placement};
use crate::AppKind;

pub use focus::before_cursor;
pub use keyboard::{access, refresh_layout, request_access};

/// Remote desktops and virtual machines take a shortcut's keys one by one, so they get real typing.
const REMOTE: [&str; 12] = [
    "com.microsoft.rdc",
    "com.microsoft.windowsapp",
    "com.apple.screensharing",
    "com.philandro.anydesk",
    "com.teamviewer.",
    "com.vmware.",
    "com.omnissa.",
    "com.citrix.",
    "com.realvnc.",
    "com.parallels.",
    "com.utmapp.",
    "tv.parsec.",
];

pub fn front_app() -> Option<AppKind> {
    autoreleasepool(|_| {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(AppKind {
            name: app.localizedName()?.to_string(),
            id: app
                .bundleIdentifier()
                .map(|id| id.to_string())
                .unwrap_or_default(),
        })
    })
}

#[derive(Default)]
pub struct Inserter {
    clipboard: clipboard::Clipboard,
}

impl Inserter {
    pub fn insert(&mut self, text: &str) -> Result<Placement> {
        autoreleasepool(|_| {
            let front = front_app();
            if access() != Access::Granted || front.is_none() {
                return self.keep(text);
            }
            keyboard::wait_for_modifiers();
            let id = front.map(|app| app.id.to_lowercase()).unwrap_or_default();
            if REMOTE.iter().any(|known| id.starts_with(known)) {
                keyboard::type_slowly(text);
                return Ok(Placement::Inserted);
            }
            if focus::drops_pastes() {
                keyboard::type_text(text);
                return Ok(Placement::Inserted);
            }
            let offer = self.clipboard.offer(text)?;
            keyboard::paste();
            if offer.taken() {
                self.clipboard.restore_later(offer);
                Ok(Placement::Inserted)
            } else {
                self.keep(text)
            }
        })
    }

    pub fn keep(&mut self, text: &str) -> Result<Placement> {
        self.clipboard.keep(text)?;
        Ok(Placement::Copied)
    }
}

fn pause(millis: u64) {
    thread::sleep(Duration::from_millis(millis));
}
