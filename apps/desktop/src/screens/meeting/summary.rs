use std::time::Duration;

use rune::{DecorationStyle, El, TextDecoration, Tx, col, el, icon, row, spacer, text};
use yc_app::api::{MeetingDetail, SummaryMode};
use yc_core::meeting::MeetingStatus;
use yc_core::summary::{Summary, Task};
use yc_core::transcript::SPEAKER_ME;

use super::section_label;
use crate::components::avatar::avatar;
use crate::components::controls::{checkbox, tiny_button};
use crate::format;
use crate::state::{State, Voice, speaker_name, speaker_slot};
use crate::theme::{Ui, enter, fonts, icons};

const FACES: usize = 3;

pub fn view(s: &State, detail: &MeetingDetail, ui: Ui) -> El {
    let column = col()
        .key("summary")
        .w_full()
        .pt(4.0)
        .gap(24.0)
        .children((!s.meeting.voices.is_empty()).then(|| people(s, detail, ui)));
    match &detail.summary {
        _ if s.meeting.rebuilding => {
            column.child(note(ui, ui.tr("Собираю итоги…", "Writing the summary…")))
        }
        Some(summary) => column.children(sections(s, detail, summary, ui)),
        None if detail.meeting.status == MeetingStatus::Ready => column.child(missing(s, ui)),
        None => column,
    }
}

fn missing(s: &State, ui: Ui) -> El {
    if s.settings.summaries.mode == SummaryMode::Off {
        return note(
            ui,
            ui.tr(
                "Итоги выключены в настройках",
                "Summaries are off in Settings",
            ),
        );
    }
    row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(note(ui, ui.tr("Итогов пока нет", "No summary yet")))
        .child(tiny_button(
            ui,
            "make-summary",
            ui.tr("собрать", "write one"),
            |s, _| {
                s.rebuild_summary();
            },
        ))
}

fn note(ui: Ui, message: &'static str) -> El {
    text(message)
        .role("status")
        .font(fonts::BODY)
        .color(ui.c.muted)
        .wrap()
}

fn sections(s: &State, detail: &MeetingDetail, summary: &Summary, ui: Ui) -> Vec<El> {
    let section = |key: &'static str, label, gap| {
        col()
            .key(key)
            .w_full()
            .gap(gap)
            .child(section_label(ui, label))
    };
    let mut sections = Vec::new();
    if !summary.about.is_empty() {
        sections.push(
            section("about", ui.tr("О чём встреча", "What it was about"), 8.0)
                .selection_group(true)
                .children(summary.about.iter().map(|paragraph| {
                    text(paragraph.clone())
                        .font(fonts::sans(15.0, 400.0).lh(24.75))
                        .wrap()
                        .w_full()
                        .selectable(true)
                })),
        );
    }
    if !summary.decisions.is_empty() {
        sections.push(
            section("decisions", ui.tr("Договорённости", "Decisions"), 8.0).children(
                summary.decisions.iter().enumerate().map(|(i, decision)| {
                    let noted = decision.at_ms.is_some_and(|at| s.meeting.noted_at(at));
                    point(
                        format!("decision-{i}"),
                        &decision.text,
                        decision.at_ms,
                        noted,
                        ui,
                    )
                }),
            ),
        );
    }
    if !summary.tasks.is_empty() {
        sections.push(
            section("tasks", ui.tr("Задачи", "Tasks"), 6.0).children(
                summary
                    .tasks
                    .iter()
                    .enumerate()
                    .map(|(i, t)| task(detail, i, t, ui)),
            ),
        );
    }
    if !summary.open_questions.is_empty() {
        sections.push(
            section("open", ui.tr("Осталось открытым", "Left open"), 8.0).children(
                summary
                    .open_questions
                    .iter()
                    .enumerate()
                    .map(|(i, question)| point(format!("open-{i}"), question, None, false, ui)),
            ),
        );
    }
    sections
}

/// A bullet; when its moment is known, pressing it plays the recording from there.
fn point(key: String, label: &str, at_ms: Option<u64>, noted: bool, ui: Ui) -> El {
    let words = text(label.to_owned())
        .font(fonts::sans(15.0, 400.0).lh(23.25))
        .wrap()
        .shrink();
    let words = match at_ms {
        Some(at_ms) => words
            .key("jump")
            .role("button")
            .focusable(true)
            .text_decoration(
                TextDecoration::underline(0..label.len())
                    .style(DecorationStyle::Dashed)
                    .color(ui.c.faint)
                    .thickness(1.0)
                    .offset(4.0),
            )
            .on_press(move |s: &mut State, tx: &mut Tx| s.jump(at_ms, tx)),
        None => words,
    };
    row()
        .key(key)
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            el().w(4.0)
                .h(23.0)
                .shrink_by(0.0)
                .center_y()
                .child(el().size(4.0, 4.0).radius(2.0).fill(ui.c.muted)),
        )
        .child(words)
        .child(spacer())
        .children(noted.then(|| {
            row()
                .h(23.0)
                .center_y()
                .label(ui.tr("Из твоей заметки", "From your note"))
                .child(icon(&icons::BOOKMARK, 11.0).color(ui.c.sand))
        }))
        .children(at_ms.map(|at| {
            row().h(23.0).center_y().shrink_by(0.0).child(
                text(format::clock(Duration::from_millis(at)))
                    .font(fonts::mono(11.0, 400.0))
                    .color(ui.c.muted),
            )
        }))
}

