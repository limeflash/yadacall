use rune::{
    Align, Anim, Beat, Curve, Easing, Edge, El, ElementShader, Key, LoopSpec, Sequence, ShaderSpec,
    Spring, Transition, col, el, row, text,
};
use yc_app::api::DictationPress;
use yc_app::dictation::request_access;

use crate::components::controls::tiny_button;
use crate::components::mascot::mascot;
use crate::format;
use crate::state::{Phase, State};
use crate::theme::{EASE_OUT_SOFT, Ui, enter, fonts, settle};

const VOICE: &str = include_str!("../../../assets/shaders/voice.wgsl");
const HEIGHT: f32 = 268.0;
const CAP: (f32, f32) = (116.0, 88.0);

static BLINK: [Beat; 5] = [
    Beat::new(0.0),
    Beat::new(2.88),
    Beat::new(2.97).scale(0.35).opacity(0.0),
    Beat::new(3.07),
    Beat::new(3.2),
];

/// Dots and sound waves on both sides of the key, reaching under the header.
pub fn waves(s: &State, ui: Ui) -> El {
    el().key("waves")
        .pin(Some(0.0), Some(-60.0), Some(0.0), None)
        .h(360.0)
        .inert()
        .a11y_hidden()
        .fill(ui.c.bg)
        .shader(
            ElementShader::new(ShaderSpec::new(VOICE))
                .hide_while_compiling()
                .live_vec4(&s.dictation.wave.live)
                .uniform_color(ui.c.accent)
                .uniform_color(ui.c.text),
        )
}

pub fn view(s: &State, ui: Ui) -> El {
    col()
        .key("stage")
        .w_full()
        .min_h(HEIGHT)
        .shrink_by(0.0)
        .items_center()
        .pt(4.0)
        .pb(16.0)
        .px(24.0)
        .child(key(s, ui))
        .child(
            col()
                .key("words")
                .w_full()
                .items_center()
                .gap(2.0)
                .pt(24.0)
                .children(words(s, ui)),
        )
}

fn key(s: &State, ui: Ui) -> El {
    let down = s.dictation.phase != Phase::Idle;
    let caps = Caps::of(&s.settings.dictation.key);
    let label = format!("{} {}", ui.tr("Клавиша", "Key"), caps.name);
    let cap = el()
        .key("cap")
        .role("button")
        .label(label)
        .checked(down)
        .focusable(true)
        .absolute(0.0, 72.0)
        .size(CAP.0, CAP.1)
        .radius(20.0)
        .clip_rounded(20.0)
        .gradient(ui.c.surface_2, ui.c.surface)
        .border(if down { 0.0 } else { 1.0 }, ui.c.border)
        .offset(0.0, if down { 6.0 } else { 0.0 })
        .offset_motion(Anim::new(Curve::tween(0.16, EASE_OUT_SOFT)))
        .on_press(|_: &mut State| {})
        .on_pressing_change(|s: &mut State, down, _| s.press_drawn_key(down))
        .on_key(|s: &mut State, event, _| {
            let ours = is_press(&event.key);
            if ours {
                s.press_drawn_key(true);
            }
            ours
        })
        .on_key_up(|s: &mut State, event, _| {
            let ours = is_press(&event.key);
            if ours {
                s.press_drawn_key(false);
            }
            ours
        });
    let cap = if down {
        cap.child(fill(ui)).child(eyes(s, ui))
    } else {
        cap.child(
            text(caps.glyph)
                .key("glyph")
                .pin(None, Some(19.0), Some(14.0), None)
                .font(fonts::sans(22.0, 600.0).lh(22.0)),
        )
        .child(
            text(caps.name)
                .key("name")
                .pin(Some(14.0), None, None, Some(10.0))
                .font(fonts::SMALL_STRONG),
        )
    };
    el().size(CAP.0, 160.0)
        .shrink_by(0.0)
        .child(
            el().key("base")
                .absolute(0.0, 79.0)
                .size(CAP.0, 89.0)
                .radius(20.0)
                .fill(ui.c.surface_2)
                .border(1.0, ui.c.border),
        )
        .child(cap)
        .children((!down).then(|| {
            el().key("rider")
                .absolute(14.0, 0.0)
                .size(88.0, 88.0)
                .inert()
                .transition(
                    Transition::opacity()
                        .combined(Transition::offset(0.0, 38.0))
                        .combined(Transition::scale(0.5)),
                )
                .transition_motion(Spring::new(0.4, 0.25), settle())
                .child(mascot(ui, 88.0))
        }))
}

/// The accent colour that pours over the key from above.
fn fill(ui: Ui) -> El {
    el().key("fill")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(ui.c.accent)
        .transition(Transition::reveal(Edge::Top))
        .transition_motion(
            Anim::new(Curve::tween(0.42, EASE_OUT_SOFT)),
            Anim::new(Curve::tween(0.3, EASE_OUT_SOFT)),
        )
}

