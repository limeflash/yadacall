//! What a click on the tray icon opens.

use rune::{
    Align, App, Cx, DisplayTarget, El, Key, KeyEvent, OverlayPlacement, ResizeAnchor, ScreenEdge,
    SharedWindowSpec, Tx, WindowHandle, WindowOptions, col, displays, el, icon, row, spacer, text,
};
use yc_app::api::{DictationPress, OllamaBase, SummaryMode};
use yc_app::integrations::AgendaEvent;

use crate::components::bars::{Look, bars};
use crate::components::controls::icon_button;
use crate::components::form::{status_dot, switch};
use crate::components::mascot::mascot;
use crate::components::shell::recording_dot;
use crate::format;
use crate::platform::tray::Choice;
use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const WIDTH: f32 = if MAC { 300.0 } else { 340.0 };
/// Room for the shadow around the card.
const ROOM: f32 = 24.0;
const FROM_ICON: f32 = 6.0;
const FROM_EDGE: f32 = 8.0;
const LATER_TODAY: usize = 3;
const MAC: bool = cfg!(target_os = "macos");

pub struct PanelWindow(WindowHandle);

impl PanelWindow {
    pub fn new(app: &mut App<State>) -> Self {
        let options = WindowOptions::launcher_panel()
            .always_on_top(true)
            .windows(|w| w.tool_window(true).skip_taskbar(true))
            .linux(|l| l.skip_taskbar(true));
        let spec = SharedWindowSpec::new("panel", "YadaCall", (WIDTH + 2.0 * ROOM, 420.0), view)
            .options(options)
            .fit_content_height()
            .resize_anchor(if MAC {
                ResizeAnchor::TopLeft
            } else {
                ResizeAnchor::BottomRight
            })
            .keep_running()
            .on_key(on_key)
            .on_focus(|s, focused, _| {
                if !focused {
                    s.close_panel();
                }
            });
        Self(app.shared_window(spec))
    }

    /// Opens under the icon in the menu bar, or over the corner of the taskbar.
    pub fn show(&self, icon: Option<[i32; 4]>) {
        match icon.filter(|_| MAC).and_then(under) {
            Some(position) => self.0.set_position(position),
            None => self.0.place(
                DisplayTarget::UnderPointer,
                OverlayPlacement::Edge {
                    edge: if MAC {
                        ScreenEdge::Top
                    } else {
                        ScreenEdge::Bottom
                    },
                    margin: FROM_EDGE - ROOM,
                    align: Align::End,
                    inset: FROM_EDGE - ROOM,
                },
            ),
        }
        self.0.open();
    }

    pub fn hide(&self) {
        self.0.hide();
    }
}

fn under([x, y, width, height]: [i32; 4]) -> Option<(i32, i32)> {
    let middle = x + width / 2;
    let display = displays().into_iter().find(|display| {
        let (left, top) = display.position;
        let (wide, tall) = display.size;
        (left..left + wide as i32).contains(&middle) && (top..top + tall as i32).contains(&y)
    })?;
    let pixels = |points: f32| (f64::from(points) * display.scale) as i32;
    let left = display.position.0 + pixels(FROM_EDGE);
    let right = display.position.0 + display.size.0 as i32 - pixels(FROM_EDGE + WIDTH);
    let card = (middle - pixels(WIDTH / 2.0)).clamp(left, right.max(left));
    Some((card - pixels(ROOM), y + height + pixels(FROM_ICON - ROOM)))
}

fn on_key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
        Key::Escape => s.close_panel(),
        Key::Command('o') => s.choose(Choice::Open, tx),
        Key::Command(',') => s.choose(Choice::Settings, tx),
        Key::Command('q') => s.choose(Choice::Quit, tx),
        Key::Command('k') if s.settings.calls => s.open_calendar_from_panel(),
        _ => return false,
    }
    true
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let ui = s.ui(cx);
    cx.foreground(ui.c.text);
    cx.focus_ring(2.0, 2.0, ui.c.focus);
    let soon = s.settings.calls.then(|| s.calendar.soon(s.now)).flatten();
    let card = if s.recorder.is_active() {
        recording(s, ui)
    } else if let Some(call) = soon {
        before_call(s, call, ui)
    } else if MAC {
        menu(s, ui)
    } else {
        flyout(s, ui)
    };
    el().w_full()
        .padding(ROOM)
        .on_press(|s: &mut State| s.close_panel())
        .child(
            card.w_full()
                .hit()
                .shadow(6.0, 18.0, ui.c.shadow)
                .border(1.0, ui.c.border)
                .fill(ui.c.surface),
        )
}

