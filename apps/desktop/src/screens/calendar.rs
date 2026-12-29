use chrono::{DateTime, Utc};
use rune::{Color, El, col, el, icon, row, spacer, text};
use yc_app::integrations::{AgendaEvent, CalendarAccount};
use yc_core::meeting::MeetingStatus;

use crate::components::controls::back_link;
use crate::components::form::{Tone, pill, spinner, status_dot};
use crate::format;
use crate::screens::Route;
use crate::state::{SettingsTab, State};
use crate::theme::{Ui, enter, fonts, icons, quick, settle};

const COLUMN: f32 = 600.0;
/// Times stand in this column, right-aligned.
const TIMES: f32 = 50.0;

pub fn view(s: &State, ui: Ui) -> El {
    let today = format::day_of(s.now);
    let (over, ahead): (Vec<_>, Vec<_>) = s
        .calendar
        .shown()
        .filter(|event| format::day_of(event.start) <= today)
        .partition(|event| event.end <= s.now);
    let tomorrow = s
        .calendar
        .shown()
        .filter(|event| format::day_of(event.start) > today);
    let tomorrow: Vec<El> = tomorrow.map(|event| later_day(s, event, ui)).collect();
    let (transition, enter, exit) = enter();
    let page = col()
        .key("calendar")
        .w_full()
        .max_w(COLUMN)
        .self_center()
        .px(28.0)
        .pt(8.0)
        .pb(48.0)
        .gap(6.0)
        .transition(transition)
        .transition_motion(enter, exit)
        .child(back_link(ui, ui.tr("Звонки", "Calls"), |s| {
            s.go(Route::Calls)
        }))
        .child(heading(s, ui))
        .children((s.calendar.accounts.len() > 1).then(|| filter(s, ui)))
        .children((!over.is_empty()).then(|| past(s, &over, ui)))
        .child(now_line(s.now, ui))
        .children(ahead.first().map(|event| next(s, event, ui)))
        .children(ahead.is_empty().then(|| free(s, ui)))
        .child(
            col()
                .w_full()
                .pt(6.0)
                .children(ahead.iter().skip(1).map(|event| later(s, event, ui))),
        )
        .children(clash(&ahead).map(|at| clash_note(at, ui)))
        .children((!tomorrow.is_empty()).then(|| {
            col()
                .w_full()
                .child(
                    text(ui.tr("Завтра", "Tomorrow"))
                        .font(fonts::sans(12.0, 600.0))
                        .color(ui.c.muted)
                        .pl(TIMES + 12.0)
                        .pt(22.0)
                        .pb(6.0),
                )
                .children(tomorrow)
        }));
    col()
        .key("calendar-scroll")
        .w_full()
        .scroll(Default::default())
        .child(page)
}

fn heading(s: &State, ui: Ui) -> El {
    let faces = s
        .calendar
        .accounts
        .iter()
        .take(4)
        .enumerate()
        .map(|(i, account)| {
            account_face(ui, account, 22.0)
                .ml(if i > 0 { -3.0 } else { 0.0 })
                .outline(2.0, 0.0, ui.c.bg)
        });
    row()
        .w_full()
        .gap(16.0)
        .items_end()
        .pt(4.0)
        .pb(10.0)
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(
                    text(ui.tr("Сегодня", "Today"))
                        .role("heading")
                        .font(rune::TextStyle::new(28.0, 650.0).lh(32.2).tracking(-1.12)),
                )
                .child(
                    text(format::weekday_and_day(format::day_of(s.now), ui.lang))
                        .font(fonts::SMALL)
                        .color(ui.c.muted),
                ),
        )
        .child(
            row()
                .key("accounts")
                .role("link")
                .label(ui.tr("Аккаунты Google", "Google accounts"))
                .focusable(true)
                .h(30.0)
                .pl(4.0)
                .pr(6.0)
                .gap(4.0)
                .center_y()
                .radius(15.0)
                .press_scale(0.97)
                .on_press(|s: &mut State| s.open_settings(SettingsTab::Accounts))
                .children(faces)
                .child(icon(&icons::CHEVRON_RIGHT, 12.0).color(ui.c.muted)),
        )
}

/// The first letter of an account's name on its colour.
pub fn account_face(ui: Ui, account: &CalendarAccount, size: f32) -> El {
    let letter = account
        .label
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string());
    el().size(size, size)
        .shrink_by(0.0)
        .center()
        .radius(size / 2.0)
        .fill(account_color(ui, account))
        .a11y_hidden()
        .child(
            text(letter.unwrap_or_default())
                .font(fonts::sans(if size > 30.0 { 15.0 } else { 11.0 }, 650.0))
                .color(ui.c.ink),
        )
}

