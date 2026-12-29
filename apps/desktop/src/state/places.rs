use std::path::PathBuf;

use rune::WindowPlacement;
use serde::{Deserialize, Serialize};

/// Where the windows were left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Places {
    pub main: Option<Place>,
    pub mini: Option<(f64, f64)>,
}

/// A window's frame in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place {
    position: (i32, i32),
    size: (u32, u32),
    scale: f64,
    maximized: bool,
}

impl Places {
    fn file() -> PathBuf {
        crate::services::data_dir().join("windows.json")
    }

    pub fn load() -> Self {
        std::fs::read(Self::file())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let saved = serde_json::to_vec(self)
            .map_err(std::io::Error::from)
            .and_then(|bytes| std::fs::write(Self::file(), bytes));
        if let Err(error) = saved {
            tracing::warn!(%error, "could not remember where the windows are");
        }
    }
}

impl From<&WindowPlacement> for Place {
    fn from(placement: &WindowPlacement) -> Self {
        let (position, size) = placement
            .restore
            .unwrap_or((placement.position, placement.content_size));
        Self {
            position,
            size,
            scale: placement.scale,
            maximized: placement.maximized,
        }
    }
}

impl From<Place> for WindowPlacement {
    fn from(place: Place) -> Self {
        Self {
            position: place.position,
            content_position: place.position,
            content_size: place.size,
            scale: place.scale,
            maximized: place.maximized,
            ..Self::default()
        }
    }
}
