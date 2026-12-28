use rune::{El, Icon, col, el, icon, row, spacer, text};
use yc_app::integrations::{AccountKind, AccountStatus, CalendarAccount, RecordPolicy};

use super::connections::tile;
use crate::components::controls::{back_link, icon_button};
use crate::components::form::{
    Tone, group, inset, pill, section, setting, spinner, status_dot, switch, toggle,
};
use crate::format;
use crate::screens::calendar::account_face;
use crate::state::{SettingsTab, State};
use crate::theme::{Ui, fonts, icons, quick};

/// What hangs under an account's name starts here.
const INDENT: f32 = 48.0;

pub fn view(s: &State, ui: Ui) -> El {
    let accounts = s
        .calendar
        .accounts
        .iter()
        .filter(|a| a.kind == AccountKind::Google);
    let list = col()
        .w_full()
        .gap(8.0)
        .children(accounts.map(|account| card(s, account, ui)))
        .child(match s.connections.signing_in {
            Some(step) => sign_in(step, ui),
            None => add_button(ui),
        });
    col()
        .gap(10.0)
        .child(back_link(
            ui,
            ui.tr("Подключения", "Connections"),
            |s| {
                s.open_settings(SettingsTab::Connections);
            },
        ))
        .child(heading(ui))
        .child(list)
        .child(section(ui, ui.tr("Перед звонком", "Before a call"), None).pt(14.0))
        .child(before_call(s, ui))
        .child(section(ui, ui.tr("Что видит YadaCall", "What YadaCall sees"), None).pt(14.0))
        .child(access(ui))
}

fn heading(ui: Ui) -> El {
    row()
        .w_full()
        .gap(14.0)
        .pb(6.0)
        .center_y()
        .child(tile(ui, 44.0, 19.0))
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(3.0)
                .child(text("Google Meet").role("heading").font(fonts::HEADING.tracking(-0.96)))
                .child(
                    text(ui.tr(
                        "Встречи из всех аккаунтов — в одном списке. Личный и рабочий живут рядом и не путаются.",
                        "Calls of every account in one list. Work and personal live side by side.",
                    ))
                    .font(fonts::SMALL)
                    .color(ui.c.muted)
                    .wrap(),
                ),
        )
}

fn card(s: &State, account: &CalendarAccount, ui: Ui) -> El {
    let expired = account.status == AccountStatus::Expired;
    let asking = s.connections.removing.as_deref() == Some(account.id.as_str());
    let id = account.id.clone();
    let workspace = account.workspace.then(|| {
        el().h(22.0)
            .px(8.0)
            .center()
            .shrink_by(0.0)
            .radius(11.0)
            .fill(ui.c.surface_2)
            .child(
                text("Workspace")
                    .font(fonts::sans(11.0, 600.0))
                    .color(ui.c.muted),
            )
    });
    let names = col()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .gap(1.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text(account.label.clone())
                        .font(fonts::BODY_STRONG)
                        .truncate()
                        .min_w(0.0),
                )
                .children(workspace),
        )
        .child(
            text(account.email.clone())
                .font(fonts::mono(12.0, 400.0))
                .color(ui.c.muted)
                .truncate(),
        );
    let (mark, state, ink) = match account.status {
        AccountStatus::Ok => (
            status_dot(ui.c.accent),
            format::calls_a_week(account.meetings_this_week as usize, ui.lang),
            ui.c.muted,
        ),
        AccountStatus::Expired => (
            icon(&icons::WARN, 12.0).color(ui.c.warning_text),
            ui.tr("вход истёк", "signed out").to_owned(),
            ui.c.warning_text,
        ),
        AccountStatus::Connecting => (
            spinner(12.0, ui.c.busy),
            ui.tr("жду браузер", "waiting for the browser").to_owned(),
            ui.c.muted,
        ),
    };
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(account_face(ui, account, 36.0))
        .child(names)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .shrink_by(0.0)
                .child(mark)
                .child(text(state).font(fonts::CAPTION).color(ink)),
        )
        .child(icon_button(
            ui,
            "remove",
            ui.tr("Отключить аккаунт", "Disconnect the account"),
            &icons::CLOSE,
            move |s, _| s.connections.removing = Some(id.clone()),
        ));
    col()
        .key(format!("account-{}", account.id))
        .w_full()
        .gap(12.0)
        .padding(15.0)
        .radius(16.0)
        .fill(ui.c.surface)
        .border(
            1.0,
            if expired {
                ui.c.warning_line
            } else {
                ui.c.border
            },
        )
        .child(head)
        .children((account.status == AccountStatus::Ok).then(|| rules(account, ui)))
        .children(expired.then(|| sign_in_again(account, ui)))
        .children(asking.then(|| confirm(account, ui)))
}

