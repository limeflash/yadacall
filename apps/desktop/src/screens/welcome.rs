use rune::{Align, Cx, El, GridTrack, Icon, Spring, col, el, icon, row, spacer, text};
use yc_app::api::{
    PermissionKind, PermissionState, Permissions, SettingsPatch, ThemeChoice, UiLanguage,
};

use crate::components::form::{Tone, group, pill, spinner};
use crate::components::mascot::mascot;
use crate::components::shell::HEADER_HEIGHT;
use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const WIDTH: f32 = 440.0;

pub fn view(s: &State, ui: Ui, cx: &Cx<State>) -> El {
    let page = col()
        .w_full()
        .max_w(WIDTH)
        .gap(18.0)
        .child(greeting(ui))
        .child(choice(s, ui))
        .children(cfg!(target_os = "macos").then(|| permissions(s, ui)))
        .child(finish(s, ui));
    col()
        .w_full()
        .h_full()
        .fill(ui.c.bg)
        .child(bar(ui, cx))
        .child(
            col()
                .key("welcome")
                .grow(1.0)
                .min_h(0.0)
                .scroll(Default::default())
                .child(
                    col()
                        .w_full()
                        .min_h_frac(1.0)
                        .center()
                        .px(20.0)
                        .pb(24.0)
                        .child(page),
                ),
        )
}

fn bar(ui: Ui, cx: &Cx<State>) -> El {
    let trailing = cx.chrome_insets().trailing;
    row()
        .key("bar")
        .w_full()
        .h(HEADER_HEIGHT)
        .shrink_by(0.0)
        .px(18.0)
        .gap(10.0)
        .center_y()
        .window_drag()
        .child(spacer())
        .child(languages(ui))
        .child(theme_switch(ui))
        .children((trailing > 0.0).then(|| el().w(trailing).shrink_by(0.0)))
}

fn languages(ui: Ui) -> El {
    let option = |lang: UiLanguage, name: &'static str| {
        let current = ui.lang == lang;
        el().key(name)
            .role("radio")
            .label(name)
            .checked(current)
            .focusable(true)
            .h(22.0)
            .px(8.0)
            .center()
            .radius(11.0)
            .fill(if current {
                ui.c.accent
            } else {
                ui.c.accent.alpha(0.0)
            })
            .on_press(move |s: &mut State| {
                s.change(SettingsPatch {
                    ui_language: Some(lang),
                    ..Default::default()
                });
            })
            .child(text(name).font(fonts::mono(11.0, 600.0)).color(if current {
                ui.c.on_accent
            } else {
                ui.c.muted
            }))
    };
    row()
        .key("languages")
        .role("radiogroup")
        .label(ui.tr("Язык", "Language"))
        .h(28.0)
        .px(3.0)
        .gap(2.0)
        .center_y()
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .child(option(UiLanguage::Ru, "RU"))
        .child(option(UiLanguage::En, "EN"))
}

fn theme_switch(ui: Ui) -> El {
    let dark = ui.c.dark;
    let glyph = if dark { &icons::MOON } else { &icons::SUN };
    el().key("theme")
        .role("switch")
        .label(ui.tr("Тёмная тема", "Dark theme"))
        .checked(dark)
        .focusable(true)
        .size(50.0, 28.0)
        .radius(14.0)
        .fill(ui.c.surface)
        .border(1.0, ui.c.border)
        .on_press(move |s: &mut State| {
            let theme = Some(if dark {
                ThemeChoice::Light
            } else {
                ThemeChoice::Dark
            });
            s.change(SettingsPatch {
                theme,
                ..Default::default()
            });
        })
        .child(
            el().key("thumb")
                .pin(Some(3.0), Some(3.0), None, None)
                .size(22.0, 22.0)
                .center()
                .radius(11.0)
                .fill(ui.c.accent)
                .offset(if dark { 22.0 } else { 0.0 }, 0.0)
                .offset_motion(Spring::new(0.3, 0.8))
                .child(icon(glyph, 12.0).color(ui.c.on_accent)),
        )
}

