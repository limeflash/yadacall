//! The little key with the mascot at the bottom of the screen, seen over any program while dictating.

use std::ops::Range;
use std::time::Duration;

use rune::text::{RichLayoutOptions, measure, measure_lines_with};
use rune::{
    Anim, AnimExt, App, Color, Curve, Cx, DisplayTarget, Easing, El, Icon, Live, LiveText,
    LoopSpec, OverlayHandle, OverlayOptions, OverlaySpec, ScreenEdge, Shadow, Span, TextStyle,
    Transition, col, el, icon, rich, row, text,
};
use yc_app::api::{Settings, ThemeChoice};

use crate::components::bars;
use crate::components::mascot::{mascot, mascot_asleep};
use crate::state::State;
use crate::theme::{EASE_OUT_SOFT, Ui, fonts, icons, settle};

const SIZE: (f32, f32) = (420.0, 140.0);
const FROM_EDGE: f32 = 20.0;
const LEAVE: Duration = Duration::from_millis(260);

const LINE: f32 = 22.0;
const WORDS: TextStyle = TextStyle::new(15.0, 500.0).lh(LINE);
const LABEL: TextStyle = fonts::sans(12.0, 600.0);
const FULL: f32 = 400.0;
const SMALL: f32 = 168.0;
const LOW: f32 = 26.0;
const BEFORE_WORDS: f32 = 43.0;
/// How much of the line above shows through when the text is longer than two lines.
const PEEK: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Listening {
        hands_free: bool,
    },
    /// The voice stopped, the words wait.
    Paused {
        hands_free: bool,
    },
    Thinking {
        hands_free: bool,
    },
    Inserted,
    Copied,
    /// Nothing is heard.
    Deaf,
}

/// The settings the key is painted with.
#[derive(Clone, Default)]
pub struct Look(Settings);

impl Look {
    pub fn of(settings: &Settings) -> Self {
        Self(Settings {
            theme: settings.theme,
            accent: settings.accent.clone(),
            ui_language: settings.ui_language,
            ..Settings::default()
        })
    }
}

pub struct Pill {
    pub settings: Look,
    pub shown: Option<Shown>,
    /// What has been said so far; empty when it is not to be shown.
    pub words: String,
    /// Where the word is that the model has just corrected.
    pub corrected: Option<Range<usize>>,
    pub wave: Live<[f32; 4]>,
    pub clock: LiveText,
}

impl Default for Pill {
    fn default() -> Self {
        Self {
            settings: Look::default(),
            shown: None,
            words: String::new(),
            corrected: None,
            wave: Live::new([0.0; 4]),
            clock: LiveText::new(String::new()),
        }
    }
}

/// Shows and hides the key from the window's state.
pub struct PillWindow(OverlayHandle<Pill>);

impl PillWindow {
    pub fn new(app: &mut App<State>) -> Self {
        let spec = OverlaySpec::new("YadaCall dictation", SIZE, view)
            .edge(ScreenEdge::Bottom)
            .margin(FROM_EDGE)
            .options(OverlayOptions {
                display: DisplayTarget::UnderPointer,
                ..OverlayOptions::default()
            })
            .scenes(SCENES);
        Self(app.overlay(spec, Pill::default()))
    }

    pub fn show(&self, pill: Pill) {
        self.0.update(move |shown, tx| {
            tx.animated();
            *shown = pill;
        });
        self.0.show();
    }

    pub fn say(&self, words: String) {
        self.0.update(move |pill, tx| {
            tx.animated();
            pill.corrected = corrected(&pill.words, &words);
            pill.words = words;
        });
    }

    pub fn hide(&self) {
        self.0.update(|pill, _| pill.shown = None);
        self.0.fade_out(LEAVE);
    }
}

