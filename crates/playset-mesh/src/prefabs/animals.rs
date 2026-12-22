use super::characters::{blush, eyes, face_point, mouth};
use super::*;
use glam::Quat;

const HIP: f32 = 0.3;
const SHOULDER: f32 = 0.6;
const NECK: f32 = 0.69;

struct Fur {
    main: Vec3,
    belly: Vec3,
    paw: Vec3,
    arm: Vec3,
    leg: Vec3,
    belly_w: f32,
    feet: Vec3,
}

impl Fur {
    fn new(main: Vec3, belly: Vec3) -> Fur {
        Fur { main, belly, paw: main, arm: main, leg: main, belly_w: 0.38, feet: Vec3::ONE }
    }
}

struct Head {
    c: Vec3,
    r: f32,
}

fn soft(c: Vec3) -> Look {
    Look::smooth(c).rough(0.75)
}

fn base(m: &mut Model, f: &Fur, hr: f32, head_scale: Vec3) -> Head {
    base_with(m, f, hr, head_scale, None)
}

fn base_with(m: &mut Model, f: &Fur, hr: f32, head_scale: Vec3, mask: Option<Vec3>) -> Head {
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.115 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(capsule(0.078, 0.14, 6, 2), Xf::at(x, 0.2, 0.0), soft(f.leg));
        m.add(uv_sphere(0.092, 7, 5), Xf::at(x, 0.06, 0.035).s(f.feet.x, 0.72 * f.feet.y, 1.35 * f.feet.z), soft(f.paw));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    let prof = [(0.0, 0.25), (0.19, 0.26), (0.255, 0.34), (0.262, 0.45), (0.225, 0.58), (0.14, 0.69), (0.0, 0.73)];
    let body = lathe(&prof, 11, false, false);
    let bw = f.belly_w;
    let (belly, back) = body.split(|cen, n| n.z > bw && cen.y < 0.64 && cen.y > 0.27);
    m.add_geo(&back, soft(f.main));
    m.add_geo(&belly, soft(f.belly));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.225 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(capsule(0.064, 0.15, 6, 2), Xf::at(x + 0.04 * side, SHOULDER - 0.1, 0.01).rz(14.0 * side), soft(f.arm));
        m.add(uv_sphere(0.074, 6, 4), Xf::at(x + 0.065 * side, SHOULDER - 0.2, 0.025), soft(f.paw));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    let c0 = v3(0.0, NECK + hr * 0.78, 0.02);
    let head = uv_sphere(hr, 12, 9).xf(Xf::atv(c0).sv(head_scale));
    match mask {
        Some(mc) => {
            let (low, rest) = head.split(move |cen, n| n.z > 0.15 && cen.y < c0.y - 0.04 * hr / 0.36 && n.y > -0.85);
            m.add_geo(&rest, soft(f.main));
            m.add_geo(&low, soft(mc));
        }
        None => {
            m.add_geo(&head, soft(f.main));
        }
    }
    Head { c: c0, r: hr }
}

fn on_head(h: &Head, x: f32, y: f32, z: f32) -> (Vec3, Vec3) {
    let d = v3(x, y, z).normalize();
    (h.c + d * h.r, d)
}

fn pointed_ear(m: &mut Model, h: &Head, side: f32, outer: Vec3, inner: Vec3, tip: Option<Vec3>, len: f32, width: f32, splay: f32) {
    let (p, d) = on_head(h, 0.52 * side, 0.82, -0.08);
    let dir = (d + v3(splay * side, 0.25, 0.0)).normalize();
    let q = Quat::from_rotation_arc(Vec3::Y, dir) * Quat::from_rotation_y(-side * 0.35);
    let g = cone(width, len, 4).xf(Xf::id().ry(45.0).s(1.0, 1.0, 0.42));
    let at = Xf::atv(p - dir * 0.04).rq(q);
    match tip {
        Some(tc) => {
            let (t, rest) = g.split(|cen, _| cen.y > len * 0.52);
            m.add(rest, at, soft(outer));
            m.add(t, at, soft(tc));
        }
        None => {
            m.add(g, at, soft(outer));
        }
    }
    m.add(cone(width * 0.6, len * 0.72, 3).xf(Xf::id().s(1.0, 1.0, 0.3)), at.tl(0.0, 0.03, width * 0.2), soft(inner).no_occ());
}

