//! The little key with the mascot at the bottom of the screen, seen over any program while dictating.

use std::time::Duration;

use rune::{
    App, Cx, DisplayTarget, El, Live, LiveText, LoopSpec, OverlayHandle, OverlayOptions,
    OverlaySpec, ScreenEdge, Transition, col, el, icon, row, text,
};
use yc_app::api::Settings;

use crate::components::bars::bars;
use crate::components::mascot::{mascot, mascot_asleep};
use crate::state::State;
use crate::theme::{Ui, fonts, icons, settle};

const SIZE: (f32, f32) = (200.0, 104.0);
const FROM_EDGE: f32 = 20.0;
const LEAVE: Duration = Duration::from_millis(260);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Listening {
        hands_free: bool,
    },
    Thinking,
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
    pub wave: Live<[f32; 4]>,
    pub clock: LiveText,
}

impl Default for Pill {
    fn default() -> Self {
        Self {
            settings: Look::default(),
            shown: None,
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
        self.0.update(move |shown, _| *shown = pill);
        self.0.show();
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
    ("pill-thinking", |p| stage(p, Shown::Thinking)),
    ("pill-inserted", |p| stage(p, Shown::Inserted)),
    ("pill-copied", |p| stage(p, Shown::Copied)),
    ("pill-deaf", |p| stage(p, Shown::Deaf)),
];

fn stage(pill: &mut Pill, shown: Shown) {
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
        .pb(24.0)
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
        .transition(Transition::opacity().combined(Transition::offset(0.0, 24.0)))
        .transition_motion(settle(), settle())
        .child(
            col()
                .items_center()
                .child(el().size(32.0, 26.0).shrink_by(0.0))
                .child(cap(ui).child(label(pill, shown, ui))),
        )
        .child(
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .justify_center()
                .child(cat),
        )
}

fn cap(ui: Ui) -> El {
    row()
        .key("cap")
        .h(26.0)
        .min_w(80.0)
        .px(11.0)
        .gap(6.0)
        .center()
        .radius(9.0)
        .fill(ui.c.surface_2)
        .border(1.0, ui.c.border)
        .shadow(12.0, 8.0, rune::Color::srgba(0x00000040))
        .shadow(3.0, 0.0, ui.c.border)
        .shadow(2.0, 0.0, ui.c.surface)
}

fn label(pill: &Pill, shown: Shown, ui: Ui) -> El {
    let words = |words: &'static str| text(words).font(fonts::sans(12.0, 600.0));
    let parts = row().gap(6.0).center_y();
    match shown {
        Shown::Listening { hands_free: false } => wave(pill, ui, 14),
        Shown::Listening { hands_free: true } => parts
            .child(
                text("")
                    .font(fonts::mono(11.5, 500.0))
                    .live_text_reflow(&pill.clock),
            )
            .child(wave(pill, ui, 6)),
        Shown::Thinking => row().gap(4.0).center_y().children((0..3).map(|i| {
            el().size(4.0, 4.0)
                .radius(2.0)
                .fill(ui.c.accent)
                .looping(LoopSpec::opacity(0.9, 1.0, 0.3, i as f32 * 0.15))
        })),
        Shown::Inserted => parts
            .child(icon(&icons::CHECK, 12.0).color(ui.c.accent_text))
            .child(words(ui.tr("Вставлено", "Inserted"))),
        Shown::Copied => parts
            .child(icon(&icons::COPY, 12.0))
            .child(words(ui.tr("В буфере", "On the clipboard"))),
        Shown::Deaf => words(ui.tr("Не слышу", "Can't hear you")),
    }
}

fn wave(pill: &Pill, ui: Ui, count: u8) -> El {
    bars(ui, &pill.wave, count, (f32::from(count) * 4.0 - 2.0, 14.0))
}