type Scene = (&'static str, fn(&mut Pill));

const SCENES: &[Scene] = &[
    ("pill-listening", |p| {
        stage(p, Shown::Listening { hands_free: false })
    }),
    ("pill-hands-free", |p| {
        p.clock = LiveText::new("0:24");
        stage(p, Shown::Listening { hands_free: true });
    }),
    ("pill-first-words", |p| {
        p.words = "Привет!".into();
        stage(p, Shown::Listening { hands_free: false });
    }),
    ("pill-words", |p| {
        p.clock = LiveText::new("0:24");
        p.words = "Привет! Макеты настроек залил, посмотри, когда будет время".into();
        stage(p, Shown::Listening { hands_free: true });
    }),
    ("pill-words-long", |p| {
        p.words = LONG.into();
        p.corrected = corrected(&LONG.replace("календарём", "календарь"), LONG);
        stage(p, Shown::Listening { hands_free: false });
    }),
    ("pill-words-paused", |p| {
        p.clock = LiveText::new("0:31");
        p.words = "Привет! Макеты настроек залил".into();
        stage(p, Shown::Paused { hands_free: true });
    }),
    ("pill-words-thinking", |p| {
        p.words = LONG.into();
        stage(p, Shown::Thinking { hands_free: false });
    }),
    ("pill-thinking", |p| {
        stage(p, Shown::Thinking { hands_free: false })
    }),
    ("pill-inserted", |p| stage(p, Shown::Inserted)),
    ("pill-copied", |p| stage(p, Shown::Copied)),
    ("pill-deaf", |p| stage(p, Shown::Deaf)),
];

const LONG: &str = "Ещё поправил отступы в списке звонков и добавил тёмную тему для писем, \
                    а завтра с утра займусь календарём и пришлю всё одним сообщением";

fn stage(pill: &mut Pill, shown: Shown) {
    pill.settings.0.theme = ThemeChoice::System;
    pill.wave = Live::new([3.1, 1.0, 0.8, 0.0]);
    pill.shown = Some(shown);
}

fn view(pill: &Pill, cx: &mut Cx<Pill>) -> El {
    let ui = Ui::new(&pill.settings.0, cx.system_dark());
    cx.foreground(ui.c.text);
    col()
        .w_full()
        .h_full()
        .items_center()
        .justify_end()
        .pb(28.0)
        .a11y_hidden()
        .children(pill.shown.map(|shown| key(pill, shown, ui)))
}

fn key(pill: &Pill, shown: Shown, ui: Ui) -> El {
    let cat = if shown == Shown::Deaf {
        mascot_asleep(32.0)
    } else {
        mascot(ui, 32.0)
    };
    el().key("pill")
        .transition(Transition::opacity().combined(Transition::offset(0.0, 20.0)))
        .transition_motion(settle(), settle())
        .child(
            col()
                .items_center()
                .child(el().size(32.0, 26.0).shrink_by(0.0))
                .child(plate(pill, shown, ui)),
        )
        .child(
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .justify_center()
                .child(cat.drop_shadow(0.0, 0.0, 1.0, Color::srgba(0x00000073))),
        )
}

/// What the plate holds and how much room that takes.
struct Layout {
    width: f32,
    height: f32,
    /// The line the wave, the dots and the clock stand on.
    foot: f32,
    words: Option<Words>,
}

struct Words {
    room: f32,
    height: f32,
    lines: usize,
}

impl Layout {
    fn of(pill: &Pill, shown: Shown, ui: Ui) -> Self {
        let (hands_free, bare) = match shown {
            Shown::Listening { hands_free } | Shown::Paused { hands_free } => {
                (hands_free, if hands_free { 118.0 } else { 82.0 })
            }
            Shown::Thinking { hands_free } => (hands_free, 46.0),
            Shown::Inserted | Shown::Copied | Shown::Deaf => {
                let (glyph, label) = label(shown, ui);
                let glyph = if glyph.is_some() { 18.0 } else { 0.0 };
                let label = measure(label, &[], LABEL, None).0;
                return Self::bare((label + glyph + 26.0).ceil());
            }
        };
        if pill.words.is_empty() {
            return Self::bare(bare);
        }
        let beside = BEFORE_WORDS + if hands_free { 53.0 } else { 15.0 };
        let room = FULL - beside;
        let wide = measure(&pill.words, &[], WORDS, None).0 > SMALL - beside;
        let lines = if wide {
            let options = RichLayoutOptions::new().wrap_anywhere();
            measure_lines_with(&pill.words, WORDS, Some(room), options).len()
        } else {
            1
        };
        let peek = if lines > 2 { PEEK } else { 0.0 };
        let height = lines.min(2) as f32 * LINE + peek;
        Self {
            width: if wide { FULL } else { SMALL },
            height: height + 20.0,
            foot: 40.0,
            words: Some(Words {
                room,
                height,
                lines,
            }),
        }
    }

    fn bare(width: f32) -> Self {
        Self {
            width,
            height: LOW,
            foot: 24.0,
            words: None,
        }
    }
}

fn plate(pill: &Pill, shown: Shown, ui: Ui) -> El {
    let layout = Layout::of(pill, shown, ui);
    let shade = Shade::of(ui);
    let radius = if layout.words.is_some() { 14.0 } else { 9.0 };
    let foot = |key: &'static str| {
        row()
            .key(key)
            .center_y()
            .animated_height(layout.foot, resize())
    };
    let lead = |child: El| {
        foot("lead")
            .pin(Some(13.0), None, None, Some(1.0))
            .child(child)
    };
    let clock = |on: bool| {
        on.then(|| {
            foot("clock").pin(None, None, Some(13.0), Some(1.0)).child(
                text("")
                    .font(fonts::mono(11.5, 500.0))
                    .color(ui.c.muted)
                    .live_text_reflow(&pill.clock),
            )
        })
    };
    let still = matches!(shown, Shown::Paused { .. });
    let content = match shown {
        Shown::Listening { hands_free } | Shown::Paused { hands_free } => el()
            .children(clock(hands_free))
            .child(lead(wave(pill, ui, layout.words.is_some(), still))),
        Shown::Thinking { .. } => el().child(lead(dots(ui))),
        Shown::Inserted | Shown::Copied | Shown::Deaf => el().child(result(shown, ui)),
    };
    el().key("cap")
        .shrink_by(0.0)
        .animated_width(layout.width, settle())
        .animated_height(layout.height, resize())
        .radius(radius)
        .fill(shade.fill)
        .border(1.0, shade.line)
        .box_shadow(shadow(10.0, 28.0, -8.0, Color::srgba(0x00000080)))
        .box_shadow(shadow(3.0, 0.0, 0.0, shade.line))
        .box_shadow(shadow(3.0, 0.0, -1.0, shade.edge))
        .child(
            content
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .clip_rounded(radius)
                .children(
                    layout
                        .words
                        .map(|words| said(pill, shown, &words, shade, ui)),
                ),
        )
}

