mod history;
mod stage;

use rune::{El, col, el};

use crate::state::State;
use crate::theme::Ui;

pub fn view(s: &State, ui: Ui) -> El {
    el().w_full().child(stage::waves(s, ui)).child(
        col()
            .w_full()
            .h_full()
            .child(stage::view(s, ui))
            .child(history::view(s, ui)),
    )
}
