//! The recording's controls over other windows, on show while the main one is not in front.

use rune::{
    Align, App, Cx, DisplayTarget, El, Icon, KeyPolicy, OverlayPlacement, ScreenEdge,
    SharedWindowSpec, WindowHandle, WindowOptions, WindowPlacement, col, displays, el, icon, row,
    text,
};

use crate::components::bars::{Look, bars};
use crate::components::mascot::mascot;
use crate::components::shell::recording_dot;
use crate::state::State;
use crate::theme::{Ui, fonts, icons, quick};

const SIZE: (f32, f32) = (258.0, 78.0);
/// Room for the shadow around the key.
const ROOM: f32 = 8.0;
const STICKS_FROM: f64 = 28.0;
const FROM_EDGE: f64 = 12.0 - ROOM as f64;

pub struct MiniWindow(WindowHandle);

impl MiniWindow {
    pub fn new(app: &mut App<State>) -> Self {
        let options = WindowOptions::default()
            .visible(false)
            .borderless(true)
            .transparent(true)
            .resizable(false)
            .always_on_top(true)
            .min_size((0.0, 0.0))
            .macos(|m| {
                m.nonactivating_panel(true)
                    .key_policy(KeyPolicy::None)
                    .shadow(false)
            })
            .windows(|w| w.no_activate(true).tool_window(true).skip_taskbar(true))
            .linux(|l| l.skip_taskbar(true));
        let spec = SharedWindowSpec::new("mini-player", "YadaCall", SIZE, view)
            .options(options)
            .keep_running()
            .on_placement(|s, placement, _| {
                s.mini_moved(&placement);
                false
            });
        Self(app.shared_window(spec))
    }

    /// Shows it where the user left it, or in the corner when that place is gone.
    pub fn show(&self, place: Option<(f64, f64)>) {
        match place.filter(is_on_screen) {
            Some(place) => self.0.set_logical_position(place),
            None => self.0.place(
                DisplayTarget::UnderPointer,
                OverlayPlacement::Edge {
                    edge: ScreenEdge::Top,
                    margin: 40.0,
                    align: Align::End,
                    inset: FROM_EDGE as f32,
                },
            ),
        }
        self.0.show();
    }

    pub fn hide(&self) {
        self.0.hide();
    }

    pub fn move_to(&self, place: (f64, f64)) {
        self.0.set_logical_position(place);
    }
}

fn is_on_screen(&(x, y): &(f64, f64)) -> bool {
    displays().iter().any(|display| {
        let (left, top) = display.position;
        let inside = |at: f64, from: i32, long: u32| {
            let from = f64::from(from) / display.scale;
            at >= from - 1.0 && at < from + f64::from(long) / display.scale - 40.0
        };
        inside(x, left, display.size.0) && inside(y, top, display.size.1)
    })
}

/// Where the player ends up after a drag: near an edge of the screen it sticks to it.
pub fn stuck(placement: &WindowPlacement) -> (f64, f64) {
    let (x, y) = placement.logical_position();
    let Some(((left, top), (width, height))) = placement.logical_work_area() else {
        return (x, y);
    };
    let stick = |at: f64, from: f64, long: f32, own: f32| {
        let (near, far) = (from + FROM_EDGE, from + f64::from(long - own) - FROM_EDGE);
        if at - near < STICKS_FROM {
            near
        } else if far - at < STICKS_FROM {
            far
        } else {
            at
        }
    };
    (stick(x, left, width, SIZE.0), stick(y, top, height, SIZE.1))
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let ui = s.ui(cx);
    cx.foreground(ui.c.text);
    col()
        .w_full()
        .h_full()
        .items_center()
        .px(ROOM)
        .child(el().size(32.0, 26.0).shrink_by(0.0))
        .child(controls(s, ui))
        .child(
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .justify_center()
                .inert()
                .child(mascot(ui, 32.0)),
        )
}

fn controls(s: &State, ui: Ui) -> El {
    let paused = s.recorder.is_paused();
    let dot = if paused {
        el().size(7.0, 7.0).radius(3.5).fill(ui.c.muted)
    } else {
        recording_dot(7.0, ui.c.danger)
    };
    let (pause, glyph) = if paused {
        (ui.tr("Продолжить", "Resume"), &icons::PLAY)
    } else {
        (ui.tr("Пауза", "Pause"), &icons::PAUSE)
    };
    let stop = ui.tr("Завершить запись", "Finish the recording");
    row()
        .key("controls")
        .w_full()
        .h(36.0)
        .pl(13.0)
        .pr(5.0)
        .gap(6.0)
        .center_y()
        .radius(11.0)
        .fill(ui.c.surface_2)
        .border(1.0, ui.c.border)
        .shadow(3.0, 0.0, ui.c.border)
        .shadow(2.0, 0.0, ui.c.surface)
        .window_drag_only()
        .child(dot)
        .child(
            text("")
                .grow(1.0)
                .font(fonts::mono(13.0, 600.0))
                .live_text_reflow(&s.recorder.clock.text),
        )
        .child(bars(
            &s.meters.wave,
            14,
            (54.0, 18.0),
            Look::Lively(ui.c.accent),
        ))
        .child(button(ui, "pause", pause, glyph).on_press(|s: &mut State| s.toggle_pause()))
        .child(
            button(
                ui,
                "bookmark",
                ui.tr("Поставить закладку", "Add a bookmark"),
                &icons::BOOKMARK,
            )
            .on_press(|s: &mut State| s.add_bookmark()),
        )
        .child(
            el().key("stop")
                .role("button")
                .label(stop)
                .size(26.0, 26.0)
                .shrink_by(0.0)
                .center()
                .radius(7.0)
                .fill(ui.c.accent)
                .press_scale(0.94)
                .on_press(|s: &mut State| s.stop_recording())
                .child(icon(&icons::STOP, 11.0).color(ui.c.on_accent)),
        )
}

fn button(ui: Ui, key: &'static str, label: &'static str, glyph: &'static Icon) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .size(28.0, 28.0)
        .shrink_by(0.0)
        .center()
        .radius(9.0)
        .fill(ui.c.border.alpha(0.0))
        .hover_fill(ui.c.border)
        .hover_motion(quick(), quick())
        .press_scale(0.94)
        .child(icon(glyph, 14.0).color(ui.c.muted))
}