fn round_ear(m: &mut Model, h: &Head, side: f32, outer: Vec3, inner: Vec3, r: f32) {
    let (p, d) = on_head(h, 0.6 * side, 0.74, -0.06);
    let q = Quat::from_rotation_arc(Vec3::Z, (d * v3(0.4, 0.3, 0.0) + Vec3::Z).normalize());
    m.add(uv_sphere(r, 8, 5), Xf::atv(p + d * r * 0.25).rq(q).s(1.0, 1.0, 0.6), soft(outer));
    m.add(uv_sphere(r * 0.6, 6, 4), Xf::atv(p + d * r * 0.25 + q * v3(0.0, 0.0, r * 0.42)).rq(q).s(1.0, 1.0, 0.3), soft(inner).no_occ());
}

fn muzzle(m: &mut Model, h: &Head, y: f32, r: f32, col: Vec3, stretch: Vec3) -> Vec3 {
    let (p, n) = face_point(h.c, h.r, 0.0, y);
    let at = p - n * r * 0.35;
    m.add(uv_sphere(r, 9, 6), Xf::atv(at).s(stretch.x, stretch.y, stretch.z), soft(col));
    at + v3(0.0, 0.0, r * stretch.z)
}

fn tail_lathe(m: &mut Model, at: Vec3, dir: Vec3, len: f32, fat: f32, curl: f32, col: Vec3, tip: Option<Vec3>) {
    m.part("tail", at);
    let prof: Vec<(f32, f32)> = [0.0f32, 0.12, 0.35, 0.6, 0.82, 1.0].iter().map(|&t| ((t * std::f32::consts::PI).sin().max(0.0).powf(0.8) * fat + if t == 0.0 { fat * 0.35 } else { 0.0 }, t * len)).collect();
    let g = lathe(&prof, 8, true, false).map(move |p| {
        let t = p.y / len;
        v3(p.x, p.y, p.z + curl * t * t)
    });
    let q = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
    let x = Xf::atv(at).rq(q);
    match tip {
        Some(tc) => {
            let (t, rest) = g.split(move |cen, _| cen.y > len * 0.72);
            m.add(rest, x, soft(col));
            m.add(t, x, soft(tc));
        }
        None => {
            m.add(g, x, soft(col));
        }
    }
}

fn finish(mut m: Model, size: Vec3) -> Prefab {
    m.ao_strength = 0.72;
    m.anim.stride = 0.55;
    m.anim.run_speed = 4.2;
    m.socket("head", v3(0.0, 1.4, 0.0));
    let r = 0.3;
    let h = 1.3;
    m.finish(Rig::Biped, ColliderHint::Capsule { half_height: h * 0.5 - r, radius: r, center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}

fn std_eyes(m: &mut Model, h: &Head) {
    eyes(m, h.c, h.r, 0.135, 0.03, 0.068, c(pal::EYE));
}

pub fn fox(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xf0833a);
    let white = cx.col("belly", 0xfff4e4);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0x4a3126);
    let mut f = Fur::new(main, white);
    f.paw = dark;
    f.leg = shade(main, 0.9);
    let h = base_with(&mut m, &f, 0.36, v3(1.08, 0.97, 1.0), Some(white));
    for side in [1.0f32, -1.0] {
        pointed_ear(&mut m, &h, side, main, white, Some(dark), 0.3, 0.13, 0.1);
    }
    let (p, n) = face_point(h.c, h.r, 0.0, -0.11);
    let snout = cone(0.12, 0.18, 8).xf(Xf::id().s(1.0, 1.0, 0.72)).xf(Xf::atv(p - n * 0.05).rx(90.0));
    let (upper, lower) = snout.split(|_, nn| nn.y > 0.2);
    m.add_geo(&upper, soft(main));
    m.add_geo(&lower, soft(white));
    m.add(uv_sphere(0.045, 6, 4), Xf::atv(p + v3(0.0, 0.01, 0.115)).s(1.3, 0.9, 0.9), Look::smooth(c(pal::EYE)).rough(0.3));
    std_eyes(&mut m, &h);
    blush(&mut m, h.c, h.r, 0.22, -0.1, main);
    m.part("tail", v3(0.0, HIP + 0.1, -0.22));
    let path: Vec<Vec3> = (0..8)
        .map(|i| {
            let t = i as f32 / 7.0;
            v3(0.3 * t * t, HIP + 0.06 + 0.5 * t.powf(1.3), -0.2 - 0.34 * t + 0.12 * t * t * t)
        })
        .collect();
    let radii = [0.05, 0.12, 0.165, 0.185, 0.18, 0.15, 0.09, 0.015];
    m.add(tube(&path[..6], &radii[..6], 8), Xf::id(), soft(main));
    m.add(tube(&path[5..], &radii[5..], 8), Xf::id(), soft(white));
    finish(m, size)
}

