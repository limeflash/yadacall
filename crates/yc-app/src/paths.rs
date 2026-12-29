//! Where YadaCall keeps things: app data (index, models, runtimes, calibration) and the meeting library.
//!
//! App data goes where the app says, overridable with `YADACALL_DATA_DIR` for development and tests. `YADACALL_LIBRARY_DIR` can isolate a development library. The library
//! defaults to `~/Созвоны` when the UI language is Russian and
//! `~/YadaCall` otherwise; the user can move it in the settings.

use std::path::{Path, PathBuf};

/// Environment variable that overrides the app data directory.
pub const DATA_DIR_ENV: &str = "YADACALL_DATA_DIR";

/// Home directory of the current user.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Default library folder for a UI language.
pub fn default_library_dir(russian: bool) -> PathBuf {
    home_dir().join(if russian {
        "Созвоны"
    } else {
        "YadaCall"
    })
}

/// Whether the system language is Russian (used for first-run defaults before the user chose one).
pub fn system_is_russian() -> bool {
    sys_locale::get_locale().is_some_and(|l| l.to_ascii_lowercase().starts_with("ru"))
}

/// Expands a leading `~` or `~/`.
pub fn expand_tilde(path: &str) -> PathBuf {
    let path = path.trim();
    if path == "~" {
        return home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        return home_dir().join(rest);
    }
    PathBuf::from(path)
}

/// Shows a path with `~` for the home directory (what the settings screen displays).
pub fn collapse_home(path: &Path) -> String {
    let home = home_dir();
    match path.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Ok(rest) => format!("~/{}", rest.to_string_lossy()),
        Err(_) => path.to_string_lossy().into_owned(),
    }
}

/// Resolves the app data directory: the env override, else the given default.
pub fn data_dir(default: impl FnOnce() -> PathBuf) -> PathBuf {
    std::env::var_os(DATA_DIR_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilde_round_trip() {
        let p = expand_tilde("~/Созвоны");
        assert!(p.ends_with("Созвоны"));
        assert_eq!(collapse_home(&p), "~/Созвоны");
        assert_eq!(expand_tilde("/abs/path"), PathBuf::from("/abs/path"));
    }
}
