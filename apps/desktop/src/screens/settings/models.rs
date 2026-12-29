use rune::{El, col, el, icon, row, text};
use yc_app::api::{ModelDownload, ModelEntry, ModelKind, UiLanguage, Verdict};
use yc_core::events::DownloadState;

use crate::components::controls::icon_button;
use crate::components::dialog::Sheet;
use crate::components::form::{Tone, mark_chip, pill, section, spinner};
use crate::format;
use crate::state::{State, is_built_in};
use crate::theme::{Ui, fonts, icons, quick};

/// This many language chips are shown before "All languages".
const FIRST_LANGUAGES: usize = 6;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let models = &s.models;
    let languages: Vec<_> = models.languages().collect();
    let speech: Vec<_> = models.speech().collect();
    let calls: Vec<_> = models.calls().collect();
    let each = languages
        .iter()
        .map(|m| m.size_bytes)
        .max()
        .unwrap_or_default();
    let each = format!("{} {}", ui.tr("до", "up to"), format::bytes(each, ui.lang));
    if let Some(model) = models.removing.as_deref().and_then(|id| models.get(id)) {
        remove_dialog(model, ui, layer);
    }
    col()
        .gap(14.0)
        .children(models.built_in().map(|model| card(model, ui)))
        .children((!languages.is_empty()).then(|| {
            section(ui, ui.tr("Ещё языки", "More languages"), None)
                .child(text(each).font(fonts::sans(12.5, 400.0)).color(ui.c.muted))
        }))
        .children((!languages.is_empty()).then(|| language_chips(s, &languages, ui)))
        .child(section(ui, ui.tr("Другие модели", "Other models"), None))
        .child(list(&speech, "speech", models.more_speech, ui, |s| {
            s.models.more_speech = true
        }))
        .children(
            s.settings
                .calls
                .then(|| section(ui, ui.tr("Для звонков", "For calls"), None)),
        )
        .children(s.settings.calls.then(|| {
            list(&calls, "for-calls", models.more_calls, ui, |s| {
                s.models.more_calls = true
            })
        }))
}

/// The models that matter first; the rest wait behind a button.
fn list(models: &[&ModelEntry], key: &'static str, open: bool, ui: Ui, more: fn(&mut State)) -> El {
    let first_of_its_maker = |at: usize, model: &ModelEntry| {
        model.kind == ModelKind::Asr
            && !models[..at]
                .iter()
                .any(|other| (&other.vendor, &other.family) == (&model.vendor, &model.family))
    };
    let shown: Vec<_> = models
        .iter()
        .enumerate()
        .filter(|(at, model)| {
            open || model.installed
                || model.active
                || model.recommended
                || model.download.is_some()
                || first_of_its_maker(*at, model)
        })
        .map(|(_, model)| *model)
        .collect();
    let hidden = models.len() - shown.len();
    col()
        .key(key)
        .w_full()
        .gap(6.0)
        .children(shown.into_iter().map(|model| card(model, ui)))
        .children(
            (hidden > 0)
                .then(|| quiet(ui, "more", ui.tr("Показать все", "Show all"), more).self_start()),
        )
}

fn quiet(ui: Ui, key: &'static str, label: &'static str, action: fn(&mut State)) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(36.0)
        .px(10.0)
        .center()
        .radius(9.0)
        .hover_group()
        .hover_fill(ui.c.surface_2)
        .hover_motion(quick(), quick())
        .on_press(move |s: &mut State| action(s))
        .child(
            text(label)
                .font(fonts::SMALL_STRONG)
                .color(ui.c.muted)
                .group_color(ui.c.text),
        )
}

