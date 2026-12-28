use std::borrow::Cow;

use chrono::NaiveDate;
use rune::{El, col, el, icon, row, spacer, text};
use yc_app::api::{MeetingListItem, TaskItem};
use yc_app::integrations::AgendaEvent;
use yc_core::meeting::{MeetingStatus, Stage};

use crate::components::controls::{
    Dock, ask_dock, checkbox, icon_button, primary_button, secondary_button, text_tab,
};
use crate::components::dialog::Sheet;
use crate::components::form::caption;
use crate::components::shell::recording_dot;
use crate::format;
use crate::screens::Route;
use crate::state::{LibraryView, Recorder, State};
use crate::theme::{Ui, enter, fonts, icons, quick};

const COLUMN: f32 = 672.0;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    if s.library.discarding.is_some() {
        confirm_discard(ui, layer);
    }
    let content = match s.library.view {
        LibraryView::All => meetings(s, ui),
        LibraryView::Tasks => tasks(s, ui),
    };
    let (transition, enter, exit) = enter();
    el().w_full()
        .child(
            col()
                .key("calls-scroll")
                .w_full()
                .h_full()
                .scroll(Default::default())
                .child(
                    col()
                        .key("column")
                        .w_full()
                        .max_w(COLUMN)
                        .self_center()
                        .px(24.0)
                        .pt(14.0)
                        .pb(100.0)
                        .transition(transition)
                        .transition_motion(enter, exit)
                        .children(s.calendar.next(s.now).map(|call| next_call(s, call, ui)))
                        .children(unfinished(s, ui))
                        .child(toolbar(s, ui))
                        .child(content),
                ),
        )
        .child(ask_dock(
            s,
            ui,
            Dock {
                width: 616.0,
                side: 28.0,
                placeholder: ui.tr(
                    "Найти или спросить по всем звонкам",
                    "Search or ask across all calls",
                ),
                above: None,
            },
        ))
}

fn next_call(s: &State, call: &AgendaEvent, ui: Ui) -> El {
    let plan = if call.will_record {
        ui.tr("запишу сам", "will record")
    } else {
        ui.tr("без записи", "not recorded")
    };
    row()
        .key("next-call")
        .role("button")
        .label(call.title.clone())
        .focusable(true)
        .on_press(|s: &mut State| s.go(Route::Calendar))
        .w_full()
        .gap(14.0)
        .center_y()
        .pl(19.0)
        .pr(15.0)
        .py(15.0)
        .radius(18.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.accent_line)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(text(call.title.clone()).font(fonts::CARD_TITLE).truncate())
                .child(
                    row()
                        .child(
                            text(format::time(call.start))
                                .font(fonts::mono(13.0, 600.0))
                                .color(ui.c.accent_text),
                        )
                        .child(
                            text(format!(
                                " · {}, {plan}",
                                format::until(call.start, s.now, ui.lang)
                            ))
                            .font(fonts::SMALL)
                            .color(ui.c.muted)
                            .shrink()
                            .truncate(),
                        ),
                ),
        )
        .child(
            row()
                .h(34.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
                .radius(11.0)
                .fill(ui.c.surface_2)
                .child(text(ui.tr("Весь день", "Whole day")).font(fonts::SMALL_STRONG))
                .child(icon(&icons::CHEVRON_RIGHT, 12.0)),
        )
}