fn eyes(s: &State, ui: Ui) -> El {
    let thinking = s.dictation.phase == Phase::Thinking;
    let eye = || {
        el().w(11.0)
            .h(if thinking { 14.0 } else { 24.0 })
            .radius(6.0)
            .fill(ui.c.on_accent)
            .looping(LoopSpec::sequence(Sequence::new(&BLINK).repeating()))
    };
    row()
        .key("eyes")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .gap(18.0)
        .center()
        .a11y_hidden()
        .transition(Transition::opacity().combined(Transition::offset(0.0, -22.0)))
        .transition_motion(
            Spring::new(0.42, 0.3),
            Anim::new(Curve::tween(0.1, Easing::EASE)),
        )
        .child(eye())
        .child(eye())
}

fn words(s: &State, ui: Ui) -> Vec<El> {
    let (transition, enter, exit) = enter();
    let hold = s.settings.dictation.press == DictationPress::Hold;
    let title = |words: &'static str| {
        text(words)
            .key("title")
            .font(fonts::sans(22.0, 650.0).lh(28.6).tracking(-0.77))
            .transition(transition)
            .transition_motion(enter, exit)
    };
    let hint = |words: &'static str| {
        text(words)
            .key(words)
            .font(fonts::sans(13.5, 400.0))
            .color(ui.c.muted)
            .align(Align::Center)
            .wrap()
    };
    match s.dictation.phase {
        Phase::Idle if s.dictation.locked => vec![
            title(ui.tr("Нужен доступ к вставке", "Pasting needs permission")),
            hint(ui.tr(
                "Включи YadaCall в «Универсальном доступе»",
                "Turn YadaCall on under Accessibility",
            )),
            hint(ui.tr(
                "Уже включён? Удали его из списка кнопкой «−» и добавь снова",
                "Already on? Remove it from the list with “−” and add it again",
            )),
            el().pt(8.0).child(tiny_button(
                ui,
                "allow",
                ui.tr("Открыть настройки", "Open the settings"),
                |_, _| request_access(),
            )),
        ],
        Phase::Idle => vec![
            title(if hold {
                ui.tr("Зажми и говори", "Hold and talk")
            } else {
                ui.tr("Нажми и говори", "Press and talk")
            }),
            hint(if s.dictation.tapped {
                ui.tr(
                    "Держи, пока говоришь. Ещё раз — и можно без рук",
                    "Hold it while you talk. Tap once more to go hands-free",
                )
            } else {
                ui.tr(
                    "Текст встанет под курсор в любой программе",
                    "The text lands under the cursor in any program",
                )
            }),
        ],
        Phase::Listening { hands_free } => vec![
            heard(s, ui),
            hint(if hands_free {
                ui.tr(
                    "Без рук · нажми клавишу, чтобы закончить",
                    "Hands-free · press the key to finish",
                )
            } else {
                ui.tr("Отпусти — и текст вставится", "Let go to insert the text")
            }),
        ],
        Phase::Thinking => vec![
            heard(s, ui),
            hint(ui.tr("Убираю повторы и «эээ»", "Dropping repeats and \"um\"")),
        ],
    }
}

/// The end of what has been said; a long text shows its last words.
fn heard(s: &State, ui: Ui) -> El {
    const MOST: usize = 96;
    let words = s.dictation.words.as_str();
    let shown = if words.is_empty() {
        ui.tr("Слушаю", "Listening").to_owned()
    } else if words.chars().count() <= MOST {
        words.to_owned()
    } else {
        let from = words.char_indices().rev().nth(MOST).map_or(0, |(at, _)| at);
        let tail = &words[from..];
        format!("… {}", tail.split_once(' ').map_or(tail, |(_, rest)| rest))
    };
    text(shown)
        .key("heard")
        .role("status")
        .max_w(560.0)
        .font(fonts::sans(17.0, 600.0).lh(23.8))
        .align(Align::Center)
        .max_lines(2)
}

fn is_press(key: &Key) -> bool {
    matches!(key, Key::Enter) || matches!(key, Key::Text(typed) if typed == " ")
}

/// What is written on the key: a sign and a name.
struct Caps {
    glyph: String,
    name: String,
}

impl Caps {
    fn of(keys: &str) -> Self {
        let mut caps = format::keycaps(keys);
        let last = caps.pop().unwrap_or_default();
        if !caps.is_empty() {
            let glyph = caps.join(if cfg!(target_os = "macos") { "" } else { " " });
            return Self {
                glyph,
                name: last.to_lowercase(),
            };
        }
        let name = match last.trim_matches(['←', '→', ' ']) {
            "⌥" => "option",
            "⌘" => "command",
            "⌃" => "control",
            "Fn" => {
                return Self {
                    glyph: "fn".into(),
                    name: "globe".into(),
                };
            }
            other => {
                return Self {
                    glyph: String::new(),
                    name: other.to_owned(),
                };
            }
        };
        Self {
            glyph: last,
            name: name.into(),
        }
    }
}
