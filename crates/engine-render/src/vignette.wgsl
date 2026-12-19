// params.v.x = strength (0..1)

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(src, src_sampler, in.uv);
    let d = distance(in.uv, vec2<f32>(0.5, 0.5));
    let k = 1.0 - params.v.x * smoothstep(0.35, 0.85, d);
    return vec4<f32>(c.rgb * k, c.a);
}