pub fn cat(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0x9ea7b8);
    let white = cx.col("belly", 0xf7f4ef);
    let size = cx.size();
    let mut m = cx.model();
    let pink = c(0xf2a2ad);
    let stripe = shade(main, 0.68);
    let mut f = Fur::new(main, white);
    f.paw = white;
    let h = base(&mut m, &f, 0.36, v3(1.08, 0.95, 1.0));
    for side in [1.0f32, -1.0] {
        pointed_ear(&mut m, &h, side, main, pink, None, 0.22, 0.12, 0.18);
    }
    for (i, x) in [-0.08f32, 0.0, 0.08].iter().enumerate() {
        let (p, d) = on_head(&h, *x, 0.92, 0.32 - i as f32 * 0.0);
        let q = Quat::from_rotation_arc(Vec3::Y, d);
        m.add(uv_sphere(0.035, 5, 3), Xf::atv(p).rq(q).s(0.7, 0.3, 2.4), soft(stripe).no_occ());
    }
    let mz = muzzle(&mut m, &h, -0.12, 0.09, white, v3(1.5, 0.85, 0.8));
    m.add(uv_sphere(0.03, 6, 4), Xf::atv(mz + v3(0.0, 0.025, -0.01)).s(1.3, 0.8, 0.8), Look::smooth(pink).rough(0.4));
    for side in [1.0f32, -1.0] {
        for k in [0.0f32, 1.0] {
            m.add(cube(v3(0.17, 0.008, 0.008)), Xf::atv(mz + v3(side * 0.16, -0.005 - k * 0.03, -0.04)).rz(side * (6.0 - k * 14.0)), Look::flat(c(0x5a5e66)).no_occ().no_ao());
        }
    }
    std_eyes(&mut m, &h);
    blush(&mut m, h.c, h.r, 0.22, -0.1, main);
    m.part("tail", v3(0.0, HIP + 0.1, -0.22));
    let path: Vec<Vec3> = (0..7)
        .map(|i| {
            let t = i as f32 / 6.0;
            let a = t * 2.4;
            v3(0.06 * (t * 5.0).sin(), HIP + 0.1 + 0.55 * (1.0 - a.cos()) * 0.6, -0.22 - 0.42 * a.sin().max(0.0) * 0.8 + 0.12 * t * t)
        })
        .collect();
    let radii: Vec<f32> = (0..7).map(|i| 0.05 - 0.004 * i as f32).collect();
    m.add(tube(&path, &radii, 6), Xf::id(), soft(main));
    m.add(uv_sphere(0.028, 5, 3), Xf::atv(path[6]), soft(main));
    finish(m, size)
}