fn menu(s: &State, ui: Ui) -> El {
    let middle: Vec<_> = [next_call(s, ui), last_dictation(s, ui)]
        .into_iter()
        .flatten()
        .collect();
    col()
        .padding(9.0)
        .radius(18.0)
        .children(
            s.settings
                .calls
                .then(|| el().w_full().pb(4.0).child(record(s, ui, 40.0))),
        )
        .children(dictation(s, ui))
        .children((s.settings.calls && !middle.is_empty()).then(|| divider(ui)))
        .children(middle)
        .child(divider(ui))
        .child(item(
            ui,
            Choice::Open,
            ui.tr("Открыть YadaCall", "Open YadaCall"),
            "⌘O",
        ))
        .child(item(
            ui,
            Choice::Settings,
            ui.tr("Настройки…", "Settings…"),
            "⌘,",
        ))
        .children(s.updates.is_ready().then(|| {
            item(
                ui,
                Choice::Update,
                ui.tr("Перезапустить и обновить", "Restart to update"),
                "",
            )
        }))
        .child(item(ui, Choice::Quit, ui.tr("Выйти", "Quit"), "⌘Q"))
}

/// The panel over the Windows taskbar.
fn flyout(s: &State, ui: Ui) -> El {
    let line = || el().w_full().h(1.0).fill(ui.c.border);
    let header = row()
        .w_full()
        .pl(17.0)
        .pr(11.0)
        .pt(13.0)
        .pb(10.0)
        .gap(8.0)
        .center_y()
        .child(logo(ui))
        .child(spacer())
        .child(icon_button(
            ui,
            "settings",
            ui.tr("Настройки", "Settings"),
            &icons::GEAR,
            |s, tx| {
                s.choose(Choice::Settings, tx);
            },
        ))
        .child(icon_button(
            ui,
            "open",
            ui.tr("Открыть окно", "Open the window"),
            &icons::EXTERNAL,
            |s, tx| {
                s.choose(Choice::Open, tx);
            },
        ));
    let rows = [dictation(s, ui), last_dictation(s, ui), next_call(s, ui)];
    col()
        .radius(16.0)
        .clip_rounded(16.0)
        .child(header)
        .children(
            s.settings
                .calls
                .then(|| el().w_full().px(17.0).pb(14.0).child(record(s, ui, 44.0))),
        )
        .children(rows.iter().any(Option::is_some).then(line))
        .child(
            col()
                .w_full()
                .px(7.0)
                .pt(6.0)
                .pb(8.0)
                .children(rows.into_iter().flatten()),
        )
        .child(line())
        .child(where_it_runs(s, ui))
}

fn where_it_runs(s: &State, ui: Ui) -> El {
    let away = s.settings.calls
        && !matches!(
            s.settings.summaries.mode,
            SummaryMode::Off
                | SummaryMode::Local { .. }
                | SummaryMode::Ollama {
                    base: OllamaBase::Local,
                    ..
                }
        );
    let words = if away {
        ui.tr("Речь — на этом компьютере", "Speech stays on this computer")
    } else {
        ui.tr(
            "Всё считается на этом компьютере",
            "Everything runs on this computer",
        )
    };
    row()
        .w_full()
        .px(17.0)
        .py(10.0)
        .gap(8.0)
        .center_y()
        .fill(ui.c.bg)
        .child(status_dot(ui.c.accent))
        .child(text(words).font(fonts::CAPTION).color(ui.c.muted))
        .child(spacer())
        .children(
            s.models
                .dictation(s.settings.dictation.model.as_deref())
                .map(|model| {
                    text(format::model_name(&model.name).to_owned())
                        .font(fonts::mono(11.0, 400.0))
                        .color(ui.c.muted)
                        .truncate()
                }),
        )
}

fn logo(ui: Ui) -> El {
    let word = |part: &'static str| text(part).font(fonts::sans(14.0, 650.0).tracking(-0.42));
    row().gap(8.0).center_y().child(mascot(ui, 28.0)).child(
        row()
            .child(word("yada"))
            .child(word("call").color(ui.c.accent_text)),
    )
}

fn divider(ui: Ui) -> El {
    el().w_full()
        .px(8.0)
        .py(6.0)
        .child(el().w_full().h(1.0).fill(ui.c.border))
}

