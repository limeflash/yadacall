use rune::{El, Transition, Tx, col, el, row, spacer, text};
use rune_headless::Dialog;

use super::controls::{danger_button, primary_button, secondary_button};
use crate::state::State;
use crate::theme::{Ui, fonts, settle};

/// A window over the screen with a title, some content and two buttons.
pub struct Sheet {
    pub key: &'static str,
    pub title: &'static str,
    pub message: &'static str,
    pub body: Option<El>,
    pub confirm: &'static str,
    pub danger: bool,
}

impl Sheet {
    pub fn build(
        self,
        ui: Ui,
        close: impl Fn(&mut State) + Clone + 'static,
        confirm: impl Fn(&mut State, &mut Tx) + 'static,
        layer: &mut Vec<El>,
    ) {
        let cancel = close.clone();
        let done = if self.danger {
            danger_button(ui, "confirm", self.confirm, confirm)
        } else {
            primary_button(ui, "confirm", self.confirm, confirm)
        };
        let card = col()
            .w(400.0)
            .max_h(560.0)
            .padding(20.0)
            .gap(14.0)
            .radius(20.0)
            .fill(ui.c.surface)
            .border(1.0, ui.c.border)
            .shadow(24.0, 60.0, ui.c.shadow)
            .transition(Transition::opacity().combined(Transition::scale(0.97)))
            .transition_motion(settle(), settle())
            .child(
                col()
                    .gap(5.0)
                    .child(text(self.title).role("heading").font(fonts::CARD_TITLE))
                    .child(
                        text(self.message)
                            .font(fonts::SMALL)
                            .color(ui.c.muted)
                            .wrap(),
                    ),
            )
            .children(self.body)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(spacer())
                    .child(secondary_button(
                        ui,
                        "cancel",
                        ui.tr("Отмена", "Cancel"),
                        move |s, _| {
                            cancel(s);
                        },
                    ))
                    .child(done),
            );
        Dialog::new(self.key)
            .open(true)
            .label(self.title)
            .scrim(el().fill(ui.c.backdrop).transition(Transition::opacity()))
            .content(card)
            .on_close(close)
            .build(layer);
    }
}
