use rune::{Key, KeyEvent, Tx};

use crate::screens::Route;
use crate::state::{SettingsTab, State};

/// Keys no focused control has claimed.
pub fn on_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let bare = !(event.mods.cmd || event.mods.ctrl || event.mods.alt || event.mods.shift);
    match &event.key {
        Key::Command(',') => s.open_settings(SettingsTab::General),
        Key::Command('f') if s.route == Route::Meeting => s.open_search(tx),
        Key::Text(typed) if bare && s.route == Route::Meeting => match typed.as_str() {
            " " => s.toggle_playback(),
            "b" | "и" => s.add_mark(s.meeting.playback.at_ms, None),
            _ => return false,
        },
        _ => return false,
    }
    true
}