fn record(s: &State, ui: Ui, height: f32) -> El {
    let label = ui.tr("Записать звонок", "Record a call");
    row()
        .key("record")
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(height)
        .px(14.0)
        .gap(8.0)
        .center_y()
        .radius(if MAC { 12.0 } else { 14.0 })
        .fill(ui.c.accent)
        .press_scale(0.985)
        .on_press(|s: &mut State, tx: &mut Tx| s.choose(Choice::Record, tx))
        .child(el().size(9.0, 9.0).radius(4.5).fill(ui.c.on_accent))
        .child(
            text(label)
                .font(fonts::sans(14.0, 650.0))
                .color(ui.c.on_accent),
        )
        .child(spacer())
        .child(
            text(format::accelerator(&s.settings.hotkey_record))
                .font(fonts::mono(if MAC { 11.0 } else { 10.0 }, 600.0))
                .color(ui.c.on_accent.alpha(0.7)),
        )
}

fn dictation(s: &State, ui: Ui) -> Option<El> {
    let settings = &s.settings.dictation;
    if !settings.enabled {
        return None;
    }
    let on = !s.dictation.paused;
    let keys = format::keycaps(&settings.key).join(if MAC { "" } else { "+" });
    let hint = match (on, settings.press) {
        (false, _) => ui.tr("На паузе", "Paused").to_owned(),
        (true, DictationPress::Hold) => {
            format!(
                "{} {keys} {}",
                ui.tr("Зажми", "Hold"),
                ui.tr("и говори", "and talk")
            )
        }
        (true, DictationPress::Toggle) => {
            format!(
                "{} {keys} {}",
                ui.tr("Нажми", "Press"),
                ui.tr("и говори", "and talk")
            )
        }
    };
    let name = ui.tr("Диктовка", "Dictation");
    Some(
        row()
            .key("dictation")
            .w_full()
            .min_h(44.0)
            .pl(10.0)
            .pr(8.0)
            .py(4.0)
            .gap(10.0)
            .center_y()
            .child(icon(&icons::MIC, 16.0).color(if on { ui.c.accent_text } else { ui.c.muted }))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(text(name).font(fonts::BODY_STRONG))
                    .child(text(hint).font(fonts::CAPTION).color(ui.c.muted).truncate()),
            )
            .child(switch(ui, "switch", name, on, |s, on, _| {
                s.pause_dictation(!on)
            })),
    )
}

/// Two lines with something at the end.
fn entry(ui: Ui, key: &'static str, title: String, note: &'static str, aside: El) -> El {
    row()
        .key(key)
        .role("button")
        .label(title.clone())
        .focusable(true)
        .w_full()
        .min_h(44.0)
        .px(10.0)
        .py(4.0)
        .gap(10.0)
        .center_y()
        .radius(10.0)
        .fill(ui.c.surface_2.alpha(0.0))
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .child(text(title).font(fonts::SMALL).truncate())
                .child(text(note).font(fonts::CAPTION).color(ui.c.muted)),
        )
        .child(aside.shrink_by(0.0))
}

fn next_call(s: &State, ui: Ui) -> Option<El> {
    let call = s.settings.calls.then(|| s.calendar.next(s.now)).flatten()?;
    let left = text(format::left(call.start, s.now, ui.lang))
        .font(fonts::mono(12.0, 600.0))
        .color(ui.c.accent_text);
    let note = ui.tr("Следующий звонок", "Next call");
    Some(
        entry(ui, "next-call", call.title.clone(), note, left)
            .on_press(|s: &mut State| s.open_calendar_from_panel()),
    )
}

fn last_dictation(s: &State, ui: Ui) -> Option<El> {
    let last = s
        .settings
        .dictation
        .enabled
        .then(|| s.dictation.entries.first())
        .flatten()?;
    let copied = s.dictation.copied.as_ref() == Some(&last.id);
    let (glyph, ink) = if copied {
        (&icons::CHECK, ui.c.accent_text)
    } else {
        (&icons::COPY, ui.c.muted)
    };
    let id = last.id.clone();
    let note = ui.tr("Последняя диктовка", "Last dictation");
    Some(
        entry(
            ui,
            "last-dictation",
            last.text.clone(),
            note,
            icon(glyph, 14.0).color(ink),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| s.copy_dictated(&id, tx)),
    )
}

