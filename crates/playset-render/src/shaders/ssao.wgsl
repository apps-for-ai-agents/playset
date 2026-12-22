@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var depth_tex: texture_2d<f32>;
@group(0) @binding(2) var normal_tex: texture_2d<f32>;
@group(0) @binding(3) var ao_in: texture_2d<f32>;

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

fn view_pos_at(pix: vec2<i32>, dims: vec2<i32>) -> vec4<f32> {
    let p = clamp(pix, vec2<i32>(0), dims - 1);
    let d = textureLoad(depth_tex, p, 0).r;
    let ndc = vec2<f32>((f32(p.x) + 0.5) / f32(dims.x) * 2.0 - 1.0, 1.0 - (f32(p.y) + 0.5) / f32(dims.y) * 2.0);
    let v = g.inv_proj * vec4<f32>(ndc, d, 1.0);
    return vec4<f32>(v.xyz / v.w, d);
}

const KERNEL = array<vec3<f32>, 12>(
    vec3<f32>(0.18, 0.12, 0.25),
    vec3<f32>(-0.31, 0.22, 0.18),
    vec3<f32>(0.05, -0.42, 0.33),
    vec3<f32>(0.44, -0.08, 0.41),
    vec3<f32>(-0.21, -0.37, 0.52),
    vec3<f32>(-0.55, 0.31, 0.29),
    vec3<f32>(0.36, 0.58, 0.36),
    vec3<f32>(0.08, 0.27, 0.78),
    vec3<f32>(-0.62, -0.42, 0.42),
    vec3<f32>(0.71, -0.51, 0.22),
    vec3<f32>(-0.12, 0.85, 0.41),
    vec3<f32>(0.42, 0.21, 0.88)
);

@fragment
fn fs_ssao(in: FullOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(depth_tex));
    let pix = vec2<i32>(in.uv * vec2<f32>(dims));
    let c = view_pos_at(pix, dims);
    if (c.w <= 0.0) {
        return vec4<f32>(1.0);
    }
    let p = c.xyz;
    let n = normalize(textureLoad(normal_tex, clamp(pix, vec2<i32>(0), dims - 1), 0).xyz * 2.0 - 1.0);
    let radius = mix(0.55, 1.6, clamp(-p.z / 60.0, 0.0, 1.0));
    let ang = hash12(in.clip.xy) * 6.2831853;
    let rv = vec3<f32>(cos(ang), sin(ang), 0.37);
    let t = normalize(rv - n * dot(rv, n));
    let b = cross(n, t);
    var occ = 0.0;
    for (var i = 0; i < 12; i = i + 1) {
        let k = KERNEL[i];
        let sp = p + (t * k.x + b * k.y + n * k.z) * radius;
        let cp = g.proj * vec4<f32>(sp, 1.0);
        let suv = vec2<f32>(cp.x / cp.w * 0.5 + 0.5, 0.5 - cp.y / cp.w * 0.5);
        let spix = vec2<i32>(suv * vec2<f32>(dims));
        let sv = view_pos_at(spix, dims);
        if (sv.w > 0.0) {
            let dz = sv.z - sp.z;
            let range = smoothstep(0.0, 1.0, radius / max(abs(p.z - sv.z), 1e-4));
            occ = occ + select(0.0, 1.0, dz > 0.03) * range;
        }
    }
    let ao = clamp(1.0 - occ / 12.0, 0.0, 1.0);
    return vec4<f32>(ao, ao, ao, 1.0);
}

@fragment
fn fs_blur(in: FullOut) -> @location(0) vec4<f32> {
    let dims_ao = vec2<i32>(textureDimensions(ao_in));
    let dims_d = vec2<i32>(textureDimensions(depth_tex));
    let pix = vec2<i32>(in.uv * vec2<f32>(dims_ao));
    let scale = vec2<f32>(dims_d) / vec2<f32>(dims_ao);
    let center = view_pos_at(vec2<i32>((vec2<f32>(pix) + 0.5) * scale), dims_d).z;
    var sum = 0.0;
    var wsum = 0.0;
    for (var y = -2; y <= 2; y = y + 1) {
        for (var x = -2; x <= 2; x = x + 1) {
            let q = clamp(pix + vec2<i32>(x, y), vec2<i32>(0), dims_ao - 1);
            let z = view_pos_at(vec2<i32>((vec2<f32>(q) + 0.5) * scale), dims_d).z;
            let w = exp(-abs(z - center) * 4.0 / max(abs(center) * 0.05, 0.05));
            sum = sum + textureLoad(ao_in, q, 0).r * w;
            wsum = wsum + w;
        }
    }
    let ao = sum / max(wsum, 1e-4);
    return vec4<f32>(ao, ao, ao, 1.0);
}
