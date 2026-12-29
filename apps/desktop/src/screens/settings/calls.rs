use rune::{El, col};
use rune_headless::SelectOption;
use yc_app::api::{KeepAudio, SettingsPatch};
use yc_app::bookmark_screenshot::BookmarkScreenshot;

use super::{hotkey, memory, summaries};
use crate::components::form::{Tone, group, pill, section, setting, toggle};
use crate::components::select::Picker;
use crate::state::{Hotkey, State};
use crate::theme::Ui;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let reminders = &s.connections.reminders;
    let recording = group(
        ui,
        "recording",
        [
            toggle(
                ui,
                "offer",
                ui.tr("Предлагать запись", "Offer to record"),
                Some(ui.tr(
                    "Когда на компьютере начался звонок",
                    "When a call starts on this computer",
                )),
                reminders.detect_unscheduled,
                |s, on, _| s.change_reminders(|r| r.detect_unscheduled = on),
            ),
            toggle(
                ui,
                "stop",
                ui.tr("Останавливать запись", "Stop recording"),
                Some(ui.tr(
                    "Когда все вышли из звонка",
                    "When everyone has left the call",
                )),
                reminders.stop_when_over,
                |s, on, _| s.change_reminders(|r| r.stop_when_over = on),
            ),
            toggle(
                ui,
                "mini-player",
                ui.tr("Мини-плеер поверх окон", "Mini player over other windows"),
                None,
                s.settings.mini_player,
                |s, on, _| {
                    s.change(SettingsPatch {
                        mini_player: Some(on),
                        ..Default::default()
                    });
                },
            ),
            toggle(
                ui,
                "voices",
                ui.tr("Узнавать голоса", "Recognise voices"),
                Some(ui.tr(
                    "Имена берёт из календаря, голоса помнит с прошлых звонков",
                    "Names come from the calendar, voices are remembered from earlier calls",
                )),
                s.settings.recognize_voices,
                |s, on, _| {
                    s.change(SettingsPatch {
                        recognize_voices: Some(on),
                        ..Default::default()
                    });
                },
            ),
        ],
    );
    let storage = group(
        ui,
        "storage",
        [
            setting(
                ui,
                "keep-audio",
                ui.tr("Звук звонков", "Call audio"),
                Some(
                    ui.tr(
                        "Текст и итоги остаются всегда",
                        "The text and summary always stay",
                    )
                    .to_owned(),
                ),
                keep_audio(s, ui, layer),
            ),
            setting(
                ui,
                "folder",
                ui.tr("Папка", "Folder"),
                Some(s.settings.library_dir.clone()),
                pill(
                    ui,
                    "open",
                    Tone::Plain,
                    None,
                    ui.tr("Открыть", "Open"),
                    State::open_library,
                ),
            ),
        ],
    );
    let shortcuts = group(
        ui,
        "shortcuts",
        [
            hotkey(
                s,
                ui,
                "record-key",
                ui.tr("Начать или остановить запись", "Start or stop recording"),
                None,
                Hotkey::Record,
            ),
            hotkey(
                s,
                ui,
                "bookmark-key",
                ui.tr("Закладка", "Bookmark"),
                None,
                Hotkey::Bookmark,
            ),
            setting(
                ui,
                "bookmark-picture",
                ui.tr("Снимок к закладке", "Picture for a bookmark"),
                None,
                screenshot(s, ui, layer),
            ),
        ],
    );
    col()
        .gap(10.0)
        .child(recording)
        .child(section(ui, ui.tr("Итоги", "Summaries"), None))
        .child(summaries::view(s, ui, layer))
        .child(section(ui, ui.tr("Память", "Memory"), None))
        .child(memory::summary(s, ui))
        .child(section(ui, ui.tr("Хранение", "Storage"), None))
        .child(storage)
        .child(section(ui, ui.tr("Клавиши", "Shortcuts"), None))
        .child(shortcuts)
}

pub fn keep_options(ui: Ui) -> Vec<SelectOption> {
    vec![
        SelectOption::new("none", ui.tr("Не хранить", "Don't keep")),
        SelectOption::new("7d", ui.tr("7 дней", "7 days")),
        SelectOption::new("30d", ui.tr("30 дней", "30 days")),
        SelectOption::new("forever", ui.tr("Всегда", "Forever")),
    ]
}

pub fn keep_id(keep: KeepAudio) -> &'static str {
    match keep {
        KeepAudio::None => "none",
        KeepAudio::Days7 => "7d",
        KeepAudio::Days30 => "30d",
        KeepAudio::Forever => "forever",
    }
}

pub fn keep_from(id: &str) -> KeepAudio {
    match id {
        "none" => KeepAudio::None,
        "7d" => KeepAudio::Days7,
        "30d" => KeepAudio::Days30,
        _ => KeepAudio::Forever,
    }
}

fn keep_audio(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let picker = Picker {
        key: "keep-audio",
        label: ui.tr("Сколько хранить звук", "How long to keep the audio"),
        width: 210.0,
        options: keep_options(ui),
        current: Some(keep_id(s.settings.keep_audio).to_owned()),
    };
    picker.build(
        ui,
        &s.page.menus.keep_audio,
        |s| &mut s.page.menus.keep_audio,
        |s, id, _| {
            let keep_audio = Some(keep_from(id));
            s.change(SettingsPatch {
                keep_audio,
                ..Default::default()
            });
        },
        layer,
    )
}

fn screenshot(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let picker = Picker {
        key: "bookmark-picture",
        label: ui.tr("Снимок к закладке", "Picture for a bookmark"),
        width: 210.0,
        options: vec![
            SelectOption::new("window", ui.tr("Окно звонка", "The call's window")),
            SelectOption::new("screen", ui.tr("Весь экран", "The whole screen")),
            SelectOption::new("off", ui.tr("Без снимка", "No picture")),
        ],
        current: Some(
            match s.settings.bookmark_screenshot {
                BookmarkScreenshot::Window => "window",
                BookmarkScreenshot::Screen => "screen",
                BookmarkScreenshot::Off => "off",
            }
            .to_owned(),
        ),
    };
    picker.build(
        ui,
        &s.page.menus.screenshot,
        |s| &mut s.page.menus.screenshot,
        |s, id, _| {
            let choice = match id {
                "window" => BookmarkScreenshot::Window,
                "screen" => BookmarkScreenshot::Screen,
                _ => BookmarkScreenshot::Off,
            };
            s.change(SettingsPatch {
                bookmark_screenshot: Some(choice),
                ..Default::default()
            });
        },
        layer,
    )
}
