struct HudU {
    screen: vec4<f32>,
};

@group(0) @binding(0) var<uniform> hu: HudU;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_samp: sampler;

struct HIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) color2: vec4<f32>,
    @location(4) p: vec4<f32>,
    @location(5) q: vec4<f32>,
};

struct HOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) color2: vec4<f32>,
    @location(3) p: vec4<f32>,
    @location(4) q: vec4<f32>,
};

@vertex
fn vs_hud(v: HIn) -> HOut {
    var o: HOut;
    let ndc = vec2<f32>(v.pos.x / hu.screen.x * 2.0 - 1.0, 1.0 - v.pos.y / hu.screen.y * 2.0);
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.uv = v.uv;
    o.color = v.color;
    o.color2 = v.color2;
    o.p = v.p;
    o.q = v.q;
    return o;
}

fn encode_srgb(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3<f32>(0.0));
    let lo = x * 12.92;
    let hi = 1.055 * pow(x, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, x <= vec3<f32>(0.0031308));
}

@fragment
fn fs_hud(i: HOut) -> @location(0) vec4<f32> {
    let d = textureSampleLevel(atlas, atlas_samp, i.uv, 0.0).r;
    var col = i.color.rgb;
    var a = i.color.a;
    if (i.p.x < 0.5) {
        let range = max(i.p.y, 0.001);
        let dist = (d - 0.5) * range;
        let soft = i.p.w;
        if (soft > 0.0) {
            a = a * smoothstep(-soft, soft, dist);
        } else {
            let fill = clamp(dist + 0.5, 0.0, 1.0);
            let ow = i.p.z;
            if (ow > 0.0) {
                let outer = clamp(dist + ow + 0.5, 0.0, 1.0);
                col = mix(i.color2.rgb, i.color.rgb, fill);
                a = outer * mix(i.color2.a, i.color.a, fill);
            } else {
                a = a * fill;
            }
        }
    } else {
        let r = i.p.y;
        let half = i.p.zw;
        let qd = abs(i.uv) - half + vec2<f32>(r);
        let dist = length(max(qd, vec2<f32>(0.0))) + min(max(qd.x, qd.y), 0.0) - r;
        let soft = i.q.y;
        if (soft > 0.0) {
            a = a * (1.0 - smoothstep(-soft, soft, dist));
        } else {
            a = a * clamp(0.5 - dist, 0.0, 1.0);
        }
        a = a * clamp(i.q.x - i.uv.x + 0.5, 0.0, 1.0);
        let gloss = i.q.z;
        if (gloss > 0.0) {
            let t = clamp(-i.uv.y / max(half.y, 0.5), -1.0, 1.0);
            col = col * (1.0 + gloss * 1.4 * smoothstep(0.1, 0.9, t)) + vec3<f32>(gloss * 0.12 * smoothstep(0.55, 0.95, t));
            col = col * (1.0 - gloss * 0.9 * smoothstep(0.2, 1.0, -t));
        }
        let border = i.q.w;
        if (border > 0.0) {
            col = mix(i.color2.rgb, col, clamp(-(dist + border) + 0.5, 0.0, 1.0));
        }
    }
    if (hu.screen.z > 0.5) {
        col = encode_srgb(col);
    }
    return vec4<f32>(col * a, a);
}
