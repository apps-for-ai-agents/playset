struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    var out: SkyOut;
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    let p = uv * 2.0 - 1.0;
    out.clip = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

fn sky_dir(ndc: vec2<f32>) -> vec3<f32> {
    let a = g.inv_view_proj * vec4<f32>(ndc, 1.0, 1.0);
    let b = g.inv_view_proj * vec4<f32>(ndc, 0.0, 1.0);
    let pa = a.xyz / a.w;
    var pb = b.xyz / b.w;
    if (abs(b.w) < 1e-6) {
        pb = pa + b.xyz * 1000.0;
    }
    return normalize(pb - pa);
}

fn clouds(dir: vec3<f32>, col_in: vec3<f32>) -> vec3<f32> {
    let cover = g.sky_zenith.w;
    if (cover <= 0.001 || dir.y <= 0.0) {
        return col_in;
    }
    let t = g.cam_pos.w;
    let p = dir.xz / (dir.y + 0.1) * 0.75 + vec2<f32>(t * 0.006, t * 0.002);
    let n = fbm(p * 0.9);
    let thr = 1.0 - cover * 0.95;
    let d = smoothstep(thr - 0.05, thr + 0.22, n);
    if (d <= 0.001) {
        return col_in;
    }
    let l = g.sun_dir.xyz;
    let toward = normalize(l.xz + vec2<f32>(1e-4));
    let n2 = fbm(p * 0.9 + toward * 0.12);
    let shade_t = clamp((n2 - n) * 5.0 + 0.55, 0.0, 1.0);
    let sun_e = g.sun_color.rgb * min(g.sun_dir.w, 3.0);
    let lit = vec3<f32>(1.0) * 0.55 + sun_e * 0.32;
    let dark = mix(g.sky_horizon.rgb, g.sky_zenith.rgb, 0.4) * 0.75 + vec3<f32>(0.08);
    var c = mix(dark, lit, shade_t);
    let mu = max(dot(dir, l), 0.0);
    c = c + sun_e * pow(mu, 10.0) * 0.5 * (1.0 - d * 0.5);
    let fade = smoothstep(0.0, 0.22, dir.y);
    return mix(col_in, c, d * fade * 0.92);
}

fn stars(dir: vec3<f32>) -> vec3<f32> {
    let amount = g.sky_horizon.w;
    if (amount <= 0.001 || (dir.y <= -0.02 && !deep_space())) {
        return vec3<f32>(0.0);
    }
    var acc = vec3<f32>(0.0);
    let t = g.cam_pos.w;
    for (var layer = 0; layer < 2; layer = layer + 1) {
        let scale = 90.0 + f32(layer) * 70.0;
        let sp = dir * scale;
        let cell = floor(sp);
        let h = hash13(cell + f32(layer) * 17.0);
        if (h > 0.975) {
            let off = vec3<f32>(hash13(cell + 3.1), hash13(cell + 7.7), hash13(cell + 11.3)) * 0.6 + 0.2;
            let d = length(fract(sp) - off);
            let tw = 0.65 + 0.35 * sin(t * (1.5 + h * 4.0) + h * 60.0);
            let b = smoothstep(0.16, 0.0, d) * tw * (h - 0.975) * 40.0;
            let tint = mix(vec3<f32>(0.75, 0.85, 1.0), vec3<f32>(1.0, 0.9, 0.75), hash13(cell + 5.0));
            acc = acc + tint * b;
        }
    }
    let band = exp(-pow(dot(dir, normalize(vec3<f32>(0.3, 0.5, 0.81))) * 3.2, 2.0));
    var neb_uv = vec2<f32>(atan2(dir.z, dir.x) * 3.0, dir.y * 6.0);
    if (deep_space()) {
        neb_uv = vec2<f32>(dir.x * 5.0 + dir.z * 2.0, dir.y * 6.0 - dir.z * 3.0);
    }
    let neb = fbm(neb_uv) * band;
    acc = acc + vec3<f32>(0.35, 0.3, 0.6) * neb * 0.12;
    let above = select(smoothstep(-0.02, 0.15, dir.y), 1.0, deep_space());
    return acc * amount * above;
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    let dir = sky_dir(in.ndc);
    var col = sky_base(dir);
    let l = g.sun_dir.xyz;
    let mu = dot(dir, l);
    let night = g.sky_horizon.w;
    col = col + stars(dir);
    if (night > 0.5) {
        let moon_r = 0.9997;
        let disc = smoothstep(moon_r - 0.00012, moon_r + 0.00004, mu);
        if (disc > 0.0) {
            let q = (dir - l * mu) * 900.0;
            let crater = vnoise(q.xy * 0.08 + q.z * 0.05) * 0.3;
            col = mix(col, vec3<f32>(1.0, 0.97, 0.9) * (2.2 - crater * 2.0), disc);
        }
        col = col + g.sun_color.rgb * pow(max(mu, 0.0), 300.0) * 0.6;
    } else {
        let sun_size = 0.99965;
        let disc = smoothstep(sun_size - 0.00008, sun_size + 0.00003, mu);
        let sun_e = g.sun_color.rgb * g.sun_dir.w;
        col = col + sun_e * disc * 14.0 * smoothstep(-0.03, 0.02, dir.y);
        col = col + sun_e * pow(max(mu, 0.0), 1200.0) * 1.5;
    }
    col = clouds(dir, col);
    return vec4<f32>(col, 1.0);
}