pub fn dog(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xd9a066);
    let white = cx.col("belly", 0xfbf3e6);
    let size = cx.size();
    let mut m = cx.model();
    let ear = shade(main, 0.62);
    let f = Fur::new(main, white);
    let h = base(&mut m, &f, 0.36, v3(1.05, 0.97, 1.0));
    for side in [1.0f32, -1.0] {
        let (p, _) = on_head(&h, 0.86 * side, 0.32, -0.12);
        m.add(uv_sphere(0.13, 8, 5), Xf::atv(p + v3(0.03 * side, -0.12, 0.0)).rz(side * 18.0).s(0.42, 1.0, 0.72), soft(ear));
    }
    let (pp, pn) = face_point(h.c, h.r, -0.13, 0.08);
    let qq = Quat::from_rotation_arc(Vec3::Z, pn);
    m.add(uv_sphere(0.11, 7, 4), Xf::atv(pp - pn * 0.03).rq(qq).s(1.0, 1.05, 0.3), soft(ear).no_occ());
    let mz = muzzle(&mut m, &h, -0.12, 0.12, white, v3(1.25, 0.85, 0.85));
    m.add(uv_sphere(0.05, 7, 4), Xf::atv(mz + v3(0.0, 0.03, -0.01)).s(1.35, 0.9, 0.9), Look::smooth(c(pal::EYE)).rough(0.3));
    m.add(uv_sphere(0.04, 6, 4), Xf::atv(mz + v3(0.0, -0.065, -0.03)).s(0.9, 0.4, 1.0), Look::smooth(c(0xe86a7a)).no_occ());
    eyes(&mut m, h.c, h.r, 0.13, 0.06, 0.066, c(pal::EYE));
    m.part("body", v3(0.0, HIP, 0.0));
    m.add(torus(0.155, 0.032, 12, 4), Xf::at(0.0, NECK - 0.01, 0.0).rx(-8.0), Look::smooth(c(pal::RED)).rough(0.4));
    m.add(cylinder(0.045, 0.012, 8).centered(), Xf::at(0.0, NECK - 0.07, 0.19).rx(80.0), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3).no_occ());
    tail_lathe(&mut m, v3(0.0, HIP + 0.12, -0.22), v3(0.0, 1.0, -0.6), 0.26, 0.055, 0.0, main, None);
    finish(m, size)
}

pub fn bunny(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xf3ede6);
    let white = cx.col("belly", 0xffffff);
    let size = cx.size();
    let mut m = cx.model();
    let pink = c(0xf4a6b6);
    let mut f = Fur::new(main, white);
    f.feet = v3(1.1, 1.0, 1.25);
    let h = base(&mut m, &f, 0.36, v3(1.05, 0.97, 1.0));
    for side in [1.0f32, -1.0] {
        let (p, _) = on_head(&h, 0.32 * side, 0.92, -0.12);
        let x = Xf::atv(p + v3(0.0, 0.17, -0.02)).rz(-side * 10.0).rx(-12.0);
        m.add(capsule(0.075, 0.32, 7, 2).xf(Xf::id().s(1.0, 1.0, 0.5)), x, soft(main));
        m.add(capsule(0.045, 0.27, 5, 2).xf(Xf::id().s(1.0, 1.0, 0.3)), x.tl(0.0, -0.01, 0.026), soft(pink).no_occ());
    }
    let mz = muzzle(&mut m, &h, -0.1, 0.07, white, v3(1.6, 0.9, 0.7));
    m.add(uv_sphere(0.028, 6, 4), Xf::atv(mz + v3(0.0, 0.035, 0.0)).s(1.3, 0.8, 0.8), Look::smooth(pink).rough(0.4));
    m.add(cube(v3(0.05, 0.045, 0.012)), Xf::atv(mz + v3(0.0, -0.05, 0.0)), Look::flat(c(0xffffff)).no_occ());
    std_eyes(&mut m, &h);
    blush(&mut m, h.c, h.r, 0.22, -0.1, main);
    m.part("tail", v3(0.0, HIP + 0.08, -0.22));
    m.add(uv_sphere(0.125, 7, 5), Xf::at(0.0, HIP + 0.09, -0.27), soft(white));
    finish(m, size)
}

pub fn frog(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0x6cc04a);
    let belly = cx.col("belly", 0xe2f3a6);
    let size = cx.size();
    let mut m = cx.model();
    let mut f = Fur::new(main, belly);
    f.feet = v3(1.35, 0.8, 1.25);
    f.belly_w = 0.25;
    let h = base(&mut m, &f, 0.36, v3(1.18, 0.84, 1.02));
    for side in [1.0f32, -1.0] {
        let (p, d) = on_head(&h, 0.42 * side, 0.62, 0.3);
        let ec = p + d * 0.03;
        m.add(uv_sphere(0.125, 9, 6), Xf::atv(ec), soft(main));
        let front = ec + v3(0.0, 0.01, 0.1);
        m.add(uv_sphere(0.075, 9, 5), Xf::atv(front).s(1.0, 1.15, 0.55), Look::smooth(c(pal::EYE)).rough(0.15).no_occ().no_ao());
        m.add(ico(0.025, 0), Xf::atv(front + v3(0.025 * side, 0.035, 0.04)), Look::smooth(c(0xffffff)).rough(0.1).emit(0.4).no_occ().no_ao());
    }
    mouth(&mut m, h.c, h.r * 1.01, -0.12, 0.16, c(0x2d5a2a));
    blush(&mut m, h.c, h.r, 0.26, -0.08, main);
    for side in [1.0f32, -1.0] {
        let (p, _) = on_head(&h, 0.22 * side, -0.02, 0.98);
        m.add(uv_sphere(0.012, 4, 3), Xf::atv(p + v3(0.0, 0.0, 0.01)), Look::smooth(c(0x2d5a2a)).no_occ());
    }
    finish(m, size)
}