fn rules(account: &CalendarAccount, ui: Ui) -> El {
    let (id, show_id) = (account.id.clone(), account.id.clone());
    let label = format!(
        "{} {}",
        ui.tr("Запись звонков:", "Recording calls:"),
        account.label
    );
    let show = ui.tr("Показывать", "Show");
    row()
        .w_full()
        .gap(10.0)
        .center_y()
        .pl(INDENT)
        .child(inset(
            ui,
            "policy",
            label,
            &[
                (RecordPolicy::Ask, ui.tr("Спросить", "Ask")),
                (RecordPolicy::Always, ui.tr("Писать", "Record")),
                (RecordPolicy::Never, ui.tr("Не писать", "Don't record")),
            ],
            account.record_policy,
            move |s, policy| s.set_policy(&id, policy),
        ))
        .child(spacer())
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text(show).font(fonts::sans(12.5, 400.0)).color(ui.c.muted))
                .child(switch(
                    ui,
                    "show",
                    show,
                    account.visible,
                    move |s, on, _| {
                        s.show_account(&show_id, on);
                    },
                )),
        )
}

fn sign_in_again(account: &CalendarAccount, ui: Ui) -> El {
    let id = account.id.clone();
    row()
        .w_full()
        .gap(14.0)
        .center_y()
        .pl(INDENT)
        .child(
            text(ui.tr(
                "Google попросил войти снова. Пока не войдёшь, встречи из этого календаря не видны.",
                "Google asked you to sign in again. Calls of this calendar are hidden until you do.",
            ))
            .font(fonts::sans(12.5, 400.0))
            .color(ui.c.muted)
            .wrap()
            .grow(1.0)
            .flex_basis(0.0)
            .min_w(0.0),
        )
        .child(pill(
            ui,
            "sign-in",
            Tone::Primary,
            None,
            ui.tr("Войти снова", "Sign in again"),
            move |s, _| s.sign_in_again(&id),
        ))
}

fn confirm(account: &CalendarAccount, ui: Ui) -> El {
    let question = match ui.lang {
        yc_app::api::UiLanguage::Ru => {
            format!("Отключить {}? Записи и итоги останутся.", account.email)
        }
        yc_app::api::UiLanguage::En => {
            format!(
                "Disconnect {}? Recordings and summaries stay.",
                account.email
            )
        }
    };
    row()
        .key("confirm")
        .ml(INDENT)
        .px(12.0)
        .py(10.0)
        .gap(10.0)
        .center_y()
        .radius(12.0)
        .fill(ui.c.surface_2)
        .child(
            text(question)
                .font(fonts::sans(12.5, 400.0))
                .wrap()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0),
        )
        .child(pill(
            ui,
            "keep",
            Tone::Quiet,
            None,
            ui.tr("Отмена", "Cancel"),
            |s, _| {
                s.connections.removing = None;
            },
        ))
        .child(pill(
            ui,
            "drop",
            Tone::Danger,
            None,
            ui.tr("Отключить", "Disconnect"),
            |s, _| {
                s.remove_account();
            },
        ))
}

fn add_button(ui: Ui) -> El {
    let label = ui.tr("Добавить аккаунт Google", "Add a Google account");
    row()
        .key("add-account")
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(48.0)
        .gap(8.0)
        .center()
        .radius(16.0)
        .border(1.0, ui.c.faint)
        .border_dash(4.0, 4.0)
        .hover_fill(ui.c.surface)
        .hover_motion(quick(), quick())
        .press_scale(0.98)
        .on_press(|s: &mut State| s.add_google_account())
        .child(icon(&icons::PLUS, 14.0))
        .child(text(label).font(fonts::sans(13.5, 600.0)))
}

fn sign_in(step: u8, ui: Ui) -> El {
    let steps = [
        ui.tr("Выбираешь аккаунт", "You pick an account"),
        ui.tr(
            "Разрешаешь читать календарь",
            "You allow reading the calendar",
        ),
        ui.tr("Забираю встречи", "The calls are fetched"),
    ];
    let step_line = |(i, label): (usize, &'static str)| {
        let place = i as u8 + 1;
        let (done, active) = (step > place, step == place);
        let ring = if done {
            ui.c.accent
        } else if active {
            ui.c.accent_line
        } else {
            ui.c.border
        };
        row()
            .gap(10.0)
            .center_y()
            .child(
                el().size(18.0, 18.0)
                    .center()
                    .radius(9.0)
                    .fill(if done {
                        ui.c.accent
                    } else {
                        ui.c.accent.alpha(0.0)
                    })
                    .border(1.5, ring)
                    .children(done.then(|| icon(&icons::CHECK, 12.0).color(ui.c.on_accent)))
                    .children(active.then(|| spinner(12.0, ui.c.accent_text))),
            )
            .child(text(label).font(fonts::SMALL).color(if done || active {
                ui.c.text
            } else {
                ui.c.faint
            }))
    };
    col()
        .key("sign-in-steps")
        .w_full()
        .gap(12.0)
        .px(17.0)
        .py(15.0)
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.accent_line)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_start()
                .child(
                    col()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            text(ui.tr("Вход через Google", "Sign in with Google"))
                                .font(fonts::BODY_STRONG),
                        )
                        .child(
                            text(ui.tr(
                                "Открыл браузер. Выбери аккаунт и разреши читать календарь — сюда вернусь сам.",
                                "The browser is open. Pick an account and allow reading the calendar.",
                            ))
                            .font(fonts::sans(12.5, 400.0))
                            .color(ui.c.muted)
                            .wrap(),
                        ),
                )
                .child(pill(ui, "cancel", Tone::Quiet, None, ui.tr("Отмена", "Cancel"), |s, _| {
                    s.cancel_sign_in();
                })),
        )
        .child(col().gap(8.0).children(steps.into_iter().enumerate().map(step_line)))
}

