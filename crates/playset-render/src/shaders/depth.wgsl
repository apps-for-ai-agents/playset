@group(0) @binding(0) var<uniform> g: Globals;

struct Cascade {
    view_proj: mat4x4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(1) var<uniform> cas: Cascade;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) mat: vec4<f32>,
    @location(4) m0: vec4<f32>,
    @location(5) m1: vec4<f32>,
    @location(6) m2: vec4<f32>,
    @location(7) m3: vec4<f32>,
    @location(8) tint: vec4<f32>,
    @location(9) extra: vec4<f32>,
};

fn deformed_world(v: VIn) -> vec3<f32> {
    let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    var w = (m * vec4<f32>(v.pos, 1.0)).xyz;
    if (has_flag(v.extra.y, 16u)) {
        w = w + wind_offset(m[3].xyz, v.pos, length(m[1].xyz), g.cam_pos.w);
    }
    return w;
}

@vertex
fn vs_shadow(v: VIn) -> @builtin(position) vec4<f32> {
    return cas.view_proj * vec4<f32>(deformed_world(v), 1.0);
}

struct PreOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) n_view: vec3<f32>,
    @location(1) fade: vec2<f32>,
};

@vertex
fn vs_prepass(v: VIn) -> PreOut {
    var out: PreOut;
    let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let w = deformed_world(v);
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    let nw = world_normal(m, v.normal);
    out.n_view = (g.view * vec4<f32>(nw, 0.0)).xyz;
    out.fade = vec2<f32>(v.extra.y, v.color.a * v.tint.a);
    return out;
}

@fragment
fn fs_prepass(in: PreOut) -> @location(0) vec4<f32> {
    let n = normalize(in.n_view);
    if (dither_cut(in.clip.xy, in.fade.x, in.fade.y)) {
        discard;
    }
    return vec4<f32>(n * 0.5 + 0.5, 1.0);
}