fn language_chips(s: &State, packs: &[&ModelEntry], ui: Ui) -> El {
    let known = s
        .models
        .built_in()
        .map_or(&[][..], |model| &model.languages);
    let mut named: Vec<(usize, &str, &ModelEntry)> = packs
        .iter()
        .flat_map(|pack| {
            pack.languages
                .iter()
                .filter(|code| !known.contains(code))
                .map(move |code| (code.as_str(), *pack))
        })
        .filter_map(|(code, pack)| {
            let (rank, name) = format::language(code, ui.lang)?;
            Some((rank, name, pack))
        })
        .collect();
    named.sort_by_key(|(rank, ..)| *rank);
    let shown = if s.models.more_languages {
        named.len()
    } else {
        FIRST_LANGUAGES
    };
    let hidden = named.len() > shown;
    row()
        .key("languages")
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .children(
            named
                .into_iter()
                .take(shown)
                .map(|(_, name, pack)| language(name, pack, ui)),
        )
        .children(hidden.then(|| {
            quiet(
                ui,
                "all",
                ui.tr("Все языки", "All languages"),
                |s| {
                    s.models.more_languages = true;
                },
            )
        }))
}

fn language(name: &'static str, pack: &ModelEntry, ui: Ui) -> El {
    let id = pack.id.clone();
    let Some(download) = &pack.download else {
        let installed = pack.installed;
        return mark_chip(ui, name, installed, move |s, _| {
            if installed {
                s.models.removing = Some(id.clone());
            } else {
                s.download_model(&id);
            }
        });
    };
    let failed = matches!(download.state, DownloadState::Failed { .. });
    let ink = if failed { ui.c.warning_text } else { ui.c.text };
    row()
        .key(format!("chip-{name}"))
        .role("button")
        .label(format!("{name}, {}%", percent(download)))
        .focusable(true)
        .h(36.0)
        .px(15.0)
        .gap(8.0)
        .center_y()
        .radius(12.0)
        .clip_rounded(12.0)
        .border(
            1.0,
            if failed {
                ui.c.warning_line
            } else {
                ui.c.border
            },
        )
        .on_press(move |s: &mut State| {
            if failed {
                s.download_model(&id)
            } else {
                s.cancel_model(&id)
            }
        })
        .child(
            el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w_frac(share(download))
                .fill(ui.c.accent_soft)
                .inert(),
        )
        .child(
            icon(
                if failed {
                    &icons::REFRESH
                } else {
                    &icons::CLOSE
                },
                12.0,
            )
            .color(ink),
        )
        .child(text(name).font(fonts::SMALL_STRONG).color(ink))
}

fn share(download: &ModelDownload) -> f32 {
    let total = download.total_bytes.max(1) as f32;
    (download.done_bytes as f32 / total).clamp(0.0, 1.0)
}

fn percent(download: &ModelDownload) -> u32 {
    (share(download) * 100.0) as u32
}

fn card(model: &ModelEntry, ui: Ui) -> El {
    let main = model.active && model.installed && model.kind != ModelKind::Voice;
    let failed = model
        .download
        .as_ref()
        .is_some_and(|d| matches!(d.state, DownloadState::Failed { .. }));
    let line = if main {
        ui.c.accent_line
    } else if failed {
        ui.c.warning_line
    } else {
        ui.c.border
    };
    let badge = main.then(|| {
        el().h(20.0)
            .px(8.0)
            .center()
            .shrink_by(0.0)
            .radius(10.0)
            .fill(ui.c.accent)
            .child(
                text(ui.tr("основная", "main"))
                    .font(fonts::sans(11.0, 650.0))
                    .color(ui.c.on_accent),
            )
    });
    let inside = is_built_in(model).then(|| {
        text(ui.tr("уже внутри", "built in"))
            .font(fonts::CAPTION)
            .color(ui.c.muted)
    });
    let heavy = matches!(model.verdict, Verdict::WontRun) && !model.installed;
    let note = if heavy {
        ui.tr("не поместится в память", "won't fit in memory")
            .to_owned()
    } else {
        note(model, ui.lang)
    };
    let about = row()
        .w_full()
        .gap(5.0)
        .child(
            text(format::bytes(model.size_bytes, ui.lang))
                .font(fonts::mono(12.0, 400.0))
                .color(ui.c.muted)
                .shrink_by(0.0),
        )
        .child(
            text(format!("· {note}"))
                .font(fonts::CAPTION)
                .color(ui.c.muted)
                .truncate()
                .min_w(0.0),
        );
    let title = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            text(format::model_name(&model.name))
                .font(fonts::BODY_STRONG)
                .truncate()
                .min_w(0.0),
        )
        .children(badge)
        .children(inside);
    col()
        .key(format!("model-{}", model.id))
        .w_full()
        .gap(9.0)
        .pl(15.0)
        .pr(13.0)
        .py(13.0)
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, line)
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(title)
                        .child(about),
                )
                .children(actions(model, ui)),
        )
        .children(
            model
                .download
                .as_ref()
                .map(|download| progress(download, ui)),
        )
}

