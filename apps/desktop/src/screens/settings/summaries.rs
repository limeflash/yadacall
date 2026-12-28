use rune::{El, TextEdit, row, text_input};
use rune_headless::SelectOption;
use yc_app::api::{KeyAccount, ModelKind, SettingsPatch, SummaryMode};

use crate::components::form::{Tone, group, pill, setting, spinner};
use crate::components::select::Picker;
use crate::format;
use crate::state::{CLAUDE_MODELS, SettingsTab, State, Trial, Writer};
use crate::theme::{Ui, fonts};

const CONTROL: f32 = 210.0;

/// Who writes the summaries and everything that service needs.
pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let writer = s.writer();
    let mut rows = vec![setting(
        ui,
        "writer",
        ui.tr("Кто собирает", "Written by"),
        Some(where_text_goes(s, writer, ui)),
        writers(s, writer, ui, layer),
    )];
    match writer {
        Writer::Computer => rows.push(setting(
            ui,
            "model",
            ui.tr("Модель", "Model"),
            None,
            pill(
                ui,
                "models",
                Tone::Plain,
                None,
                ui.tr("Выбрать", "Choose"),
                |s, _| {
                    s.open_settings(SettingsTab::Models);
                },
            ),
        )),
        Writer::Ollama | Writer::OllamaCloud => rows.push(ollama(s, writer, ui, layer)),
        Writer::Claude => rows.push(setting(
            ui,
            "model",
            ui.tr("Модель", "Model"),
            None,
            claude_models(s, ui, layer),
        )),
        Writer::OpenRouter | Writer::OpenAi | Writer::LmStudio => {
            rows.push(setting(
                ui,
                "model",
                ui.tr("Модель", "Model"),
                None,
                field(
                    ui,
                    "model",
                    ui.tr("Название модели", "Model name"),
                    if writer == Writer::OpenRouter {
                        "anthropic/claude-sonnet-5.6"
                    } else {
                        ""
                    },
                    &s.page.summaries.model,
                    |s| &mut s.page.summaries.model,
                ),
            ));
            if writer != Writer::OpenRouter {
                rows.push(setting(
                    ui,
                    "address",
                    ui.tr("Адрес", "Address"),
                    None,
                    field(
                        ui,
                        "address",
                        ui.tr("Адрес сервиса", "Service address"),
                        "https://…/v1",
                        &s.page.summaries.address,
                        |s| &mut s.page.summaries.address,
                    ),
                ));
            }
        }
        Writer::Nobody => {}
    }
    if let Some(account) = writer.key() {
        rows.push(key(s, account, ui));
    }
    if !matches!(writer, Writer::Nobody | Writer::Computer) {
        rows.push(trial(s, ui));
    }
    if writer != Writer::Nobody {
        rows.push(setting(
            ui,
            "summary-language",
            ui.tr("Язык итогов", "Summary language"),
            None,
            languages(s, ui, layer),
        ));
    }
    group(ui, "summaries", rows)
}

fn where_text_goes(s: &State, writer: Writer, ui: Ui) -> String {
    let sent = |name: &str| match ui.lang {
        yc_app::api::UiLanguage::Ru => format!("Текст уйдёт в {name}, звук останется здесь"),
        yc_app::api::UiLanguage::En => format!("The text goes to {name}, the sound stays here"),
    };
    match writer {
        Writer::Computer => {
            let model = s
                .models
                .active(ModelKind::Llm)
                .map_or("Gemma 4", |m| m.name.as_str());
            format!(
                "{}, {}",
                format::model_name(model),
                ui.tr("на этом компьютере", "on this computer")
            )
        }
        Writer::Ollama => {
            let cloud = matches!(
                &s.settings.summaries.mode,
                SummaryMode::Ollama { model, .. } if is_cloud(s, model)
            );
            if cloud {
                sent("Ollama Cloud")
            } else {
                ui.tr(
                    "Через твою Ollama, на этом компьютере",
                    "With your Ollama, on this computer",
                )
                .to_owned()
            }
        }
        Writer::OllamaCloud => sent("Ollama Cloud"),
        Writer::Claude => sent("Claude"),
        Writer::OpenRouter => sent("OpenRouter"),
        Writer::OpenAi => ui
            .tr(
                "Текст уйдёт по этому адресу, звук останется здесь",
                "The text goes to this address, the sound stays here",
            )
            .to_owned(),
        Writer::LmStudio => ui
            .tr("Через твой LM Studio", "With your LM Studio")
            .to_owned(),
        Writer::Nobody => ui
            .tr("Будет только расшифровка", "You get the transcript only")
            .to_owned(),
    }
}

