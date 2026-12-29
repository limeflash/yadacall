use rune::{El, Icon, Tx, col, el, icon, row, text, text_input};

use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

/// A 30-point icon button that lights up under the pointer.
pub fn icon_button(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .help(label)
        .focusable(true)
        .size(30.0, 30.0)
        .center()
        .radius(9.0)
        .group_fill(ui.c.surface_2)
        .group_color(ui.c.text)
        .hover_group()
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(action)
        .child(icon(glyph, 16.0).color(ui.c.muted).group_color(ui.c.text))
}

/// A text tab: bold when selected.
pub fn text_tab(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    selected: bool,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    text(label)
        .key(key)
        .role("tab")
        .checked(selected)
        .focusable(true)
        .font(fonts::sans(14.0, if selected { 700.0 } else { 500.0 }))
        .color(if selected { ui.c.text } else { ui.c.muted })
        .on_press(action)
}

pub fn checkbox(
    ui: Ui,
    label: String,
    checked: bool,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    el().key("check")
        .role("checkbox")
        .label(label)
        .checked(checked)
        .focusable(true)
        .size(18.0, 18.0)
        .center()
        .radius(6.0)
        .fill(if checked { ui.c.accent } else { ui.c.surface })
        .border(1.5, if checked { ui.c.accent } else { ui.c.faint })
        .hover_border(ui.c.accent_line)
        .on_press(action)
        .children(checked.then(|| {
            icon(&icons::CHECK, 13.0)
                .key("mark")
                .color(ui.c.on_accent)
                .transition(rune::Transition::scale(0.4))
        }))
}

/// A filled button in the accent colour.
pub fn primary_button(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_frame(key, label, action).fill(ui.c.accent).child(
        text(label)
            .font(fonts::sans(13.0, 650.0))
            .color(ui.c.on_accent),
    )
}

/// A filled button for something that can't be undone.
pub fn danger_button(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_frame(key, label, action)
        .fill(ui.c.danger)
        .child(text(label).font(fonts::sans(13.0, 650.0)).color(ui.c.ink))
}

/// A quiet button with an outline.
pub fn secondary_button(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_frame(key, label, action)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .hover_fill(ui.c.surface_2)
        .child(text(label).font(fonts::SMALL_STRONG))
}

fn button_frame(
    key: &'static str,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(36.0)
        .px(14.0)
        .gap(8.0)
        .center()
        .radius(11.0)
        .hover_motion(quick(), quick())
        .press_scale(0.97)
        .on_press(action)
}

/// The floating question field at the bottom of a screen.
pub struct Dock {
    pub width: f32,
    pub side: f32,
    pub placeholder: &'static str,
    /// Stands over the field: the player of an open meeting.
    pub above: Option<El>,
}

pub fn ask_dock(s: &State, ui: Ui, dock: Dock) -> El {
    let Dock {
        width,
        side,
        placeholder,
        above,
    } = dock;
    let field = row()
        .w_full()
        .max_w(width)
        .h(48.0)
        .gap(10.0)
        .center_y()
        .pl(19.0)
        .pr(6.0)
        .radius(24.0)
        .fill(ui.c.dock)
        .border(1.0, ui.c.border)
        .backdrop_blur(16.0)
        .shadow(12.0, 30.0, ui.c.shadow)
        .child(
            text_input(&s.ask.question, fonts::BODY)
                .key("question")
                .label(placeholder)
                .single_line()
                .placeholder(placeholder, ui.c.muted)
                .grow(1.0)
                .min_w(0.0)
                .on_edit(|s: &mut State| &mut s.ask.question)
                .on_submit(|s: &mut State, _| s.ask()),
        )
        .child(
            el().key("send")
                .role("button")
                .label(ui.tr("Спросить", "Ask"))
                .focusable(true)
                .size(36.0, 36.0)
                .center()
                .radius(18.0)
                .fill(ui.c.surface_2)
                .press_scale(0.94)
                .on_press(|s: &mut State| s.ask())
                .child(icon(&icons::ARROW_UP, 16.0).color(ui.c.muted)),
        );
    el().key("dock")
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .h(if above.is_some() { 150.0 } else { 110.0 })
        .linear_gradient(
            std::f32::consts::PI,
            [(0.0, ui.c.bg.alpha(0.0)), (0.6, ui.c.bg)],
        )
        .child(
            col()
                .pin(Some(0.0), None, Some(0.0), Some(18.0))
                .center_y()
                .px(side)
                .gap(8.0)
                .children(above)
                .child(field),
        )
}

pub fn back_link(ui: Ui, label: impl Into<String>, action: impl Fn(&mut State) + 'static) -> El {
    let label = label.into();
    row()
        .key("back")
        .role("link")
        .label(label.clone())
        .focusable(true)
        .self_start()
        .gap(6.0)
        .center_y()
        .hover_group()
        .on_press(action)
        .child(
            icon(&icons::BACK, 14.0)
                .color(ui.c.muted)
                .group_color(ui.c.text),
        )
        .child(
            text(label)
                .font(fonts::SMALL)
                .color(ui.c.muted)
                .group_color(ui.c.text),
        )
}

/// A small rounded button with an icon.
pub fn chip_button(
    ui: Ui,
    key: &'static str,
    glyph: &'static Icon,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(28.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .press_scale(0.97)
        .on_press(action)
        .child(icon(glyph, 12.0))
        .child(text(label).font(fonts::sans(12.0, 600.0)))
}

/// The outline around a text field and whatever stands beside it.
pub fn field_box(ui: Ui, height: f32) -> El {
    row()
        .w_full()
        .h(height)
        .px(15.0)
        .gap(10.0)
        .center_y()
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
}

/// A row of equal tabs with a thumb that slides to the chosen one.
pub fn segmented<T: Copy + PartialEq + 'static>(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    options: &[(T, &'static str)],
    chosen: T,
    choose: impl Fn(&mut State, T) + Clone + 'static,
) -> El {
    let segment = |&(value, name): &(T, &'static str)| {
        let current = value == chosen;
        let choose = choose.clone();
        el().key(name)
            .role("tab")
            .label(name)
            .checked(current)
            .focusable(true)
            .grow(1.0)
            .flex_basis(0.0)
            .h(28.0)
            .center()
            .on_press(move |s: &mut State| choose(s, value))
            .children(current.then(|| {
                el().key("thumb")
                    .matched(key)
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(10.0)
                    .fill(ui.c.surface_2)
                    .border(1.0, ui.c.accent_line)
            }))
            .child(text(name).font(fonts::sans(12.0, 600.0)).color(if current {
                ui.c.text
            } else {
                ui.c.muted
            }))
    };
    row()
        .key(key)
        .role("tablist")
        .label(label)
        .w_full()
        .padding(4.0)
        .radius(13.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .children(options.iter().map(segment))
}

/// A small pill with one word on it.
pub fn tiny_button(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(22.0)
        .px(9.0)
        .center()
        .radius(8.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .hover_border(ui.c.accent_line)
        .hover_motion(quick(), quick())
        .press_scale(0.97)
        .on_press(action)
        .child(text(label).font(fonts::sans(11.0, 600.0)))
}
