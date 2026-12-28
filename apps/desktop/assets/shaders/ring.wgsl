// params[0]: mic level, call level, phase in seconds, brightness
// params[1]: accent, params[2]: other side's colour (both linear, straight alpha)

const BARS: f32 = 62.0;
const TAU: f32 = 6.28318530718;
const INNER: f32 = 68.0;
const HALF_WIDTH: f32 = 1.5;

fn bar(index: f32, point: vec2<f32>, level: vec2<f32>, phase: f32) -> vec2<f32> {
    let angle = index / BARS * TAU - TAU / 4.0;
    let axis = vec2<f32>(cos(angle), sin(angle));
    let mine = axis.x < 0.0;
    let loud = select(level.y, level.x, mine);
    let wave = (sin(index * 1.9 + phase * 11.0) * 0.5 + 0.5) * (sin(index * 0.7 - phase * 6.4) * 0.5 + 0.5);
    let length = 3.0 + loud * (4.0 + wave * 30.0);
    let along = clamp(dot(point, axis), INNER, INNER + length);
    let away = distance(point, axis * along) - HALF_WIDTH;
    let cover = clamp(0.5 - away * u_rune.scale, 0.0, 1.0);
    return vec2<f32>(cover * (0.3 + loud * 0.7), select(0.0, 1.0, mine));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let point = in.uv * u_rune.size - vec2<f32>(130.0, 136.0);
    let level = u_rune.params[0];
    let turn = fract((atan2(point.y, point.x) + TAU / 4.0) / TAU) * BARS;
    let near = round(turn);
    var best = vec2<f32>(0.0);
    for (var step = -1.0; step <= 1.0; step += 1.0) {
        let found = bar((near + step + BARS) % BARS, point, level.xy, level.z);
        if (found.x > best.x) { best = found; }
    }
    let color = mix(u_rune.params[2], u_rune.params[1], best.y);
    let alpha = best.x * level.w * color.a;
    return rune_from_srgb(vec4<f32>(rune_linear_to_srgb(color.rgb), 1.0)) * alpha;
}
