use rune::{El, el, text};

use crate::state::speaker_slot;
use crate::theme::{Ui, fonts};

/// A round initial in the speaker's colour; a dashed question mark for a voice nobody named.
pub fn avatar(ui: Ui, key: &str, name: Option<&str>, size: f32) -> El {
    let circle = el()
        .size(size, size)
        .shrink_by(0.0)
        .center()
        .radius(size / 2.0)
        .a11y_hidden();
    let initial = name.and_then(|name| name.chars().next());
    let letter = |shown: String| text(shown).font(fonts::sans(size * 0.41, 700.0));
    match initial {
        Some(initial) => circle
            .fill(ui.c.speakers[speaker_slot(key)])
            .child(letter(initial.to_uppercase().to_string()).color(ui.c.ink)),
        None => circle
            .border(1.5, ui.c.faint)
            .border_dash(3.0, 3.0)
            .child(letter("?".to_owned()).color(ui.c.muted)),
    }
}
