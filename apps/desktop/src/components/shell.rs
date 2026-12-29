use rune::{Cx, El, LoopSpec, col, el, icon, row, spacer, text};

use super::mascot::mascot;
use crate::screens::Route;
use crate::state::{SettingsTab, State};
use crate::theme::{Ui, fonts, icons, quick};

pub const HEADER_HEIGHT: f32 = 60.0;
const SIDE: f32 = 16.0;

/// The window: the shared header with a screen under it.
pub fn shell(s: &State, ui: Ui, cx: &Cx<State>, screen: El) -> El {
    col()
        .w_full()
        .h_full()
        .fill(ui.c.bg)
        .child(header(s, ui, cx))
        .child(screen.grow(1.0).min_h(0.0))
}

fn header(s: &State, ui: Ui, cx: &Cx<State>) -> El {
    let insets = cx.chrome_insets();
    let side = |content: El| content.flex_basis(0.0).grow(1.0).min_w(0.0).center_y();
    row()
        .key("header")
        .h(HEADER_HEIGHT)
        .w_full()
        .px(SIDE)
        .gap(12.0)
        .center_y()
        .window_drag()
        .child(
            side(row())
                .children((insets.leading > 0.0).then(|| el().w(insets.leading).shrink_by(0.0)))
                .children((s.route != Route::Dictation).then(|| logo(ui))),
        )
        .children((s.settings.calls && s.settings.dictation.enabled).then(|| tabs(s, ui)))
        .child(
            side(row())
                .gap(8.0)
                .child(spacer())
                .child(settings_button(s, ui))
                .children(s.route.can_record().then(|| record_button(s, ui)))
                .children((insets.trailing > 0.0).then(|| el().w(insets.trailing).shrink_by(0.0))),
        )
}

fn logo(ui: Ui) -> El {
    el().key("logo")
        .role("button")
        .label("YadaCall")
        .focusable(true)
        .on_press(|s: &mut State| s.go(Route::Calls))
        .child(mascot(ui, 32.0))
}

fn tabs(s: &State, ui: Ui) -> El {
    let tab = |key: &'static str, label: &'static str, route: Route| {
        let current = s.route.section() == route;
        el().key(key)
            .role("tab")
            .label(label)
            .checked(current)
            .focusable(true)
            .h(32.0)
            .px(14.0)
            .center()
            .radius(11.0)
            .fill(if current {
                ui.c.surface_2
            } else {
                ui.c.surface_2.alpha(0.0)
            })
            .hover_motion(quick(), quick())
            .on_press(move |s: &mut State| match route {
                Route::Dictation => s.open_dictation(),
                route => s.go(route),
            })
            .child(text(label).font(fonts::SMALL_STRONG).color(if current {
                ui.c.text
            } else {
                ui.c.muted
            }))
    };
    row()
        .key("tabs")
        .role("tablist")
        .label(ui.tr("Разделы", "Sections"))
        .gap(2.0)
        .padding(3.0)
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(tab("calls", ui.tr("Звонки", "Calls"), Route::Calls))
        .child(tab(
            "dictation",
            ui.tr("Диктовка", "Dictation"),
            Route::Dictation,
        ))
}

fn settings_button(s: &State, ui: Ui) -> El {
    let current = s.route == Route::Settings;
    el().key("settings")
        .role("button")
        .label(ui.tr("Настройки", "Settings"))
        .focusable(true)
        .size(36.0, 36.0)
        .center()
        .radius(11.0)
        .fill(if current {
            ui.c.surface_2
        } else {
            ui.c.surface_2.alpha(0.0)
        })
        .hover_group()
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(|s: &mut State| s.open_settings(SettingsTab::General))
        .child(
            icon(&icons::GEAR, 19.0)
                .color(if current { ui.c.text } else { ui.c.muted })
                .group_color(ui.c.text),
        )
}

fn record_button(s: &State, ui: Ui) -> El {
    let button = row()
        .key("record")
        .role("button")
        .focusable(true)
        .h(36.0)
        .px(14.0)
        .gap(8.0)
        .center_y()
        .radius(12.0)
        .fill(ui.c.accent)
        .press_scale(0.97)
        .on_press(|s: &mut State| s.open_recording());
    if s.recorder.is_active() {
        button
            .label(ui.tr("Вернуться к записи", "Back to the recording"))
            .child(recording_dot(8.0, ui.c.on_accent))
            .child(
                text("")
                    .font(fonts::mono(13.0, 600.0))
                    .live_text_reflow(&s.recorder.clock.text)
                    .color(ui.c.on_accent),
            )
    } else {
        let label = ui.tr("Записать", "Record");
        button
            .label(label)
            .child(el().size(8.0, 8.0).radius(4.0).fill(ui.c.on_accent))
            .child(
                text(label)
                    .font(fonts::sans(13.0, 650.0))
                    .color(ui.c.on_accent),
            )
    }
}

pub fn recording_dot(size: f32, color: rune::Color) -> El {
    el().size(size, size)
        .radius(size / 2.0)
        .fill(color)
        .looping(LoopSpec::opacity(1.0, 0.0, 0.25, 1.0))
        .a11y_hidden()
}
