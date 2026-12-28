use rune::{El, GridTrack, Icon, Spring, col, el, icon, row, spacer, text, text_input};
use rune_headless::SelectOption;
use yc_app::api::{SettingsPatch, ThemeChoice, UiLanguage};

use crate::components::form::{caption, group, inset, section, setting, switch, toggle};
use crate::components::select::Picker;
use crate::state::{State, Update};
use crate::theme::palette::{ACCENTS, Palette, parse_accent};
use crate::theme::{Ui, fonts, icons};

const SOURCES: &str = "https://github.com/limeflash/yadacall";
const LICENSES: &str = "https://github.com/limeflash/yadacall#license";
const PREVIEW: f32 = 66.0;
/// Where the dark half of the system theme's preview begins, clockwise from up.
const CUT: f32 = 2.14;

pub fn view(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let settings = &s.settings;
    let (calls, dictation) = (settings.calls, settings.dictation.enabled);
    let note = if calls {
        ui.tr(
            "Диктовка спрятана из приложения и трея. Клавиша свободна.",
            "Dictation is hidden from the app and the tray. Its key is free.",
        )
    } else {
        ui.tr(
            "Звонки спрятаны из приложения и трея. Записи на месте и вернутся вместе с переключателем.",
            "Calls are hidden from the app and the tray. The recordings are safe and come back with the switch.",
        )
    };
    let halves = group(
        ui,
        "halves",
        [
            half(
                ui,
                "use-dictation",
                &icons::MIC,
                ui.tr("Диктовка", "Dictation"),
                ui.tr(
                    "Зажал клавишу, сказал — текст в любом приложении",
                    "Hold a key and speak: the text lands in any app",
                ),
                dictation,
                State::use_dictation,
            ),
            half(
                ui,
                "use-calls",
                &icons::PHONE,
                ui.tr("Звонки", "Calls"),
                ui.tr(
                    "Запись, расшифровка, итоги и задачи",
                    "Recording, transcript, summary and tasks",
                ),
                calls,
                State::use_calls,
            ),
        ],
    );
    col()
        .gap(10.0)
        .child(halves)
        .children((!(calls && dictation)).then(|| {
            text(note)
                .font(fonts::sans(12.5, 400.0))
                .color(ui.c.muted)
                .wrap()
                .px(4.0)
        }))
        .child(section(ui, ui.tr("Вид", "Appearance"), None))
        .child(themes(s, ui))
        .child(accents(s, ui))
        .child(section(ui, ui.tr("Система", "System"), None))
        .child(system(s, ui, layer))
        .child(footer(s, ui))
}

fn half(
    ui: Ui,
    key: &'static str,
    glyph: &'static Icon,
    name: &'static str,
    note: &'static str,
    on: bool,
    set: fn(&mut State, bool),
) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(68.0)
        .px(17.0)
        .py(9.0)
        .gap(16.0)
        .center_y()
        .on_press(move |s: &mut State| set(s, !on))
        .child(
            el().size(38.0, 38.0)
                .shrink_by(0.0)
                .center()
                .radius(12.0)
                .fill(if on { ui.c.accent_soft } else { ui.c.surface_2 })
                .child(icon(glyph, 18.0).color(if on { ui.c.accent_text } else { ui.c.muted })),
        )
        .child(caption(
            ui,
            text(name).font(fonts::BODY_STRONG),
            Some(note.to_owned()),
        ))
        .child(switch(ui, "switch", name, on, move |s, on, _| set(s, on)))
}

fn themes(s: &State, ui: Ui) -> El {
    let choices = [
        (ThemeChoice::System, ui.tr("Система", "System")),
        (ThemeChoice::Light, ui.tr("Светлая", "Light")),
        (ThemeChoice::Dark, ui.tr("Тёмная", "Dark")),
    ];
    let cards = choices.map(|(theme, name)| theme_card(s, ui, theme, name));
    el().key("themes")
        .role("radiogroup")
        .label(ui.tr("Тема", "Theme"))
        .w_full()
        .grid_columns(&[GridTrack::fr(1.0), GridTrack::fr(1.0), GridTrack::fr(1.0)])
        .gap(8.0)
        .children(cards)
}

