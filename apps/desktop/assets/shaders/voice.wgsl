// params[0]: phase in seconds, how much it listens (0..1), loudness (0..1)
// params[1]: accent, params[2]: resting dots (both linear)

const GRID: f32 = 16.0;
const CENTER_Y: f32 = 180.0;
const REACH: f32 = 330.0;
const FIRST_BAR: f32 = 76.0;
const STEP: f32 = 8.0;

fn over(top: vec4<f32>, under: vec4<f32>) -> vec4<f32> {
    return top + under * (1.0 - top.a);
}

fn paint(color: vec3<f32>, alpha: f32) -> vec4<f32> {
    return rune_from_srgb(vec4<f32>(rune_linear_to_srgb(color), 1.0)) * alpha;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = u_rune.size;
    let point = in.uv * size;
    let center = vec2<f32>(size.x / 2.0, CENTER_Y);
    let phase = u_rune.params[0].x;
    let on = u_rune.params[0].y;
    let loud = 0.25 + 0.75 * u_rune.params[0].z;
    let accent = u_rune.params[1].rgb;

    let origin = vec2<f32>(center.x % GRID, GRID / 2.0);
    let dot_at = round((point - origin) / GRID) * GRID + origin;
    let away = distance(dot_at, center);
    let fade = max(0.0, 1.0 - away / REACH) * max(0.0, 1.0 - dot_at.y / size.y);
    let ripple = on * loud * max(0.0, sin(away / 26.0 - phase * 5.0)) * fade;
    let off = abs(point - dot_at);
    let edge = max(off.x, off.y) - 0.8 - ripple * 0.5;
    let cover = clamp(0.5 - edge * u_rune.scale, 0.0, 1.0);
    var color = paint(u_rune.params[2].rgb, cover * 0.13 * fade);
    if (ripple > 0.12) { color = paint(accent, cover * (0.1 + ripple * 0.7)); }

    let count = floor((size.x / 2.0 - 92.0) / STEP);
    let side = abs(point.x - center.x) - FIRST_BAR;
    let index = round(side / STEP);
    if (index >= 0.0 && index < count) {
        let ease = pow(1.0 - index / count, 1.1);
        let voice = abs(sin(index * 1.7 + phase * 7.1) * cos(index * 0.6 - phase * 4.3));
        let calm = (1.0 - on) * 12.0 * (0.5 + 0.5 * sin(index * 0.55 - phase * 1.6)) * ease;
        let height = 4.0 + calm + on * loud * (8.0 + 62.0 * voice) * ease;
        let from_axis = vec2<f32>(side - index * STEP, max(0.0, abs(point.y - center.y) - (height / 2.0 - 2.0)));
        let bar = clamp(0.5 - (length(from_axis) - 2.0) * u_rune.scale, 0.0, 1.0);
        color = over(paint(accent, bar * ((0.3 + 0.55 * on) * ease + 0.04)), color);
    }
    return color;
}