fn note(model: &ModelEntry, lang: UiLanguage) -> String {
    let work = match (lang, model.kind) {
        (_, ModelKind::Asr) => {
            let names: Vec<_> = model
                .languages
                .iter()
                .filter_map(|code| format::language(code, lang))
                .map(|(_, name)| name.to_lowercase())
                .collect();
            let languages = names.join(", ");
            if languages.is_empty() {
                match lang {
                    UiLanguage::Ru => "25 языков".to_owned(),
                    UiLanguage::En => "25 languages".to_owned(),
                }
            } else {
                languages
            }
        }
        (UiLanguage::Ru, ModelKind::Voice) => "различает собеседников".to_owned(),
        (UiLanguage::En, ModelKind::Voice) => "tells the speakers apart".to_owned(),
        (UiLanguage::Ru, ModelKind::Embed) => "ищет по смыслу".to_owned(),
        (UiLanguage::En, ModelKind::Embed) => "searches by meaning".to_owned(),
        (UiLanguage::Ru, ModelKind::Llm) => "собирает итоги".to_owned(),
        (UiLanguage::En, ModelKind::Llm) => "writes the summaries".to_owned(),
    };
    if model.license_custom || model.kind == ModelKind::Asr {
        format!("{work} · {}", model.license)
    } else {
        work
    }
}

fn actions(model: &ModelEntry, ui: Ui) -> Vec<El> {
    let id = || model.id.clone();
    let cancel = |id: String| {
        icon_button(
            ui,
            "cancel",
            ui.tr("Отменить загрузку", "Cancel the download"),
            &icons::CLOSE,
            move |s, _| {
                s.cancel_model(&id);
            },
        )
    };
    let again = |id: String, glyph, label| {
        pill(ui, "again", Tone::Plain, glyph, label, move |s, _| {
            s.download_model(&id)
        })
    };
    let Some(download) = &model.download else {
        if !model.installed {
            let id = id();
            return vec![pill(
                ui,
                "download",
                Tone::Plain,
                Some(&icons::DOWNLOAD),
                ui.tr("Скачать", "Download"),
                move |s, _| s.download_model(&id),
            )];
        }
        let mut buttons = Vec::new();
        if !model.active {
            let id = id();
            let label = ui.tr("Сделать основной", "Make it the main one");
            buttons.push(pill(ui, "use", Tone::Plain, None, label, move |s, _| {
                s.use_model(&id)
            }));
        }
        if !is_built_in(model) && (!model.active || model.kind == ModelKind::Llm) {
            let id = id();
            let label = ui.tr("Удалить модель", "Remove the model");
            buttons.push(icon_button(
                ui,
                "remove",
                label,
                &icons::TRASH,
                move |s, _| {
                    s.models.removing = Some(id.clone());
                },
            ));
        }
        return buttons;
    };
    match download.state {
        DownloadState::Queued | DownloadState::Running => {
            let pausing = id();
            let done = text(format!("{}%", percent(download)))
                .font(fonts::mono(13.0, 600.0))
                .color(ui.c.accent_text);
            let label = ui.tr("Пауза", "Pause");
            let pause = icon_button(ui, "pause", label, &icons::PAUSE, move |s, _| {
                s.pause_model(&pausing);
            });
            vec![done, pause, cancel(id())]
        }
        DownloadState::Paused => {
            vec![
                again(id(), None, ui.tr("Продолжить", "Resume")),
                cancel(id()),
            ]
        }
        DownloadState::Failed { .. } => {
            let retry = again(id(), Some(&icons::REFRESH), ui.tr("Повторить", "Try again"));
            vec![retry, cancel(id())]
        }
        DownloadState::Verifying | DownloadState::Done => vec![
            row()
                .gap(7.0)
                .center_y()
                .child(spinner(13.0, ui.c.accent_text))
                .child(
                    text(ui.tr("проверяю", "checking"))
                        .font(fonts::CAPTION)
                        .color(ui.c.muted),
                ),
        ],
    }
}

