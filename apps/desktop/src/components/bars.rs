use rune::{El, ElementShader, Live, ShaderSpec, el};

use crate::theme::Ui;

const BARS: &str = include_str!("../../assets/shaders/bars.wgsl");
const GAP: f32 = 2.0;

/// A row of sound bars. `sound` holds the phase in seconds, how much it listens and the loudness.
pub fn bars(ui: Ui, sound: &Live<[f32; 4]>, count: u8, size: (f32, f32)) -> El {
    el().size(size.0, size.1).fill(ui.c.surface_2).shader(
        ElementShader::new(ShaderSpec::new(BARS))
            .hide_while_compiling()
            .live_vec4(sound)
            .uniform_color(ui.c.accent)
            .uniform_vec4([f32::from(count), GAP, 0.0, 0.0]),
    )
}