fn task(detail: &MeetingDetail, index: usize, task: &Task, ui: Ui) -> El {
    let owner = match task.owner.as_deref() {
        None | Some(SPEAKER_ME) => ui.tr("вы", "you").to_owned(),
        Some(owner) => {
            speaker_name(&detail.meeting, owner, ui.lang).unwrap_or_else(|| owner.to_owned())
        }
    };
    let whose = match task.due.as_deref() {
        Some(due) => format!("{owner} · {}", format::due_day(due, ui.lang)),
        None => owner,
    };
    let label = text(task.text.clone())
        .font(fonts::sans(15.0, 400.0))
        .wrap()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0);
    let label = if task.done {
        label
            .color(ui.c.muted)
            .text_decoration(TextDecoration::strikethrough(0..task.text.len()))
    } else {
        label
    };
    row()
        .key(format!("task-{index}"))
        .w_full()
        .gap(12.0)
        .py(4.0)
        .center_y()
        .child(checkbox(ui, task.text.clone(), task.done, move |s, _| {
            s.toggle_summary_task(index);
        }))
        .child(label)
        .child(
            text(whose)
                .font(fonts::CAPTION)
                .color(ui.c.muted)
                .shrink_by(0.0),
        )
}

fn people(s: &State, detail: &MeetingDetail, ui: Ui) -> El {
    let voices = &s.meeting.voices;
    let name = |voice: &Voice| speaker_name(&detail.meeting, &voice.key, ui.lang);
    let others: Vec<(&Voice, String)> = voices
        .iter()
        .filter(|voice| voice.key != SPEAKER_ME)
        .filter_map(|voice| Some((voice, name(voice)?)))
        .collect();
    let named = if others.is_empty() {
        ui.tr("Вы", "You").to_owned()
    } else {
        others
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let guests = match s.meeting.unnamed() {
        0 => None,
        1 => Some(ui.tr(" и гость", " and a guest").to_owned()),
        n => Some(format::and_guests(n, ui.lang)),
    };
    let open = s.meeting.people_open;
    let faces = row().children(
        others
            .iter()
            .take(FACES)
            .enumerate()
            .map(|(i, (voice, name))| {
                el().size(26.0, 26.0)
                    .ml(if i == 0 { -2.0 } else { -6.0 })
                    .center()
                    .radius(13.0)
                    .fill(ui.c.surface_2)
                    .child(avatar(ui, &voice.key, Some(name), 22.0))
            }),
    );
    let header = row()
        .key("people-toggle")
        .role("button")
        .label(ui.tr("Кто сколько говорил", "Who talked how much"))
        .expanded(open)
        .focusable(true)
        .w_full()
        .h(44.0)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .on_press(|s: &mut State| s.meeting.people_open = !s.meeting.people_open)
        .children((!others.is_empty()).then_some(faces))
        .child(
            row()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .child(text(named).font(fonts::BODY).shrink().truncate())
                .children(guests.map(|g| text(g).font(fonts::BODY).color(ui.c.muted))),
        )
        .child(
            icon(
                if open {
                    &icons::CHEVRON_DOWN
                } else {
                    &icons::CHEVRON_RIGHT
                },
                14.0,
            )
            .color(ui.c.muted),
        );
    let (transition, enter, exit) = enter();
    col()
        .key("people")
        .w_full()
        .radius(16.0)
        .fill(ui.c.surface_2)
        .child(header)
        .children(open.then(|| {
            col()
                .key("talk")
                .w_full()
                .px(16.0)
                .pt(2.0)
                .pb(14.0)
                .gap(9.0)
                .transition(transition)
                .transition_motion(enter, exit)
                .child(
                    text(ui.tr("Кто сколько говорил", "Who talked how much"))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted),
                )
                .children(voices.iter().map(|voice| share(voice, name(voice), ui)))
        }))
}

fn share(voice: &Voice, name: Option<String>, ui: Ui) -> El {
    let line = row()
        .key(format!("share-{}", voice.key))
        .w_full()
        .h(22.0)
        .gap(10.0)
        .center_y();
    let label = |shown: String| text(shown).font(fonts::SMALL).w(84.0).truncate();
    let Some(name) = name else {
        return line
            .child(label(ui.tr("Гость", "Guest").to_owned()).color(ui.c.muted))
            .child(
                text(ui.tr("голос не узнан", "voice not recognised"))
                    .font(fonts::CAPTION)
                    .color(ui.c.muted)
                    .grow(1.0),
            )
            .child(tiny_button(
                ui,
                "name",
                ui.tr("назвать", "name"),
                |s, _| s.open_naming(),
            ));
    };
    let filled = voice.percent as f32;
    line.child(label(name))
        .child(
            row()
                .grow(1.0)
                .flex_basis(0.0)
                .h(5.0)
                .radius(2.5)
                .fill(ui.c.bg)
                .child(
                    el().grow(filled)
                        .flex_basis(0.0)
                        .h(5.0)
                        .radius(2.5)
                        .fill(ui.c.speakers[speaker_slot(&voice.key)]),
                )
                .child(el().grow(100.0 - filled).flex_basis(0.0)),
        )
        .child(
            row().w(36.0).child(spacer()).child(
                text(format!("{}%", voice.percent))
                    .font(fonts::mono(12.0, 400.0))
                    .color(ui.c.muted),
            ),
        )
}