/// The last two lines; earlier ones roll up out of sight.
fn said(pill: &Pill, shown: Shown, words: &Words, shade: Shade, ui: Ui) -> El {
    let said = pill.words.as_str();
    let mut spans = Vec::new();
    if matches!(shown, Shown::Listening { .. }) {
        spans.push(Span::new(fresh(said), said.len()).color(shade.soft));
        if let Some(word) = pill.corrected.clone() {
            spans.push(Span::new(word.start, word.end).color(ui.c.accent_text));
        }
    }
    let thinking = matches!(shown, Shown::Thinking { .. });
    let fade = if words.lines > 2 { 12.0 } else { 0.0 };
    el().key("said")
        .pin(Some(BEFORE_WORDS), None, None, Some(10.0))
        .w(words.room)
        .animated_height(words.height, resize())
        .clip_fade_linear(0.0, fade, 0.0, 0.0)
        .transition(Transition::opacity())
        .transition_motion(
            Anim::new(Curve::tween(0.22, Easing::LINEAR)).delay(0.16),
            Anim::INSTANT,
        )
        .opacity(if thinking { 0.55 } else { 1.0 })
        .opacity_motion(Anim::new(Curve::tween(0.25, Easing::LINEAR)))
        .child(
            rich(said.to_owned(), spans)
                .key("roll")
                .absolute(0.0, 0.0)
                .w(words.room)
                .font(WORDS)
                .color(ui.c.text)
                .wrap_greedy()
                .wrap_anywhere()
                .reveal(0.24)
                .offset(0.0, words.height - words.lines as f32 * LINE)
                .offset_motion(Anim::new(Curve::tween(0.3, EASE_OUT_SOFT))),
        )
}

/// Where the last two words begin; the model may still change them.
fn fresh(words: &str) -> usize {
    words.rmatch_indices(' ').nth(1).map_or(0, |(at, _)| at + 1)
}

/// The first settled word that differs from what stood in its place before.
fn corrected(before: &str, now: &str) -> Option<Range<usize>> {
    let settled = &now[..fresh(now)];
    settled
        .split(' ')
        .zip(before.split(' '))
        .find(|(now, before)| now != before)
        .map(|(word, _)| {
            let start = word.as_ptr() as usize - now.as_ptr() as usize;
            start..start + word.len()
        })
        .filter(|word| !word.is_empty())
}

#[derive(Clone, Copy)]
struct Shade {
    fill: Color,
    line: Color,
    edge: Color,
    soft: Color,
}

impl Shade {
    fn of(ui: Ui) -> Self {
        let [fill, line, edge, soft] = if ui.c.dark {
            [0x1d1d22, 0x3a3a42, 0x141417, 0xa3a3ac]
        } else {
            [0xffffff, 0xcfcfca, 0xefefec, 0x6b6b73]
        }
        .map(Color::srgb);
        Self {
            fill,
            line,
            edge,
            soft,
        }
    }
}

fn shadow(y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        y,
        blur,
        spread,
        color,
        ..Shadow::default()
    }
}

fn resize() -> Anim {
    Anim::new(Curve::tween(0.26, EASE_OUT_SOFT))
}

fn label(shown: Shown, ui: Ui) -> (Option<&'static Icon>, &'static str) {
    match shown {
        Shown::Inserted => (Some(&icons::CHECK), ui.tr("Вставлено", "Inserted")),
        Shown::Copied => (Some(&icons::COPY), ui.tr("В буфере", "Copied")),
        _ => (None, ui.tr("Не слышу", "Can’t hear you")),
    }
}

fn result(shown: Shown, ui: Ui) -> El {
    let (glyph, label) = label(shown, ui);
    row()
        .key(label)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .gap(6.0)
        .center()
        .children(glyph.map(|glyph| icon(glyph, 12.0)))
        .child(text(label).font(LABEL))
}

fn dots(ui: Ui) -> El {
    row().gap(4.0).center_y().children((0..3).map(|i| {
        el().size(4.0, 4.0)
            .radius(2.0)
            .fill(ui.c.accent_text)
            .looping(LoopSpec::opacity(0.9, 1.0, 0.3, i as f32 * 0.15))
    }))
}

/// Fourteen bars, or the first five when words need the room.
fn wave(pill: &Pill, ui: Ui, short: bool, still: bool) -> El {
    let look = if still {
        bars::Look::Still(ui.c.muted)
    } else {
        bars::Look::Lively(ui.c.accent_text)
    };
    el().key("wave")
        .h(14.0)
        .animated_width(if short { 18.0 } else { 54.0 }, settle())
        .clip_rounded(0.0)
        .child(bars::bars(&pill.wave, 14, (54.0, 14.0), look).absolute(0.0, 0.0))
}