fn greeting(ui: Ui) -> El {
    col()
        .w_full()
        .items_center()
        .gap(14.0)
        .child(mascot(ui, 76.0))
        .child(
            col()
                .items_center()
                .gap(6.0)
                .child(
                    text(ui.tr("Что будешь делать?", "What are you here for?"))
                        .role("heading")
                        .font(fonts::sans(24.0, 650.0).lh(28.8).tracking(-0.84)),
                )
                .child(
                    text(ui.tr(
                        "Лишнее не покажу. Поменять можно в настройках.",
                        "I'll hide the rest. You can change it in the settings.",
                    ))
                    .font(fonts::BODY)
                    .color(ui.c.muted)
                    .align(Align::Center)
                    .wrap(),
                ),
        )
}

fn choice(s: &State, ui: Ui) -> El {
    let dictation = card(
        ui,
        "dictation",
        &icons::MIC,
        ui.tr("Диктовать", "Dictate"),
        ui.tr(
            "Голос вместо клавиатуры в любом приложении",
            "Your voice instead of the keyboard, in any app",
        ),
        s.welcome.dictation,
        State::welcome_dictation,
    );
    let calls = card(
        ui,
        "calls",
        &icons::PHONE,
        ui.tr("Записывать звонки", "Record calls"),
        ui.tr(
            "Расшифровка, итоги и задачи после созвона",
            "Transcript, summary and tasks after the call",
        ),
        s.welcome.calls,
        State::welcome_calls,
    );
    el().w_full()
        .grid_columns(&[GridTrack::fr(1.0), GridTrack::fr(1.0)])
        .gap(10.0)
        .child(dictation)
        .child(calls)
}

fn card(
    ui: Ui,
    key: &'static str,
    glyph: &'static Icon,
    name: &'static str,
    note: &'static str,
    on: bool,
    press: fn(&mut State),
) -> El {
    let ring = el()
        .size(20.0, 20.0)
        .center()
        .radius(10.0)
        .fill(if on {
            ui.c.accent
        } else {
            ui.c.accent.alpha(0.0)
        })
        .border(1.5, if on { ui.c.accent } else { ui.c.faint })
        .children(on.then(|| icon(&icons::CHECK, 11.0).color(ui.c.on_accent)));
    col()
        .key(key)
        .role("checkbox")
        .label(name)
        .checked(on)
        .focusable(true)
        .padding(15.5)
        .gap(3.0)
        .radius(16.0)
        .fill(if on { ui.c.accent_soft } else { ui.c.surface })
        .border(1.5, if on { ui.c.accent_line } else { ui.c.border })
        .press_scale(0.985)
        .on_press(press)
        .child(
            row()
                .w_full()
                .pb(5.0)
                .center_y()
                .child(icon(glyph, 20.0).color(if on { ui.c.accent_text } else { ui.c.muted }))
                .child(spacer())
                .child(ring),
        )
        .child(text(name).font(fonts::sans(15.0, 600.0)))
        .child(
            text(note)
                .font(fonts::sans(12.5, 400.0).lh(17.5))
                .color(ui.c.muted)
                .wrap(),
        )
}

