use rune::{El, Transition, el, row, text};

use crate::state::{State, Toast};
use crate::theme::{Ui, fonts, settle};

pub enum Place {
    Top(f32),
    Bottom(f32),
}

pub fn toast(ui: Ui, toast: &Toast, place: Place) -> El {
    let mut card = row()
        .key("toast")
        .role("status")
        .label(toast.text.clone())
        .max_w(440.0)
        .min_h(40.0)
        .px(15.0)
        .py(9.0)
        .gap(14.0)
        .center_y()
        .radius(14.0)
        .fill(ui.c.surface_2)
        .border(1.0, ui.c.border)
        .shadow(12.0, 30.0, ui.c.shadow)
        .transition(Transition::opacity().combined(Transition::offset(0.0, 10.0)))
        .transition_motion(settle(), settle())
        .child(text(toast.text.clone()).font(fonts::SMALL).wrap().shrink());
    if let Some(action) = &toast.action {
        card = card.child(
            text(action.label)
                .key("toast-action")
                .role("button")
                .focusable(true)
                .font(fonts::SMALL_STRONG)
                .color(ui.c.accent_text)
                .on_press(|s: &mut State, tx: &mut rune::Tx| s.take_toast_action(tx)),
        );
    }
    let (top, bottom) = match place {
        Place::Top(gap) => (Some(gap), None),
        Place::Bottom(gap) => (None, Some(gap)),
    };
    el().key("toasts")
        .pin(Some(24.0), top, Some(24.0), bottom)
        .justify_center()
        .child(card)
}