pub fn bear(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0x9a6a45);
    let tan = cx.col("belly", 0xe3c08e);
    let size = cx.size();
    let mut m = cx.model();
    let mut f = Fur::new(main, tan);
    f.feet = v3(1.1, 1.0, 1.1);
    let h = base(&mut m, &f, 0.37, v3(1.08, 0.97, 1.0));
    for side in [1.0f32, -1.0] {
        round_ear(&mut m, &h, side, main, tan, 0.11);
    }
    let mz = muzzle(&mut m, &h, -0.12, 0.13, tan, v3(1.3, 0.9, 0.75));
    m.add(uv_sphere(0.05, 7, 4), Xf::atv(mz + v3(0.0, 0.035, -0.01)).s(1.4, 0.85, 0.9), Look::smooth(c(pal::EYE)).rough(0.3));
    mouth(&mut m, mz - v3(0.0, 0.0, 0.1), 0.1, -0.035, 0.035, c(0x4a3126));
    std_eyes(&mut m, &h);
    blush(&mut m, h.c, h.r, 0.23, -0.1, main);
    m.part("tail", v3(0.0, HIP + 0.08, -0.22));
    m.add(uv_sphere(0.085, 6, 4), Xf::at(0.0, HIP + 0.09, -0.27), soft(main));
    finish(m, size)
}

pub fn penguin(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0x354260);
    let white = cx.col("belly", 0xf8f8f4);
    let size = cx.size();
    let mut m = cx.model();
    let orange = c(0xf5a23a);
    let mut f = Fur::new(main, white);
    f.paw = orange;
    f.leg = main;
    f.feet = v3(1.25, 0.7, 1.2);
    f.belly_w = 0.05;
    let hr = 0.35;
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.11 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(capsule(0.07, 0.1, 6, 2), Xf::at(x, 0.2, 0.0), soft(main));
        m.add(uv_sphere(0.092, 7, 5), Xf::at(x, 0.05, 0.05).ry(side * 12.0).s(1.25, 0.55, 1.5), soft(orange));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    let prof = [(0.0, 0.22), (0.2, 0.23), (0.275, 0.33), (0.28, 0.45), (0.24, 0.58), (0.15, 0.69), (0.0, 0.73)];
    let body = lathe(&prof, 11, false, false);
    let (belly, back) = body.split(|cen, n| n.z > -0.3 && cen.y < 0.66);
    m.add_geo(&back, soft(main));
    m.add_geo(&belly, soft(white));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.25 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(uv_sphere(0.12, 7, 5), Xf::at(x + 0.03 * side, SHOULDER - 0.13, -0.01).rz(side * 16.0).s(0.32, 1.0, 0.62), soft(main));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    let hc = v3(0.0, NECK + hr * 0.78, 0.02);
    let head = uv_sphere(hr, 12, 9).xf(Xf::atv(hc).s(1.04, 0.97, 1.0));
    let (face, crown) = head.split(move |cen, n| n.z > 0.2 && cen.y < hc.y + 0.13 && n.y < 0.75);
    m.add_geo(&crown, soft(main));
    m.add_geo(&face, soft(white));
    let h = Head { c: hc, r: hr };
    let (p, n) = face_point(hc, hr, 0.0, -0.06);
    m.add(cone(0.065, 0.15, 6).xf(Xf::id().s(1.0, 1.0, 0.7)), Xf::atv(p - n * 0.02).rx(80.0), Look::smooth(orange).rough(0.45));
    std_eyes(&mut m, &h);
    blush(&mut m, hc, hr, 0.22, -0.1, white);
    m.part("tail", v3(0.0, HIP + 0.02, -0.22));
    m.add(cone(0.08, 0.16, 4).xf(Xf::id().s(1.0, 1.0, 0.4)), Xf::at(0.0, HIP - 0.02, -0.24).rx(-125.0), soft(main));
    finish(m, size)
}

