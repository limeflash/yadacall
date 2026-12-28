use rune::{El, Tx, el, icon, row, text};
use rune_headless::{Select, SelectOption, SelectState};

use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const ROW: f32 = 34.0;

/// A compact drop-down list `width` points wide.
pub struct Picker {
    pub key: &'static str,
    pub label: &'static str,
    pub width: f32,
    pub options: Vec<SelectOption>,
    pub current: Option<String>,
}

impl Picker {
    pub fn build(
        self,
        ui: Ui,
        state: &SelectState,
        access: impl for<'a> Fn(&'a mut State) -> &'a mut SelectState + 'static,
        choose: impl Fn(&mut State, &str, &mut Tx) + Clone + 'static,
        layer: &mut Vec<El>,
    ) -> El {
        let width = self.width;
        let shown = self
            .options
            .iter()
            .find(|option| Some(option.id()) == self.current.as_deref())
            .or(self.options.first())
            .map(|option| option.label().to_owned())
            .unwrap_or_default();
        let trigger = row()
            .w(width)
            .h(36.0)
            .gap(8.0)
            .center_y()
            .pl(13.0)
            .pr(12.0)
            .radius(12.0)
            .fill(ui.c.surface)
            .border(1.0, ui.c.border)
            .child(
                text(shown)
                    .font(fonts::sans(12.0, 500.0))
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
            .child(icon(&icons::CHEVRON_DOWN, 14.0).color(ui.c.muted));
        let surface = el()
            .w(width.max(200.0))
            .padding(5.0)
            .radius(14.0)
            .fill(ui.c.surface)
            .border(1.0, ui.c.border)
            .shadow(14.0, 30.0, ui.c.shadow);
        Select::new(self.key)
            .label(self.label)
            .options(&self.options)
            .current(self.current.as_deref())
            .open_state(state, access)
            .on_choose(choose)
            .trigger(trigger)
            .surface(surface)
            .render_option(move |option| {
                row()
                    .w_full()
                    .h(ROW)
                    .gap(8.0)
                    .center_y()
                    .px(10.0)
                    .radius(9.0)
                    .focus_highlight(ui.c.surface_2)
                    .hover_motion(quick(), quick())
                    .child(
                        text(option.label)
                            .font(fonts::SMALL)
                            .truncate()
                            .grow(1.0)
                            .min_w(0.0),
                    )
                    .children(
                        option
                            .detail
                            .map(|detail| text(detail).font(fonts::CAPTION).color(ui.c.muted)),
                    )
                    .children(
                        option
                            .selected
                            .then(|| icon(&icons::CHECK, 14.0).color(ui.c.accent_text)),
                    )
            })
            .build(layer)
    }
}
