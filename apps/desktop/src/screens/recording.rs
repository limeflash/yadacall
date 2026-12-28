use rune::{Align, El, Span, Transition, col, el, icon, rich, row, text, text_input};
use rune_headless::SelectOption;
use yc_core::meeting::MeetingStatus;

use crate::components::controls::{field_box, icon_button, primary_button, secondary_button};
use crate::components::orb::{Orb, orb, sound_field};
use crate::components::select::Picker;
use crate::components::shell::recording_dot;
use crate::format;
use crate::state::{BARS, Finished, Meters, State};
use crate::theme::{Ui, enter, fonts, icons};

const COLUMN: f32 = 440.0;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let recorder = &s.recorder;
    let processing = recorder
        .finished
        .as_ref()
        .filter(|f| matches!(f.status, MeetingStatus::Processing { .. }));
    let phase = if recorder.is_paused() {
        Orb::Paused
    } else if recorder.is_active() {
        Orb::Listening
    } else if processing.is_some() {
        Orb::Reading
    } else {
        Orb::Waiting
    };
    let label = match phase {
        Orb::Waiting => ui.tr("Начать запись", "Start recording"),
        Orb::Reading => ui.tr("Распознаю", "Transcribing"),
        _ => ui.tr("Идёт запись", "Recording"),
    };
    let stage = orb(ui, phase, &s.meters, label, |s| {
        let busy = s
            .recorder
            .finished
            .as_ref()
            .is_some_and(Finished::is_processing);
        if !s.recorder.is_active() && !busy {
            s.start_from_form();
        }
    });
    let body = match (phase, &recorder.finished) {
        (Orb::Listening | Orb::Paused, _) => live(s, ui),
        (Orb::Reading, Some(finished)) => reading(finished, ui),
        (_, Some(finished)) => done(finished, ui),
        _ => form(s, ui, layer),
    };
    let (transition, enter, exit) = enter();
    el().w_full()
        .children(recorder.is_active().then(|| sound_field(ui, &s.meters)))
        .child(
            col()
                .key("recording-scroll")
                .w_full()
                .h_full()
                .scroll(Default::default())
                .child(
                    col()
                        .w_full()
                        .max_w(COLUMN)
                        .self_center()
                        .px(24.0)
                        .pt(12.0)
                        .pb(20.0)
                        .gap(12.0)
                        .child(stage.self_center())
                        .child(headline(s, ui, phase))
                        .child(body.transition(transition).transition_motion(enter, exit)),
                ),
        )
}

fn headline(s: &State, ui: Ui, phase: Orb) -> El {
    let big = fonts::mono(32.0, 600.0).tracking(-1.28);
    let progress = s.recorder.finished.as_ref().map_or(0.0, Finished::progress);
    let title = match phase {
        Orb::Listening | Orb::Paused => text("")
            .key("time")
            .font(big)
            .live_text_reflow(&s.recorder.clock.text),
        Orb::Reading => text(format!("{:.0}%", progress * 100.0))
            .key("progress")
            .font(big),
        Orb::Waiting => text(if s.recorder.finished.is_some() {
            ui.tr("Готово", "Done")
        } else {
            ui.tr("Новая запись", "New recording")
        })
        .key("title")
        .role("heading")
        .font(fonts::sans(22.0, 650.0).lh(28.6).tracking(-0.77)),
    };
    let status = match phase {
        Orb::Listening => ui.tr(
            "Идёт запись · всё остаётся на компьютере",
            "Recording · everything stays on this computer",
        ),
        Orb::Paused => ui.tr("Пауза — звук не пишется", "Paused, no sound is recorded"),
        Orb::Reading => ui.tr(
            "Звук становится текстом на этом компьютере",
            "Turning sound into text on this computer",
        ),
        Orb::Waiting if s.recorder.finished.is_some() => ui.tr(
            "Нажми на котика, чтобы записать ещё",
            "Press the cat to record another one",
        ),
        Orb::Waiting => ui.tr(
            "Микрофон и звук звонка, на этом компьютере",
            "Microphone and call sound, on this computer",
        ),
    };
    let dot = match phase {
        Orb::Listening => Some(recording_dot(6.0, ui.c.danger)),
        Orb::Paused => Some(el().size(6.0, 6.0).radius(3.0).fill(ui.c.warning)),
        _ => None,
    };
    col()
        .key("headline")
        .w_full()
        .center_y()
        .gap(2.0)
        .mt(-2.0)
        .child(title)
        .child(
            row()
                .gap(7.0)
                .center_y()
                .children(dot)
                .child(text(status).font(fonts::CAPTION).color(ui.c.muted)),
        )
}