fn account_color(ui: Ui, account: &CalendarAccount) -> Color {
    rune::hex(&account.color).unwrap_or(ui.c.muted)
}

fn event_color(s: &State, event: &AgendaEvent, ui: Ui) -> Color {
    let account = s.calendar.account(&event.account_id);
    account.map_or(ui.c.muted, |account| account_color(ui, account))
}

fn account_name<'a>(s: &'a State, event: &AgendaEvent) -> &'a str {
    s.calendar
        .account(&event.account_id)
        .map_or("", |account| account.label.as_str())
}

fn filter(s: &State, ui: Ui) -> El {
    let chip = |id: Option<&str>, name: &str| {
        let chosen = s.calendar.only.as_deref() == id;
        let id = id.map(str::to_owned);
        el().key(format!("only-{}", id.as_deref().unwrap_or("all")))
            .role("radio")
            .label(name.to_owned())
            .checked(chosen)
            .focusable(true)
            .h(30.0)
            .px(13.0)
            .center()
            .radius(15.0)
            .fill(if chosen {
                ui.c.accent_soft
            } else {
                ui.c.surface
            })
            .border(
                1.0,
                if chosen {
                    ui.c.accent_line
                } else {
                    ui.c.border
                },
            )
            .on_press(move |s: &mut State| s.calendar.only.clone_from(&id))
            .child(
                text(name.to_owned())
                    .font(fonts::sans(12.0, 650.0))
                    .color(if chosen { ui.c.text } else { ui.c.muted }),
            )
    };
    row()
        .key("filter")
        .role("radiogroup")
        .label(ui.tr("Чей календарь", "Whose calendar"))
        .w_full()
        .flex_wrap()
        .gap(6.0)
        .child(chip(None, ui.tr("Все", "All")))
        .children(
            s.calendar
                .accounts
                .iter()
                .filter(|a| a.visible)
                .map(|a| chip(Some(&a.id), &a.label)),
        )
}

fn past(s: &State, events: &[&AgendaEvent], ui: Ui) -> El {
    let open = s.calendar.past_open;
    let recorded = events.iter().all(|event| event.meeting_id.is_some());
    let label = format!(
        "{} · {}{}",
        ui.tr("Ранее", "Earlier"),
        format::calls(events.len(), ui.lang),
        if recorded {
            ui.tr(", записаны", ", recorded")
        } else {
            ""
        },
    );
    let fold = row()
        .key("past-fold")
        .role("button")
        .label(label.clone())
        .expanded(open)
        .focusable(true)
        .w_full()
        .gap(8.0)
        .center_y()
        .pl(8.0)
        .pr(10.0)
        .py(7.0)
        .radius(10.0)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(|s: &mut State| s.calendar.past_open = !s.calendar.past_open)
        .child(
            icon(&icons::CHEVRON_RIGHT, 12.0)
                .color(ui.c.muted)
                .rotate(if open {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                })
                .rotate_motion(settle()),
        )
        .child(text(label).font(fonts::sans(12.5, 400.0)).color(ui.c.muted));
    col()
        .key("past")
        .w_full()
        .mt(10.0)
        .child(fold)
        .children(open.then(|| {
            col()
                .key("past-calls")
                .w_full()
                .children(events.iter().map(|e| past_event(s, e, ui)))
        }))
}

fn past_event(s: &State, event: &AgendaEvent, ui: Ui) -> El {
    let meeting = event.meeting_id.as_deref();
    let status = meeting
        .and_then(|id| s.library.meetings.iter().find(|m| m.id == id))
        .map(|m| &m.status);
    let (mark, note) = match status {
        Some(MeetingStatus::Ready) => (Some(status_dot(ui.c.accent)), ui.tr("итоги", "summary")),
        Some(MeetingStatus::Processing { .. }) => (
            Some(spinner(11.0, ui.c.busy)),
            ui.tr("расшифровываю", "transcribing"),
        ),
        Some(MeetingStatus::Recording) => {
            (Some(status_dot(ui.c.danger)), ui.tr("пишу", "recording"))
        }
        Some(MeetingStatus::Failed { .. }) => {
            (Some(status_dot(ui.c.warning)), ui.tr("не вышло", "failed"))
        }
        None => (None, ui.tr("без записи", "not recorded")),
    };
    let line = thin_line(s, event, 18.0, ui)
        .py(8.0)
        .pr(10.0)
        .radius(12.0)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .children(mark)
                .child(text(note).font(fonts::CAPTION).color(ui.c.muted)),
        );
    let Some(id) = meeting.map(str::to_owned) else {
        return line;
    };
    line.role("link")
        .label(event.title.clone())
        .focusable(true)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(move |s: &mut State| s.open_meeting(&id, None))
}

