use rune::{El, Icon, LoopSpec, Spring, Tx, col, el, icon, row, text};

use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const ON: f32 = 16.0;

/// A card of settings, one under another with hairlines between them.
pub fn group(ui: Ui, key: &'static str, rows: impl IntoIterator<Item = El>) -> El {
    let rows = rows.into_iter().enumerate().map(|(i, row)| {
        if i == 0 {
            row
        } else {
            row.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), None)
                    .h(1.0)
                    .fill(ui.c.border),
            )
        }
    });
    col()
        .key(key)
        .w_full()
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .children(rows)
}

/// One setting: a name, an optional note under it and the control on the right.
pub fn setting(
    ui: Ui,
    key: &'static str,
    name: impl Into<String>,
    note: Option<String>,
    control: El,
) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(52.0)
        .px(17.0)
        .py(9.0)
        .gap(16.0)
        .center_y()
        .child(caption(ui, text(name.into()).font(fonts::BODY), note))
        .child(control.shrink_by(0.0))
}

/// A setting that is on or off; the whole row takes the press.
pub fn toggle(
    ui: Ui,
    key: &'static str,
    name: &'static str,
    note: Option<&'static str>,
    on: bool,
    set: impl Fn(&mut State, bool, &mut Tx) + 'static,
) -> El {
    setting(ui, key, name, note.map(str::to_owned), switch_face(ui, on))
        .role("switch")
        .label(name)
        .checked(on)
        .focusable(true)
        .on_press(move |s: &mut State, tx: &mut Tx| set(s, !on, tx))
}

/// Two lines of text that take the free space of a row.
pub fn caption(ui: Ui, name: El, note: Option<String>) -> El {
    col()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .gap(1.0)
        .child(name)
        .children(note.map(|note| text(note).font(fonts::CAPTION).color(ui.c.muted).wrap()))
}

pub fn switch(
    ui: Ui,
    key: &'static str,
    label: impl Into<String>,
    on: bool,
    set: impl Fn(&mut State, bool, &mut Tx) + 'static,
) -> El {
    switch_face(ui, on)
        .key(key)
        .role("switch")
        .label(label)
        .checked(on)
        .focusable(true)
        .on_press(move |s: &mut State, tx: &mut Tx| set(s, !on, tx))
}

fn switch_face(ui: Ui, on: bool) -> El {
    el().size(40.0, 24.0)
        .shrink_by(0.0)
        .radius(12.0)
        .fill(if on { ui.c.accent } else { ui.c.surface_2 })
        .child(
            el().key("thumb")
                .pin(Some(3.0), Some(3.0), None, None)
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(if on { ui.c.on_accent } else { ui.c.muted })
                .offset(if on { ON } else { 0.0 }, 0.0)
                .offset_motion(Spring::new(0.3, 0.7)),
        )
}

/// The heading of a part of a settings page.
pub fn section(ui: Ui, name: &'static str, aside: Option<&'static str>) -> El {
    row()
        .w_full()
        .px(4.0)
        .pt(12.0)
        .gap(12.0)
        .items_baseline()
        .child(
            text(name)
                .role("heading")
                .font(fonts::SMALL_STRONG)
                .color(ui.c.muted)
                .grow(1.0),
        )
        .children(aside.map(|aside| text(aside).font(fonts::sans(12.5, 400.0)).color(ui.c.muted)))
}

