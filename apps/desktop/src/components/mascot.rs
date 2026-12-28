use std::sync::OnceLock;

use rune::{
    Beat, Color, El, ElementShader, Image, ImageCache, LoopSpec, Sequence, ShaderSpec, Waker, el,
};

use crate::theme::Ui;

const ARTWORK: &[u8] = include_bytes!("../../assets/mascot/cat.webp");
/// Rune's colour filters leave pictures alone, so the picture has a shader for the same.
const TINT: &str = include_str!("../../assets/shaders/tint.wgsl");
const ASLEEP: f32 = 0.75;
const EYE: u32 = 0x7dffb8;
const LEFT_EYE: [f32; 4] = [0.4515, 0.5931, 0.0740, 0.1512];
const RIGHT_EYE: [f32; 4] = [0.6609, 0.5776, 0.0647, 0.1481];

static CAT: OnceLock<Image> = OnceLock::new();

static BLINK: [Beat; 5] = [
    Beat::new(0.0),
    Beat::new(4.32),
    Beat::new(4.46).scale(0.35).opacity(0.0),
    Beat::new(4.6),
    Beat::new(4.8),
];

/// Decodes the artwork; views draw nothing in its place until this has run.
pub fn load(waker: Waker) {
    CAT.get_or_init(|| ImageCache::new(waker).load(ARTWORK));
}

/// The cat, tinted from its original mint to the accent colour.
pub fn mascot(ui: Ui, size: f32) -> El {
    cat(size, ui.c.accent_turn, false)
}

/// The cat when nothing is heard: grey.
pub fn mascot_asleep(size: f32) -> El {
    cat(size, 0.0, true)
}

fn cat(size: f32, turn: f32, asleep: bool) -> El {
    let frame = el().size(size, size).shrink_by(0.0).a11y_hidden();
    let Some(cat) = CAT.get() else {
        return frame;
    };
    let eye = |[x, y, w, h]: [f32; 4]| {
        el().absolute(x * size, y * size)
            .size(w * size, h * size)
            .radius(w * size / 2.0)
            .fill(Color::srgb(EYE))
            .looping(LoopSpec::sequence(Sequence::new(&BLINK).repeating()))
    };
    let picture = el()
        .absolute(0.0, 0.0)
        .size(size, size)
        .pixels(cat.pixels());
    let (picture, eyes) = if asleep {
        (
            tinted(picture, [0.0, ASLEEP, 1.0, 0.0]),
            el().grayscale(1.0).brightness(ASLEEP),
        )
    } else if turn == 0.0 {
        (picture, el())
    } else {
        (
            tinted(picture, [turn, 1.0, 0.0, 0.0]),
            el().hue_rotate(turn),
        )
    };
    frame.child(picture).child(
        eyes.absolute(0.0, 0.0)
            .size(size, size)
            .child(eye(LEFT_EYE))
            .child(eye(RIGHT_EYE)),
    )
}

fn tinted(picture: El, tint: [f32; 4]) -> El {
    picture.shader(ElementShader::new(ShaderSpec::new(TINT)).uniform_vec4(tint))
}