fn is_cloud(s: &State, model: &str) -> bool {
    let listed = s.page.summaries.ollama.as_ref();
    let known = listed.and_then(|status| status.models.iter().find(|m| m.name == model));
    known.map_or_else(|| model.ends_with("cloud"), |model| model.cloud)
}

fn writers(s: &State, writer: Writer, ui: Ui, layer: &mut Vec<El>) -> El {
    let name = |writer: Writer| match writer {
        Writer::Computer => ui.tr("Этот компьютер", "This computer"),
        Writer::Ollama => "Ollama",
        Writer::OllamaCloud => "Ollama Cloud",
        Writer::Claude => ui.tr("Claude по API", "Claude API"),
        Writer::OpenRouter => "OpenRouter",
        Writer::OpenAi => ui.tr("OpenAI или свой сервер", "OpenAI or your server"),
        Writer::LmStudio => "LM Studio",
        Writer::Nobody => ui.tr("Без итогов", "No summaries"),
    };
    let picker = Picker {
        key: "writer",
        label: ui.tr("Кто собирает итоги", "Who writes the summaries"),
        width: CONTROL,
        options: Writer::ALL
            .map(|w| SelectOption::new(w.id(), name(w)))
            .into(),
        current: Some(writer.id().to_owned()),
    };
    picker.build(
        ui,
        &s.page.menus.summaries,
        |s| &mut s.page.menus.summaries,
        |s, id, _| s.choose_writer(id),
        layer,
    )
}

fn model_menu(
    s: &State,
    ui: Ui,
    options: Vec<SelectOption>,
    current: String,
    layer: &mut Vec<El>,
) -> El {
    let picker = Picker {
        key: "summary-model",
        label: ui.tr("Модель итогов", "Summary model"),
        width: CONTROL,
        options,
        current: Some(current),
    };
    picker.build(
        ui,
        &s.page.menus.summary_model,
        |s| &mut s.page.menus.summary_model,
        |s, name, _| s.choose_summary_model(name),
        layer,
    )
}

fn claude_models(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let SummaryMode::Api { model, .. } = &s.settings.summaries.mode else {
        return row();
    };
    let mut options: Vec<_> = CLAUDE_MODELS
        .iter()
        .map(|(id, name)| SelectOption::new(*id, *name))
        .collect();
    if !model.is_empty() && !CLAUDE_MODELS.iter().any(|(id, _)| id == model) {
        options.insert(0, SelectOption::new(model, model));
    }
    model_menu(s, ui, options, model.clone(), layer)
}

fn ollama(s: &State, writer: Writer, ui: Ui, layer: &mut Vec<El>) -> El {
    let status = s.page.summaries.ollama.as_ref();
    let note = match status {
        None => ui.tr("Ищу модели…", "Looking for models…"),
        Some(found) if writer == Writer::OllamaCloud && !found.running => match &found.error {
            Some(error) if error == "no key" => ui.tr("Нужен ключ", "Needs a key"),
            _ => ui.tr(
                "Не отвечает или ключ не подошёл",
                "No answer, or the key is wrong",
            ),
        },
        Some(found) if !found.running => ui.tr(
            "Ollama не найдена на этом компьютере",
            "Ollama is not running on this computer",
        ),
        Some(found) if found.models.is_empty() => {
            ui.tr("В Ollama пока нет моделей", "Ollama has no models yet")
        }
        Some(found) if !found.signed_in => ui.tr(
            "Облачные модели появятся после входа в Ollama",
            "Cloud models appear once Ollama is signed in",
        ),
        Some(_) => "",
    };
    let SummaryMode::Ollama { model, .. } = &s.settings.summaries.mode else {
        return row();
    };
    let usable = status.iter().flat_map(|found| &found.models);
    let mut options: Vec<_> = usable
        .filter(|m| !m.name.contains("embed"))
        .map(|m| SelectOption::new(&m.name, &m.name))
        .collect();
    let control = if options.is_empty() {
        pill(
            ui,
            "find",
            Tone::Plain,
            None,
            ui.tr("Найти снова", "Look again"),
            |s, _| {
                s.find_ollama();
            },
        )
    } else {
        if !options.iter().any(|option| option.id() == model) {
            options.insert(0, SelectOption::new(model, model));
        }
        model_menu(s, ui, options, model.clone(), layer)
    };
    let note = (!note.is_empty()).then(|| note.to_owned());
    setting(ui, "model", ui.tr("Модель", "Model"), note, control)
}