fn form(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let placeholder = s.calendar.next(s.now).map_or_else(
        || {
            ui.tr("Как назовём звонок?", "What should we call it?")
                .to_owned()
        },
        |call| call.title.clone(),
    );
    let name = field_box(ui, 44.0).child(
        text_input(&s.recorder.title, fonts::sans(14.0, 500.0))
            .key("name")
            .label(ui.tr("Название звонка", "Call name"))
            .single_line()
            .placeholder(placeholder, ui.c.muted)
            .grow(1.0)
            .min_w(0.0)
            .on_edit(|s: &mut State| &mut s.recorder.title)
            .on_submit(|s: &mut State, _| s.start_from_form()),
    );
    let hotkey = format::accelerator(&s.settings.hotkey_record);
    let start = row()
        .key("start")
        .role("button")
        .label(ui.tr("Начать запись", "Start recording"))
        .focusable(true)
        .w_full()
        .h(48.0)
        .gap(10.0)
        .center()
        .radius(14.0)
        .fill(ui.c.accent)
        .press_scale(0.98)
        .on_press(|s: &mut State| s.start_from_form())
        .child(el().size(9.0, 9.0).radius(4.5).fill(ui.c.on_accent))
        .child(
            text(ui.tr("Начать запись", "Start recording"))
                .font(fonts::ITEM)
                .color(ui.c.on_accent),
        )
        .child(
            text(hotkey)
                .font(fonts::mono(12.0, 400.0))
                .color(ui.c.on_accent.alpha(0.7)),
        );
    col()
        .key("form")
        .w_full()
        .gap(12.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(name)
                .child(microphone(s, ui, layer)),
        )
        .child(start)
        .children((!s.recorder.tip_hidden).then(|| headphones_tip(ui)))
}

fn microphone(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let label = ui.tr("Микрофон", "Microphone");
    let options = s
        .recorder
        .devices
        .iter()
        .map(|device| SelectOption::new(device.id.clone(), device.name.clone()))
        .collect();
    let current = s.recorder.device.clone().or_else(|| {
        let default = s.recorder.devices.iter().find(|d| d.is_default)?;
        Some(default.id.clone())
    });
    let picker = Picker {
        key: "microphone",
        label,
        width: 176.0,
        options,
        current,
    };
    row()
        .key("microphone-row")
        .w_full()
        .min_h(54.0)
        .gap(12.0)
        .center_y()
        .pl(15.0)
        .pr(11.0)
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(text(label).font(fonts::SMALL_STRONG).grow(1.0))
        .child(picker.build(
            ui,
            &s.recorder.device_menu,
            |s| &mut s.recorder.device_menu,
            |s, id, _| s.recorder.device = Some(id.to_owned()),
            layer,
        ))
}

