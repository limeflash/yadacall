//! Opening at login. The entry has the name YadaCall 0.1 gave it, so an old one is taken over.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const HIDDEN: &str = "--minimized";
const NAME: &str = "YadaCall";

/// The last answer wins, however quickly the switch is flipped.
static WANTED: AtomicBool = AtomicBool::new(false);
static CHANGING: Mutex<()> = Mutex::new(());

/// Remembers what is wanted; [`apply`] does the work.
pub fn want(on: bool) {
    WANTED.store(on, Ordering::Release);
}

/// Blocks on the file system or the registry.
pub fn apply() -> Result<(), String> {
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    set(WANTED.load(Ordering::Acquire))
}

/// The app was opened by the system at login and stays in the tray.
pub fn is_hidden_start() -> bool {
    std::env::args().any(|arg| arg == HIDDEN)
}

#[cfg(target_os = "macos")]
fn set(on: bool) -> Result<(), String> {
    let agent = yc_app::paths::home_dir().join(format!("Library/LaunchAgents/{NAME}.plist"));
    if !on {
        return match std::fs::remove_file(&agent) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let program = program
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let entry = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{NAME}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{program}</string>
    <string>{HIDDEN}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
    );
    if std::fs::read_to_string(&agent).is_ok_and(|current| current == entry) {
        return Ok(());
    }
    if let Some(folder) = agent.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(&agent, entry).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "macos"))]
fn set(on: bool) -> Result<(), String> {
    use rune::login_item::{LoginItemOptions, set_enabled_with};

    let entry = LoginItemOptions::new()
        .app_id(NAME)
        .display_name(NAME)
        .arg(HIDDEN);
    set_enabled_with(on, &entry)
        .map(|_| ())
        .map_err(|e| e.to_string())
}
