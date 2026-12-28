use rune::{AppHandle, Shortcut, ShortcutError, ShortcutId, ShortcutPhase};

use crate::state::{Hotkey, State};

/// What a shortcut heard in every app does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Global {
    Set(Hotkey),
    /// Escape, taken only while someone dictates.
    CancelDictation,
}

/// The shortcuts this app holds.
#[derive(Default)]
pub struct Hotkeys {
    held: Vec<(Global, String, Option<ShortcutId>)>,
}

impl Hotkeys {
    /// Holds exactly the `wanted` ones; returns those that another program turned out to keep to
    /// itself. They are tried again every time.
    pub fn follow(
        &mut self,
        handle: &AppHandle<State>,
        wanted: &[(Global, String)],
    ) -> Vec<String> {
        self.held.retain(|(global, keys, id)| {
            let keep = wanted.iter().any(|(g, k)| g == global && k == keys);
            if !keep
                && let Some(id) = id
                && let Err(error) = handle.unregister_shortcut(*id)
            {
                tracing::debug!(%error, keys, "could not release a shortcut");
            }
            keep
        });
        let mut taken = Vec::new();
        for (global, keys) in wanted {
            let known = self.held.iter_mut().find(|(held, _, _)| held == global);
            if known.as_ref().is_some_and(|(_, _, id)| id.is_some()) {
                continue;
            }
            let registered = register(handle, *global, keys);
            if let Some((_, _, id)) = known {
                *id = registered.ok();
                continue;
            }
            let id = registered
                .inspect_err(|error| {
                    tracing::warn!(%error, keys, "could not take a shortcut");
                    taken.push(keys.clone());
                })
                .ok();
            self.held.push((*global, keys.clone(), id));
        }
        taken
    }
}

fn register(
    handle: &AppHandle<State>,
    global: Global,
    keys: &str,
) -> Result<ShortcutId, ShortcutError> {
    let shortcut: Shortcut = keys.parse()?;
    if global == Global::Set(Hotkey::Dictate) {
        return handle.register_hold_shortcut(shortcut, |s: &mut State, event, _| {
            s.dictation.key(event.phase == ShortcutPhase::Pressed);
        });
    }
    handle.register_shortcut(shortcut, move |s: &mut State, _| match global {
        Global::Set(Hotkey::Record) => s.toggle_recording(),
        Global::Set(Hotkey::Bookmark) => s.add_bookmark(),
        Global::Set(Hotkey::PasteAgain) => s.dictation.paste_again(),
        Global::Set(Hotkey::Dictate) => {}
        Global::CancelDictation => s.dictation.cancel(),
    })
}