pub fn duck(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xf7cf45);
    let belly = cx.col_opt("belly").unwrap_or_else(|| mix(main, c(0xffffff), 0.45));
    let size = cx.size();
    let mut m = cx.model();
    let orange = c(0xf29a2e);
    let mut f = Fur::new(main, belly);
    f.paw = orange;
    f.leg = orange;
    f.feet = v3(1.3, 0.7, 1.3);
    f.belly_w = 0.3;
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.11 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(cylinder(0.035, 0.24, 6), Xf::at(x, 0.05, 0.0), Look::smooth(orange).rough(0.5));
        m.add(uv_sphere(0.092, 7, 5), Xf::at(x, 0.04, 0.06).ry(side * 10.0).s(1.3, 0.45, 1.55), soft(orange));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    let prof = [(0.0, 0.24), (0.2, 0.25), (0.27, 0.34), (0.27, 0.46), (0.22, 0.6), (0.13, 0.7), (0.0, 0.73)];
    let body = lathe(&prof, 11, false, false);
    let (b1, back) = body.split(|cen, n| n.z > 0.3 && cen.y < 0.62);
    m.add_geo(&back, soft(main));
    m.add_geo(&b1, soft(f.belly));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.25 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(uv_sphere(0.13, 7, 5), Xf::at(x + 0.02 * side, SHOULDER - 0.1, -0.04).rz(side * 30.0).rx(20.0).s(0.32, 0.8, 0.95), soft(shade(main, 0.94)));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    let hr = 0.35;
    let hc = v3(0.0, NECK + hr * 0.78, 0.02);
    m.add(uv_sphere(hr, 12, 9), Xf::atv(hc).s(1.02, 1.0, 1.0), soft(main));
    let h = Head { c: hc, r: hr };
    let (p, n) = face_point(hc, hr, 0.0, -0.1);
    m.add(uv_sphere(0.12, 9, 5), Xf::atv(p + n * 0.035).s(1.25, 0.34, 1.05), Look::smooth(orange).rough(0.45));
    for (i, a) in [-22.0f32, 0.0, 22.0].iter().enumerate() {
        let (tp, d) = on_head(&h, a.to_radians().sin() * 0.3, 1.0, -0.05);
        m.add(cone(0.035, 0.12 + 0.03 * (i == 1) as i32 as f32, 4), Xf::atv(tp - d * 0.02).rq(Quat::from_rotation_arc(Vec3::Y, (d + v3(0.0, 0.0, -0.5)).normalize())).rz(-*a), soft(main));
    }
    std_eyes(&mut m, &h);
    blush(&mut m, hc, hr, 0.22, -0.07, main);
    m.part("tail", v3(0.0, HIP + 0.1, -0.22));
    m.add(cone(0.09, 0.18, 4).xf(Xf::id().s(1.0, 1.0, 0.45)), Xf::at(0.0, HIP + 0.12, -0.24).rx(-55.0), soft(main));
    finish(m, size)
}

