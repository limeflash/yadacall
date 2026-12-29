use rune::{El, col, row, text};
use yc_app::api::{MemoryNote, MemoryView};

use crate::components::controls::{back_link, icon_button};
use crate::components::form::{Tone, caption, group, pill, setting, toggle};
use crate::state::{SettingsTab, State};
use crate::theme::{Ui, fonts, icons};

/// The row in the settings of calls that leads here.
pub fn summary(s: &State, ui: Ui) -> El {
    let note = match &s.page.memory.view {
        None => None,
        Some(view) if !view.enabled => Some(ui.tr("Выключена", "Off").to_owned()),
        Some(view) if view.notes.is_empty() => Some(ui.tr("Пока пусто", "Empty so far").to_owned()),
        Some(view) => Some(format!(
            "{}: {}",
            ui.tr("Заметок", "Notes"),
            view.notes.len()
        )),
    };
    let open = pill(
        ui,
        "open-memory",
        Tone::Plain,
        None,
        ui.tr("Открыть", "Open"),
        |s, _| s.open_settings(SettingsTab::Memory),
    );
    let name = ui.tr(
        "Что помощник помнит о тебе",
        "What the assistant remembers of you",
    );
    group(ui, "memory", [setting(ui, "memory", name, note, open)])
}

pub fn view(s: &State, ui: Ui) -> El {
    let page = col()
        .gap(10.0)
        .child(back_link(ui, ui.tr("Звонки", "Calls"), |s| {
            s.open_settings(SettingsTab::Calls);
        }))
        .child(heading(ui));
    let Some(view) = &s.page.memory.view else {
        return page;
    };
    page.child(group(
        ui,
        "memory-switch",
        [toggle(
            ui,
            "remember",
            ui.tr("Запоминать", "Remember"),
            Some(ui.tr(
                "Заметки лежат на этом компьютере. С вопросом они уходят модели, которая отвечает",
                "The notes are kept on this computer. They go with a question to the model that answers",
            )),
            view.enabled,
            |s, on, _| s.enable_memory(on),
        )],
    ))
    .child(notes(view, ui))
    .children((!view.notes.is_empty()).then(|| clear(s, ui)))
}

fn heading(ui: Ui) -> El {
    col()
        .w_full()
        .gap(3.0)
        .pb(6.0)
        .child(
            text(ui.tr("Память", "Memory"))
                .role("heading")
                .font(fonts::HEADING.tracking(-0.96)),
        )
        .child(
            text(ui.tr(
                "Помощник учится на том, что ты пишешь ему сам. Из звонков он ничего о тебе не запоминает.",
                "The assistant learns from what you write to it. It takes nothing about you from calls.",
            ))
            .font(fonts::SMALL)
            .color(ui.c.muted)
            .wrap(),
        )
}

fn notes(view: &MemoryView, ui: Ui) -> El {
    if view.notes.is_empty() {
        let hint = ui.tr(
            "Напиши в вопросе «запомни, что…», и заметка появится здесь",
            "Write “remember that…” in a question and the note shows up here",
        );
        return text(hint)
            .font(fonts::BODY)
            .color(ui.c.muted)
            .wrap()
            .w_full()
            .px(4.0)
            .py(12.0);
    }
    group(ui, "notes", view.notes.iter().map(|n| note(n, ui)))
        .role("list")
        .label(ui.tr("Заметки", "Notes"))
}

fn note(note: &MemoryNote, ui: Ui) -> El {
    let id = note.id;
    row()
        .key(format!("note-{id}"))
        .role("listitem")
        .w_full()
        .min_h(48.0)
        .pl(17.0)
        .pr(9.0)
        .py(9.0)
        .gap(12.0)
        .center_y()
        .child(caption(
            ui,
            text(note.text.clone()).font(fonts::BODY).wrap(),
            None,
        ))
        .child(icon_button(
            ui,
            "remove",
            ui.tr("Забыть", "Forget"),
            &icons::CLOSE,
            move |s, _| s.remove_note(id),
        ))
}

fn clear(s: &State, ui: Ui) -> El {
    let line = row().w_full().pt(4.0).gap(10.0).center_y();
    if !s.page.memory.confirm_clear {
        return line.child(pill(
            ui,
            "clear",
            Tone::Quiet,
            None,
            ui.tr("Забыть всё", "Forget everything"),
            |s, _| s.page.memory.confirm_clear = true,
        ));
    }
    line.child(
        text(ui.tr(
            "Забыть всё? Вернуть заметки не получится.",
            "Forget everything? The notes cannot be brought back.",
        ))
        .font(fonts::SMALL)
        .wrap()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .px(4.0),
    )
    .child(pill(
        ui,
        "keep",
        Tone::Quiet,
        None,
        ui.tr("Отмена", "Cancel"),
        |s, _| s.page.memory.confirm_clear = false,
    ))
    .child(pill(
        ui,
        "clear-all",
        Tone::Danger,
        None,
        ui.tr("Забыть", "Forget"),
        |s, _| s.clear_memory(),
    ))
}
