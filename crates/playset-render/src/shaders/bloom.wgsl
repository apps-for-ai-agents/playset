struct BloomParams {
    p: vec4<f32>,
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> bp: BloomParams;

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

fn s(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(src, samp, uv, 0.0).rgb;
}

fn karis(c: vec3<f32>) -> f32 {
    return 1.0 / (1.0 + max(c.r, max(c.g, c.b)));
}

fn down13(uv: vec2<f32>, first: bool) -> vec3<f32> {
    let ts = 1.0 / vec2<f32>(textureDimensions(src));
    let a = s(uv + ts * vec2<f32>(-2.0, -2.0));
    let b = s(uv + ts * vec2<f32>(0.0, -2.0));
    let c = s(uv + ts * vec2<f32>(2.0, -2.0));
    let d = s(uv + ts * vec2<f32>(-2.0, 0.0));
    let e = s(uv);
    let f = s(uv + ts * vec2<f32>(2.0, 0.0));
    let gg = s(uv + ts * vec2<f32>(-2.0, 2.0));
    let h = s(uv + ts * vec2<f32>(0.0, 2.0));
    let i = s(uv + ts * vec2<f32>(2.0, 2.0));
    let j = s(uv + ts * vec2<f32>(-1.0, -1.0));
    let k = s(uv + ts * vec2<f32>(1.0, -1.0));
    let l = s(uv + ts * vec2<f32>(-1.0, 1.0));
    let m = s(uv + ts * vec2<f32>(1.0, 1.0));
    if (first) {
        let g0 = (a + b + d + e) * 0.25;
        let g1 = (b + c + e + f) * 0.25;
        let g2 = (d + e + gg + h) * 0.25;
        let g3 = (e + f + h + i) * 0.25;
        let g4 = (j + k + l + m) * 0.25;
        let w0 = karis(g0) * 0.125;
        let w1 = karis(g1) * 0.125;
        let w2 = karis(g2) * 0.125;
        let w3 = karis(g3) * 0.125;
        let w4 = karis(g4) * 0.5;
        return (g0 * w0 + g1 * w1 + g2 * w2 + g3 * w3 + g4 * w4) / (w0 + w1 + w2 + w3 + w4);
    }
    var o = e * 0.125;
    o = o + (a + c + gg + i) * 0.03125;
    o = o + (b + d + f + h) * 0.0625;
    o = o + (j + k + l + m) * 0.125;
    return o;
}

@fragment
fn fs_down_first(in: FullOut) -> @location(0) vec4<f32> {
    var c = down13(in.uv, true);
    let thr = bp.p.x;
    let knee = max(thr * 0.6, 1e-4);
    let br = max(c.r, max(c.g, c.b));
    var soft = clamp(br - thr + knee, 0.0, 2.0 * knee);
    soft = soft * soft / (4.0 * knee + 1e-5);
    let contrib = max(soft, br - thr) / max(br, 1e-5);
    c = c * max(contrib, 0.0);
    return vec4<f32>(min(c, vec3<f32>(64.0)), 1.0);
}

@fragment
fn fs_down(in: FullOut) -> @location(0) vec4<f32> {
    return vec4<f32>(down13(in.uv, false), 1.0);
}

@fragment
fn fs_up(in: FullOut) -> @location(0) vec4<f32> {
    let ts = 1.0 / vec2<f32>(textureDimensions(src));
    let r = bp.p.y;
    var o = s(in.uv) * 4.0;
    o = o + (s(in.uv + ts * vec2<f32>(-r, 0.0)) + s(in.uv + ts * vec2<f32>(r, 0.0)) + s(in.uv + ts * vec2<f32>(0.0, -r)) + s(in.uv + ts * vec2<f32>(0.0, r))) * 2.0;
    o = o + s(in.uv + ts * vec2<f32>(-r, -r)) + s(in.uv + ts * vec2<f32>(r, -r)) + s(in.uv + ts * vec2<f32>(-r, r)) + s(in.uv + ts * vec2<f32>(r, r));
    return vec4<f32>(o / 16.0 * bp.p.z, 1.0);
}