fn later_day(s: &State, event: &AgendaEvent, ui: Ui) -> El {
    thin_line(s, event, 16.0, ui).py(6.0).pr(6.0)
}

/// A time at the right edge of its column.
fn time_cell(at: DateTime<Utc>, font: rune::TextStyle, color: Color) -> El {
    row()
        .w(TIMES)
        .shrink_by(0.0)
        .justify_end()
        .child(text(format::time(at)).font(font).color(color))
}

/// A quiet line for a call that isn't today's concern.
fn thin_line(s: &State, event: &AgendaEvent, bar: f32, ui: Ui) -> El {
    row()
        .key(format!("event-{}", event.id))
        .w_full()
        .gap(12.0)
        .center_y()
        .child(time_cell(event.start, fonts::mono(12.0, 400.0), ui.c.muted))
        .child(
            el().size(3.0, bar)
                .radius(2.0)
                .fill(event_color(s, event, ui).alpha(0.45)),
        )
        .child(
            text(event.title.clone())
                .font(fonts::sans(13.5, 400.0))
                .color(ui.c.muted)
                .truncate()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0),
        )
}

fn now_line(now: DateTime<Utc>, ui: Ui) -> El {
    row()
        .w_full()
        .gap(10.0)
        .center_y()
        .pt(6.0)
        .pb(4.0)
        .child(time_cell(now, fonts::mono(11.0, 600.0), ui.c.accent_text))
        .child(el().size(7.0, 7.0).radius(3.5).fill(ui.c.accent).outline(
            4.0,
            0.0,
            ui.c.accent_soft,
        ))
        .child(el().grow(1.0).h(1.0).linear_gradient(
            std::f32::consts::FRAC_PI_2,
            [(0.0, ui.c.accent_line), (1.0, ui.c.accent_line.alpha(0.0))],
        ))
}

fn next(s: &State, event: &AgendaEvent, ui: Ui) -> El {
    let started = event.start <= s.now;
    let people = event.attendees.join(", ");
    let whose = [account_name(s, event), people.as_str()];
    let whose = whose
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let head = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            col()
                .w(62.0)
                .gap(2.0)
                .items_end()
                .child(
                    text(format::time(event.start))
                        .font(fonts::mono(17.0, 600.0).lh(22.1).tracking(-0.34)),
                )
                .child(
                    text(length(event, ui))
                        .font(fonts::sans(11.5, 400.0))
                        .color(ui.c.muted),
                ),
        )
        .child(
            el().w(3.0)
                .self_stretch()
                .radius(2.0)
                .fill(event_color(s, event, ui)),
        )
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    row()
                        .w_full()
                        .gap(10.0)
                        .center_y()
                        .child(
                            text(event.title.clone())
                                .font(fonts::sans(18.0, 650.0).lh(23.4).tracking(-0.45))
                                .truncate()
                                .grow(1.0)
                                .flex_basis(0.0)
                                .min_w(0.0),
                        )
                        .child(
                            text(format::countdown(event.start, s.now, ui.lang))
                                .font(fonts::mono(12.5, 600.0))
                                .color(if started {
                                    ui.c.danger_text
                                } else {
                                    ui.c.accent_text
                                }),
                        ),
                )
                .child(
                    text(whose)
                        .font(fonts::sans(12.5, 400.0))
                        .color(ui.c.muted)
                        .truncate(),
                ),
        );
    let (id, quiet_id) = (event.id.clone(), event.id.clone());
    let label = if event.meet_url.is_some() {
        ui.tr("Войти и записать", "Join and record")
    } else {
        ui.tr("Записать", "Record")
    };
    let join = row()
        .key("join")
        .role("button")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .h(40.0)
        .gap(8.0)
        .center()
        .radius(12.0)
        .fill(ui.c.accent)
        .press_scale(0.97)
        .on_press(move |s: &mut State| s.join_event(id.clone(), true))
        .child(icon(&icons::VIDEO, 14.0).color(ui.c.on_accent))
        .child(text(label).font(fonts::BODY_STRONG).color(ui.c.on_accent));
    col()
        .key("next")
        .w_full()
        .gap(16.0)
        .pt(17.0)
        .pr(19.0)
        .pb(17.0)
        .radius(20.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.accent_line)
        .child(head)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .pl(78.0)
                .child(join)
                .children(event.meet_url.is_some().then(|| {
                    pill(
                        ui,
                        "join-only",
                        Tone::Quiet,
                        None,
                        ui.tr("Без записи", "Don't record"),
                        move |s, _| s.join_event(quiet_id.clone(), false),
                    )
                    .h(36.0)
                    .radius(11.0)
                })),
        )
}