fn theme_card(s: &State, ui: Ui, theme: ThemeChoice, name: &'static str) -> El {
    let chosen = s.settings.theme == theme;
    let accent = ui.c.accent;
    let first = Palette::new(theme == ThemeChoice::Dark, accent);
    let preview = el()
        .w_full()
        .h(PREVIEW)
        .radius(11.0)
        .clip_rounded(11.0)
        .border(1.0, ui.c.text.alpha(0.1))
        .child(sample(first))
        .children((theme == ThemeChoice::System).then(|| {
            sample(Palette::new(true, accent)).mask_linear(CUT, [(0.497, 0.0), (0.503, 1.0)])
        }));
    let tick = el()
        .key("tick")
        .size(14.0, 14.0)
        .center()
        .radius(7.0)
        .fill(accent)
        .child(icon(&icons::CHECK, 9.0).color(ui.c.on_accent));
    col()
        .key(name)
        .role("radio")
        .label(name)
        .checked(chosen)
        .focusable(true)
        .pt(6.0)
        .px(6.0)
        .pb(9.0)
        .gap(8.0)
        .radius(16.0)
        .fill(if chosen {
            ui.c.accent_soft
        } else {
            ui.c.surface
        })
        .border(
            if chosen { 2.0 } else { 1.0 },
            if chosen { accent } else { ui.c.border },
        )
        .scale(if chosen { 1.0 } else { 0.97 })
        .scale_motion(Spring::new(0.35, 0.7))
        .on_press(move |s: &mut State| {
            s.change(SettingsPatch {
                theme: Some(theme),
                ..Default::default()
            });
        })
        .child(preview)
        .child(
            row()
                .w_full()
                .h(16.0)
                .gap(5.0)
                .center()
                .children(chosen.then_some(tick))
                .child(
                    text(name)
                        .font(fonts::sans(12.0, if chosen { 800.0 } else { 600.0 }))
                        .color(if chosen { ui.c.text } else { ui.c.muted }),
                ),
        )
}

/// A tiny window in the colours of a theme.
fn sample(c: Palette) -> El {
    let bar = if c.dark { c.surface_2 } else { c.surface };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(c.bg)
        .child(
            row()
                .pin(Some(0.0), Some(14.0), Some(0.0), None)
                .center()
                .child(el().size(24.0, 24.0).radius(12.0).fill(c.accent)),
        )
        .child(
            el().pin(Some(10.0), None, Some(10.0), Some(9.0))
                .h(9.0)
                .radius(4.0)
                .fill(bar)
                .border(1.0, c.border),
        )
}

fn accents(s: &State, ui: Ui) -> El {
    let current = s.settings.accent.to_lowercase();
    let swatch = |&(hex, ru, en): &(&'static str, &'static str, &'static str)| {
        let name = ui.tr(ru, en);
        let chosen = current == hex;
        let color = parse_accent(hex);
        col()
            .key(hex)
            .role("radio")
            .label(name)
            .checked(chosen)
            .focusable(true)
            .min_w(56.0)
            .gap(7.0)
            .items_center()
            .on_press(move |s: &mut State| s.pick_accent(hex))
            .child(
                el().size(42.0, 42.0).center().child(
                    el().size(38.0, 38.0)
                        .center()
                        .radius(19.0)
                        .fill(color)
                        .scale(if chosen { 42.0 / 38.0 } else { 1.0 })
                        .scale_motion(Spring::new(0.35, 0.6))
                        .outline(2.0, 3.0, if chosen { color } else { color.alpha(0.0) })
                        .children(
                            chosen.then(|| icon(&icons::CHECK, 18.0).key("tick").color(ui.c.ink)),
                        ),
                ),
            )
            .child(
                text(name)
                    .font(fonts::sans(11.0, if chosen { 700.0 } else { 500.0 }))
                    .color(if chosen { ui.c.text } else { ui.c.muted }),
            )
    };
    let custom = row()
        .gap(12.0)
        .center_y()
        .child(
            text(ui.tr("Свой", "Custom"))
                .font(fonts::SMALL)
                .color(ui.c.muted),
        )
        .child(
            row()
                .w(141.0)
                .h(38.0)
                .pl(13.0)
                .pr(7.0)
                .gap(8.0)
                .center_y()
                .radius(12.0)
                .fill(ui.c.surface)
                .border(1.0, ui.c.border)
                .child(text("#").font(fonts::mono(13.0, 400.0)).color(ui.c.muted))
                .child(
                    text_input(&s.page.accent, fonts::mono(13.0, 700.0))
                        .key("hex")
                        .label(ui.tr("Свой цвет, HEX", "Custom colour, HEX"))
                        .single_line()
                        .grow(1.0)
                        .min_w(0.0)
                        .on_edit(|s: &mut State| &mut s.page.accent)
                        .on_input_change(|s: &mut State, _| s.type_accent()),
                )
                .child(
                    el().size(26.0, 26.0)
                        .shrink_by(0.0)
                        .radius(8.0)
                        .fill(ui.c.accent),
                ),
        );
    col()
        .w_full()
        .gap(14.0)
        .pt(10.0)
        .px(2.0)
        .pb(4.0)
        .child(
            row()
                .key("accents")
                .role("radiogroup")
                .label(ui.tr("Цвет", "Colour"))
                .flex_wrap()
                .gap(10.0)
                .children(ACCENTS.iter().map(swatch)),
        )
        .child(custom)
}

