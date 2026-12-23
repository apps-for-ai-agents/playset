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

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) mat: vec4<f32>,
    @location(4) extra: vec4<f32>,
};

fn deformed_world_m(m: mat4x4<f32>, pos: vec3<f32>, flags: f32) -> vec3<f32> {
    var w = (m * vec4<f32>(pos, 1.0)).xyz;
    if (has_flag(flags, 16u)) {
        w = w + wind_offset(m[3].xyz, pos, length(m[1].xyz), g.cam_pos.w);
    }
    return w;
}

@vertex
fn vs_main(v: VIn) -> VOut {
    var out: VOut;
    let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let w = deformed_world_m(m, v.pos, v.extra.y);
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    out.world = w;
    out.normal = world_normal(m, v.normal);
    out.color = v.color * v.tint;
    out.mat = v.mat;
    out.extra = v.extra;
    return out;
}

fn toon_ramp(x: f32) -> f32 {
    let a = smoothstep(-0.02, 0.06, x);
    let b = smoothstep(0.42, 0.5, x);
    return a * 0.62 + b * 0.38;
}

fn shade(albedo_in: vec3<f32>, n_in: vec3<f32>, world: vec3<f32>, mat: vec4<f32>, emissive_inst: f32, flags: f32, frag: vec2<f32>) -> vec3<f32> {
    let v = normalize(g.cam_pos.xyz - world);
    var n = n_in;
    if (dot(n, v) < -0.05) {
        n = -n;
    }
    let albedo = albedo_in;
    let rough = clamp(mat.x, 0.06, 1.0);
    let metal = clamp(mat.y, 0.0, 1.0);
    let baked = clamp(mat.w, 0.0, 1.0);
    let toon = g.sun_color.w;
    if (has_flag(flags, 4u)) {
        return albedo * (1.0 + mat.z * 3.0 + emissive_inst);
    }
    let l = g.sun_dir.xyz;
    let ndl_raw = dot(n, l);
    var shadow = 1.0;
    if (ndl_raw > -0.1) {
        shadow = sun_shadow(world, n, frag);
    }
    let ssao = mix(1.0, screen_ao(frag), g.misc.w);
    let ao = baked * ssao;
    var diff = clamp(ndl_raw, 0.0, 1.0);
    let wrap = clamp((ndl_raw + 0.25) / 1.25, 0.0, 1.0);
    diff = mix(diff, wrap * wrap, 0.25);
    diff = mix(diff, toon_ramp(ndl_raw), toon);
    let sun_e = g.sun_color.rgb * g.sun_dir.w;
    let f0 = mix(vec3<f32>(0.04), albedo, metal);
    let dcol = albedo * (1.0 - metal);
    let ndv = max(dot(n, v), 1e-4);
    let h = normalize(v + l);
    let ndh = max(dot(n, h), 0.0);
    let vdh = max(dot(v, h), 0.0);
    let a = rough * rough;
    let a2 = a * a;
    let dd = ndh * ndh * (a2 - 1.0) + 1.0;
    var d_ggx = a2 / (PI * dd * dd);
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let ndl = max(ndl_raw, 0.0);
    let vis = 1.0 / (4.0 * (ndl * (1.0 - k) + k) * (ndv * (1.0 - k) + k));
    let fres = f0 + (1.0 - f0) * pow(1.0 - vdh, 5.0);
    if (toon > 0.0) {
        d_ggx = mix(d_ggx, smoothstep(0.5, 0.55, d_ggx * a2 * 6.0) * 2.0, toon);
    }
    let spec = d_ggx * vis * fres * ndl;
    var col = (dcol / PI * diff + spec) * sun_e * shadow;
    let amb = hemi_ambient(n);
    col = col + dcol * amb * ao;
    let r = reflect(-v, n);
    let fr = f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);
    let env = sky_base(normalize(vec3<f32>(r.x, max(r.y, -0.2), r.z))) * g.ground.w;
    let env_w = (1.0 - rough) * (1.0 - rough);
    col = col + env * fr * mix(0.25, 1.0, env_w) * ao * mix(0.6, 1.0, shadow);
    let rim = pow(1.0 - ndv, 4.0) * (0.35 + 0.65 * shadow);
    col = col + albedo * g.sky_horizon.rgb * rim * 0.35 * g.ground.w * baked;
    let lc = i32(g.misc.x);
    for (var i = 0; i < lc; i = i + 1) {
        let lt = g.lights[i];
        let dl = lt.pos_range.xyz - world;
        let dist2 = max(dot(dl, dl), 1e-4);
        let dist = sqrt(dist2);
        let range = lt.pos_range.w;
        let q = dist / range;
        let win = clamp(1.0 - q * q * q * q, 0.0, 1.0);
        let reach = max(range * 0.2, 1.0);
        let att = win * win / (dist2 / (reach * reach) + 1.0);
        let ll = dl / dist;
        let pndl = max(dot(n, ll), 0.0);
        let ph = normalize(v + ll);
        let pndh = max(dot(n, ph), 0.0);
        let pdd = pndh * pndh * (a2 - 1.0) + 1.0;
        let pspec = a2 / (PI * pdd * pdd) * vis * f0.g * pndl;
        let pd = mix(pndl, toon_ramp(dot(n, ll)), toon);
        col = col + (dcol * pd + pspec) * lt.color_int.rgb * lt.color_int.w * att;
    }
    let em = mat.z * 3.0;
    col = col + albedo * em + glow_color(albedo) * emissive_inst * 2.0;
    return col;
}