/// Recordings a crash or a full disk cut short, to finish or to throw away.
fn unfinished(s: &State, ui: Ui) -> Option<El> {
    if s.library.unfinished.is_empty() {
        return None;
    }
    let today = format::day_of(s.now);
    let recordings = s.library.unfinished.iter().map(|recording| {
        let id = recording.id;
        let day = format::day_heading(format::day_of(recording.started_at), today, ui.lang);
        let note = format!(
            "{day}, {} · {}",
            format::time(recording.started_at),
            format::duration(recording.audio_ms, ui.lang)
        );
        row()
            .key(id.to_string())
            .w_full()
            .gap(8.0)
            .center_y()
            .child(caption(
                ui,
                text(recording.title.clone())
                    .font(fonts::BODY_STRONG)
                    .truncate(),
                Some(note),
            ))
            .child(secondary_button(
                ui,
                "discard",
                ui.tr("Удалить", "Delete"),
                move |s, _| {
                    s.library.discarding = Some(id);
                },
            ))
            .child(primary_button(
                ui,
                "restore",
                ui.tr("Восстановить", "Restore"),
                move |s, _| {
                    s.restore_recording(id);
                },
            ))
    });
    Some(
        col()
            .key("unfinished")
            .w_full()
            .mt(12.0)
            .px(19.0)
            .py(15.0)
            .gap(12.0)
            .radius(18.0)
            .fill(ui.c.surface)
            .border(1.0, ui.c.warning_line)
            .child(
                text(ui.tr(
                    "Запись оборвалась, звук цел",
                    "The recording was cut short, the sound is safe",
                ))
                .font(fonts::SMALL)
                .color(ui.c.warning_text),
            )
            .children(recordings),
    )
}

fn confirm_discard(ui: Ui, layer: &mut Vec<El>) {
    Sheet {
        key: "discard-recording",
        title: ui.tr("Удалить запись?", "Delete this recording?"),
        message: ui.tr(
            "Звук удалится с диска. Вернуть его не получится.",
            "The sound will be removed from disk for good.",
        ),
        body: None,
        confirm: ui.tr("Удалить", "Delete"),
        danger: true,
    }
    .build(
        ui,
        |s| s.library.discarding = None,
        |s, _| s.discard_recording(),
        layer,
    );
}

fn toolbar(s: &State, ui: Ui) -> El {
    let view = s.library.view;
    let open = s.library.open_tasks();
    row()
        .key("toolbar")
        .w_full()
        .gap(18.0)
        .center_y()
        .px(12.0)
        .pt(22.0)
        .child(text_tab(
            ui,
            "all",
            ui.tr("Все звонки", "All calls"),
            view == LibraryView::All,
            |s, _| s.library.view = LibraryView::All,
        ))
        .child(
            row()
                .key("mine")
                .gap(7.0)
                .center_y()
                .child(text_tab(
                    ui,
                    "tasks",
                    ui.tr("Мои задачи", "My tasks"),
                    view == LibraryView::Tasks,
                    |s, _| s.library.view = LibraryView::Tasks,
                ))
                .children((open > 0).then(|| counter(open, ui))),
        )
        .child(spacer())
        .child(icon_button(
            ui,
            "import",
            ui.tr("Загрузить аудио или видео", "Import audio or video"),
            &icons::UPLOAD,
            |s, tx| s.import_recordings(tx),
        ))
}

fn counter(count: usize, ui: Ui) -> El {
    el().key("count")
        .h(18.0)
        .min_w(18.0)
        .px(5.0)
        .center()
        .radius(9.0)
        .fill(ui.c.accent_soft)
        .child(
            text(count.to_string())
                .font(fonts::mono(11.0, 600.0))
                .color(ui.c.accent_text),
        )
}

enum Row {
    Day(NaiveDate),
    Meeting(usize),
}

fn meetings(s: &State, ui: Ui) -> El {
    let today = format::day_of(s.now);
    let mut rows = Vec::with_capacity(s.library.meetings.len() + 8);
    let mut day = None;
    for (index, meeting) in s.library.meetings.iter().enumerate() {
        let started = format::day_of(meeting.started_at);
        if day.replace(started) != Some(started) {
            rows.push(Row::Day(started));
        }
        rows.push(Row::Meeting(index));
    }
    let rows = std::rc::Rc::new(rows);
    let keys = std::rc::Rc::clone(&rows);
    col().key("meetings").w_full().virtual_rows(
        rows.len(),
        62.0,
        move |s: &State, i| match keys[i] {
            Row::Day(day) => Cow::Owned(day.to_string()),
            Row::Meeting(index) => Cow::Borrowed(s.library.meetings[index].id.as_str()),
        },
        move |s: &State, i| match rows[i] {
            Row::Day(day) => text(format::day_heading(day, today, ui.lang))
                .font(fonts::sans(12.5, 600.0))
                .color(ui.c.muted)
                .px(12.0)
                .pt(16.0)
                .pb(4.0),
            Row::Meeting(index) => meeting(&s.library.meetings[index], &s.recorder, ui),
        },
    )
}

