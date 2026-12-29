use std::borrow::Cow;
use std::rc::Rc;

use chrono::NaiveDate;
use rune::{El, col, el, icon, row, text, text_input};
use yc_app::dictation::Entry;

use crate::components::controls::icon_button;
use crate::format;
use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const ROW: f32 = 86.0;

#[derive(Clone, Copy)]
enum Line {
    Day(NaiveDate),
    Entry(usize),
}

pub fn view(s: &State, ui: Ui) -> El {
    let found = s.dictation.found();
    let body = if s.dictation.entries.is_empty() {
        note(
            ui,
            "blank",
            ui.tr(
                "Здесь появится всё, что надиктуешь",
                "Everything you dictate will show up here",
            ),
        )
        .py(72.0)
        .items_center()
    } else if found.is_empty() {
        note(
            ui,
            "nothing",
            ui.tr("Такого ты не говорил", "You haven't said that"),
        )
        .padding(16.0)
    } else {
        rows(s, found, ui)
    };
    col()
        .key("history")
        .role("region")
        .label(ui.tr("История диктовок", "Dictation history"))
        .grow(1.0)
        .min_h(0.0)
        .mx(16.0)
        .corners([24.0, 24.0, 0.0, 0.0])
        .fill(ui.c.surface)
        .border_sides([1.0, 1.0, 0.0, 1.0], ui.c.border)
        .child(header(s, ui))
        .child(
            col()
                .key("history-scroll")
                .grow(1.0)
                .min_h(0.0)
                .scroll(Default::default())
                .clip_fade_linear(0.0, 10.0, 0.0, 28.0)
                .child(col().w_full().px(9.0).pb(16.0).child(body)),
        )
}

fn note(ui: Ui, key: &'static str, words: &'static str) -> El {
    col()
        .key(key)
        .w_full()
        .child(text(words).font(fonts::BODY).color(ui.c.muted))
}

fn header(s: &State, ui: Ui) -> El {
    let searching = s.dictation.search.as_ref();
    let title = match searching {
        Some(query) => text_input(query, fonts::BODY)
            .key("find-dictation")
            .label(ui.tr("Найти в диктовках", "Search the dictations"))
            .single_line()
            .placeholder(ui.tr("Найти", "Search"), ui.c.muted)
            .on_edit_opt(|s: &mut State| s.dictation.search.as_mut()),
        None => {
            let day = s.dictation.entries.first().map_or(s.now, |entry| entry.at);
            let day = format::day_of(day);
            text(format::day_heading(day, format::day_of(s.now), ui.lang))
                .key("newest-day")
                .font(fonts::SMALL_STRONG)
                .color(ui.c.muted)
        }
    };
    let (label, glyph) = match searching {
        Some(_) => (ui.tr("Закрыть поиск", "Close the search"), &icons::CLOSE),
        None => (
            ui.tr("Найти в диктовках", "Search the dictations"),
            &icons::SEARCH,
        ),
    };
    let empty = s.dictation.entries.is_empty();
    row()
        .key("history-header")
        .w_full()
        .h(53.0)
        .shrink_by(0.0)
        .gap(4.0)
        .center_y()
        .pl(25.0)
        .pr(17.0)
        .child(title.grow(1.0).flex_basis(0.0).min_w(0.0))
        .children((!empty).then(|| {
            icon_button(ui, "find", label, glyph, |s, tx| {
                s.toggle_dictation_search(tx)
            })
        }))
        .children((!empty && searching.is_none()).then(|| clear(ui)))
}

fn clear(ui: Ui) -> El {
    let label = ui.tr("Очистить", "Clear");
    el().key("clear")
        .role("button")
        .label(label)
        .focusable(true)
        .h(30.0)
        .px(10.0)
        .center()
        .radius(9.0)
        .hover_group()
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(|s: &mut State| s.clear_dictated())
        .child(
            text(label)
                .font(fonts::SMALL_STRONG)
                .color(ui.c.muted)
                .group_color(ui.c.text),
        )
}

/// The texts by day; the newest day stands in the header.
fn rows(s: &State, found: Vec<usize>, ui: Ui) -> El {
    let today = format::day_of(s.now);
    let mut lines = Vec::with_capacity(found.len() + 8);
    let mut last = None;
    for index in found {
        let day = format::day_of(s.dictation.entries[index].at);
        if last.replace(day).is_some_and(|last| last != day) {
            lines.push(Line::Day(day));
        }
        lines.push(Line::Entry(index));
    }
    let lines = Rc::new(lines);
    let keys = Rc::clone(&lines);
    col().key("texts").w_full().virtual_rows(
        lines.len(),
        ROW,
        move |s: &State, i| match keys[i] {
            Line::Day(day) => Cow::Owned(day.to_string()),
            Line::Entry(index) => Cow::Borrowed(s.dictation.entries[index].id.as_str()),
        },
        move |s: &State, i| match lines[i] {
            Line::Day(day) => text(format::day_heading(day, today, ui.lang))
                .font(fonts::SMALL_STRONG)
                .color(ui.c.muted)
                .px(16.0)
                .pt(16.0)
                .pb(6.0),
            Line::Entry(index) => entry(s, &s.dictation.entries[index], ui),
        },
    )
}

fn entry(s: &State, entry: &Entry, ui: Ui) -> El {
    let place = entry.app.clone().unwrap_or_else(|| {
        ui.tr(
            "Без поля ввода, в буфере",
            "No text field, on the clipboard",
        )
        .into()
    });
    let (is_task, copied) = (
        s.is_task(&entry.id),
        s.dictation.copied.as_ref() == Some(&entry.id),
    );
    let id = Rc::<str>::from(entry.id.as_str());
    let (task_id, delete_id, copy_id) = (Rc::clone(&id), Rc::clone(&id), id);
    let act = |key, label, done: bool, glyph| {
        let color = if done { ui.c.accent_text } else { ui.c.muted };
        let glyph = if done { &icons::CHECK } else { glyph };
        el().key(key)
            .role("button")
            .label(label)
            .help(label)
            .focusable(true)
            .size(30.0, 30.0)
            .shrink_by(0.0)
            .center()
            .radius(9.0)
            .hover_fill(ui.c.bg)
            .hover_motion(quick(), quick())
            .child(icon(glyph, 14.0).color(color))
    };
    let task = act(
        "task",
        ui.tr("Сделать задачей", "Make it a task"),
        is_task,
        &icons::LIST,
    )
    .checked(is_task)
    .on_press(move |s: &mut State| s.toggle_dictated_task(&task_id));
    let task = if is_task { task } else { on_hover(task) };
    row()
        .w_full()
        .gap(10.0)
        .items_start()
        .pl(16.0)
        .pr(8.0)
        .py(12.0)
        .radius(16.0)
        .hover_group()
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(entry.text.clone())
                        .font(fonts::sans(14.5, 400.0))
                        .max_lines(2),
                )
                .child(
                    text(format!("{place} · {}", format::time(entry.at)))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted)
                        .truncate(),
                ),
        )
        .children(s.settings.calls.then_some(task))
        .child(on_hover(
            act("delete", ui.tr("Удалить", "Delete"), false, &icons::TRASH)
                .on_press(move |s: &mut State| s.forget_dictated(&delete_id)),
        ))
        .child(
            act("copy", ui.tr("Скопировать", "Copy"), copied, &icons::COPY)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| s.copy_dictated(&copy_id, tx)),
        )
}

fn on_hover(button: El) -> El {
    button.group_opacity(0.0, 1.0)
}