fn progress(download: &ModelDownload, ui: Ui) -> El {
    let size = |bytes| format::bytes(bytes, ui.lang);
    let amount = format!(
        "{} {} {}",
        size(download.done_bytes),
        ui.tr("из", "of"),
        size(download.total_bytes),
    );
    let (line, bar, ink) = match &download.state {
        DownloadState::Queued => (
            ui.tr("Жду очереди", "Queued").to_owned(),
            ui.c.faint,
            ui.c.muted,
        ),
        DownloadState::Running => {
            let per_second = ui.tr("/с", "/s");
            let speed = size(download.bytes_per_sec);
            (
                format!("{amount} · {speed}{per_second}"),
                ui.c.accent,
                ui.c.muted,
            )
        }
        DownloadState::Paused => (
            format!("{} · {amount}", ui.tr("На паузе", "Paused")),
            ui.c.faint,
            ui.c.muted,
        ),
        DownloadState::Verifying | DownloadState::Done => {
            let line = ui.tr(
                "Скачано · сверяю контрольную сумму",
                "Downloaded · checking it",
            );
            (line.to_owned(), ui.c.accent, ui.c.muted)
        }
        DownloadState::Failed {
            resumable: true, ..
        } => {
            let at = percent(download);
            let line = match ui.lang {
                UiLanguage::Ru => format!("Связь прервалась на {at}% — докачаю с этого места"),
                UiLanguage::En => format!("The connection broke at {at}%, it can go on from there"),
            };
            (line, ui.c.warning, ui.c.warning_text)
        }
        DownloadState::Failed { message, .. } => (message.clone(), ui.c.warning, ui.c.warning_text),
    };
    let left = download
        .eta_secs
        .filter(|_| download.state == DownloadState::Running)
        .map(|seconds| format::remaining(seconds, ui.lang));
    let small = fonts::mono(11.0, 400.0);
    col()
        .w_full()
        .gap(6.0)
        .child(
            el().w_full()
                .h(6.0)
                .radius(3.0)
                .clip_rounded(3.0)
                .fill(ui.c.surface_2)
                .child(el().h(6.0).w_frac(share(download)).radius(3.0).fill(bar)),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    text(line)
                        .font(small)
                        .color(ink)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .children(left.map(|left| text(left).font(small).color(ink))),
        )
}

fn remove_dialog(model: &ModelEntry, ui: Ui, layer: &mut Vec<El>) {
    Sheet {
        key: "remove-model",
        title: ui.tr("Удалить модель?", "Remove the model?"),
        message: ui.tr(
            "Она освободит место на диске. Скачать её снова можно в любой момент.",
            "This frees disk space. You can download it again at any time.",
        ),
        body: Some(
            text(format!(
                "{} · {}",
                format::model_name(&model.name),
                format::bytes(model.size_bytes, ui.lang)
            ))
            .font(fonts::BODY_STRONG),
        ),
        confirm: ui.tr("Удалить", "Remove"),
        danger: true,
    }
    .build(
        ui,
        |s| s.models.removing = None,
        |s, _| s.remove_model(),
        layer,
    );
}
