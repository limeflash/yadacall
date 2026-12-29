use rune::{El, Span, col, el, icon, rich, row, text, text_input};
use rune_headless::SelectOption;
use yc_app::api::{DictationPress, UserTerm};

use super::calls::{keep_from, keep_id, keep_options};
use super::hotkey;
use crate::components::form::{Tone, group, inset, pill, section, section_link, setting, toggle};
use crate::components::select::Picker;
use crate::format;
use crate::state::{Hotkey, SettingsTab, State, hears_live};
use crate::theme::{Ui, enter, fonts, icons, quick};

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let dictation = &s.settings.dictation;
    let hold = dictation.press == DictationPress::Hold;
    let hands_free = ui.tr(
        "Два быстрых нажатия — говорить без рук",
        "Two quick presses: talk hands-free",
    );
    let keys = group(
        ui,
        "keys",
        [
            hotkey(
                s,
                ui,
                "dictation-key",
                ui.tr("Клавиша", "Key"),
                hold.then_some(hands_free),
                Hotkey::Dictate,
            ),
            setting(
                ui,
                "press",
                ui.tr("Как работает", "How it works"),
                None,
                inset(
                    ui,
                    "press",
                    ui.tr("Как работает клавиша", "How the key works"),
                    &[
                        (DictationPress::Hold, ui.tr("Держать", "Hold")),
                        (DictationPress::Toggle, ui.tr("Нажать", "Press")),
                    ],
                    dictation.press,
                    |s, press| s.change_dictation(|d| d.press = press),
                ),
            ),
            hotkey(
                s,
                ui,
                "again-key",
                ui.tr("Вставить последнее ещё раз", "Paste the last text again"),
                None,
                Hotkey::PasteAgain,
            ),
            toggle(
                ui,
                "sounds",
                ui.tr("Звук в начале и в конце", "Sound at the start and end"),
                None,
                dictation.sounds,
                |s, on, _| s.change_dictation(|d| d.sounds = on),
            ),
        ],
    );
    let style = group(
        ui,
        "style",
        [
            toggle(
                ui,
                "polish",
                ui.tr("Причёсывать", "Tidy up"),
                Some(ui.tr(
                    "Убирает «эээ», повторы и оговорки",
                    "Drops \"um\", repeats and slips",
                )),
                dictation.polish,
                |s, on, _| s.change_dictation(|d| d.polish = on),
            ),
            toggle(
                ui,
                "adapt",
                ui.tr("Подстраиваться под приложение", "Follow the app"),
                Some(ui.tr(
                    "В мессенджерах без точки в конце, в редакторах кода — дословно",
                    "No final full stop in messengers, word for word in code editors",
                )),
                dictation.adapt,
                |s, on, _| s.change_dictation(|d| d.adapt = on),
            ),
        ],
    );
    let history = group(
        ui,
        "history",
        [setting(
            ui,
            "history",
            ui.tr("История диктовок", "Dictation history"),
            Some(
                ui.tr("Звук не сохраняется никогда", "The sound is never stored")
                    .to_owned(),
            ),
            history_menu(s, ui, layer),
        )],
    );
    let words = s
        .settings
        .terms
        .iter()
        .enumerate()
        .map(|(i, term)| word(i, term, ui));
    col()
        .gap(10.0)
        .child(keys)
        .child(section_link(
            ui,
            ui.tr("Распознавание", "Recognition"),
            ui.tr("Все модели", "All models"),
            |s| s.open_settings(SettingsTab::Models),
        ))
        .child(speech(s, ui, layer))
        .child(section(ui, ui.tr("Текст", "Text"), None))
        .child(style)
        .child(section(
            ui,
            ui.tr("Словарь", "Dictionary"),
            Some(ui.tr(
                "общий для диктовки и звонков",
                "shared by dictation and calls",
            )),
        ))
        .children((!s.settings.terms.is_empty()).then(|| {
            row()
                .key("words")
                .w_full()
                .flex_wrap()
                .gap(6.0)
                .children(words)
        }))
        .child(new_word(s, ui))
        .child(section(ui, ui.tr("Хранение", "Storage"), None))
        .child(history)
}

fn speech(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let dictation = &s.settings.dictation;
    let model = s.models.dictation(dictation.model.as_deref());
    let name = model.map(|model| format::model_name(&model.name));
    let own = model.is_some_and(|model| dictation.model.as_ref() == Some(&model.id));
    let note = if own {
        Some(
            ui.tr("Только для диктовки", "For dictation only")
                .to_owned(),
        )
    } else {
        name.map(|name| format!("{} {name}", ui.tr("Сейчас это", "Now it is")))
    };
    let words = toggle(
        ui,
        "words",
        ui.tr("Показывать слова, пока говорю", "Show words as I speak"),
        Some(ui.tr(
            "Умеет только TinyASR. Другие модели отдают текст в конце",
            "Only TinyASR can do this. Other models return the text at the end",
        )),
        dictation.words,
        |s, on, _| s.change_dictation(|d| d.words = on),
    );
    let wordless = model.filter(|model| dictation.words && !hears_live(model));
    group(
        ui,
        "speech",
        [
            setting(
                ui,
                "model",
                ui.tr("Модель речи", "Speech model"),
                note,
                model_menu(s, ui, layer),
            ),
            col()
                .key("live-words")
                .w_full()
                .child(words)
                .children(wordless.map(|model| no_words(&model.family, ui))),
        ],
    )
}

