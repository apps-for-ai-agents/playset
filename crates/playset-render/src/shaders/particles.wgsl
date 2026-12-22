struct PIn {
    @builtin(vertex_index) vi: u32,
    @location(0) pos_size: vec4<f32>,
    @location(1) vel_rot: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) extra: vec4<f32>,
};

struct POut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) extra: vec4<f32>,
    @location(3) world: vec3<f32>,
    @location(4) light: vec3<f32>,
};

@vertex
fn vs_particle(in: PIn) -> POut {
    var out: POut;
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0)
    );
    let c = corners[in.vi % 6u];
    let p = in.pos_size.xyz;
    let size = in.pos_size.w;
    let shape = u32(in.extra.y + 0.5);
    let right = vec3<f32>(g.view[0][0], g.view[1][0], g.view[2][0]);
    let up = vec3<f32>(g.view[0][1], g.view[1][1], g.view[2][1]);
    var world = p;
    if (shape == 3u) {
        let vel = in.vel_rot.xyz;
        let sp = length(vel);
        var axis = up;
        if (sp > 1e-4) {
            axis = vel / sp;
        }
        let to_cam = normalize(g.cam_pos.xyz - p);
        var perp = cross(axis, to_cam);
        let pl = length(perp);
        if (pl > 1e-3) {
            perp = perp / pl;
        } else {
            perp = right;
        }
        let len = size + sp * 0.045;
        world = p + axis * c.y * len + perp * c.x * size * 0.45;
    } else {
        let r = in.vel_rot.w;
        let cs = cos(r);
        let sn = sin(r);
        let rc = vec2<f32>(c.x * cs - c.y * sn, c.x * sn + c.y * cs);
        world = p + (right * rc.x + up * rc.y) * size;
    }
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.uv = c;
    out.color = in.color;
    out.extra = vec4<f32>(in.extra.x, in.extra.y, size, in.extra.z);
    out.world = world;
    var light = vec3<f32>(1.0);
    if (shape == 5u) {
        let sun_e = g.sun_color.rgb * g.sun_dir.w;
        let amb = hemi_ambient(vec3<f32>(0.0, 1.0, 0.0));
        light = amb * 1.15 + sun_e * 0.22;
    }
    out.light = light;
    return out;
}

@fragment
fn fs_particle(in: POut) -> @location(0) vec4<f32> {
    let shape = u32(in.extra.y + 0.5);
    let uv = in.uv;
    let r = length(uv);
    var a = 0.0;
    var rgb = in.color.rgb;
    let em = in.extra.x;
    if (shape == 0u) {
        let core = 1.0 - smoothstep(0.0, 0.35, r);
        let halo = pow(clamp(1.0 - r, 0.0, 1.0), 2.2);
        a = clamp(halo * 0.75 + core * 0.6, 0.0, 1.0);
        rgb = mix(rgb, vec3<f32>(1.0), core * 0.5 * clamp(em * 0.25, 0.0, 1.0));
    } else if (shape == 4u) {
        let ring = 1.0 - smoothstep(0.0, 0.09, abs(r - 0.82));
        a = ring * (1.0 - smoothstep(0.9, 1.0, r));
    } else if (shape == 3u) {
        let sx = 1.0 - smoothstep(0.2, 1.0, abs(uv.x));
        let sy = 1.0 - smoothstep(0.55, 1.0, abs(uv.y));
        a = sx * sy;
    } else {
        let seed = in.extra.w * 0.37;
        let nz = vnoise(uv * 2.3 + vec2<f32>(seed, seed * 1.7)) * 0.6 + vnoise(uv * 5.1 - vec2<f32>(seed * 0.7, seed)) * 0.4;
        let rw = r * (0.75 + (1.0 - nz) * 0.55);
        let body = exp(-rw * rw * 4.2);
        a = clamp(body * (0.35 + nz * 0.9), 0.0, 1.0) * (1.0 - smoothstep(0.75, 1.0, r));
        let nview = normalize(vec3<f32>(uv.x, uv.y, sqrt(max(1.0 - r * r, 0.0)) + 0.3));
        let right = vec3<f32>(g.view[0][0], g.view[1][0], g.view[2][0]);
        let up = vec3<f32>(g.view[0][1], g.view[1][1], g.view[2][1]);
        let fwd = vec3<f32>(g.view[0][2], g.view[1][2], g.view[2][2]);
        let nw = normalize(right * nview.x + up * nview.y + fwd * nview.z);
        let sun_e = g.sun_color.rgb * g.sun_dir.w;
        let ndl = dot(nw, g.sun_dir.xyz) * 0.5 + 0.5;
        rgb = rgb * (in.light + sun_e * ndl * 0.28 * (0.6 + 0.4 * nz));
    }
    let pix = vec2<i32>(in.clip.xy);
    let scene_lin = linear_scene_depth(pix);
    let part_lin = view_depth_of(in.world);
    let soft = clamp((scene_lin - part_lin) / max(in.extra.z * 0.6, 0.05), 0.0, 1.0);
    let near_fade = clamp((part_lin - 0.3) / 0.6, 0.0, 1.0);
    let alpha = clamp(in.color.a * a * soft * near_fade, 0.0, 1.0);
    var col = rgb * (1.0 + em * 1.6);
    col = apply_fog(col, in.world);
    let additive = clamp(em * 0.25, 0.0, 0.85);
    return vec4<f32>(col * alpha, alpha * (1.0 - additive));
}
