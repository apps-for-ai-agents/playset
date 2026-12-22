struct PostParams {
    fade: vec4<f32>,
    grade: vec4<f32>,
    opts: vec4<f32>,
    extra: vec4<f32>,
};

@group(0) @binding(0) var<uniform> pp: PostParams;
@group(0) @binding(1) var hdr_tex: texture_2d<f32>;
@group(0) @binding(2) var bloom_tex: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct FullOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> FullOut {
    var out: FullOut;
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    out.clip = vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2<f32>(uv.x, 1.0 - uv.y);
    return out;
}

fn lum(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn agx_contrast(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    let x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

fn agx(c: vec3<f32>, sat: f32, power: f32) -> vec3<f32> {
    let m = mat3x3<f32>(
        vec3<f32>(0.842479062253094, 0.0423282422610123, 0.0423756549057051),
        vec3<f32>(0.0784335999999992, 0.878468636469772, 0.0784336),
        vec3<f32>(0.0792237451477643, 0.0791661274605434, 0.879142973793104)
    );
    let inv = mat3x3<f32>(
        vec3<f32>(1.19687900512017, -0.0528968517574562, -0.0529716355144438),
        vec3<f32>(-0.0980208811401368, 1.15190312990417, -0.0980434501171241),
        vec3<f32>(-0.0990297440797205, -0.0989611768448433, 1.15107367264116)
    );
    let min_ev = -12.47393;
    let max_ev = 4.026069;
    var x = m * max(c, vec3<f32>(1e-10));
    x = clamp(log2(x), vec3<f32>(min_ev), vec3<f32>(max_ev));
    x = (x - min_ev) / (max_ev - min_ev);
    x = agx_contrast(x);
    x = pow(max(x, vec3<f32>(0.0)), vec3<f32>(power));
    let l = lum(x);
    x = l + sat * (x - l);
    x = inv * x;
    return pow(max(x, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn neutral(c_in: vec3<f32>) -> vec3<f32> {
    var c = c_in;
    let start = 0.8 - 0.04;
    let desat = 0.04;
    let x = min(c.r, min(c.g, c.b));
    var offset = 0.04;
    if (x < 0.08) {
        offset = x - 6.25 * x * x;
    }
    c = c - offset;
    let peak = max(c.r, max(c.g, c.b));
    if (peak < start) {
        return c;
    }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    c = c * (new_peak / peak);
    let gg = 1.0 - 1.0 / (desat * (peak - new_peak) + 1.0);
    return mix(c, vec3<f32>(new_peak), gg);
}

fn sat_knee(pc: vec3<f32>) -> vec3<f32> {
    let mx = max(pc.r, max(pc.g, pc.b));
    let mn = min(pc.r, min(pc.g, pc.b));
    if (mx < 1e-4) {
        return pc;
    }
    let s = (mx - mn) / mx;
    let knee = 0.7;
    if (s <= knee) {
        return pc;
    }
    let t = (s - knee) / (1.0 - knee);
    let s2 = knee + (1.0 - knee) * 0.5 * t * (2.0 - t);
    return vec3<f32>(mx) - (vec3<f32>(mx) - pc) * (s2 / s);
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn from_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((max(c, vec3<f32>(0.0)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

fn hash12p(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

@fragment
fn fs_post(in: FullOut) -> @location(0) vec4<f32> {
    let exposure = pp.grade.x;
    let saturation = pp.grade.y;
    let contrast = pp.grade.z;
    let vignette = pp.grade.w;
    var c = textureSampleLevel(hdr_tex, samp, in.uv, 0.0).rgb;
    if (pp.opts.y > 0.0) {
        let b = textureSampleLevel(bloom_tex, samp, in.uv, 0.0).rgb;
        c = c + b * pp.opts.y;
    }
    c = c * exposure;
    let warmth = pp.extra.x;
    c = c * vec3<f32>(1.0 + warmth * 0.08, 1.0 + warmth * 0.01, 1.0 - warmth * 0.09);
    let l0 = lum(c);
    c = max(vec3<f32>(l0) + (c - vec3<f32>(l0)) * saturation, vec3<f32>(0.0));
    let mode = i32(pp.opts.z + 0.5);
    if (mode == 0) {
        c = agx(c, pp.extra.y, pp.extra.z);
    } else if (mode == 1) {
        c = neutral(c);
    } else {
        c = aces(c * 0.8);
    }
    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    var pc = pow(c, vec3<f32>(1.0 / 2.2));
    pc = pc + (contrast - 1.0) * (pc - 0.5) * 4.0 * pc * (1.0 - pc);
    c = pow(clamp(pc, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
    let asp = pp.extra.w;
    let q = (in.uv - 0.5) * vec2<f32>(asp, 1.0);
    let r = length(q) / length(vec2<f32>(asp, 1.0) * 0.5);
    let vig = 1.0 - vignette * smoothstep(0.45, 1.15, r) * 0.9;
    c = c * vig;
    c = mix(c, pp.fade.rgb, clamp(pp.fade.a, 0.0, 1.0));
    c = from_srgb(sat_knee(to_srgb(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)))));
    if (pp.opts.x > 0.5) {
        c = to_srgb(c);
    }
    let dith = (hash12p(in.clip.xy) + hash12p(in.clip.xy + 17.3) - 1.0) / 255.0;
    c = c + vec3<f32>(dith);
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