/// Says why the words will not show and offers the model that can do it.
fn no_words(name: &str, ui: Ui) -> El {
    let (transition, enter, exit) = enter();
    let why = ui.tr(
        "отдаёт текст в конце, поэтому слов в окошке не будет",
        "returns the text at the end, so the window won’t show words",
    );
    row()
        .key("no-words")
        .role("status")
        .mx(9.0)
        .mb(9.0)
        .pl(14.0)
        .pr(10.0)
        .py(10.0)
        .gap(14.0)
        .center_y()
        .radius(10.0)
        .fill(ui.c.surface_2)
        .transition(transition)
        .transition_motion(enter, exit)
        .child(
            text(format!("{name} {why}"))
                .font(fonts::SMALL)
                .wrap()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0),
        )
        .child(pill(
            ui,
            "use-tiny",
            Tone::Plain,
            None,
            ui.tr("Взять TinyASR", "Use TinyASR"),
            |s, _| {
                let tiny = s.models.built_in().map(|model| model.id.clone());
                s.change_dictation(|d| d.model = tiny);
            },
        ))
}

fn word(index: usize, term: &UserTerm, ui: Ui) -> El {
    let heard = term
        .heard
        .as_ref()
        .map(|heard| format!("{heard} → "))
        .unwrap_or_default();
    let split = heard.len();
    let shown = format!("{heard}{}", term.word);
    let spans = vec![
        Span::new(0, split).color(ui.c.muted),
        Span::new(split, shown.len()).weight(600.0),
    ];
    row()
        .key(format!("word-{shown}"))
        .h(30.0)
        .pl(12.0)
        .pr(6.0)
        .gap(7.0)
        .center_y()
        .radius(10.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(rich(shown, spans).font(fonts::sans(12.5, 400.0)))
        .child(
            el().key("remove")
                .role("button")
                .label(format!("{} {}", ui.tr("Убрать", "Remove"), term.word))
                .focusable(true)
                .size(20.0, 20.0)
                .center()
                .radius(6.0)
                .hover_group()
                .hover_fill(ui.c.surface_2)
                .hover_motion(quick(), quick())
                .on_press(move |s: &mut State| s.remove_word(index))
                .child(
                    icon(&icons::CLOSE, 12.0)
                        .color(ui.c.muted)
                        .group_color(ui.c.text),
                ),
        )
}

fn new_word(s: &State, ui: Ui) -> El {
    let hint = ui.tr("Имя, термин или название", "A name, term or title");
    row()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .h(40.0)
                .px(15.0)
                .center_y()
                .radius(12.0)
                .fill(ui.c.surface)
                .border(1.0, ui.c.border)
                .child(
                    text_input(&s.page.word, fonts::BODY)
                        .key("word")
                        .label(ui.tr("Новое слово", "New word"))
                        .help(ui.tr(
                            "«джира → Jira» исправит то, как слово слышится",
                            "\"jeera → Jira\" fixes how a word is heard",
                        ))
                        .single_line()
                        .placeholder(hint, ui.c.muted)
                        .grow(1.0)
                        .min_w(0.0)
                        .on_edit(|s: &mut State| &mut s.page.word)
                        .on_submit(|s: &mut State, _| s.add_word()),
                ),
        )
        .child(
            el().key("add-word")
                .role("button")
                .label(ui.tr("Добавить", "Add"))
                .focusable(true)
                .h(40.0)
                .px(17.0)
                .center()
                .shrink_by(0.0)
                .radius(12.0)
                .fill(ui.c.surface_2)
                .border(1.0, ui.c.border)
                .press_scale(0.97)
                .on_press(|s: &mut State| s.add_word())
                .child(text(ui.tr("Добавить", "Add")).font(fonts::SMALL_STRONG)),
        )
}

fn model_menu(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    const FOR_CALLS: &str = "";
    let models = s.models.for_dictation();
    let options = std::iter::once(SelectOption::new(
        FOR_CALLS,
        ui.tr("Как для звонков", "Same as for calls"),
    ))
    .chain(models.map(|model| SelectOption::new(&model.id, format::model_name(&model.name))));
    let picker = Picker {
        key: "dictation-model",
        label: ui.tr("Модель речи для диктовки", "Speech model for dictation"),
        width: 210.0,
        options: options.collect(),
        current: s.settings.dictation.model.clone(),
    };
    picker.build(
        ui,
        &s.page.menus.dictation_model,
        |s| &mut s.page.menus.dictation_model,
        |s, id, _| {
            let model = (id != FOR_CALLS).then(|| id.to_owned());
            s.change_dictation(|d| d.model = model);
        },
        layer,
    )
}

fn history_menu(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let picker = Picker {
        key: "history",
        label: ui.tr("Сколько хранить историю", "How long to keep the history"),
        width: 210.0,
        options: keep_options(ui),
        current: Some(keep_id(s.settings.dictation.history).to_owned()),
    };
    picker.build(
        ui,
        &s.page.menus.history,
        |s| &mut s.page.menus.history,
        |s, id, _| {
            let keep = keep_from(id);
            s.change_dictation(|d| d.history = keep);
        },
        layer,
    )
}
