@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_samp: sampler_comparison;
@group(0) @binding(3) var ao_tex: texture_2d<f32>;
@group(0) @binding(4) var lin_samp: sampler;
@group(0) @binding(5) var scene_depth: texture_2d<f32>;
@group(0) @binding(6) var scene_tex: texture_2d<f32>;

fn view_depth_of(world: vec3<f32>) -> f32 {
    return -(g.view * vec4<f32>(world, 1.0)).z;
}

fn linear_scene_depth(pix: vec2<i32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(scene_depth));
    let p = clamp(pix, vec2<i32>(0), dims - 1);
    let d = textureLoad(scene_depth, p, 0).r;
    let ndc = vec2<f32>((f32(p.x) + 0.5) / f32(dims.x) * 2.0 - 1.0, 1.0 - (f32(p.y) + 0.5) / f32(dims.y) * 2.0);
    let v = g.inv_proj * vec4<f32>(ndc, d, 1.0);
    return -v.z / v.w;
}

fn sample_cascade(world: vec3<f32>, n: vec3<f32>, c: i32) -> f32 {
    let texel_world = g.cascade_texel[c];
    let ndl = clamp(dot(n, g.sun_dir.xyz), 0.0, 1.0);
    let offset = n * texel_world * (1.2 + 1.8 * (1.0 - ndl)) + g.sun_dir.xyz * texel_world * 0.5;
    let lp = g.shadow_mats[c] * vec4<f32>(world + offset, 1.0);
    let ndc = lp.xyz / lp.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let ts = g.shadow.x;
    let radius = g.shadow.z / max(texel_world, 1e-4);
    let r = clamp(radius, 0.75, 3.0) * ts;
    let depth = ndc.z;
    var sum = 0.0;
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(-1.0, -1.0) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(0.0, -1.2) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(1.0, -1.0) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(-1.2, 0.0) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv, c, depth) * 2.0;
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(1.2, 0.0) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(-1.0, 1.0) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(0.0, 1.2) * r, c, depth);
    sum = sum + textureSampleCompareLevel(shadow_map, shadow_samp, uv + vec2<f32>(1.0, 1.0) * r, c, depth);
    return sum / 10.0;
}

fn sun_shadow(world: vec3<f32>, n: vec3<f32>, frag: vec2<f32>) -> f32 {
    let vd = view_depth_of(world);
    let maxd = g.splits.w;
    if (vd >= maxd || g.shadow.w < 0.5) {
        return 1.0;
    }
    let count = i32(g.shadow.w);
    var c = 0;
    if (vd > g.splits.x) {
        c = 1;
    }
    if (vd > g.splits.y) {
        c = 2;
    }
    c = min(c, count - 1);
    var lo = 0.0;
    if (c == 1) {
        lo = g.splits.x;
    }
    if (c == 2) {
        lo = g.splits.y;
    }
    let hi = g.splits[c];
    let blend = smoothstep(hi - (hi - lo) * 0.12, hi, vd);
    if (c < count - 1 && hash12(frag) < blend) {
        c = c + 1;
    }
    let s = sample_cascade(world, n, c);
    let fade = smoothstep(maxd * 0.85, maxd, vd);
    return mix(s, 1.0, fade);
}

fn screen_ao(frag: vec2<f32>) -> f32 {
    let uv = frag * g.screen.zw;
    return textureSampleLevel(ao_tex, lin_samp, uv, 0.0).r;
}