fn key(s: &State, account: KeyAccount, ui: Ui) -> El {
    let saved = s.has_key(account);
    let note = if saved {
        ui.tr(
            "Лежит в связке ключей системы",
            "Kept in the system keychain",
        )
    } else {
        ui.tr(
            "Ляжет в связку ключей системы",
            "Goes to the system keychain",
        )
    };
    let control = if saved {
        pill(
            ui,
            "remove",
            Tone::Quiet,
            None,
            ui.tr("Удалить", "Remove"),
            move |s, _| {
                s.remove_key(account);
            },
        )
    } else {
        let input = field(
            ui,
            "key",
            ui.tr("Ключ API", "API key"),
            "sk-…",
            &s.page.summaries.key,
            |s| &mut s.page.summaries.key,
        );
        row().gap(8.0).center_y().child(input).child(pill(
            ui,
            "save",
            Tone::Plain,
            None,
            ui.tr("Сохранить", "Save"),
            move |s, _| s.save_key(account),
        ))
    };
    setting(
        ui,
        "key",
        ui.tr("Ключ API", "API key"),
        Some(note.to_owned()),
        control,
    )
}

fn trial(s: &State, ui: Ui) -> El {
    let trial = &s.page.summaries.trial;
    let note = match trial {
        Trial::Idle => ui
            .tr("Один короткий запрос", "One short request")
            .to_owned(),
        Trial::Running => ui.tr("Жду ответа…", "Waiting for an answer…").to_owned(),
        Trial::Done(result) if result.ok => {
            let took = format::seconds(result.latency_ms, ui.lang);
            format!("{} {took}", ui.tr("Ответила за", "Answered in"))
        }
        Trial::Done(result) => result
            .error
            .clone()
            .unwrap_or_else(|| ui.tr("Не ответила", "No answer").to_owned()),
    };
    let control = if matches!(trial, Trial::Running) {
        spinner(14.0, ui.c.accent_text)
    } else {
        pill(
            ui,
            "try",
            Tone::Plain,
            None,
            ui.tr("Проверить", "Check"),
            |s, _| s.try_writer(),
        )
    };
    setting(ui, "trial", ui.tr("Проверка", "Check"), Some(note), control)
}

fn languages(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let picker = Picker {
        key: "summary-language",
        label: ui.tr("Язык итогов", "Summary language"),
        width: CONTROL,
        options: vec![
            SelectOption::new("auto", ui.tr("Как в звонке", "As in the call")),
            SelectOption::new("ru", "Русский"),
            SelectOption::new("en", "English"),
        ],
        current: Some(s.settings.summary_language.clone()),
    };
    picker.build(
        ui,
        &s.page.menus.summary_language,
        |s| &mut s.page.menus.summary_language,
        |s, id, _| {
            let summary_language = Some(id.to_owned());
            s.change(SettingsPatch {
                summary_language,
                ..Default::default()
            });
        },
        layer,
    )
}

fn field(
    ui: Ui,
    key: &'static str,
    label: &'static str,
    hint: &'static str,
    value: &TextEdit,
    edit: impl for<'a> Fn(&'a mut State) -> &'a mut TextEdit + 'static,
) -> El {
    let input = text_input(value, fonts::mono(12.0, 400.0))
        .key(key)
        .label(label)
        .single_line()
        .placeholder(hint, ui.c.muted)
        .grow(1.0)
        .min_w(0.0)
        .on_edit(edit);
    let input = if key == "key" {
        input.secure()
    } else {
        input
            .on_submit(|s: &mut State, _| s.save_service())
            .on_focus_lost(|s: &mut State, _| {
                s.save_service();
            })
    };
    row()
        .w(CONTROL)
        .h(36.0)
        .px(13.0)
        .center_y()
        .radius(12.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(input)
}
