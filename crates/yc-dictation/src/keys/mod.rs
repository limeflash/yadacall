//! Watches one modifier that is pressed alone, which ordinary shortcuts cannot express.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(windows)]
use windows as platform;

use std::str::FromStr;

use crate::gesture::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Any,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    Alt,
    Ctrl,
    /// Command on a Mac, the Windows key elsewhere.
    Super,
    /// The globe key of a Mac.
    Fn,
}

/// A modifier pressed without anything else: "Alt", "right_alt", "Fn".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lone {
    pub modifier: Modifier,
    pub side: Side,
}

impl FromStr for Lone {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        let name = name.trim().to_ascii_lowercase();
        let (side, base) = if let Some(base) = name.strip_prefix("left_") {
            (Side::Left, base)
        } else if let Some(base) = name.strip_prefix("right_") {
            (Side::Right, base)
        } else {
            (Side::Any, name.as_str())
        };
        let modifier = match base {
            "alt" | "option" => Modifier::Alt,
            "ctrl" | "control" => Modifier::Ctrl,
            "super" | "cmd" | "command" | "meta" | "win" => Modifier::Super,
            "fn" => Modifier::Fn,
            _ => return Err(()),
        };
        Ok(Self { modifier, side })
    }
}

/// Listens on a thread of its own until dropped.
pub struct Watcher {
    lone: Lone,
    #[cfg(any(target_os = "macos", windows))]
    _listener: platform::Listener,
}

impl Watcher {
    #[cfg(any(target_os = "macos", windows))]
    pub fn start(lone: Lone, on_key: impl Fn(Key) + Send + 'static) -> Self {
        Self {
            lone,
            _listener: platform::Listener::start(lone, Box::new(on_key)),
        }
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    pub fn start(lone: Lone, _: impl Fn(Key) + Send + 'static) -> Self {
        Self { lone }
    }

    pub fn key(&self) -> Lone {
        self.lone
    }
}
