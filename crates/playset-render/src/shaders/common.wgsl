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

fn dither_cut(frag: vec2<f32>, flags: f32, coverage: f32) -> bool {
    if (!has_flag(flags, 256u)) {
        return false;
    }
    let x = u32(frag.x) & 3u;
    let y = u32(frag.y) & 3u;
    let a = x ^ y;
    let rank = ((a & 1u) << 3u) | ((y & 1u) << 2u) | (a & 2u) | ((y & 2u) >> 1u);
    return (f32(rank) + 0.5) / 16.0 > coverage;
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

fn sky_above(dir: vec3<f32>) -> vec3<f32> {
    let e = max(dir.y, 0.0);
    let low = sun_low();
    let ts = toward_sun(dir);
    let warm = g.sky_horizon.rgb;
    let cool = cool_of(warm);
    let hor = mix(cool, warm, mix(1.0, ts * ts, low * 0.85));
    let zen = g.sky_zenith.rgb;
    let mid = mix(hor, zen, 0.45) * vec3<f32>(1.0 + 0.16 * low, 1.0 - 0.1 * low, 1.0 + 0.1 * low);
    var col = mix(hor, mid, smoothstep(0.0, 0.11, e));
    col = mix(col, zen, smoothstep(0.07, 0.45, e));
    let l = g.sun_dir.xyz;
    let mu = max(dot(dir, l), 0.0);
    let sun_e = g.sun_color.rgb * min(g.sun_dir.w, 3.0);
    let band = exp(-e * 12.0) * pow(ts, 3.0) * low;
    col = col + sun_e * band * vec3<f32>(0.3, 0.2, 0.08);
    let glow = pow(mu, 5.0) * 0.3 * low + pow(mu, 8.0) * 0.22 + pow(mu, 28.0) * 0.45 + pow(mu, 400.0) * 0.8;
    col = col + sun_e * glow * 0.3 * (1.0 - 0.5 * e);
    let haze = exp(-e * 18.0);
    col = mix(col, fog_tint(dir), haze * 0.35);
    let disc = smoothstep(0.99950, 0.99968, mu) * smoothstep(0.0, 0.02, l.y);
    return col + sun_e * disc * 4.0;
}

fn fog_factor(cam: vec3<f32>, dir: vec3<f32>, dist: f32) -> f32 {
    let density = g.fog_color.w;
    var f = 0.0;
    if (density > 0.0) {
        let d = max(dist - g.fog.x, 0.0);
        let falloff = max(g.fog.y, 0.0001);
        let base_h = select(0.0, g.fog.z, g.fog.w > 0.5);
        let h0 = cam.y - base_h;
        let dy = dir.y * d;
        var hf = exp(-falloff * h0);
        if (abs(dy) > 0.01) {
            hf = hf * (1.0 - exp(-falloff * dy)) / (falloff * dy);
        }
        f = 1.0 - exp(-density * d * clamp(hf, 0.0, 4.0));
    }
    let far = max(g.misc.z, 1.0);
    f = max(f, smoothstep(far * 0.55, far * 0.95, dist));
    return clamp(f, 0.0, 1.0);
}

fn deep_space() -> bool {
    return g.fog.w < -0.5;
}

fn space_sky(dir: vec3<f32>) -> vec3<f32> {
    let a = dot(dir, normalize(vec3<f32>(0.3, 0.5, 0.81))) * 1.6;
    var col = mix(g.sky_zenith.rgb, g.sky_horizon.rgb, 0.5 + 0.5 * exp(-a * a));
    let l = g.sun_dir.xyz;
    let mu = max(dot(dir, l), 0.0);
    let sun_e = g.sun_color.rgb * min(g.sun_dir.w, 3.0);
    let glow = pow(mu, 5.0) * 0.3 * sun_low() + pow(mu, 8.0) * 0.22 + pow(mu, 28.0) * 0.45 + pow(mu, 400.0) * 0.8;
    col = col + sun_e * glow * 0.3;
    return col + sun_e * smoothstep(0.99950, 0.99968, mu) * 4.0;
}

fn sky_base(dir: vec3<f32>) -> vec3<f32> {
    if (deep_space()) {
        return space_sky(dir);
    }
    if (dir.y >= 0.0) {
        return sky_above(dir);
    }
    let cam = g.cam_pos.xyz;
    let plane_h = select(0.0, g.fog.z, g.fog.w > 0.5);
    let hgt = cam.y - plane_h;
    let horizon = fog_tint(dir);
    if (hgt <= 0.05) {
        return mix(horizon, g.ground.rgb * 0.3, smoothstep(0.0, -0.5, dir.y));
    }
    let dist = hgt / max(-dir.y, 1e-4);
    var base = g.ground.rgb;
    if (g.fog.w > 0.5) {
        base = g.water_color.rgb * 0.5;
    }
    let sun_e = g.sun_color.rgb * g.sun_dir.w;
    let lit = base * (sun_e * max(g.sun_dir.y, 0.0) / PI + hemi_ambient(vec3<f32>(0.0, 1.0, 0.0)));
    let f = fog_factor(cam, dir, dist);
    return mix(lit, horizon, max(f, smoothstep(-0.02, 0.0, dir.y)));
}

fn amb_hue(c: vec3<f32>, tgt: f32) -> vec3<f32> {
    let l = max(luminance(c), 1e-4);
    let n = c * (tgt / l);
    let gray = vec3<f32>(tgt);
    return min(mix(gray, n, 0.7), vec3<f32>(tgt * 3.0));
}

fn sky_blue(c: vec3<f32>) -> vec3<f32> {
    let gg = max(c.g, c.b * 0.55);
    let r = min(c.r, gg * 0.7);
    return vec3<f32>(r, gg, c.b);
}

fn hemi_ambient(n: vec3<f32>) -> vec3<f32> {
    let zen = mix(vec3<f32>(0.42), amb_hue(sky_blue(g.sky_zenith.rgb), 0.42), 0.8);
    let hor = amb_hue(g.sky_horizon.rgb, 0.42);
    let sky_up = mix(zen, hor, 0.3);
    let side = mix(zen, hor, 0.5) * 0.85;
    let grd = amb_hue(g.ground.rgb, 0.22) * 0.6 + hor * 0.06;
    let up = n.y * 0.5 + 0.5;
    var a = mix(grd, side, smoothstep(0.0, 0.5, up));
    a = mix(a, sky_up, smoothstep(0.5, 1.0, up));
    return a * g.ground.w;
}

fn apply_fog(col: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    let cam = g.cam_pos.xyz;
    let delta = world - cam;
    let dist = length(delta);
    let dir = delta / max(dist, 0.0001);
    var tint = fog_tint(dir);
    if (deep_space()) {
        tint = sky_base(dir);
    }
    return mix(col, tint, fog_factor(cam, dir, dist));
}

fn tame_albedo(c: vec3<f32>) -> vec3<f32> {
    let gd = clamp((c.g - max(c.r, c.b)) / max(c.g, 1e-4), 0.0, 1.0);
    let l = luminance(c);
    var o = mix(c, vec3<f32>(l), 0.44 * gd);
    o = o * vec3<f32>(1.0 + 0.2 * gd, 1.0 - 0.1 * gd, 1.0 - 0.5 * gd);
    return o;
}

fn surface_variation(world: vec3<f32>, flags: f32) -> vec3<f32> {
    if (has_flag(flags, 64u) || has_flag(flags, 4u)) {
        return vec3<f32>(1.0);
    }
    let q = world.xz + vec2<f32>(world.y * 0.7, -world.y * 0.5);
    let m1 = vnoise(q * 0.04 + vec2<f32>(17.0, 3.0));
    let m2 = vnoise(q * 0.15 - vec2<f32>(5.0, 11.0));
    let value = 1.0 + (m1 - 0.5) * 0.42 + (m2 - 0.5) * 0.2;
    let hue = (vnoise(q * 0.055 + vec2<f32>(41.0, 7.0)) - 0.5) * 0.36;
    let grain = (vnoise(q * 3.3) - 0.5) * 0.07 + (vnoise(q * 11.0 + 3.7) - 0.5) * 0.05;
    return vec3<f32>(1.0 + hue, 1.0 + hue * 0.2, 1.0 - hue * 0.9) * (value + grain);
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