fn glow_color(albedo: vec3<f32>) -> vec3<f32> {
    let mx = max(albedo.r, max(albedo.g, albedo.b));
    let hue = albedo / max(mx, 0.02);
    return mix(hue * 0.9 + vec3<f32>(0.1), vec3<f32>(1.0), clamp(mx - 1.0, 0.0, 1.0));
}

@fragment
fn fs_glass(in: VOut) -> @location(0) vec4<f32> {
    let v = normalize(g.cam_pos.xyz - in.world);
    var n = normalize(in.normal);
    if (dot(n, v) < 0.0) {
        n = -n;
    }
    let ndv = clamp(dot(n, v), 0.0, 1.0);
    let base = in.color.rgb;
    let mx = max(base.r, max(base.g, base.b));
    let hue = mix(vec3<f32>(1.0), base / max(mx, 0.02), 0.6);
    let rad = max(in.extra.z, 0.05);
    let cen = in.world - n * rad;
    let ior = 1.5;
    let d1 = refract(-v, n, 1.0 / ior);
    let t = max(-2.0 * dot(in.world - cen, d1), 0.0);
    let p2 = in.world + d1 * t;
    let n2 = normalize(p2 - cen);
    var d2 = refract(d1, -n2, ior);
    if (dot(d2, d2) < 1e-4) {
        d2 = reflect(d1, -n2);
    }
    let here = in.clip.xy * g.screen.zw;
    let back_d = linear_scene_depth(vec2<i32>(in.clip.xy));
    let s = clamp(back_d - view_depth_of(p2), 0.3, 40.0);
    let q = p2 + d2 * s;
    let cq = g.view_proj * vec4<f32>(q, 1.0);
    var uv = here;
    if (cq.w > 0.01) {
        uv = clamp(vec2<f32>(cq.x / cq.w * 0.5 + 0.5, 0.5 - cq.y / cq.w * 0.5), vec2<f32>(0.002), vec2<f32>(0.998));
        let pix = vec2<i32>(uv * g.screen.xy);
        if (linear_scene_depth(pix) < view_depth_of(in.world) - 0.05) {
            uv = here;
        }
    }
    let behind = textureSampleLevel(scene_tex, lin_samp, uv, 0.0).rgb;
    let path = t / (2.0 * rad);
    let tint = pow(hue, vec3<f32>(0.6 + 1.2 * path)) * (0.82 + 0.15 * min(mx, 1.0));
    let fres = 0.04 + 0.96 * pow(1.0 - ndv, 5.0);
    let edge = pow(1.0 - ndv, 2.0);
    let r = reflect(-v, n);
    let env = sky_base(normalize(vec3<f32>(r.x, max(r.y, -0.2), r.z)));
    let l = g.sun_dir.xyz;
    let h = normalize(v + l);
    let ndh = max(dot(n, h), 0.0);
    let ndl = max(dot(n, l), 0.0);
    let shadow = sun_shadow(in.world, n, in.clip.xy);
    let sun_e = g.sun_color.rgb * g.sun_dir.w;
    let spec = min(pow(ndh, 900.0) * 60.0 + pow(ndh, 90.0) * 1.2, 40.0) * ndl * shadow;
    var col = behind * tint * (1.0 - fres) * (1.0 - 0.3 * edge);
    col = col + env * fres * 0.9 + sun_e * spec * 0.25;
    col = col + base * edge * hemi_ambient(n) * 0.3;
    col = col + hue * sun_e * pow(max(dot(n, -l), 0.0), 3.0) * 0.08 * shadow;
    col = col + glow_color(base) * in.extra.x * 1.2;
    return vec4<f32>(apply_fog(col, in.world), 1.0);
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let albedo = tame_albedo(in.color.rgb) * surface_variation(in.world, in.extra.y);
    var col = shade(albedo, normalize(in.normal), in.world, in.mat, in.extra.x, in.extra.y, in.clip.xy);
    col = apply_fog(col, in.world);
    if (dither_cut(in.clip.xy, in.extra.y, in.color.a)) {
        discard;
    }
    return vec4<f32>(col, 1.0);
}

