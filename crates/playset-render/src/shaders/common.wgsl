struct Light {
    pos_range: vec4<f32>,
    color_int: vec4<f32>,
};

struct Globals {
    view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    inv_proj: mat4x4<f32>,
    shadow_mats: array<mat4x4<f32>, 3>,
    cam_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    ground: vec4<f32>,
    fog_color: vec4<f32>,
    fog: vec4<f32>,
    water_color: vec4<f32>,
    screen: vec4<f32>,
    splits: vec4<f32>,
    shadow: vec4<f32>,
    cascade_texel: vec4<f32>,
    misc: vec4<f32>,
    grade: vec4<f32>,
    lights: array<Light, 16>,
};

const PI: f32 = 3.14159265;

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn hash13(p3i: vec3<f32>) -> f32 {
    var p3 = fract(p3i * 0.1031);
    p3 = p3 + dot(p3, p3.zyx + 31.32);
    return fract((p3.x + p3.y) * p3.z);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash12(i);
    let b = hash12(i + vec2<f32>(1.0, 0.0));
    let c = hash12(i + vec2<f32>(0.0, 1.0));
    let d = hash12(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var p = p0;
    var a = 0.5;
    var s = 0.0;
    for (var i = 0; i < 5; i = i + 1) {
        s = s + a * vnoise(p);
        p = vec2<f32>(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6);
        a = a * 0.5;
    }
    return s;
}

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn has_flag(flags: f32, bit: u32) -> bool {
    return (u32(flags + 0.5) & bit) != 0u;
}

fn sun_low() -> f32 {
    return 1.0 - clamp(g.sun_dir.y * 1.6, 0.0, 1.0);
}

fn toward_sun(dir: vec3<f32>) -> f32 {
    let l = g.sun_dir.xyz;
    let lh = normalize(vec3<f32>(l.x, 0.0, l.z) + vec3<f32>(1e-4, 0.0, 0.0));
    let dh = normalize(vec3<f32>(dir.x, 0.0, dir.z) + vec3<f32>(1e-4, 0.0, 0.0));
    return dot(lh, dh) * 0.5 + 0.5;
}

fn cool_of(c: vec3<f32>) -> vec3<f32> {
    let zen = g.sky_zenith.rgb;
    let l = max(luminance(c), 1e-4);
    let zl = max(luminance(zen), 1e-4);
    return mix(c, zen * (l / zl), 0.55);
}

fn fog_tint(dir: vec3<f32>) -> vec3<f32> {
    let l = g.sun_dir.xyz;
    let mu = max(dot(dir, l), 0.0);
    let low = sun_low();
    let ts = toward_sun(dir);
    let base = mix(cool_of(g.fog_color.rgb), g.fog_color.rgb, mix(1.0, ts * ts, low * 0.85));
    let glow = pow(mu, 6.0) * (0.25 + 0.75 * low) * 0.9 + pow(mu, 40.0) * 0.5;
    return base + g.sun_color.rgb * glow * min(g.sun_dir.w, 3.0) * 0.22;
}

fn sky_base(dir: vec3<f32>) -> vec3<f32> {
    let y = dir.y;
    let up = clamp(y, 0.0, 1.0);
    let t = 1.0 - pow(1.0 - up, 3.0);
    let low = sun_low();
    let ts = toward_sun(dir);
    let hor = mix(cool_of(g.sky_horizon.rgb), g.sky_horizon.rgb, mix(1.0, ts * ts, low * 0.8));
    var col = mix(hor, g.sky_zenith.rgb, t);
    let l = g.sun_dir.xyz;
    let mu = max(dot(dir, l), 0.0);
    let glow = pow(mu, 4.0) * 0.35 * low + pow(mu, 24.0) * 0.45;
    col = col + g.sun_color.rgb * glow * min(g.sun_dir.w, 3.0) * 0.3 * (1.0 - 0.6 * up);
    let haze = exp(-max(y, 0.0) * 9.0);
    col = mix(col, fog_tint(dir), haze * 0.55);
    if (y < 0.0) {
        let gd = mix(fog_tint(dir), g.ground.rgb * (0.35 + 0.65 * g.ground.w) * 0.8, smoothstep(0.0, -0.35, y));
        col = mix(fog_tint(dir), gd, smoothstep(0.0, -0.08, y));
    }
    return col;
}

fn amb_hue(c: vec3<f32>, tgt: f32) -> vec3<f32> {
    let l = max(luminance(c), 1e-4);
    let n = c * (tgt / l);
    let gray = vec3<f32>(tgt);
    return min(mix(gray, n, 0.7), vec3<f32>(tgt * 3.0));
}

fn hemi_ambient(n: vec3<f32>) -> vec3<f32> {
    let zen = amb_hue(g.sky_zenith.rgb, 0.42);
    let hor = amb_hue(g.sky_horizon.rgb, 0.42);
    let sky_up = mix(zen, hor, 0.22);
    let side = mix(zen, hor, 0.5) * 0.85;
    let grd = amb_hue(g.ground.rgb, 0.22) * 0.6 + hor * 0.06;
    let up = n.y * 0.5 + 0.5;
    var a = mix(grd, side, smoothstep(0.0, 0.5, up));
    a = mix(a, sky_up, smoothstep(0.5, 1.0, up));
    return a * g.ground.w;
}

fn apply_fog(col: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let density = g.fog_color.w;
    if (density <= 0.0) {
        return col;
    }
    let cam = g.cam_pos.xyz;
    let delta = world - cam;
    let dist = length(delta);
    let dir = delta / max(dist, 0.0001);
    let d = max(dist - g.fog.x, 0.0);
    let falloff = max(g.fog.y, 0.0001);
    let base_h = select(0.0, g.fog.z, g.fog.w > 0.5);
    let h0 = cam.y - base_h;
    let dy = delta.y * (d / max(dist, 0.0001));
    var hf = exp(-falloff * h0);
    if (abs(dy) > 0.01) {
        hf = hf * (1.0 - exp(-falloff * dy)) / (falloff * dy);
    }
    let amount = density * d * clamp(hf, 0.0, 4.0);
    let f = 1.0 - exp(-amount);
    return mix(col, fog_tint(dir), clamp(f, 0.0, 1.0));
}

fn wind_offset(world_origin: vec3<f32>, local_pos: vec3<f32>, scale_y: f32, t: f32) -> vec3<f32> {
    let h = max(local_pos.y * scale_y, 0.0);
    let ph = dot(world_origin.xz, vec2<f32>(0.37, 0.23)) + dot(local_pos.xz, vec2<f32>(0.9, 0.7));
    let s = sin(t * 1.6 + ph) * 0.7 + sin(t * 2.9 + ph * 1.7) * 0.3;
    let gust = 0.6 + 0.4 * sin(t * 0.37 + world_origin.x * 0.05);
    let bend = h * h * 0.012 * gust;
    return vec3<f32>(0.8, 0.0, 0.5) * s * bend + vec3<f32>(0.0, -abs(s) * bend * 0.15, 0.0);
}

fn instance_scale(m: mat4x4<f32>) -> vec3<f32> {
    return vec3<f32>(length(m[0].xyz), length(m[1].xyz), length(m[2].xyz));
}

fn world_normal(m: mat4x4<f32>, n: vec3<f32>) -> vec3<f32> {
    let s = instance_scale(m);
    let inv2 = 1.0 / max(s * s, vec3<f32>(1e-8));
    let mm = mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz);
    return normalize(mm * (n * inv2));
}