fn item(ui: Ui, choice: Choice, name: &'static str, keys: &'static str) -> El {
    row()
        .key(name)
        .role("menuitem")
        .label(name)
        .focusable(true)
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(9.0)
        .fill(ui.c.surface_2.alpha(0.0))
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(move |s: &mut State, tx: &mut Tx| s.choose(choice, tx))
        .child(text(name).font(fonts::SMALL))
        .child(spacer())
        .child(text(keys).font(fonts::mono(11.0, 400.0)).color(ui.c.muted))
}

fn recording(s: &State, ui: Ui) -> El {
    let recorder = &s.recorder;
    let paused = recorder.is_paused();
    let dot = if paused {
        el().size(7.0, 7.0).radius(3.5).fill(ui.c.muted)
    } else {
        recording_dot(7.0, ui.c.danger)
    };
    let said = recorder.live.back().map(|line| {
        let who = if line.mine {
            ui.tr("Вы", "You")
        } else {
            ui.tr("Собеседник", "Them")
        };
        format!("{who} — {}", line.text)
    });
    let title = recorder.title.text.trim();
    let title = if title.is_empty() {
        ui.tr("Звонок", "Call")
    } else {
        title
    };
    let button = |key: &'static str, label: &'static str| {
        el().key(key)
            .role("button")
            .label(label)
            .focusable(true)
            .flex_basis(0.0)
            .h(36.0)
            .center()
            .radius(11.0)
            .press_scale(0.97)
    };
    let plain = |key, label: &'static str| {
        button(key, label)
            .grow(1.0)
            .fill(ui.c.bg)
            .border(1.0, ui.c.border)
            .hover_border(ui.c.accent_line)
            .child(text(label).font(fonts::SMALL_STRONG))
    };
    let stop = ui.tr("Завершить", "Finish");
    let pause = if paused {
        ui.tr("Дальше", "Resume")
    } else {
        ui.tr("Пауза", "Pause")
    };
    col()
        .padding(17.0)
        .gap(14.0)
        .radius(16.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(dot)
                .child(
                    text(if paused {
                        ui.tr("Пауза", "Paused")
                    } else {
                        ui.tr("Запись", "Recording")
                    })
                    .font(fonts::sans(12.0, 600.0)),
                )
                .child(spacer())
                .child(
                    text("")
                        .font(fonts::mono(22.0, 600.0).tracking(-0.88))
                        .live_text_reflow(&recorder.clock.text),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(text(title.to_owned()).font(fonts::BODY_STRONG).truncate())
                .child(
                    text(said.unwrap_or_else(|| ui.tr("Слушаю", "Listening").to_owned()))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted)
                        .truncate(),
                ),
        )
        .child(
            bars(
                &s.meters.wave,
                40,
                (WIDTH - 34.0, 30.0),
                Look::Lively(ui.c.accent),
            )
            .mask_linear(std::f32::consts::FRAC_PI_2, [(0.0, 0.25), (1.0, 1.0)]),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(plain("pause", pause).on_press(|s: &mut State| s.toggle_pause()))
                .child(
                    plain("bookmark", ui.tr("Закладка", "Bookmark"))
                        .on_press(|s: &mut State| s.add_bookmark()),
                )
                .child(
                    button("stop", stop)
                        .grow(1.5)
                        .fill(ui.c.accent)
                        .on_press(|s: &mut State| {
                            s.stop_recording();
                            s.close_panel();
                        })
                        .child(
                            text(stop)
                                .font(fonts::sans(13.0, 650.0))
                                .color(ui.c.on_accent),
                        ),
                ),
        )
}