fn before_call(s: &State, ui: Ui) -> El {
    let reminders = &s.connections.reminders;
    group(
        ui,
        "before",
        [
            setting(
                ui,
                "remind",
                ui.tr("Напомнить до начала", "Remind before it starts"),
                None,
                inset(
                    ui,
                    "remind",
                    ui.tr("За сколько напомнить", "How long before"),
                    &[
                        (1, ui.tr("1 мин", "1 min")),
                        (2, ui.tr("2 мин", "2 min")),
                        (5, ui.tr("5 мин", "5 min")),
                    ],
                    reminders.remind_minutes,
                    |s, minutes| s.change_reminders(|r| r.remind_minutes = minutes),
                ),
            ),
            toggle(
                ui,
                "right-account",
                ui.tr(
                    "Открывать Meet в нужном аккаунте",
                    "Open Meet in the right account",
                ),
                Some(ui.tr(
                    "Рабочая встреча — под рабочим, личная — под личным, без «Сменить аккаунт»",
                    "A work call opens as work, a personal one as personal",
                )),
                reminders.open_in_account,
                |s, on, _| s.change_reminders(|r| r.open_in_account = on),
            ),
            toggle(
                ui,
                "unscheduled",
                ui.tr(
                    "Замечать звонки не из календаря",
                    "Notice calls that aren't scheduled",
                ),
                Some(ui.tr(
                    "Зашёл в Meet по ссылке из чата — предложу записать",
                    "Join Meet from a chat link and a recording is offered",
                )),
                reminders.detect_unscheduled,
                |s, on, _| s.change_reminders(|r| r.detect_unscheduled = on),
            ),
        ],
    )
}

fn access(ui: Ui) -> El {
    let line = |allowed: bool, glyph: &'static Icon, label: &'static str| {
        let (fill, ink, color) = if allowed {
            (ui.c.accent_soft, ui.c.accent_text, ui.c.text)
        } else {
            (ui.c.surface_2, ui.c.muted, ui.c.muted)
        };
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(
                el().size(20.0, 20.0)
                    .shrink_by(0.0)
                    .center()
                    .radius(10.0)
                    .fill(fill)
                    .child(icon(glyph, 12.0).color(ink)),
            )
            .child(
                text(label)
                    .font(fonts::SMALL)
                    .color(color)
                    .wrap()
                    .min_w(0.0),
            )
    };
    let keys = if cfg!(target_os = "macos") {
        ui.tr("в Связке ключей", "in the Keychain")
    } else {
        ui.tr("в хранилище ключей системы", "in the system's key store")
    };
    let promise = match ui.lang {
        yc_app::api::UiLanguage::Ru => {
            format!("Только чтение календаря. Ключи входа лежат {keys} и никуда не уходят.")
        }
        yc_app::api::UiLanguage::En => {
            format!("Reading the calendar only. The sign-in keys stay {keys}.")
        }
    };
    col()
        .w_full()
        .gap(10.0)
        .px(17.0)
        .py(15.0)
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(line(
            true,
            &icons::CHECK,
            ui.tr(
                "Время, название и ссылка на звонок",
                "Time, title and link of a call",
            ),
        ))
        .child(line(
            true,
            &icons::CHECK,
            ui.tr(
                "Участники — чтобы подписать голоса в расшифровке",
                "Participants, to name the voices in the transcript",
            ),
        ))
        .child(line(
            false,
            &icons::CLOSE,
            ui.tr(
                "Почта, файлы и контакты — нет",
                "Mail, files and contacts: no",
            ),
        ))
        .child(el().w_full().h(1.0).fill(ui.c.border))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_start()
                .child(icon(&icons::LOCK, 12.0).color(ui.c.muted).mt(2.0))
                .child(
                    text(promise)
                        .font(fonts::CAPTION)
                        .color(ui.c.muted)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                ),
        )
}