fn headphones_tip(ui: Ui) -> El {
    row()
        .key("tip")
        .w_full()
        .gap(12.0)
        .center_y()
        .pl(11.0)
        .pr(9.0)
        .py(11.0)
        .radius(16.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .transition(Transition::opacity())
        .child(
            el().size(36.0, 36.0)
                .center()
                .radius(11.0)
                .fill(ui.c.surface_2)
                .child(icon(&icons::HEADPHONES, 18.0).color(ui.c.muted)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(ui.tr("Лучше в наушниках", "Better with headphones"))
                        .font(fonts::sans(13.0, 650.0)),
                )
                .child(
                    text(ui.tr(
                        "Так твой голос и собеседник не смешаются",
                        "Your voice and the other side stay separate",
                    ))
                    .font(fonts::CAPTION.lh(16.2))
                    .color(ui.c.muted)
                    .wrap(),
                ),
        )
        .child(icon_button(
            ui,
            "hide-tip",
            ui.tr("Скрыть подсказку", "Hide the tip"),
            &icons::CLOSE,
            |s, _| s.recorder.tip_hidden = true,
        ))
}

fn live(s: &State, ui: Ui) -> El {
    let recorder = &s.recorder;
    let title = text_input(&recorder.title, fonts::sans(16.0, 600.0).tracking(-0.32))
        .key("live-name")
        .label(ui.tr("Название звонка", "Call name"))
        .single_line()
        .align(Align::Center)
        .placeholder(ui.tr("Без названия", "Untitled"), ui.c.muted)
        .w_full()
        .py(4.0)
        .on_edit(|s: &mut State| &mut s.recorder.title);
    let source = match recorder.snapshot.system_source.as_deref() {
        Some(app) if app != "System" => match ui.lang {
            yc_app::api::UiLanguage::Ru => format!("Звук {app}"),
            yc_app::api::UiLanguage::En => format!("{app} sound"),
        },
        _ => ui.tr("Звук звонка", "Call sound").to_owned(),
    };
    col()
        .key("live")
        .w_full()
        .center_y()
        .gap(12.0)
        .child(title)
        .child(
            row()
                .gap(6.0)
                .mt(-8.0)
                .child(track(
                    ui,
                    &icons::MIC,
                    ui.tr("Микрофон", "Microphone").to_owned(),
                    &s.meters,
                    true,
                ))
                .child(track(ui, &icons::MONITOR, source, &s.meters, false)),
        )
        .child(controls(s, ui))
        .child(notes(s, ui))
        .children(recorder.call_is_silent.then(|| silence_warning(ui)))
        .child(transcript(s, ui))
}

fn track(ui: Ui, glyph: &'static rune::Icon, name: String, meters: &Meters, mine: bool) -> El {
    let bars = if mine { &meters.mic } else { &meters.system };
    let mut level = row().gap(2.0).h(10.0).items_end().a11y_hidden();
    for (i, lit) in bars.iter().enumerate().take(BARS) {
        let height = 4.0 + i as f32 * 2.0;
        let bar = || el().w(2.0).h(height).radius(1.0);
        level = level.child(
            bar()
                .fill(ui.c.faint)
                .child(bar().absolute(0.0, 0.0).fill(ui.c.accent).live_opacity(lit)),
        );
    }
    row()
        .h(28.0)
        .px(12.0)
        .gap(7.0)
        .center_y()
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(icon(glyph, 13.0))
        .child(text(name).font(fonts::CAPTION))
        .child(level)
}

fn controls(s: &State, ui: Ui) -> El {
    let paused = s.recorder.is_paused();
    let captioned = |button: El, caption: &'static str| {
        col().w(64.0).center_y().gap(6.0).child(button).child(
            text(caption)
                .font(fonts::sans(11.0, 400.0))
                .color(ui.c.muted),
        )
    };
    let round = |key: &'static str, label: &'static str| {
        el().key(key)
            .role("button")
            .label(label)
            .focusable(true)
            .size(44.0, 44.0)
            .center()
            .radius(22.0)
            .fill(ui.c.surface)
            .border(1.0, ui.c.border)
            .hover_fill(ui.c.surface_2)
            .press_scale(0.94)
    };
    let pause_label = if paused {
        ui.tr("Дальше", "Resume")
    } else {
        ui.tr("Пауза", "Pause")
    };
    let pause = round("pause", pause_label)
        .on_press(|s: &mut State| s.toggle_pause())
        .child(if paused {
            icon(&icons::PLAY, 15.0).ml(2.0)
        } else {
            icon(&icons::PAUSE, 16.0)
        });
    let stop = el()
        .key("stop")
        .role("button")
        .label(ui.tr("Завершить и собрать итоги", "Finish and write the summary"))
        .focusable(true)
        .size(56.0, 56.0)
        .center()
        .radius(28.0)
        .fill(ui.c.accent)
        .press_scale(0.94)
        .on_press(|s: &mut State| s.stop_recording())
        .child(icon(&icons::STOP, 18.0).color(ui.c.on_accent));
    let mark_label = ui.tr("Поставить закладку", "Add a bookmark");
    let mark = round("bookmark", mark_label)
        .help(format!(
            "{mark_label} · {}",
            format::accelerator(&s.settings.hotkey_bookmark)
        ))
        .on_press(|s: &mut State| s.add_bookmark())
        .child(icon(&icons::BOOKMARK, 16.0));
    row()
        .key("controls")
        .gap(16.0)
        .items_end()
        .child(captioned(pause, pause_label))
        .child(captioned(stop, ui.tr("Завершить", "Finish")))
        .child(captioned(mark, ui.tr("Закладка", "Bookmark")))
}