fn before_call(s: &State, call: &AgendaEvent, ui: Ui) -> El {
    let later: Vec<_> = s
        .calendar
        .events
        .iter()
        .filter(|event| event.id != call.id && event.start > s.now)
        .filter(|event| format::day_of(event.start) == format::day_of(s.now))
        .take(LATER_TODAY)
        .collect();
    let mut header = row()
        .w_full()
        .px(8.0)
        .pt(6.0)
        .gap(8.0)
        .center_y()
        .child(logo(ui));
    if !MAC {
        header = header.child(spacer()).child(icon_button(
            ui,
            "open",
            ui.tr("Открыть окно", "Open the window"),
            &icons::EXTERNAL,
            |s, tx| s.choose(Choice::Open, tx),
        ));
    }
    let calendar = ui.tr("Весь календарь", "The whole calendar");
    col()
        .padding(9.0)
        .gap(8.0)
        .radius(18.0)
        .child(header)
        .child(call_card(s, call, ui))
        .children((!later.is_empty()).then(|| {
            col()
                .w_full()
                .child(
                    el().px(10.0).pt(4.0).pb(4.0).child(
                        text(ui.tr("Дальше сегодня", "Later today"))
                            .font(fonts::CAPTION)
                            .color(ui.c.muted),
                    ),
                )
                .children(later.iter().map(|event| later_call(s, event, ui)))
        }))
        .child(
            col()
                .w_full()
                .child(
                    el().w_full()
                        .px(6.0)
                        .child(el().w_full().h(1.0).fill(ui.c.border)),
                )
                .child(
                    row()
                        .key("calendar")
                        .role("button")
                        .label(calendar)
                        .focusable(true)
                        .w_full()
                        .h(38.0)
                        .px(10.0)
                        .center_y()
                        .on_press(|s: &mut State| s.open_calendar_from_panel())
                        .child(text(calendar).font(fonts::SMALL))
                        .child(spacer())
                        .children(
                            MAC.then(|| {
                                text("⌘K").font(fonts::mono(11.0, 400.0)).color(ui.c.muted)
                            }),
                        ),
                ),
        )
}

fn call_card(s: &State, call: &AgendaEvent, ui: Ui) -> El {
    let account = s.calendar.account(&call.account_id);
    let when = match account {
        Some(account) => format!("{} · {}", format::time(call.start), account.label),
        None => format::time(call.start),
    };
    let button = |key: &'static str, label: &'static str, record: bool| {
        let id = call.id.clone();
        el().key(key)
            .role("button")
            .label(label)
            .focusable(true)
            .h(34.0)
            .center()
            .radius(11.0)
            .press_scale(0.97)
            .on_press(move |s: &mut State| {
                s.join_event(id.clone(), record);
                s.close_panel();
            })
    };
    let (join, aside) = (
        ui.tr("Войти и записать", "Join and record"),
        ui.tr("Без записи", "Just join"),
    );
    col()
        .w_full()
        .padding(15.0)
        .gap(14.0)
        .radius(14.0)
        .fill(ui.c.bg)
        .border(1.0, ui.c.accent_line)
        .child(
            row()
                .w_full()
                .items_baseline()
                .child(
                    text(ui.tr("Следующий звонок", "Next call"))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted),
                )
                .child(spacer())
                .child(
                    text(format::left(call.start, s.now, ui.lang))
                        .font(fonts::mono(20.0, 600.0).tracking(-0.8))
                        .color(ui.c.accent_text),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(
                    el().w(3.0)
                        .self_stretch()
                        .radius(1.5)
                        .fill(account_color(s, call, ui)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(call.title.clone()).font(fonts::BODY_STRONG).truncate())
                        .child(text(when).font(fonts::CAPTION).color(ui.c.muted).truncate()),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    button("join", join, true)
                        .grow(1.4)
                        .flex_basis(0.0)
                        .fill(ui.c.accent)
                        .child(
                            text(join)
                                .font(fonts::sans(13.0, 650.0))
                                .color(ui.c.on_accent),
                        ),
                )
                .child(
                    button("just-join", aside, false)
                        .grow(1.0)
                        .flex_basis(0.0)
                        .fill(ui.c.surface)
                        .border(1.0, ui.c.border)
                        .hover_border(ui.c.accent_line)
                        .child(text(aside).font(fonts::SMALL_STRONG)),
                ),
        )
}

fn account_color(s: &State, call: &AgendaEvent, ui: Ui) -> rune::Color {
    s.calendar
        .account(&call.account_id)
        .and_then(|account| rune::hex(&account.color))
        .unwrap_or(ui.c.accent)
}

fn later_call(s: &State, call: &AgendaEvent, ui: Ui) -> El {
    row()
        .key(call.id.clone())
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(13.0)
        .center_y()
        .child(
            text(format::time(call.start))
                .font(fonts::mono(12.0, 400.0))
                .color(ui.c.muted),
        )
        .child(
            el().size(6.0, 6.0)
                .shrink_by(0.0)
                .radius(3.0)
                .fill(account_color(s, call, ui)),
        )
        .child(
            text(call.title.clone())
                .font(fonts::SMALL)
                .shrink()
                .truncate(),
        )
}