fn meeting(item: &MeetingListItem, recorder: &Recorder, ui: Ui) -> El {
    let subtitle = match &item.status {
        MeetingStatus::Recording => Some(ui.tr(
            "Идёт запись, текст пишется на лету",
            "Recording, the text appears as you talk",
        )),
        MeetingStatus::Processing { stage, .. } => Some(match stage {
            Stage::Transcribe => ui.tr("Распознаю на компьютере", "Transcribing on this computer"),
            Stage::Diarize => ui.tr("Разбираю, кто говорил", "Working out who spoke"),
            Stage::Index => ui.tr("Готовлю поиск", "Preparing search"),
            Stage::Summarize => ui.tr("Пишу итоги", "Writing the summary"),
        }),
        _ => None,
    };
    let (subtitle, color) = match (&item.status, subtitle) {
        (MeetingStatus::Failed { message, .. }, _) => (Some(message.clone()), ui.c.danger_text),
        (_, Some(text)) => (Some(text.to_owned()), ui.c.muted),
        _ => (item.snippet.clone(), ui.c.muted),
    };
    row()
        .role("button")
        .label(item.title.clone())
        .focusable(true)
        .on_press({
            let id = item.id.clone();
            move |s: &mut State| s.open_meeting(&id, None)
        })
        .w_full()
        .gap(12.0)
        .items_baseline()
        .px(12.0)
        .py(10.0)
        .radius(14.0)
        .hover_fill(ui.c.surface)
        .hover_motion(quick(), quick())
        .child(
            text(format::time(item.started_at))
                .font(fonts::mono(12.0, 500.0))
                .color(ui.c.muted)
                .w(46.0),
        )
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(item.title.clone()).font(fonts::ITEM).truncate())
                .children(
                    subtitle.map(|line| text(line).font(fonts::SMALL).color(color).truncate()),
                ),
        )
        .child(trailing(item, recorder, ui))
}

fn trailing(item: &MeetingListItem, recorder: &Recorder, ui: Ui) -> El {
    match &item.status {
        MeetingStatus::Recording => row()
            .gap(6.0)
            .center_y()
            .child(recording_dot(7.0, ui.c.danger))
            .child(
                text("")
                    .font(fonts::mono(12.0, 600.0))
                    .live_text_reflow(&recorder.clock.text),
            ),
        MeetingStatus::Processing { progress, .. } => text(format!("{:.0}%", progress * 100.0))
            .font(fonts::mono(12.0, 600.0))
            .color(ui.c.accent_text),
        _ => text(format::duration(item.duration_ms, ui.lang))
            .font(fonts::CAPTION)
            .color(ui.c.muted),
    }
}

fn tasks(s: &State, ui: Ui) -> El {
    col()
        .key("tasks")
        .w_full()
        .pt(10.0)
        .children(s.library.tasks.iter().map(|item| task(item, ui)))
}

fn task(item: &TaskItem, ui: Ui) -> El {
    let (meeting, index) = (item.meeting_id.clone(), item.index);
    let title = text(item.text.clone())
        .font(fonts::sans(15.0, 400.0))
        .wrap();
    let title = if item.done {
        title
            .color(ui.c.muted)
            .strike(0, item.text.len(), Some(ui.c.faint))
    } else {
        title
    };
    row()
        .key(format!("{meeting}/{index}"))
        .w_full()
        .gap(12.0)
        .center_y()
        .px(12.0)
        .py(10.0)
        .child(checkbox(ui, item.text.clone(), item.done, move |s, _| {
            s.toggle_task(&meeting, index);
        }))
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(1.0)
                .child(title)
                .child(
                    text(item.meeting_title.clone())
                        .font(fonts::sans(12.5, 400.0))
                        .color(ui.c.muted)
                        .truncate(),
                ),
        )
        .child(
            text(format::due(item.due.as_deref(), ui.lang))
                .font(fonts::sans(12.5, 400.0))
                .color(ui.c.muted),
        )
}
