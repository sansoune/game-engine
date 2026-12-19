// params.v.x = exposure

fn aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let hdr = textureSample(src, src_sampler, in.uv).rgb * params.v.x;
    // The swapchain is sRGB, so the hardware applies the gamma curve for us.
    return vec4<f32>(aces(hdr), 1.0);
}