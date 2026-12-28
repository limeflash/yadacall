mod accounts;
mod calls;
mod connections;
mod dictation;
mod general;
mod memory;
mod models;
mod summaries;

use rune::{El, col, el, row, text};

use crate::components::form::{Tone, keys, pill, setting};
use crate::format;
use crate::state::{Hotkey, SettingsTab, State};
use crate::theme::{Ui, enter, fonts, quick};

const SIDE: f32 = 24.0;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let page = match s.page.tab {
        SettingsTab::General => general::view(s, ui, layer),
        SettingsTab::Calls => calls::view(s, ui, layer),
        SettingsTab::Memory => memory::view(s, ui),
        SettingsTab::Dictation => dictation::view(s, ui, layer),
        SettingsTab::Models => models::view(s, ui, layer),
        SettingsTab::Connections => connections::view(s, ui),
        SettingsTab::Accounts => accounts::view(s, ui),
    };
    let (transition, enter, exit) = enter();
    col()
        .key("settings-scroll")
        .w_full()
        .scroll(Default::default())
        .child(
            col()
                .w_full()
                .px(SIDE)
                .pb(32.0)
                .gap(10.0)
                .child(tabs(s, ui))
                .child(
                    page.key(format!("page-{}", s.page.tab as u8))
                        .w_full()
                        .transition(transition)
                        .transition_motion(enter, exit),
                ),
        )
}

fn tabs(s: &State, ui: Ui) -> El {
    let tab = |tab: SettingsTab, name: &'static str| {
        let open = match s.page.tab {
            SettingsTab::Accounts => SettingsTab::Connections,
            SettingsTab::Memory => SettingsTab::Calls,
            open => open,
        };
        let current = open == tab;
        el().key(format!("tab-{}", tab as u8))
            .role("tab")
            .label(name)
            .checked(current)
            .focusable(true)
            .h(32.0)
            .px(11.0)
            .center()
            .radius(10.0)
            .fill(if current {
                ui.c.surface_2
            } else {
                ui.c.surface_2.alpha(0.0)
            })
            .hover_group()
            .hover_motion(quick(), quick())
            .on_press(move |s: &mut State| s.open_settings(tab))
            .child(
                text(name)
                    .font(fonts::sans(13.0, if current { 600.0 } else { 500.0 }))
                    .color(if current { ui.c.text } else { ui.c.muted })
                    .group_color(ui.c.text),
            )
    };
    let calls = s.settings.calls;
    row()
        .key("settings-tabs")
        .role("tablist")
        .label(ui.tr("Разделы настроек", "Settings sections"))
        .w_full()
        .sticky_top(0.0)
        .gap(4.0)
        .py(12.0)
        .fill(ui.c.bg)
        .child(tab(SettingsTab::General, ui.tr("Общие", "General")))
        .children(calls.then(|| tab(SettingsTab::Calls, ui.tr("Звонки", "Calls"))))
        .children(
            s.settings
                .dictation
                .enabled
                .then(|| tab(SettingsTab::Dictation, ui.tr("Диктовка", "Dictation"))),
        )
        .child(tab(SettingsTab::Models, ui.tr("Модели", "Models")))
        .children(calls.then(|| {
            tab(
                SettingsTab::Connections,
                ui.tr("Подключения", "Connections"),
            )
        }))
}

/// A shortcut with a way to set another one.
fn hotkey(
    s: &State,
    ui: Ui,
    key: &'static str,
    name: &'static str,
    note: Option<&'static str>,
    hotkey: Hotkey,
) -> El {
    let listening = s.page.capture == Some(hotkey);
    let shown = if listening {
        text(ui.tr("Нажми клавиши…", "Press the keys…"))
            .font(fonts::SMALL)
            .color(ui.c.accent_text)
    } else {
        keys(ui, &format::keycaps(s.hotkey(hotkey)))
    };
    let (label, next) = if listening {
        (ui.tr("Отмена", "Cancel"), None)
    } else {
        (ui.tr("Изменить", "Change"), Some(hotkey))
    };
    let change = pill(ui, "change", Tone::Plain, None, label, move |s, _| {
        s.capture_hotkey(next)
    });
    setting(
        ui,
        key,
        name,
        note.map(str::to_owned),
        row().gap(10.0).center_y().child(shown).child(change),
    )
}
