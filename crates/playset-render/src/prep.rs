use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use playset_scene::{flags, shapes, Camera, Environment, Frame, MeshId};
use std::collections::HashMap;

pub const MAX_LIGHTS: usize = 16;
pub const CASCADES: usize = 3;
pub const MESH_CUBE: MeshId = u32::MAX - 1;
pub const MESH_SHARD: MeshId = u32::MAX - 2;
pub const MESH_WATER_GRID: MeshId = u32::MAX - 3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GlobalsRaw {
    pub view_proj: [[f32; 4]; 4],
    pub view: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub inv_proj: [[f32; 4]; 4],
    pub shadow_mats: [[[f32; 4]; 4]; 3],
    pub cam_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_zenith: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub ground: [f32; 4],
    pub fog_color: [f32; 4],
    pub fog: [f32; 4],
    pub water_color: [f32; 4],
    pub screen: [f32; 4],
    pub splits: [f32; 4],
    pub shadow: [f32; 4],
    pub cascade_texel: [f32; 4],
    pub misc: [f32; 4],
    pub grade: [f32; 4],
    pub lights: [[f32; 8]; MAX_LIGHTS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct CascadeRaw {
    pub view_proj: [[f32; 4]; 4],
    pub params: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct InstRaw {
    pub m: [[f32; 4]; 4],
    pub tint: [f32; 4],
    pub extra: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct PartRaw {
    pub pos_size: [f32; 4],
    pub vel_rot: [f32; 4],
    pub color: [f32; 4],
    pub extra: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct Batch {
    pub mesh: MeshId,
    pub first: u32,
    pub count: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct MeshBounds {
    pub center: Vec3,
    pub radius: f32,
}

pub struct Prepared {
    pub globals: GlobalsRaw,
    pub cascades: [CascadeRaw; CASCADES],
    pub cascade_count: usize,
    pub instances: Vec<InstRaw>,
    pub opaque: Vec<Batch>,
    pub outline: Vec<Batch>,
    pub trans: Vec<Batch>,
    pub water: Vec<Batch>,
    pub glass: Vec<Batch>,
    pub shadow: [Vec<Batch>; CASCADES],
    pub particles: Vec<PartRaw>,
    pub view_proj: Mat4,
    pub visible: u32,
    pub culled: u32,
}

pub struct PrepSettings {
    pub width: u32,
    pub height: u32,
    pub shadow_size: u32,
    pub ssao: bool,
}

pub fn camera_matrices(cam: &Camera, aspect: f32) -> (Mat4, Mat4) {
    let eye = Vec3::from(cam.eye);
    let mut target = Vec3::from(cam.target);
    if (target - eye).length_squared() < 1e-8 {
        target = eye + Vec3::new(0.0, 0.0, -1.0);
    }
    let mut up = Vec3::from(cam.up);
    let fwd = (target - eye).normalize();
    if up.length_squared() < 1e-8 || fwd.cross(up.normalize()).length_squared() < 1e-6 {
        up = if fwd.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    }
    let view = glam::camera::rh::view::look_at_mat4(eye, target, up);
    let near = cam.near.max(0.01);
    let far = cam.far.max(near + 1.0);
    let proj = if cam.ortho_height > 0.0 {
        let h = cam.ortho_height * 0.5;
        let w = h * aspect;
        glam::camera::rh::proj::directx::orthographic(-w, w, -h, h, far, near)
    } else {
        glam::camera::rh::proj::directx::perspective(cam.fov_y.clamp(0.05, 3.0), aspect, far, near)
    };
    (view, proj)
}

fn frustum_planes(m: Mat4) -> [Vec4; 6] {
    let r0 = m.row(0);
    let r1 = m.row(1);
    let r2 = m.row(2);
    let r3 = m.row(3);
    let mut p = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
    for q in p.iter_mut() {
        let l = q.truncate().length();
        if l > 0.0 {
            *q /= l;
        }
    }
    p
}

fn sphere_visible(planes: &[Vec4; 6], c: Vec3, r: f32) -> bool {
    planes.iter().all(|p| p.truncate().dot(c) + p.w >= -r)
}

fn slice_corners(cam: &Camera, view: Mat4, aspect: f32, d0: f32, d1: f32) -> [Vec3; 8] {
    let inv = view.inverse();
    let mut out = [Vec3::ZERO; 8];
    let (hx0, hy0, hx1, hy1) = if cam.ortho_height > 0.0 {
        let h = cam.ortho_height * 0.5;
        (h * aspect, h, h * aspect, h)
    } else {
        let t = (cam.fov_y * 0.5).tan();
        (t * d0 * aspect, t * d0, t * d1 * aspect, t * d1)
    };
    let mut i = 0;
    for (d, hx, hy) in [(d0, hx0, hy0), (d1, hx1, hy1)] {
        for sy in [-1.0f32, 1.0] {
            for sx in [-1.0f32, 1.0] {
                out[i] = inv.transform_point3(Vec3::new(sx * hx, sy * hy, -d));
                i += 1;
            }
        }
    }
    out
}

struct CascadeInfo {
    raw: CascadeRaw,
    center_ls: Vec3,
    radius: f32,
    extra: f32,
}

fn light_basis(to_sun: Vec3) -> Mat4 {
    let up = if to_sun.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    glam::camera::rh::view::look_at_mat4(Vec3::ZERO, -to_sun, up)
}

pub fn prepare(
    frame: &Frame,
    bounds: &HashMap<MeshId, MeshBounds>,
    s: &PrepSettings,
) -> Prepared {
    let env: &Environment = &frame.env;
    let cam = &frame.camera;
    let aspect = s.width.max(1) as f32 / s.height.max(1) as f32;
    let (view, proj) = camera_matrices(cam, aspect);
    let view_proj = proj * view;
    let planes = frustum_planes(view_proj);
    let eye = Vec3::from(cam.eye);

    let sun_travel = Vec3::from(env.sun_dir);
    let mut to_sun = if sun_travel.length_squared() > 1e-8 { -sun_travel.normalize() } else { Vec3::Y };
    let look = (Vec3::from(cam.target) - eye).normalize_or(Vec3::NEG_Z);
    let td = {
        let x = ((-look.y - 0.55) / 0.25).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut ambient = env.ambient.max(0.0);
    let mut sun_scale = 1.0f32;
    if td > 0.0 && to_sun.y > 0.02 {
        let elev = to_sun.y.clamp(-1.0, 1.0).asin();
        let want = elev.max(50f32.to_radians());
        let e2 = elev + (want - elev) * td;
        let hz = Vec3::new(to_sun.x, 0.0, to_sun.z).normalize_or(Vec3::X);
        to_sun = hz * e2.cos() + Vec3::Y * e2.sin();
        ambient *= 1.0 + 0.1 * td;
        sun_scale = 1.0 - 0.15 * td * ((want - elev) / 0.6).clamp(0.0, 1.0);
    }

    let shadow_dist = env.shadow_distance.max(1.0).min(cam.far);
    let near = cam.near.max(0.05);
    let cascade_count = if env.sun_intensity > 0.01 { CASCADES } else { 0 };
    let mut splits = [shadow_dist; CASCADES];
    let lambda = 0.82f32;
    for (i, sp) in splits.iter_mut().enumerate() {
        let f = (i + 1) as f32 / CASCADES as f32;
        let uni = near + (shadow_dist - near) * f;
        let lg = near * (shadow_dist / near).powf(f);
        *sp = lg * lambda + uni * (1.0 - lambda);
    }
    let lview = light_basis(to_sun);
    let res = s.shadow_size as f32;
    let mut infos: Vec<CascadeInfo> = Vec::new();
    let mut prev = near;
    for &split in splits.iter().take(cascade_count) {
        let corners = slice_corners(cam, view, aspect, prev, split);
        let mut center = Vec3::ZERO;
        for c in corners.iter() {
            center += *c;
        }
        center /= 8.0;
        let mut radius = 0.0f32;
        for c in corners.iter() {
            radius = radius.max((*c - center).length());
        }
        radius = (radius * 8.0).ceil() / 8.0;
        let texel = 2.0 * radius / res;
        let mut cls = lview.transform_point3(center);
        cls.x = (cls.x / texel).floor() * texel;
        cls.y = (cls.y / texel).floor() * texel;
        let extra = 120.0f32.max(radius * 2.0);
        let near_d = -(cls.z + radius + extra);
        let far_d = -(cls.z - radius);
        let ortho = glam::camera::rh::proj::directx::orthographic(cls.x - radius, cls.x + radius, cls.y - radius, cls.y + radius, near_d, far_d);
        let vp = ortho * lview;
        infos.push(CascadeInfo {
            raw: CascadeRaw { view_proj: vp.to_cols_array_2d(), params: [texel, radius, 0.0, 0.0] },
            center_ls: cls,
            radius,
            extra,
        });
        prev = split;
    }

    let mut opaque_list: Vec<(MeshId, InstRaw)> = Vec::new();
    let mut outline_list: Vec<(MeshId, InstRaw)> = Vec::new();
    let mut trans_list: Vec<(f32, MeshId, InstRaw)> = Vec::new();
    let mut water_list: Vec<(MeshId, InstRaw)> = Vec::new();
    let mut glass_list: Vec<(MeshId, InstRaw)> = Vec::new();
    let mut shadow_lists: [Vec<(MeshId, InstRaw)>; CASCADES] = Default::default();
    let mut visible = 0u32;
    let mut culled = 0u32;
    let global_outline = env.outline;

    let mut consider = |mesh: MeshId, model: Mat4, tint: [f32; 4], emissive: f32, fl: u32, b: &MeshBounds| {
        let sx = model.x_axis.truncate().length();
        let sy = model.y_axis.truncate().length();
        let sz = model.z_axis.truncate().length();
        let mut r = b.radius * sx.max(sy).max(sz);
        if fl & flags::WIND != 0 {
            r *= 1.15;
        }
        let c = model.transform_point3(b.center);
        let raw = InstRaw {
            m: model.to_cols_array_2d(),
            tint,
            extra: [emissive, fl as f32, 0.0, 0.0],
        };
        let is_water = fl & flags::WATER != 0;
        let faded = fl & flags::FADE != 0 && fl & flags::GLASS == 0;
        if fl & flags::CAST_SHADOW != 0 && !is_water && (tint[3] > 0.5 || faded) {
            for (ci, info) in infos.iter().enumerate() {
                let ls = lview.transform_point3(c);
                let dx = (ls.x - info.center_ls.x).abs();
                let dy = (ls.y - info.center_ls.y).abs();
                let z_hi = info.center_ls.z + info.radius + info.extra;
                let z_lo = info.center_ls.z - info.radius;
                if dx <= info.radius + r && dy <= info.radius + r && ls.z - r <= z_hi && ls.z + r >= z_lo {
                    shadow_lists[ci].push((mesh, raw));
                }
            }
        }
        if !sphere_visible(&planes, c, r) {
            culled += 1;
            return;
        }
        visible += 1;
        if is_water {
            water_list.push((mesh, raw));
        } else if fl & flags::GLASS != 0 {
            let mut gr = raw;
            gr.extra[2] = r;
            glass_list.push((mesh, gr));
        } else if faded {
            opaque_list.push((mesh, raw));
        } else if tint[3] < 0.995 {
            let d = (c - eye).length();
            trans_list.push((d, mesh, raw));
        } else {
            opaque_list.push((mesh, raw));
            let want = fl & flags::OUTLINE != 0 || global_outline > 0.0;
            if want && fl & flags::UNLIT == 0 {
                let w = if global_outline > 0.0 { global_outline } else { 2.5 };
                let mut o = raw;
                o.extra[3] = w;
                outline_list.push((mesh, o));
            }
        }
    };

    for inst in frame.instances.iter() {
        let Some(b) = bounds.get(&inst.mesh) else { continue };
        let model = Mat4::from_cols_array_2d(&inst.model);
        consider(inst.mesh, model, inst.tint, inst.emissive, inst.flags, b);
    }

    let mut particles: Vec<PartRaw> = Vec::new();
    let mut part_sort: Vec<(f32, PartRaw)> = Vec::new();
    for (i, p) in frame.particles.iter().enumerate() {
        let pos = Vec3::from(p.pos);
        match p.shape {
            shapes::CUBE | shapes::SHARD => {
                let mesh = if p.shape == shapes::CUBE { MESH_CUBE } else { MESH_SHARD };
                let Some(b) = bounds.get(&mesh) else { continue };
                let seed = i as f32 * 1.618;
                let axis = Vec3::new(seed.sin(), (seed * 1.3).cos(), (seed * 0.7).sin() + 0.3).normalize_or(Vec3::Y);
                let rot = glam::Quat::from_axis_angle(axis, p.rot);
                let stretch = if p.shape == shapes::SHARD { Vec3::new(0.6, 1.4, 0.6) } else { Vec3::ONE };
                let model = Mat4::from_scale_rotation_translation(stretch * p.size.max(0.001), rot, pos);
                consider(mesh, model, p.color, p.emissive, flags::RECEIVE_SHADOW, b);
            }
            _ => {
                if !sphere_visible(&planes, pos, p.size * 2.0) {
                    continue;
                }
                let d = (pos - eye).length();
                part_sort.push((
                    d,
                    PartRaw {
                        pos_size: [p.pos[0], p.pos[1], p.pos[2], p.size],
                        vel_rot: [p.vel[0], p.vel[1], p.vel[2], p.rot],
                        color: p.color,
                        extra: [p.emissive, p.shape as f32, i as f32, 0.0],
                    },
                ));
            }
        }
    }
    part_sort.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    particles.extend(part_sort.into_iter().map(|x| x.1));

    if let Some(level) = env.water_level {
        if bounds.contains_key(&MESH_WATER_GRID) {
            let snap = 8.0;
            let cx = (eye.x / snap).floor() * snap;
            let cz = (eye.z / snap).floor() * snap;
            let model = Mat4::from_translation(Vec3::new(cx, level, cz));
            let wc = env.water_color;
            let raw = InstRaw { m: model.to_cols_array_2d(), tint: [wc[0], wc[1], wc[2], 1.0], extra: [0.0, flags::WATER as f32, 0.0, 0.0] };
            water_list.push((MESH_WATER_GRID, raw));
        }
    }

    let mut instances: Vec<InstRaw> = Vec::with_capacity(opaque_list.len() * 2 + trans_list.len() + water_list.len());
    let mut emit_sorted = |list: &mut Vec<(MeshId, InstRaw)>, out: &mut Vec<InstRaw>| -> Vec<Batch> {
        list.sort_by_key(|x| x.0);
        let mut batches: Vec<Batch> = Vec::new();
        for (mesh, raw) in list.iter() {
            let idx = out.len() as u32;
            out.push(*raw);
            match batches.last_mut() {
                Some(b) if b.mesh == *mesh => b.count += 1,
                _ => batches.push(Batch { mesh: *mesh, first: idx, count: 1 }),
            }
        }
        batches
    };
    let opaque = emit_sorted(&mut opaque_list, &mut instances);
    let outline = emit_sorted(&mut outline_list, &mut instances);
    let water = emit_sorted(&mut water_list, &mut instances);
    let glass = emit_sorted(&mut glass_list, &mut instances);
    let mut shadow: [Vec<Batch>; CASCADES] = Default::default();
    for ci in 0..CASCADES {
        shadow[ci] = emit_sorted(&mut shadow_lists[ci], &mut instances);
    }
    trans_list.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut trans: Vec<Batch> = Vec::new();
    for (_, mesh, raw) in trans_list.iter() {
        let idx = instances.len() as u32;
        instances.push(*raw);
        match trans.last_mut() {
            Some(b) if b.mesh == *mesh => b.count += 1,
            _ => trans.push(Batch { mesh: *mesh, first: idx, count: 1 }),
        }
    }

    let mut lights = [[0.0f32; 8]; MAX_LIGHTS];
    let mut lsorted: Vec<&playset_scene::PointLight> = frame.lights.iter().filter(|l| l.intensity > 0.0 && l.range > 0.0).collect();
    lsorted.retain(|l| sphere_visible(&planes, Vec3::from(l.pos), l.range));
    lsorted.sort_by(|a, b| {
        let da = (Vec3::from(a.pos) - eye).length() / a.intensity.max(1e-3).sqrt();
        let db = (Vec3::from(b.pos) - eye).length() / b.intensity.max(1e-3).sqrt();
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });
    let lc = lsorted.len().min(MAX_LIGHTS);
    for (i, l) in lsorted.iter().take(lc).enumerate() {
        lights[i] = [l.pos[0], l.pos[1], l.pos[2], l.range, l.color[0], l.color[1], l.color[2], l.intensity];
    }

    let mut shadow_mats = [[[0.0f32; 4]; 4]; 3];
    let mut cascade_texel = [1.0f32; 4];
    let mut cascades = [CascadeRaw { view_proj: Mat4::IDENTITY.to_cols_array_2d(), params: [0.0; 4] }; CASCADES];
    for (i, info) in infos.iter().enumerate() {
        shadow_mats[i] = info.raw.view_proj;
        cascade_texel[i] = info.raw.params[0];
        cascades[i] = info.raw;
    }

    let w = s.width.max(1) as f32;
    let h = s.height.max(1) as f32;
    let has_water = env.water_level.is_some();
    let globals = GlobalsRaw {
        view_proj: view_proj.to_cols_array_2d(),
        view: view.to_cols_array_2d(),
        proj: proj.to_cols_array_2d(),
        inv_view_proj: view_proj.inverse().to_cols_array_2d(),
        inv_proj: proj.inverse().to_cols_array_2d(),
        shadow_mats,
        cam_pos: [eye.x, eye.y, eye.z, frame.time],
        sun_dir: [to_sun.x, to_sun.y, to_sun.z, env.sun_intensity.max(0.0) * sun_scale],
        sun_color: [env.sun_color[0], env.sun_color[1], env.sun_color[2], env.toon.clamp(0.0, 1.0)],
        sky_zenith: [env.sky_zenith[0], env.sky_zenith[1], env.sky_zenith[2], env.clouds.clamp(0.0, 1.0)],
        sky_horizon: [env.sky_horizon[0], env.sky_horizon[1], env.sky_horizon[2], env.stars.clamp(0.0, 1.0)],
        ground: [env.ground[0], env.ground[1], env.ground[2], ambient],
        fog_color: [env.fog_color[0], env.fog_color[1], env.fog_color[2], env.fog_density.max(0.0)],
        fog: [env.fog_start.max(0.0), env.fog_height_falloff, env.water_level.unwrap_or(0.0), if has_water { 1.0 } else if env.open_below && env.deep_space { -1.0 } else { 0.0 }],
        water_color: [env.water_color[0], env.water_color[1], env.water_color[2], env.ao.clamp(0.0, 2.0)],
        screen: [w, h, 1.0 / w, 1.0 / h],
        splits: [splits[0], splits[1], splits[2], if cascade_count > 0 { shadow_dist } else { 0.0 }],
        shadow: [1.0 / res, 0.0, 0.035, cascade_count as f32],
        cascade_texel,
        misc: [lc as f32, env.outline, cam.far.max(1.0), if s.ssao { env.ao.clamp(0.0, 1.0) } else { 0.0 }],
        grade: [env.exposure, env.saturation, env.contrast, env.vignette],
        lights,
    };

    Prepared {
        globals,
        cascades,
        cascade_count,
        instances,
        opaque,
        outline,
        trans,
        water,
        glass,
        shadow,
        particles,
        view_proj,
        visible,
        culled,
    }
}