fn permissions(s: &State, ui: Ui) -> El {
    let granted = |pick: fn(&Permissions) -> PermissionState| {
        s.welcome
            .permissions
            .as_ref()
            .is_some_and(|given| pick(given) == PermissionState::Granted)
    };
    let ask = |kind: PermissionKind| {
        if s.welcome.asking == Some(kind) {
            return el().w(98.0).center().child(spinner(14.0, ui.c.muted));
        }
        allow(ui, move |s, _| s.allow(kind))
    };
    let mut rows = vec![permission(
        ui,
        "microphone",
        &icons::MIC,
        ui.tr("Микрофон", "Microphone"),
        None,
        if granted(|given| given.microphone) {
            allowed(ui)
        } else {
            ask(PermissionKind::Microphone)
        },
    )];
    if s.welcome.dictation {
        rows.push(permission(
            ui,
            "pasting",
            &icons::TEXT,
            ui.tr("Вставка текста", "Inserting text"),
            Some(ui.tr(
                "Разрешение «Универсальный доступ»",
                "The Accessibility permission",
            )),
            if s.welcome.can_paste {
                allowed(ui)
            } else {
                allow(ui, |_, _| yc_app::dictation::request_access())
            },
        ));
    }
    if s.welcome.calls {
        rows.push(permission(
            ui,
            "system-audio",
            &icons::MONITOR,
            ui.tr("Звук собеседников", "The other side's sound"),
            Some(ui.tr(
                "Разрешение «Запись системного звука»",
                "The System Audio Recording permission",
            )),
            if granted(|given| given.system_audio) {
                allowed(ui)
            } else {
                ask(PermissionKind::SystemAudio)
            },
        ));
    }
    group(ui, "permissions", rows)
}

fn permission(
    ui: Ui,
    key: &'static str,
    glyph: &'static Icon,
    name: &'static str,
    note: Option<&'static str>,
    control: El,
) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(52.0)
        .px(17.0)
        .py(11.0)
        .gap(12.0)
        .center_y()
        .child(
            el().size(30.0, 30.0)
                .shrink_by(0.0)
                .center()
                .radius(9.0)
                .fill(ui.c.surface_2)
                .child(icon(glyph, 15.0).color(ui.c.muted)),
        )
        .child(
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .gap(1.0)
                .child(text(name).font(fonts::BODY_STRONG))
                .children(note.map(|note| text(note).font(fonts::CAPTION).color(ui.c.muted))),
        )
        .child(control)
}

fn allow(ui: Ui, action: impl Fn(&mut State, &mut rune::Tx) + 'static) -> El {
    pill(
        ui,
        "allow",
        Tone::Plain,
        None,
        ui.tr("Разрешить", "Allow"),
        action,
    )
}

fn allowed(ui: Ui) -> El {
    row()
        .key("allowed")
        .h(22.0)
        .pl(5.0)
        .pr(9.0)
        .gap(6.0)
        .center_y()
        .shrink_by(0.0)
        .radius(11.0)
        .fill(ui.c.accent_soft)
        .border(1.0, ui.c.accent_line)
        .child(
            el().size(14.0, 14.0)
                .center()
                .radius(7.0)
                .fill(ui.c.accent)
                .child(icon(&icons::CHECK, 9.0).color(ui.c.on_accent)),
        )
        .child(
            text(ui.tr("Разрешено", "Allowed"))
                .font(fonts::sans(11.0, 600.0))
                .color(ui.c.accent_text),
        )
}

fn finish(s: &State, ui: Ui) -> El {
    let note = if s.welcome.calls {
        ui.tr(
            "Расшифровка уже внутри. Модель для итогов предложу после первого звонка",
            "Transcription is already inside. I'll suggest a model for summaries after the first call",
        )
    } else {
        ui.tr(
            "Расшифровка уже внутри, качать ничего не нужно",
            "Speech recognition is already inside, nothing to download",
        )
    };
    col()
        .w_full()
        .gap(10.0)
        .child(
            el().key("done")
                .role("button")
                .label(ui.tr("Готово", "Done"))
                .focusable(true)
                .w_full()
                .h(44.0)
                .center()
                .radius(14.0)
                .fill(ui.c.accent)
                .hover_motion(quick(), quick())
                .press_scale(0.985)
                .on_press(State::finish_welcome)
                .child(
                    text(ui.tr("Готово", "Done"))
                        .font(fonts::sans(14.0, 650.0))
                        .color(ui.c.on_accent),
                ),
        )
        .child(
            text(note)
                .font(fonts::sans(12.0, 400.0))
                .color(ui.c.muted)
                .wrap(),
        )
}
