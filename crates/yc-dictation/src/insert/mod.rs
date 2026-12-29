//! Puts text where the cursor is, in whatever app is in front.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(target_os = "macos", windows)))]
mod other;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(any(target_os = "macos", windows)))]
use other as platform;
#[cfg(windows)]
use windows as platform;

use yc_core::Result;

use crate::AppKind;

/// Whether the system lets the app type into others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    Missing,
    /// This system has no way to do it.
    Unsupported,
}

pub fn access() -> Access {
    platform::access()
}

/// Shows the system's own request; the answer comes later through [`access`].
pub fn request_access() {
    platform::request_access();
}

/// Learns which key types "v" in the current layout. macOS answers this only on the main thread.
pub fn refresh_layout() {
    platform::refresh_layout();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    Inserted,
    /// Nobody took the text; it stays on the clipboard.
    Copied,
}

/// Pastes text and puts the clipboard back the way it was.
#[derive(Default)]
pub struct Inserter(platform::Inserter);

impl Inserter {
    pub fn insert(&mut self, text: &str) -> Result<Placement> {
        self.0.insert(text)
    }

    /// Leaves the text on the clipboard as if it was copied.
    pub fn keep(&mut self, text: &str) -> Result<Placement> {
        self.0.keep(text)
    }
}

/// The app in front.
pub fn front_app() -> Option<AppKind> {
    platform::front_app()
}

/// The character right before the cursor, when the app tells it.
pub fn before_cursor() -> Option<char> {
    platform::before_cursor()
}