fn notes(s: &State, ui: Ui) -> El {
    let field = field_box(ui, 42.0)
        .key("note-field")
        .child(icon(&icons::BOOKMARK, 14.0).color(ui.c.sand))
        .child(
            text_input(&s.recorder.note, fonts::sans(13.5, 400.0))
                .key("note")
                .label(ui.tr("Заметка к этому моменту", "Note about this moment"))
                .single_line()
                .placeholder(
                    ui.tr("Заметка — попадёт в итоги", "A note for the summary"),
                    ui.c.muted,
                )
                .grow(1.0)
                .min_w(0.0)
                .on_edit(|s: &mut State| &mut s.recorder.note)
                .on_submit(|s: &mut State, _| s.add_bookmark()),
        )
        .child(
            text("↵")
                .font(fonts::mono(11.0, 400.0))
                .color(ui.c.muted)
                .a11y_hidden(),
        );
    let last = s.recorder.marks.last().map(|mark| {
        let label = mark
            .label
            .clone()
            .unwrap_or_else(|| ui.tr("Закладка", "Bookmark").to_owned());
        row()
            .key(format!("mark-{}", s.recorder.marks.len()))
            .w_full()
            .gap(10.0)
            .px(14.0)
            .transition(Transition::opacity().combined(Transition::offset(0.0, 6.0)))
            .child(
                text(format::clock(mark.at))
                    .font(fonts::mono(12.5, 400.0))
                    .color(ui.c.sand),
            )
            .child(
                text(label)
                    .font(fonts::sans(12.5, 400.0))
                    .color(ui.c.muted)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
    });
    col()
        .key("notes")
        .w_full()
        .gap(6.0)
        .child(field)
        .children(last)
}

fn silence_warning(ui: Ui) -> El {
    let lead = ui.tr("Собеседника не слышно.", "The other side is silent.");
    let rest = ui.tr(
        " Проверь, что звонок идёт через этот компьютер.",
        " Check that the call plays on this computer.",
    );
    row()
        .key("silence")
        .role("alert")
        .w_full()
        .gap(10.0)
        .center_y()
        .px(13.0)
        .py(11.0)
        .radius(14.0)
        .fill(ui.c.warning_soft)
        .border(1.0, ui.c.warning_line)
        .transition(Transition::opacity())
        .child(recording_dot(8.0, ui.c.warning))
        .child(
            rich(
                format!("{lead}{rest}"),
                vec![Span::new(0, lead.len()).bold()],
            )
            .font(fonts::CAPTION.lh(16.2))
            .grow(1.0)
            .min_w(0.0),
        )
}

fn transcript(s: &State, ui: Ui) -> El {
    let last = s.recorder.live.len().saturating_sub(1);
    let lines = s.recorder.live.iter().enumerate().map(|(i, line)| {
        let who = if line.mine {
            ui.tr("Я", "Me")
        } else {
            ui.tr("Собеседник", "Them")
        };
        rich(
            format!("{who} — {}", line.text),
            vec![Span::new(0, who.len()).weight(600.0)],
        )
        .font(fonts::SMALL.lh(19.5))
        .color(if i == last { ui.c.text } else { ui.c.muted })
        .align(Align::Center)
        .w_full()
    });
    let waiting = s.recorder.live.is_empty().then(|| {
        text(ui.tr(
            "Текст появится, как только кто-то заговорит",
            "The text appears as soon as someone speaks",
        ))
        .font(fonts::SMALL.lh(19.5))
        .color(ui.c.muted)
    });
    col()
        .key("transcript")
        .role("log")
        .label(ui.tr("Расшифровка на лету", "Live transcript"))
        .w_full()
        .h(68.0)
        .clip_soft(0.0)
        .mask_fade_y(0.55, 0.0)
        .justify_end()
        .center_y()
        .gap(6.0)
        .children(lines)
        .children(waiting)
}

fn reading(finished: &Finished, ui: Ui) -> El {
    let shown = (finished.words.len() as f32 * finished.progress()).ceil() as usize;
    let said = finished.words[..shown.min(finished.words.len())].join(" ");
    let line = if said.is_empty() {
        finished.title.clone()
    } else {
        said
    };
    text(line)
        .key("reading")
        .font(fonts::sans(15.0, 400.0).lh(24.0))
        .color(ui.c.text)
        .align(Align::Center)
        .wrap()
        .w_full()
        .pt(12.0)
}

fn done(finished: &Finished, ui: Ui) -> El {
    let failure = match &finished.status {
        MeetingStatus::Failed { message, .. } => Some(message.clone()),
        _ => None,
    };
    let title = if failure.is_some() {
        ui.tr("Не получилось распознать", "Could not transcribe")
    } else {
        ui.tr(
            "Расшифровка и итоги готовы",
            "Transcript and summary are ready",
        )
    };
    let (fill, line) = if failure.is_some() {
        (ui.c.danger_soft, ui.c.danger_line)
    } else {
        (ui.c.accent_soft, ui.c.accent_line)
    };
    col()
        .key("done")
        .w_full()
        .gap(12.0)
        .padding(15.0)
        .radius(16.0)
        .fill(fill)
        .border(1.0, line)
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(text(title).font(fonts::sans(14.0, 650.0)))
                .child(
                    text(failure.unwrap_or_else(|| finished.title.clone()))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted)
                        .wrap()
                        .max_lines(2),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    primary_button(ui, "open", ui.tr("Открыть", "Open"), |s, _| {
                        if let Some(id) = s.recorder.finished.as_ref().map(|f| f.id.clone()) {
                            s.open_meeting(&id, None);
                        }
                    })
                    .grow(1.0),
                )
                .child(
                    secondary_button(
                        ui,
                        "copy",
                        ui.tr("Скопировать", "Copy"),
                        |s, _| {
                            if let Some(id) = s.recorder.finished.as_ref().map(|f| f.id.clone()) {
                                s.copy_for_claude(id);
                            }
                        },
                    )
                    .grow(1.3),
                ),
        )
}
