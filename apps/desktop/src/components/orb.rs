use rune::{
    Beat, El, ElementShader, LoopSpec, Sequence, ShaderSpec, Spring, Transition, el, row, text,
};

use super::mascot::mascot;
use crate::state::{Meters, State};
use crate::theme::{Ui, fonts, settle};

const RING: &str = include_str!("../../assets/shaders/ring.wgsl");
const DOTS: &str = include_str!("../../assets/shaders/dots.wgsl");
const DOTS_HEIGHT: f32 = 520.0;

static BLINK: [Beat; 5] = [
    Beat::new(0.0),
    Beat::new(4.32),
    Beat::new(4.46).scale(0.35).opacity(0.0),
    Beat::new(4.6),
    Beat::new(4.8),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Orb {
    Waiting,
    Listening,
    Paused,
    Reading,
}

/// Dots that light up as sound spreads from the orb.
pub fn sound_field(ui: Ui, meters: &Meters) -> El {
    let mut shader = ElementShader::new(ShaderSpec::new(DOTS)).hide_while_compiling();
    for pair in &meters.ripples {
        shader = shader.live_vec4(pair);
    }
    el().key("sound-field")
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(DOTS_HEIGHT)
        .a11y_hidden()
        .fill(ui.c.bg)
        .shader(
            shader
                .uniform_color(ui.c.accent)
                .uniform_color(ui.c.them)
                .uniform_color(ui.c.text),
        )
        .transition(Transition::opacity())
}

/// The record button: a key the mascot sits on, which it dives into when recording starts.
pub fn orb(
    ui: Ui,
    state: Orb,
    meters: &Meters,
    label: &'static str,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let waiting = state == Orb::Waiting;
    let button = el()
        .key("orb")
        .role("button")
        .label(label)
        .focusable(true)
        .on_press(press);
    let button = if waiting {
        button
            .absolute(72.0, 78.0)
            .size(116.0, 88.0)
            .radius(20.0)
            .gradient(ui.c.surface_2, ui.c.surface)
            .border(1.0, ui.c.border)
            .press_scale(0.98)
            .child(
                el().key("dot")
                    .pin(None, Some(25.0), Some(17.0), None)
                    .size(14.0, 14.0)
                    .radius(7.0)
                    .fill(ui.c.danger),
            )
            .child(
                text(ui.tr("запись", "record"))
                    .key("caption")
                    .pin(Some(15.0), None, None, Some(12.0))
                    .font(fonts::SMALL_STRONG),
            )
    } else {
        button
            .absolute(78.0, 80.0)
            .size(104.0, 104.0)
            .radius(52.0)
            .gradient(ui.c.accent, ui.c.accent)
            .child(eyes(ui, state, meters))
    };
    el().key("stage")
        .size(260.0, if waiting { 196.0 } else { 226.0 })
        .children(waiting.then(|| {
            el().key("key-base")
                .absolute(72.0, 85.0)
                .size(116.0, 89.0)
                .radius(20.0)
                .fill(ui.c.surface_2)
                .border(1.0, ui.c.border)
        }))
        .children(matches!(state, Orb::Listening | Orb::Paused).then(|| ring(ui, meters)))
        .child(button)
        .children(waiting.then(|| {
            el().key("rider")
                .absolute(86.0, 6.0)
                .size(88.0, 88.0)
                .inert()
                .transition(
                    Transition::opacity()
                        .combined(Transition::offset(0.0, 38.0))
                        .combined(Transition::scale(0.5)),
                )
                .transition_motion(settle(), settle())
                .child(mascot(ui, 88.0))
        }))
}

fn ring(ui: Ui, meters: &Meters) -> El {
    let shader = ElementShader::new(ShaderSpec::new(RING))
        .hide_while_compiling()
        .live_vec4(&meters.ring)
        .uniform_color(ui.c.accent)
        .uniform_color(ui.c.them);
    el().key("ring")
        .absolute(0.0, -4.0)
        .size(260.0, 264.0)
        .a11y_hidden()
        .fill(ui.c.bg)
        .shader(shader)
        .transition(Transition::opacity())
}

fn eyes(ui: Ui, state: Orb, meters: &Meters) -> El {
    let height = match state {
        Orb::Paused => 3.0,
        Orb::Reading => 18.0,
        _ => 26.0,
    };
    let eye = || {
        let eye = el().w(12.0).h(height).radius(6.0).fill(ui.c.on_accent);
        if state == Orb::Listening {
            eye.looping(LoopSpec::sequence(Sequence::new(&BLINK).repeating()))
        } else {
            eye
        }
    };
    let eyes = row()
        .key("eyes")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .gap(18.0)
        .center()
        .a11y_hidden()
        .child(eye())
        .child(eye());
    match state {
        Orb::Reading => eyes.looping(LoopSpec::slide(1.35, [-0.135, 0.05], [0.135, 0.05])),
        _ => eyes.live_offset(meters.gaze.smooth(Spring::new(0.35, 0.0))),
    }
}