fn system(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let settings = &s.settings;
    let mut rows = vec![
        setting(
            ui,
            "microphone",
            ui.tr("Микрофон", "Microphone"),
            None,
            microphone(s, ui, layer),
        ),
        toggle(
            ui,
            "launch-at-login",
            ui.tr("Запуск при входе", "Open at login"),
            None,
            settings.launch_at_login,
            |s, on, _| {
                s.change(SettingsPatch {
                    launch_at_login: Some(on),
                    ..Default::default()
                });
            },
        ),
    ];
    if cfg!(target_os = "macos") {
        rows.push(toggle(
            ui,
            "dock-icon",
            ui.tr("Значок в Dock", "Dock icon"),
            Some(ui.tr(
                "Без него останется только в меню-баре",
                "Without it the app lives in the menu bar only",
            )),
            settings.dock_icon,
            |s, on, _| {
                s.change(SettingsPatch {
                    dock_icon: Some(on),
                    ..Default::default()
                })
            },
        ));
    }
    rows.push(setting(
        ui,
        "language",
        ui.tr("Язык", "Language"),
        None,
        inset(
            ui,
            "language",
            ui.tr("Язык приложения", "App language"),
            &[(UiLanguage::Ru, "RU"), (UiLanguage::En, "EN")],
            settings.ui_language,
            |s, lang| {
                s.change(SettingsPatch {
                    ui_language: Some(lang),
                    ..Default::default()
                })
            },
        ),
    ));
    group(ui, "system", rows)
}

fn microphone(s: &State, ui: Ui, layer: &mut Vec<El>) -> El {
    let label = ui.tr("Микрофон", "Microphone");
    let system = SelectOption::new("", ui.tr("Как в системе", "System default"));
    let devices = s.recorder.devices.iter();
    let picker = Picker {
        key: "microphone",
        label,
        width: 210.0,
        options: std::iter::once(system)
            .chain(devices.map(|device| SelectOption::new(&device.name, &device.name)))
            .collect(),
        current: Some(s.settings.mic_device.clone().unwrap_or_default()),
    };
    picker.build(
        ui,
        &s.page.menus.microphone,
        |s| &mut s.page.menus.microphone,
        |s, name, _| {
            let device = (!name.is_empty()).then(|| name.to_owned());
            s.change(SettingsPatch {
                mic_device: Some(device),
                ..Default::default()
            });
        },
        layer,
    )
}

fn update(s: &State, ui: Ui) -> Option<El> {
    let words = |ru: &'static str, en: &'static str| ui.tr(ru, en).to_owned();
    let press: fn(&mut State) = match s.updates.now {
        Update::Ready(_) | Update::Manual(_) => State::install_update,
        _ => State::check_for_updates,
    };
    let (label, can_press) = match &s.updates.now {
        Update::Off => return None,
        Update::Unknown => (words("Проверить обновления", "Check for updates"), true),
        Update::Checking => (words("Проверяю", "Checking"), false),
        Update::Latest => (words("Последняя версия", "Up to date"), true),
        Update::Downloading { version, percent } => {
            let part = percent
                .map(|percent| format!(", {percent}%"))
                .unwrap_or_default();
            (
                format!("{} {version}{part}", ui.tr("Загружаю", "Downloading")),
                false,
            )
        }
        Update::Ready(version) => (
            format!(
                "{} {version}",
                ui.tr("Перезапустить и обновить до", "Restart to update to")
            ),
            true,
        ),
        Update::Manual(version) => (format!("{} {version}", ui.tr("Скачать", "Download")), true),
        Update::Installing => (words("Обновляю", "Updating"), false),
        Update::Failed => (
            words("Не вышло, проверить снова", "Failed, check again"),
            true,
        ),
    };
    let has_news = matches!(s.updates.now, Update::Ready(_) | Update::Manual(_));
    let line = text(label)
        .key("update")
        .font(fonts::CAPTION)
        .color(if has_news {
            ui.c.accent_text
        } else {
            ui.c.muted
        });
    Some(if can_press {
        line.role("button")
            .focusable(true)
            .hover_group()
            .group_color(ui.c.text)
            .on_press(move |s: &mut State| press(s))
    } else {
        line.role("status")
    })
}

fn footer(s: &State, ui: Ui) -> El {
    let link = |key: &'static str, name: &'static str, url: &'static str| {
        text(name)
            .key(key)
            .role("link")
            .focusable(true)
            .font(fonts::CAPTION)
            .color(ui.c.muted)
            .hover_group()
            .group_color(ui.c.text)
            .on_press(move |_: &mut State, tx: &mut rune::Tx| {
                if let Err(error) = tx.open_url(url) {
                    tracing::warn!(%error, "could not open a link");
                }
            })
    };
    let version = concat!("YadaCall ", env!("CARGO_PKG_VERSION"), " · MIT");
    row()
        .w_full()
        .pt(8.0)
        .px(4.0)
        .gap(12.0)
        .child(text(version).font(fonts::CAPTION).color(ui.c.muted))
        .children(update(s, ui))
        .child(spacer())
        .child(link("sources", ui.tr("Исходники", "Source code"), SOURCES))
        .child(link("licenses", ui.tr("Лицензии", "Licenses"), LICENSES))
}