fn free(s: &State, ui: Ui) -> El {
    let (line, connect) = if s.calendar.accounts.is_empty() {
        let line = ui.tr(
            "Подключи календарь, и я напомню о звонках и запишу их сам",
            "Connect a calendar and calls will be announced and recorded for you",
        );
        (line, true)
    } else {
        (
            ui.tr("Больше звонков сегодня нет", "No more calls today"),
            false,
        )
    };
    col()
        .w_full()
        .gap(12.0)
        .items_start()
        .pl(TIMES + 12.0)
        .py(14.0)
        .child(text(line).font(fonts::BODY).color(ui.c.muted).wrap())
        .children(connect.then(|| {
            pill(
                ui,
                "connect",
                Tone::Primary,
                None,
                ui.tr("Подключить календарь", "Connect a calendar"),
                |s, _| s.open_settings(SettingsTab::Accounts),
            )
        }))
}

fn later(s: &State, event: &AgendaEvent, ui: Ui) -> El {
    let details = format!("{} · {}", account_name(s, event), length(event, ui));
    row()
        .key(format!("event-{}", event.id))
        .w_full()
        .gap(12.0)
        .center_y()
        .py(10.0)
        .pr(6.0)
        .radius(14.0)
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .child(time_cell(event.start, fonts::mono(13.0, 600.0), ui.c.text))
        .child(
            el().size(3.0, 30.0)
                .radius(2.0)
                .fill(event_color(s, event, ui)),
        )
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(event.title.clone())
                        .font(fonts::BODY_STRONG)
                        .truncate(),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            text(details)
                                .font(fonts::CAPTION)
                                .color(ui.c.muted)
                                .truncate(),
                        )
                        .children((!event.overlaps.is_empty()).then(|| {
                            text(ui.tr("· накладка", "· overlaps"))
                                .font(fonts::CAPTION)
                                .color(ui.c.warning_text)
                        }))
                        .child(spacer()),
                ),
        )
        .child(plan(event, ui))
}

/// Whether the call will be recorded; a press changes it.
fn plan(event: &AgendaEvent, ui: Ui) -> El {
    let record = event.will_record;
    let label = if record {
        ui.tr("запишу", "will record")
    } else {
        ui.tr("без записи", "not recorded")
    };
    let action = if record {
        ui.tr("Не записывать", "Don't record")
    } else {
        ui.tr("Записать", "Record")
    };
    let id = event.id.clone();
    row()
        .key("plan")
        .role("switch")
        .label(format!("{action} «{}»", event.title))
        .checked(record)
        .focusable(true)
        .h(26.0)
        .px(11.0)
        .gap(6.0)
        .center_y()
        .shrink_by(0.0)
        .radius(13.0)
        .fill(if record {
            ui.c.accent_soft
        } else {
            ui.c.accent_soft.alpha(0.0)
        })
        .border(
            1.0,
            if record {
                ui.c.border.alpha(0.0)
            } else {
                ui.c.border
            },
        )
        .press_scale(0.97)
        .on_press(move |s: &mut State| s.set_event_recording(&id, !record))
        .child(
            el().size(7.0, 7.0)
                .radius(3.5)
                .fill(if record {
                    ui.c.accent
                } else {
                    ui.c.accent.alpha(0.0)
                })
                .border(1.5, if record { ui.c.accent } else { ui.c.faint }),
        )
        .child(text(label).font(fonts::sans(12.0, 600.0)).color(if record {
            ui.c.accent_text
        } else {
            ui.c.muted
        }))
}

/// When two calls of different accounts first run at once.
fn clash(events: &[&AgendaEvent]) -> Option<DateTime<Utc>> {
    let second = |event: &&&AgendaEvent| {
        let earlier = events.iter().filter(|other| other.start <= event.start);
        earlier
            .into_iter()
            .any(|other| event.overlaps.contains(&other.id))
    };
    events.iter().find(second).map(|event| event.start)
}

fn clash_note(at: DateTime<Utc>, ui: Ui) -> El {
    let time = format::time(at);
    let line = match ui.lang {
        yc_app::api::UiLanguage::Ru => format!(
            "В {time} звонки из двух аккаунтов идут одновременно — запишу тот, в который зайдёшь."
        ),
        yc_app::api::UiLanguage::En => {
            format!("Calls of two accounts overlap at {time}; the one you join gets recorded.")
        }
    };
    row()
        .w_full()
        .gap(7.0)
        .items_start()
        .pl(TIMES + 12.0)
        .pr(6.0)
        .child(icon(&icons::WARN, 12.0).color(ui.c.warning_text).mt(2.0))
        .child(
            text(line)
                .font(fonts::CAPTION)
                .color(ui.c.muted)
                .wrap()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0),
        )
}

fn length(event: &AgendaEvent, ui: Ui) -> String {
    let ms = (event.end - event.start).num_milliseconds();
    format::duration(ms.max(0) as u64, ui.lang)
}
