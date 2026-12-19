struct Globals {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,      // unit vector pointing towards the sun
    sun_color: vec4<f32>,    // linear, intensity included
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) m3: vec4<f32>,
    @location(6) n0: vec4<f32>,
    @location(7) n1: vec4<f32>,
    @location(8) n2: vec4<f32>,
    @location(9) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) world: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let model = mat4x4<f32>(in.m0, in.m1, in.m2, in.m3);
    let nmat = mat3x3<f32>(in.n0.xyz, in.n1.xyz, in.n2.xyz);
    let world = model * vec4<f32>(in.pos, 1.0);

    var out: VsOut;
    out.clip = g.view_proj * world;
    out.normal = nmat * in.normal;
    out.color = in.color.rgb;
    out.world = world.xyz;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let ndotl = max(dot(n, normalize(g.sun_dir.xyz)), 0.0);
    let ambient = mix(g.ground_color.rgb, g.sky_color.rgb, n.y * 0.5 + 0.5);
    let lit = in.color * (g.sun_color.rgb * ndotl + ambient);
    return vec4<f32>(lit, 1.0);
}