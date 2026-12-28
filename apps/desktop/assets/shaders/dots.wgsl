// params[0..4]: eight ripples as (age, strength) pairs; a negative strength came from the call
// params[4]: accent, params[5]: other side's colour, params[6]: resting dots (all linear)

const GRID: f32 = 16.0;
const CENTER_Y: f32 = 144.0;
const ORB: f32 = 104.0;
const SPEED: f32 = 110.0;
const LIFE: f32 = 3.0;

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let point = in.uv * u_rune.size;
    let center = vec2<f32>(u_rune.size.x / 2.0, CENTER_Y);
    let offset = vec2<f32>(center.x % GRID, GRID / 2.0);
    let dot_at = round((point - offset) / GRID) * GRID + offset;
    let away = distance(dot_at, center);
    if (away < ORB + 12.0) { return vec4<f32>(0.0); }

    var strength = 0.0;
    var from_mic = true;
    for (var i = 0u; i < 8u; i++) {
        let ripple = vec2<f32>(rune_param(i * 2u), rune_param(i * 2u + 1u));
        if (ripple.x >= LIFE) { continue; }
        let gap = away - ORB - ripple.x * SPEED;
        let light = exp(-gap * gap / 120.0) * abs(ripple.y) * (1.0 - ripple.x / LIFE);
        if (light > strength) {
            strength = light;
            from_mic = ripple.y > 0.0;
        }
    }
    let left = dot_at.x < center.x;
    let glow = strength * select(0.2, 0.8, from_mic == left);
    let half = 0.6 + glow * 0.7;
    let edge = max(abs(point.x - dot_at.x), abs(point.y - dot_at.y)) - half;
    let cover = clamp(0.5 - edge * u_rune.scale, 0.0, 1.0);
    let fall = max(0.0, 1.0 - away / 360.0);
    let fade = 1.0 - smoothstep(0.45, 0.8, in.uv.y);
    var color = u_rune.params[6];
    if (glow > 0.05) { color = select(u_rune.params[5], u_rune.params[4], left); }
    let alpha = cover * fade * min(1.0, 0.03 + fall * 0.09 + glow);
    return rune_from_srgb(vec4<f32>(rune_linear_to_srgb(color.rgb), 1.0)) * alpha;
}