@fragment
fn fs_trans(in: VOut) -> @location(0) vec4<f32> {
    var col = shade(in.color.rgb, normalize(in.normal), in.world, in.mat, in.extra.x, in.extra.y, in.clip.xy);
    col = apply_fog(col, in.world);
    let a = clamp(in.color.a, 0.0, 1.0);
    return vec4<f32>(col * a, a);
}

struct OIn {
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
    @location(10) smooth_n: vec3<f32>,
};

struct OOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_outline(v: OIn) -> OOut {
    var out: OOut;
    let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let w = deformed_world_m(m, v.pos, v.extra.y);
    var clip = g.view_proj * vec4<f32>(w, 1.0);
    let nw = world_normal(m, v.smooth_n);
    let nc = (g.view_proj * vec4<f32>(nw, 0.0)).xy;
    let len = length(nc);
    if (len > 1e-5) {
        let width = max(v.extra.w, 0.0) * (g.screen.y / 1080.0);
        clip = vec4<f32>(clip.xy + nc / len * width * 2.0 * g.screen.zw * clip.w, clip.z, clip.w);
    }
    out.clip = clip;
    out.world = w;
    out.color = v.color * v.tint;
    return out;
}

@fragment
fn fs_outline(in: OOut) -> @location(0) vec4<f32> {
    let base = in.color.rgb;
    var col = base * base * 0.18 + vec3<f32>(0.006, 0.006, 0.012);
    col = apply_fog(col, in.world);
    return vec4<f32>(col, 1.0);
}

struct WOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) extra: vec4<f32>,
};

fn wave_height(p: vec2<f32>, t: f32) -> f32 {
    var h = 0.0;
    h = h + sin(dot(p, vec2<f32>(0.62, 0.35)) * 0.9 + t * 1.1) * 0.06;
    h = h + sin(dot(p, vec2<f32>(-0.4, 0.71)) * 1.3 + t * 1.5) * 0.04;
    h = h + sin(dot(p, vec2<f32>(0.9, -0.2)) * 2.1 + t * 2.1) * 0.02;
    return h;
}

@vertex
fn vs_water(v: VIn) -> WOut {
    var out: WOut;
    let m = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    var w = (m * vec4<f32>(v.pos, 1.0)).xyz;
    w.y = w.y + wave_height(w.xz, g.cam_pos.w);
    out.clip = g.view_proj * vec4<f32>(w, 1.0);
    out.world = w;
    out.color = v.color * v.tint;
    out.extra = v.extra;
    return out;
}

fn water_normal(p: vec2<f32>, t: f32) -> vec3<f32> {
    var dx = 0.0;
    var dz = 0.0;
    let d1 = vec2<f32>(0.62, 0.35);
    let d2 = vec2<f32>(-0.4, 0.71);
    let d3 = vec2<f32>(0.9, -0.2);
    let c1 = cos(dot(p, d1) * 0.9 + t * 1.1) * 0.06 * 0.9;
    let c2 = cos(dot(p, d2) * 1.3 + t * 1.5) * 0.04 * 1.3;
    let c3 = cos(dot(p, d3) * 2.1 + t * 2.1) * 0.02 * 2.1;
    dx = d1.x * c1 + d2.x * c2 + d3.x * c3;
    dz = d1.y * c1 + d2.y * c2 + d3.y * c3;
    let q = p * 1.7 + vec2<f32>(t * 0.35, t * 0.22);
    let e = 0.15;
    let n0 = vnoise(q);
    let nx = vnoise(q + vec2<f32>(e, 0.0));
    let nz = vnoise(q + vec2<f32>(0.0, e));
    let r = p * 3.9 - vec2<f32>(t * 0.42, -t * 0.31);
    let m0 = vnoise(r);
    let mx = vnoise(r + vec2<f32>(e, 0.0));
    let mz = vnoise(r + vec2<f32>(0.0, e));
    dx = dx + ((nx - n0) * 0.6 + (mx - m0) * 0.3) / e * 0.22;
    dz = dz + ((nz - n0) * 0.6 + (mz - m0) * 0.3) / e * 0.22;
    return normalize(vec3<f32>(-dx, 1.0, -dz));
}

