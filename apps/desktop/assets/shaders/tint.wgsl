// params[0].x: how far to turn the hue, in radians; params[0].y: brightness; params[0].z: share of grey
// The weights are those of the CSS hue-rotate and grayscale filters.

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let source = rune_sample_srgb(in.uv);
    let turn = u_rune.params[0];
    let c = cos(turn.x);
    let s = sin(turn.x);
    let rgb = source.rgb;
    let luma = dot(rgb, LUMA);
    let sine = vec3<f32>(
        dot(rgb, vec3<f32>(-0.2126, -0.7152, 0.9278)),
        dot(rgb, vec3<f32>(0.143, 0.140, -0.283)),
        dot(rgb, vec3<f32>(-0.7874, 0.7152, 0.0722)),
    );
    let turned = vec3<f32>(luma) + (rgb - vec3<f32>(luma)) * c + sine * s;
    let grey = mix(turned, vec3<f32>(luma), turn.z) * turn.y;
    return rune_from_srgb(vec4<f32>(clamp(grey, vec3<f32>(0.0), vec3<f32>(1.0)), source.a));
}