pub fn pig(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xf6a8b4);
    let belly = cx.col("belly", 0xfac3cb);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0xe07f90);
    let mut f = Fur::new(main, belly);
    f.paw = dark;
    let h = base(&mut m, &f, 0.37, v3(1.08, 0.96, 1.0));
    for side in [1.0f32, -1.0] {
        let (p, d) = on_head(&h, 0.55 * side, 0.78, 0.05);
        let q = Quat::from_rotation_arc(Vec3::Y, (d + v3(0.0, -0.1, 0.55)).normalize());
        m.add(cone(0.11, 0.2, 3).xf(Xf::id().s(1.0, 1.0, 0.35)), Xf::atv(p - d * 0.02).rq(q), soft(main));
    }
    let (p, n) = face_point(h.c, h.r, 0.0, -0.1);
    let q = Quat::from_rotation_arc(Vec3::Y, n);
    m.add(cylinder(0.1, 0.09, 12), Xf::atv(p - n * 0.04).rq(q).s(1.15, 1.0, 0.85), Look::smooth(dark).rough(0.6));
    for side in [1.0f32, -1.0] {
        m.add(uv_sphere(0.024, 5, 3), Xf::atv(p + n * 0.05 + v3(0.04 * side, 0.0, 0.0)).s(0.8, 1.2, 0.5), Look::smooth(c(0x8a3d4c)).no_occ().no_ao());
    }
    eyes(&mut m, h.c, h.r, 0.14, 0.07, 0.062, c(pal::EYE));
    blush(&mut m, h.c, h.r, 0.24, -0.06, main);
    m.part("tail", v3(0.0, HIP + 0.12, -0.24));
    let path: Vec<Vec3> = (0..9)
        .map(|i| {
            let t = i as f32 / 8.0;
            let a = t * std::f32::consts::TAU * 1.3;
            v3(0.07 * a.sin(), HIP + 0.13 + 0.07 * (1.0 - a.cos()) + 0.05 * t, -0.24 - 0.16 * t)
        })
        .collect();
    m.add(tube(&path, &[0.032, 0.03, 0.028, 0.026, 0.024, 0.022, 0.02, 0.018, 0.016], 5), Xf::id(), soft(main));
    finish(m, size)
}

pub fn panda(cx: &mut Ctx) -> Prefab {
    let main = cx.col("color", 0xf7f6f2);
    let black = cx.col("accent", 0x2a2a30);
    let size = cx.size();
    let mut m = cx.model();
    let mut f = Fur::new(main, main);
    f.paw = black;
    f.arm = black;
    f.leg = black;
    f.feet = v3(1.1, 1.0, 1.1);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.115 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(capsule(0.085, 0.14, 6, 2), Xf::at(x, 0.2, 0.0), soft(black));
        m.add(uv_sphere(0.095, 7, 5), Xf::at(x, 0.06, 0.035).s(1.1, 0.72, 1.4), soft(black));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    let prof = [(0.0, 0.25), (0.2, 0.26), (0.27, 0.34), (0.275, 0.45), (0.235, 0.58), (0.145, 0.69), (0.0, 0.73)];
    let body = lathe(&prof, 11, false, false);
    let (band, rest) = body.split(|cen, _| cen.y > 0.56);
    m.add_geo(&rest, soft(main));
    m.add_geo(&band, soft(black));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.23 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(capsule(0.072, 0.15, 6, 2), Xf::at(x + 0.04 * side, SHOULDER - 0.1, 0.01).rz(14.0 * side), soft(black));
        m.add(uv_sphere(0.08, 6, 4), Xf::at(x + 0.065 * side, SHOULDER - 0.2, 0.025), soft(black));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    let hr = 0.37;
    let hc = v3(0.0, NECK + hr * 0.78, 0.02);
    m.add(uv_sphere(hr, 12, 9), Xf::atv(hc).s(1.1, 0.95, 1.0), soft(main));
    let h = Head { c: hc, r: hr };
    for side in [1.0f32, -1.0] {
        round_ear(&mut m, &h, side, black, black, 0.115);
        let (p, n) = face_point(hc, hr, 0.14 * side, 0.02);
        let q = Quat::from_rotation_arc(Vec3::Z, n);
        m.add(uv_sphere(0.1, 8, 5), Xf::atv(p - n * 0.035).rq(q).rz(side * 35.0).s(0.8, 1.15, 0.35), soft(black).no_occ());
    }
    eyes(&mut m, hc, hr * 1.04, 0.14, 0.03, 0.06, c(0x111116));
    let mz = muzzle(&mut m, &h, -0.13, 0.11, main, v3(1.3, 0.85, 0.8));
    m.add(uv_sphere(0.045, 7, 4), Xf::atv(mz + v3(0.0, 0.035, -0.01)).s(1.4, 0.8, 0.9), Look::smooth(black).rough(0.3));
    blush(&mut m, hc, hr, 0.25, -0.12, main);
    m.part("tail", v3(0.0, HIP + 0.08, -0.22));
    m.add(uv_sphere(0.065, 6, 4), Xf::at(0.0, HIP + 0.08, -0.27), soft(main));
    finish(m, size)
}