/// A heading with a link to a related page on the right.
pub fn section_link(
    ui: Ui,
    name: &'static str,
    link: &'static str,
    open: impl Fn(&mut State) + 'static,
) -> El {
    section(ui, name, None).child(
        text(link)
            .key("section-link")
            .role("link")
            .focusable(true)
            .font(fonts::sans(12.5, 400.0))
            .color(ui.c.muted)
            .hover_group()
            .group_color(ui.c.text)
            .on_press(open),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Primary,
    Quiet,
    Danger,
}

/// A 28-point pill button.
pub fn pill(
    ui: Ui,
    key: &'static str,
    tone: Tone,
    glyph: Option<&'static Icon>,
    label: &'static str,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let clear = ui.c.surface.alpha(0.0);
    let (fill, line, ink, hover) = match tone {
        Tone::Plain => (ui.c.surface, ui.c.border, ui.c.text, ui.c.surface_2),
        Tone::Primary => (ui.c.accent, ui.c.accent, ui.c.on_accent, ui.c.accent),
        Tone::Quiet => (clear, clear, ui.c.muted, ui.c.surface_2),
        Tone::Danger => (ui.c.danger_soft, clear, ui.c.danger_text, ui.c.danger_soft),
    };
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(28.0)
        .px(12.0)
        .gap(8.0)
        .center()
        .shrink_by(0.0)
        .radius(14.0)
        .fill(fill)
        .border(1.0, line)
        .hover_fill(hover)
        .hover_motion(quick(), quick())
        .press_scale(0.97)
        .on_press(action)
        .children(glyph.map(|glyph| icon(glyph, 12.0).color(ink)))
        .child(text(label).font(fonts::sans(12.0, 650.0)).color(ink))
}

/// A compact choice between a few words.
pub fn inset<T: Copy + PartialEq + 'static>(
    ui: Ui,
    key: &'static str,
    label: impl Into<String>,
    options: &[(T, &'static str)],
    chosen: T,
    choose: impl Fn(&mut State, T) + Clone + 'static,
) -> El {
    let option = |&(value, name): &(T, &'static str)| {
        let current = value == chosen;
        let choose = choose.clone();
        el().key(name)
            .role("radio")
            .label(name)
            .checked(current)
            .focusable(true)
            .h(28.0)
            .px(12.0)
            .center()
            .radius(9.0)
            .fill(if current {
                ui.c.surface
            } else {
                ui.c.surface.alpha(0.0)
            })
            .on_press(move |s: &mut State| choose(s, value))
            .child(text(name).font(fonts::sans(12.0, 650.0)).color(if current {
                ui.c.text
            } else {
                ui.c.muted
            }))
    };
    row()
        .key(key)
        .role("radiogroup")
        .label(label)
        .shrink_by(0.0)
        .gap(2.0)
        .padding(2.0)
        .radius(11.0)
        .fill(ui.c.surface_2)
        .children(options.iter().map(option))
}

/// A choice that can be marked: a plus turns into a tick.
pub fn mark_chip(
    ui: Ui,
    label: impl Into<String>,
    marked: bool,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let ink = if marked { ui.c.accent_text } else { ui.c.text };
    row()
        .key(format!("chip-{label}"))
        .role("checkbox")
        .label(label.clone())
        .checked(marked)
        .focusable(true)
        .h(36.0)
        .px(15.0)
        .gap(8.0)
        .center_y()
        .radius(12.0)
        .fill(if marked {
            ui.c.accent_soft
        } else {
            ui.c.accent_soft.alpha(0.0)
        })
        .border(
            1.0,
            if marked {
                ui.c.accent_line
            } else {
                ui.c.border
            },
        )
        .press_scale(0.97)
        .on_press(action)
        .child(icon(if marked { &icons::CHECK } else { &icons::PLUS }, 12.0).color(ink))
        .child(text(label).font(fonts::SMALL_STRONG).color(ink))
}

/// The keys of a shortcut as caps.
pub fn keys(ui: Ui, names: &[String]) -> El {
    let cap = |name: &String| {
        el().h(24.0)
            .min_w(24.0)
            .px(7.0)
            .center()
            .radius(7.0)
            .fill(ui.c.surface_2)
            .border(1.0, ui.c.border)
            .child(text(name.clone()).font(fonts::mono(12.0, 700.0)))
    };
    row().gap(4.0).center_y().children(names.iter().map(cap))
}

pub fn spinner(size: f32, color: rune::Color) -> El {
    icon(&icons::SPINNER, size)
        .color(color)
        .looping(LoopSpec::rotation(1.0))
        .a11y_hidden()
}

pub fn status_dot(color: rune::Color) -> El {
    el().size(8.0, 8.0).radius(4.0).fill(color).a11y_hidden()
}
