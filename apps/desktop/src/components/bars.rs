use rune::{Color, El, ElementShader, Live, ShaderSpec, el};

const BARS: &str = include_str!("../../assets/shaders/bars.wgsl");
const GAP: f32 = 2.0;

#[derive(Clone, Copy)]
pub enum Look {
    Lively(Color),
    /// Low bars that do not move.
    Still(Color),
}

/// A row of sound bars. `sound` holds the phase in seconds, how much it listens and the loudness.
pub fn bars(sound: &Live<[f32; 4]>, count: u8, size: (f32, f32), look: Look) -> El {
    let (color, still) = match look {
        Look::Lively(color) => (color, 0.0),
        Look::Still(color) => (color, 1.0),
    };
    el().size(size.0, size.1).fill(color).shader(
        ElementShader::new(ShaderSpec::new(BARS))
            .hide_while_compiling()
            .live_vec4(sound)
            .uniform_color(color)
            .uniform_vec4([f32::from(count), GAP, still, 0.0]),
    )
}
