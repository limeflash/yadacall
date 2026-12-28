mod dialogs;
mod menu;
mod player;
mod summary;
mod transcript;

use rune::{El, Tx, col, el, row, text, text_input};
use yc_app::api::MeetingDetail;
use yc_core::meeting::MeetingStatus;

use crate::components::controls::{Dock, ask_dock, back_link, segmented};
use crate::components::orb::{Orb, orb};
use crate::format;
use crate::screens::Route;
use crate::state::{MeetingTab, State, TITLE_FIELD};
use crate::theme::{Ui, enter, fonts};

const COLUMN: f32 = 640.0;
const SIDE: f32 = 28.0;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let Some(detail) = &s.meeting.detail else {
        return el().w_full();
    };
    dialogs::build(s, ui, layer);
    let listening =
        detail.has_audio && (s.meeting.tab == MeetingTab::Transcript || s.meeting.playback.touched);
    let body = match s.meeting.tab {
        MeetingTab::Summary => summary::view(s, detail, ui),
        MeetingTab::Transcript => transcript::view(s, detail, ui),
    };
    let first_pass = first_pass(detail);
    let sections = first_pass.is_none().then(|| {
        segmented(
            ui,
            "sections",
            ui.tr("Раздел звонка", "Call section"),
            &[
                (MeetingTab::Summary, ui.tr("Итоги", "Summary")),
                (MeetingTab::Transcript, ui.tr("Расшифровка", "Transcript")),
            ],
            s.meeting.tab,
            |s, tab| s.meeting.tab = tab,
        )
    });
    let body = match first_pass {
        Some(progress) => reading(s, progress, ui),
        None => col()
            .w_full()
            .gap(16.0)
            .children(status(detail, ui))
            .child(body),
    };
    let dock = first_pass.is_none().then(|| {
        ask_dock(
            s,
            ui,
            Dock {
                width: 600.0,
                side: 24.0,
                placeholder: ui.tr("Спросить об этом звонке", "Ask about this call"),
                above: listening.then(|| player::view(s, detail, ui)),
            },
        )
    });
    let (transition, enter, exit) = enter();
    el().w_full()
        .child(
            col()
                .key("meeting-scroll")
                .w_full()
                .h_full()
                .scroll(Default::default())
                .scroll_padding_sides([20.0, 0.0, 150.0, 0.0])
                .child(
                    col()
                        .key("meeting-column")
                        .w_full()
                        .max_w(COLUMN)
                        .self_center()
                        .px(SIDE)
                        .pt(13.0)
                        .pb(170.0)
                        .gap(16.0)
                        .transition(transition)
                        .transition_motion(enter, exit)
                        .child(back_link(ui, ui.tr("Звонки", "Calls"), |s| {
                            s.go(Route::Calls);
                        }))
                        .child(heading(s, detail, ui, layer))
                        .children(sections)
                        .child(body),
                ),
        )
        .children(dock)
}

/// How far the first transcription is, while there is nothing else to show yet.
fn first_pass(detail: &MeetingDetail) -> Option<f32> {
    match detail.meeting.status {
        MeetingStatus::Processing { progress, .. } if detail.turns.is_empty() => Some(progress),
        _ => None,
    }
}

fn reading(s: &State, progress: f32, ui: Ui) -> El {
    col()
        .key("reading")
        .w_full()
        .items_center()
        .gap(2.0)
        .child(orb(
            ui,
            Orb::Reading,
            &s.meters,
            ui.tr("Распознаю", "Transcribing"),
            |_| {},
        ))
        .child(
            text(format!("{:.0}%", progress * 100.0))
                .role("status")
                .font(fonts::mono(32.0, 600.0).tracking(-1.28)),
        )
        .child(
            text(ui.tr(
                "Звук становится текстом на этом компьютере",
                "Turning sound into text on this computer",
            ))
            .font(fonts::CAPTION)
            .color(ui.c.muted),
        )
}

fn heading(s: &State, detail: &MeetingDetail, ui: Ui, layer: &mut Vec<El>) -> El {
    let meeting = &detail.meeting;
    let ended = meeting.started_at + chrono::Duration::milliseconds(meeting.duration_ms as i64);
    let when = format!(
        "{} – {} · {}",
        format::time(meeting.started_at),
        format::time(ended),
        format::duration(meeting.duration_ms, ui.lang),
    );
    let title = match &s.meeting.title {
        Some(title) => text_input(title, fonts::TITLE)
            .key(TITLE_FIELD)
            .label(ui.tr("Название звонка", "Call title"))
            .single_line()
            .w_full()
            .on_edit_opt(|s: &mut State| s.meeting.title.as_mut())
            .on_submit(|s: &mut State, _| s.finish_rename())
            .on_focus_lost(|s: &mut State, _| s.finish_rename())
            .on_escape(|s: &mut State, _: &mut Tx| s.meeting.title = None),
        None => text(meeting.title.clone())
            .key("title")
            .role("heading")
            .font(fonts::TITLE)
            .wrap()
            .on_double_press(|s: &mut State, tx: &mut Tx| s.start_rename(tx)),
    };
    row()
        .w_full()
        .mt(-6.0)
        .gap(12.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(4.0)
                .child(title)
                .child(text(when).font(fonts::mono(12.0, 400.0)).color(ui.c.muted)),
        )
        .child(menu::build(s, detail, ui, layer))
}

fn status(detail: &MeetingDetail, ui: Ui) -> Option<El> {
    let (message, color) = match &detail.meeting.status {
        MeetingStatus::Processing { progress, .. } => (
            format!(
                "{} {}%",
                ui.tr("Распознаю звонок,", "Transcribing the call,"),
                (progress * 100.0).round(),
            ),
            ui.c.muted,
        ),
        MeetingStatus::Failed { message, .. } => (message.clone(), ui.c.danger_text),
        _ => return None,
    };
    Some(
        text(message)
            .key("status")
            .role("status")
            .font(fonts::SMALL)
            .color(color)
            .wrap(),
    )
}

fn section_label(ui: Ui, label: impl Into<String>) -> El {
    text(label.into())
        .role("heading")
        .font(fonts::SMALL_STRONG)
        .color(ui.c.muted)
}
