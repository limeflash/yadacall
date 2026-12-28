use rune::{El, col, el, icon, row, text, text_input};
use yc_app::api::McpAccess;
use yc_app::integrations::{AccountKind, ConnectionState};

use crate::components::controls::{field_box, icon_button};
use crate::components::form::{
    Tone, caption, group, mark_chip, pill, section, setting, spinner, toggle,
};
use crate::state::{SettingsTab, State};
use crate::theme::{Ui, fonts, icons, quick};

pub fn view(s: &State, ui: Ui) -> El {
    let soon = s
        .connections
        .services
        .iter()
        .filter(|c| c.state == ConnectionState::Soon);
    let chips = soon.map(|service| {
        let id = service.id.clone();
        mark_chip(ui, service.name.clone(), service.want, move |s, _| {
            s.toggle_want(&id)
        })
    });
    col()
        .gap(14.0)
        .child(google(s, ui))
        .child(other_calendar(s, ui))
        .child(section(ui, ui.tr("Приложения с ИИ", "AI apps"), None))
        .child(programs(s, ui))
        .child(section(
            ui,
            ui.tr("Скоро", "Coming later"),
            Some(ui.tr("отметь, что нужнее", "mark what you need")),
        ))
        .child(
            row()
                .key("soon")
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .children(chips),
        )
        .child(
            text(ui.tr(
                "Записывать можно любой звонок и без подключения",
                "Any call can be recorded without a connection",
            ))
            .font(fonts::sans(12.5, 400.0))
            .color(ui.c.muted)
            .wrap()
            .pt(6.0)
            .px(4.0),
        )
}

/// The letter of a service on a soft tile.
pub fn tile(ui: Ui, size: f32, letter: f32) -> El {
    el().size(size, size)
        .shrink_by(0.0)
        .center()
        .radius(size * 0.3)
        .fill(ui.c.accent_soft)
        .a11y_hidden()
        .child(
            text("G")
                .font(fonts::sans(letter, 650.0))
                .color(ui.c.accent_text),
        )
}

fn google(s: &State, ui: Ui) -> El {
    let accounts = s
        .calendar
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Google);
    let names: Vec<_> = accounts.map(|account| account.label.as_str()).collect();
    let note = if names.is_empty() {
        ui.tr(
            "Расписание и вход в звонок",
            "Your schedule and one-press joining",
        )
        .to_owned()
    } else {
        format!(
            "{} · {}",
            names.join(", "),
            ui.tr("расписание и вход в звонок", "schedule and joining")
        )
    };
    let line = if names.is_empty() {
        ui.c.border
    } else {
        ui.c.accent_line
    };
    row()
        .key("google")
        .role("link")
        .label("Google Meet")
        .focusable(true)
        .w_full()
        .gap(14.0)
        .px(17.0)
        .py(15.0)
        .center_y()
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, line)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(|s: &mut State| s.open_settings(SettingsTab::Accounts))
        .child(tile(ui, 38.0, 16.0))
        .child(caption(
            ui,
            text("Google Meet").font(fonts::BODY_STRONG),
            Some(note),
        ))
        .child(icon(&icons::CHEVRON_RIGHT, 16.0).color(ui.c.muted))
}

fn other_calendar(s: &State, ui: Ui) -> El {
    let linked = s
        .calendar
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Link);
    let control = if s.connections.link.is_some() {
        pill(
            ui,
            "close",
            Tone::Quiet,
            None,
            ui.tr("Отмена", "Cancel"),
            |s, _| {
                s.connections.link = None;
            },
        )
    } else {
        pill(
            ui,
            "paste",
            Tone::Plain,
            None,
            ui.tr("Вставить ссылку", "Paste a link"),
            |s, _| {
                s.connections.link = Some(Default::default());
            },
        )
    };
    let mut rows = vec![setting(
        ui,
        "calendar",
        ui.tr("Другой календарь", "Another calendar"),
        Some(
            ui.tr(
                "Outlook, Apple или любой другой, по ссылке ICS",
                "Outlook, Apple or any other, by its ICS link",
            )
            .to_owned(),
        ),
        control,
    )];
    rows.extend(s.connections.link.as_ref().map(|link| {
        let action = if s.connections.link_busy {
            spinner(14.0, ui.c.accent_text)
        } else {
            pill(
                ui,
                "add",
                Tone::Primary,
                None,
                ui.tr("Подключить", "Connect"),
                |s, _| {
                    s.add_calendar_link();
                },
            )
        };
        row()
            .key("link")
            .w_full()
            .gap(10.0)
            .px(17.0)
            .py(10.0)
            .center_y()
            .child(
                field_box(ui, 38.0).child(
                    text_input(link, fonts::SMALL)
                        .key("address")
                        .label(ui.tr("Ссылка на календарь", "Calendar link"))
                        .single_line()
                        .autofocus()
                        .placeholder("https://…/calendar.ics", ui.c.muted)
                        .grow(1.0)
                        .min_w(0.0)
                        .on_edit_opt(|s: &mut State| s.connections.link.as_mut())
                        .on_submit(|s: &mut State, _| s.add_calendar_link()),
                ),
            )
            .child(action)
    }));
    rows.extend(linked.map(|account| {
        let id = account.id.clone();
        let label = ui.tr("Отключить календарь", "Disconnect the calendar");
        let remove = icon_button(ui, "remove", label, &icons::CLOSE, move |s, _| {
            s.connections.removing = Some(id.clone());
            s.remove_account();
        });
        row()
            .key(format!("linked-{}", account.id))
            .w_full()
            .min_h(52.0)
            .px(17.0)
            .py(9.0)
            .gap(12.0)
            .center_y()
            .child(caption(
                ui,
                text(account.label.clone()).font(fonts::BODY).truncate(),
                Some(account.email.clone()).filter(|email| !email.is_empty()),
            ))
            .child(remove)
    }));
    group(ui, "other-calendar", rows)
}

fn programs(s: &State, ui: Ui) -> El {
    let access = s.settings.mcp;
    let mut rows = vec![toggle(
        ui,
        "mcp",
        ui.tr("Доступ к звонкам", "Access to your calls"),
        Some(ui.tr(
            "Claude и другие смогут читать и искать, через MCP на этом компьютере",
            "Claude and others can read and search, over MCP on this computer",
        )),
        access != McpAccess::Off,
        |s, on, _| s.allow_programs(if on { McpAccess::Read } else { McpAccess::Off }),
    )];
    if access != McpAccess::Off {
        rows.push(toggle(
            ui,
            "mcp-write",
            ui.tr("Разрешить менять", "Allow changes"),
            Some(ui.tr(
                "Переименовывать, отмечать задачи, начинать запись",
                "Rename, tick off tasks, start a recording",
            )),
            access == McpAccess::Write,
            |s, on, _| {
                s.allow_programs(if on {
                    McpAccess::Write
                } else {
                    McpAccess::Read
                })
            },
        ));
        rows.push(setting(
            ui,
            "mcp-command",
            ui.tr("Подключить Claude Code", "Connect Claude Code"),
            Some(
                ui.tr("Одна команда для терминала", "One command for the terminal")
                    .to_owned(),
            ),
            pill(
                ui,
                "copy",
                Tone::Plain,
                Some(&icons::COPY),
                ui.tr("Скопировать", "Copy"),
                |s, tx| {
                    let program = std::env::current_exe().unwrap_or_default();
                    tx.copy(format!(
                        "claude mcp add yadacall -- \"{}\" --mcp",
                        program.display()
                    ));
                    s.say(s.tr("Команда скопирована", "The command is copied"));
                },
            ),
        ));
    }
    group(ui, "programs", rows)
}