@fragment
fn fs_water(in: WOut) -> @location(0) vec4<f32> {
    let t = g.cam_pos.w;
    let world = in.world;
    let v = normalize(g.cam_pos.xyz - world);
    var n = water_normal(world.xz, t);
    let dist = length(g.cam_pos.xyz - world);
    n = normalize(mix(n, vec3<f32>(0.0, 1.0, 0.0), clamp(dist / 140.0, 0.0, 0.75)));
    let pix = vec2<i32>(in.clip.xy);
    let scene_lin = linear_scene_depth(pix);
    let water_lin = view_depth_of(world);
    let thick = max(scene_lin - water_lin, 0.0);
    let vert = thick * clamp(v.y, 0.12, 1.0);
    let base = in.color.rgb;
    let bl = max(luminance(base), 1e-3);
    let deep = base * (0.16 / bl) * vec3<f32>(0.55, 0.85, 1.1) * 0.55;
    let shallow = mix(base * (0.45 / bl), vec3<f32>(0.32, 0.85, 0.78), 0.55);
    let depth_t = 1.0 - exp(-vert * 0.9);
    let albedo = mix(shallow, deep, smoothstep(0.0, 1.0, depth_t));
    let l = g.sun_dir.xyz;
    let shadow = sun_shadow(world, vec3<f32>(0.0, 1.0, 0.0), in.clip.xy);
    let sun_e = g.sun_color.rgb * g.sun_dir.w;
    let sun_l = max(luminance(sun_e), 1e-3);
    let sun_neutral = mix(vec3<f32>(sun_l), sun_e, 0.45);
    let ndl = max(dot(n, l), 0.0);
    let amb = hemi_ambient(vec3<f32>(0.0, 1.0, 0.0));
    var col = albedo * (sun_neutral * (0.2 + 0.5 * ndl) * (0.55 + 0.45 * shadow) / PI + amb * 1.3);
    let ndv = max(dot(n, v), 0.0);
    let fres = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    let r = reflect(-v, n);
    let rdir = normalize(vec3<f32>(r.x, max(r.y, 0.0) * 0.7 + 0.12, r.z));
    let sky = sky_base(rdir);
    col = mix(col, sky, clamp(fres * 0.75, 0.0, 0.6));
    let h = normalize(v + l);
    let ndh = max(dot(n, h), 0.0);
    let glint = pow(ndh, 1400.0) * 90.0 + pow(ndh, 160.0) * 0.9;
    col = col + sun_e * glint * shadow * 0.2;
    let wob = vnoise(world.xz * 1.3 + vec2<f32>(t * 0.15, -t * 0.1)) - 0.5;
    let fv = vert + wob * 0.06;
    let line0 = 1.0 - smoothstep(0.035, 0.07, fv);
    let ph = fract(t * 0.16);
    let line_d = 0.08 + ph * 0.42;
    let w1 = 0.022 * (1.0 - ph * 0.6);
    let line1 = (1.0 - smoothstep(w1 * 0.4, w1, abs(fv - line_d))) * (1.0 - ph) * 0.85;
    let ph2 = fract(t * 0.16 + 0.5);
    let line_d2 = 0.08 + ph2 * 0.42;
    let w2 = 0.022 * (1.0 - ph2 * 0.6);
    let line2 = (1.0 - smoothstep(w2 * 0.4, w2, abs(fv - line_d2))) * (1.0 - ph2) * 0.85;
    let breakup = smoothstep(0.25, 0.6, vnoise(world.xz * 4.0 + vec2<f32>(t * 0.3, 0.0)));
    let foam = clamp(max(line0, max(line1, line2) * breakup), 0.0, 1.0);
    let foam_col = vec3<f32>(0.97, 0.99, 1.0) * (sun_neutral * (0.5 + 0.5 * shadow) / PI * 0.85 + amb * 1.2);
    col = mix(col, foam_col, foam);
    var alpha = clamp(0.28 + depth_t * 0.9 + fres * 0.35, 0.0, 1.0);
    alpha = max(alpha, foam);
    alpha = alpha * smoothstep(0.0, 0.025, vert);
    col = apply_fog(col, world);
    return vec4<f32>(col * alpha, alpha);
}
