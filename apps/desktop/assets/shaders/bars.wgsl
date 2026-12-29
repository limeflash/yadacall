// params[0]: phase in seconds, how much it listens (0..1), loudness (0..1)
// params[1]: colour (linear)
// params[2]: how many bars, the gap between them, whether they stand still

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let point = in.uv * u_rune.size;
    let phase = u_rune.params[0].x;
    let loud = u_rune.params[0].z;
    let gap = u_rune.params[2].y;
    let step = (u_rune.size.x + gap) / u_rune.params[2].x;
    let radius = min(2.0, (step - gap) / 2.0);
    let index = floor(point.x / step);
    let tall = (5.0 + 7.0 * abs(sin(index * 2.3 + 0.6))) * u_rune.size.y / 14.0;
    let swing = 0.5 + 0.5 * sin(phase * 9.0 + index * 2.4);
    let lively = mix(0.3, 0.45 + 0.7 * swing, min(1.0, 0.15 + loud));
    let height = max(2.0 * radius, tall * mix(lively, 0.22, u_rune.params[2].z));
    let from_axis = vec2<f32>(
        max(0.0, abs(point.x - index * step - (step - gap) / 2.0) - ((step - gap) / 2.0 - radius)),
        max(0.0, abs(point.y - u_rune.size.y / 2.0) - (height / 2.0 - radius)),
    );
    let cover = clamp(0.5 - (length(from_axis) - radius) * u_rune.scale, 0.0, 1.0);
    return rune_from_srgb(vec4<f32>(rune_linear_to_srgb(u_rune.params[1].rgb), 1.0)) * cover;
}
