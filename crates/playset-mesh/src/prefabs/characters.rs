use super::*;
use glam::Quat;

pub(crate) fn face_point(center: Vec3, r: f32, x: f32, y: f32) -> (Vec3, Vec3) {
    let z = (r * r - x * x - y * y).max(0.0).sqrt();
    let n = v3(x, y, z).normalize();
    (center + n * r, n)
}

pub(crate) fn eyes(m: &mut Model, head: Vec3, r: f32, spread: f32, y: f32, size: f32, col: Vec3) {
    for side in [-1.0f32, 1.0] {
        let (p, n) = face_point(head, r, spread * side, y);
        let q = Quat::from_rotation_arc(Vec3::Z, n);
        m.add(uv_sphere(size, 10, 8), Xf::atv(p - n * size * 0.2).rq(q).s(0.78, 1.18, 0.42), Look::smooth(col).rough(0.15).no_occ().no_ao());
        let hp = p + q * v3(size * 0.28 * side, size * 0.45, size * 0.3);
        m.add(ico(size * 0.32, 1), Xf::atv(hp), Look::smooth(c(0xffffff)).rough(0.1).emit(0.4).no_occ().no_ao());
    }
}

pub(crate) fn blush(m: &mut Model, head: Vec3, r: f32, spread: f32, y: f32, skin: Vec3) {
    for side in [-1.0f32, 1.0] {
        let (p, n) = face_point(head, r, spread * side, y);
        let q = Quat::from_rotation_arc(Vec3::Z, n);
        m.add(uv_sphere(r * 0.16, 8, 5), Xf::atv(p - n * r * 0.035).rq(q).s(1.25, 0.8, 0.3), Look::smooth(mix(skin, c(pal::BLUSH), 0.75)).no_occ());
    }
}

pub(crate) fn mouth(m: &mut Model, head: Vec3, r: f32, y: f32, w: f32, col: Vec3) {
    let (p, n) = face_point(head, r, 0.0, y);
    let q = Quat::from_rotation_arc(Vec3::Z, n);
    let path: Vec<Vec3> = (0..5)
        .map(|i| {
            let t = i as f32 / 4.0 * 2.0 - 1.0;
            p + q * v3(t * w, (t * t - 1.0) * w * 0.45, -r * 0.01 * t * t)
        })
        .collect();
    m.add(tube(&path, &[w * 0.16], 4), Xf::id(), Look::flat(col).rough(0.5).no_occ().no_ao());
}

pub(crate) struct Body {
    pub skin: Vec3,
    pub shirt: Vec3,
    pub pants: Vec3,
    pub shoes: Vec3,
    pub sleeve: Vec3,
    pub hand: Vec3,
    pub head_r: f32,
    pub head_y: f32,
}

pub(crate) const HIP: f32 = 0.42;
pub(crate) const SHOULDER: f32 = 0.77;
pub(crate) const NECK: f32 = 0.84;

pub(crate) fn chibi(m: &mut Model, b: &Body, draw_head: bool) {
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.105 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(capsule(0.085, 0.4, 8, 3), Xf::at(x, 0.27, 0.0), Look::smooth(b.pants));
        m.add(capsule(0.095, 0.3, 8, 3).xf(Xf::id().rx(90.0).s(1.0, 0.82, 1.0)), Xf::at(x, 0.085, 0.035), Look::smooth(b.shoes).rough(0.5));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    let prof = [(0.0, 0.35), (0.2, 0.36), (0.235, 0.44), (0.235, 0.56), (0.205, 0.7), (0.15, 0.8), (0.07, 0.865), (0.0, 0.875)];
    m.add(lathe(&prof, 14, false, false), Xf::id(), Look::smooth(b.shirt));
    m.add(lathe(&[(0.243, 0.455), (0.248, 0.48), (0.243, 0.505)], 14, false, false), Xf::id(), Look::smooth(c(0x5b3a22)).rough(0.5));
    m.add(bevel_box(v3(0.09, 0.07, 0.03), 0.012), Xf::at(0.0, 0.48, 0.245), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3).no_occ());
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.245 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(capsule(0.072, 0.34, 8, 3), Xf::at(x + 0.03 * side, SHOULDER - 0.13, 0.0).rz(8.0 * side), Look::smooth(b.sleeve));
        m.add(uv_sphere(0.082, 8, 6), Xf::at(x + 0.055 * side, SHOULDER - 0.3, 0.01), Look::smooth(b.hand));
    }
    if draw_head {
        m.part("head", v3(0.0, NECK, 0.0));
        m.add(uv_sphere(b.head_r, 16, 11), Xf::at(0.0, b.head_y, 0.0), Look::smooth(b.skin).rough(0.55));
    }
}

fn biped_finish(mut m: Model, height: f32, size: Vec3) -> Prefab {
    m.anim.stride = 0.75;
    m.anim.run_speed = 4.5;
    let r = 0.32;
    m.finish(Rig::Biped, ColliderHint::Capsule { half_height: (height * 0.5 - r).max(0.0), radius: r, center: v3(0.0, height * 0.5, 0.0) }, 0, size)
}

pub fn hero(cx: &mut Ctx) -> Prefab {
    let shirt = cx.col("color", pal::BLUE);
    let hair = cx.col("hair", pal::HAIR);
    let skin = cx.col("skin", pal::SKIN);
    let scarf = cx.col("scarf", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let hy = 1.13;
    let hr = 0.335;
    let b = Body { skin, shirt, pants: c(0x5a4a3c), shoes: c(0x6b3f24), sleeve: shirt, hand: skin, head_r: hr, head_y: hy };
    chibi(&mut m, &b, true);
    let head = v3(0.0, hy, 0.0);
    m.add(hemisphere(hr * 1.06, 14, 5), Xf::atv(head + v3(0.0, 0.005, -0.012)).rx(-24.0), Look::smooth(hair).rough(0.7));
    let tufts = [(-0.16f32, 0.27f32, 0.2f32, 30.0f32, -20.0f32), (0.0, 0.31, 0.22, 18.0, 0.0), (0.16, 0.26, 0.2, 30.0, 20.0), (-0.09, 0.33, 0.0, -10.0, -10.0), (0.1, 0.33, -0.05, -20.0, 12.0)];
    for (x, y, z, tilt, roll) in tufts {
        m.add(cone(0.11, 0.24, 6).xf(Xf::id().s(1.0, 1.0, 0.75)), Xf::atv(head + v3(x, y - 0.06, z)).rx(tilt - 15.0).rz(-roll), Look::smooth(hair).rough(0.7));
    }
    for (i, x) in [-0.15f32, -0.05, 0.06, 0.16].iter().enumerate() {
        let (p, n) = face_point(head, hr * 1.02, *x, 0.2 - (i % 2) as f32 * 0.02);
        let q = Quat::from_rotation_arc(Vec3::Y, -n * 0.4 - Vec3::Y);
        m.add(cone(0.075, 0.17, 5), Xf::atv(p + v3(0.0, 0.07, -0.02)).rq(q).s(1.0, 1.0, 0.6), Look::smooth(hair).rough(0.7));
    }
    eyes(&mut m, head, hr, 0.12, -0.03, 0.058, c(pal::EYE));
    blush(&mut m, head, hr, 0.2, -0.1, skin);
    mouth(&mut m, head, hr, -0.14, 0.035, c(0x7a3030));
    m.part("body", v3(0.0, HIP, 0.0));
    m.add(torus(0.155, 0.055, 14, 6), Xf::at(0.0, 0.84, 0.0).rx(-8.0), Look::smooth(scarf).rough(0.8));
    m.part("cape", v3(0.0, 0.84, -0.13));
    let tail = thick_surface(|u, v| v3((u - 0.5) * 0.16 * (1.0 - v * 0.3), -v * 0.38, -0.03 - v * 0.1 + (v * 3.0).sin() * 0.02), 2, 4, 0.04);
    m.add(tail, Xf::at(0.06, 0.84, -0.13).rz(-8.0), Look::smooth(scarf).rough(0.8));
    m.part("body", v3(0.0, HIP, 0.0));
    m.socket("hand_r", v3(-0.3, SHOULDER - 0.3, 0.0));
    m.socket("head", v3(0.0, 1.5, 0.0));
    biped_finish(m, 1.5, size)
}

pub fn knight(cx: &mut Ctx) -> Prefab {
    let cloth = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let steel = c(0xc3cad3);
    let dark = c(0x7c8594);
    let skin = c(pal::SKIN);
    let hy = 1.13;
    let hr = 0.33;
    let b = Body { skin, shirt: steel, pants: dark, shoes: c(0x5b616c), sleeve: steel, hand: c(0x6b4a30), head_r: hr, head_y: hy };
    chibi(&mut m, &b, true);
    let ml = |cc: Vec3| Look::smooth(cc).metal(0.75).rough(0.32);
    m.part("body", v3(0.0, HIP, 0.0));
    let tab = thick_surface(|u, v| v3((u - 0.5) * 0.3, 0.8 - v * 0.42, 0.205 + (u - 0.5).powi(2) * -0.25 + v * 0.03), 3, 3, 0.03);
    m.add(tab, Xf::id(), Look::smooth(cloth).rough(0.8));
    m.add(cube(v3(0.04, 0.2, 0.012)), Xf::at(0.0, 0.62, 0.238), Look::flat(c(pal::GOLD)).metal(0.7).no_occ());
    m.add(cube(v3(0.14, 0.04, 0.012)), Xf::at(0.0, 0.66, 0.238), Look::flat(c(pal::GOLD)).metal(0.7).no_occ());
    let head = v3(0.0, hy, 0.0);
    m.part("head", v3(0.0, NECK, 0.0));
    m.add(hemisphere(hr * 1.1, 14, 5), Xf::atv(head + v3(0.0, -0.02, -0.01)).rx(-16.0), ml(steel));
    m.add(lathe(&[(hr * 1.12, -0.03), (hr * 1.14, 0.0), (hr * 1.12, 0.03)], 14, false, false), Xf::atv(head + v3(0.0, 0.02, 0.0)).rx(-16.0), ml(dark));
    m.add(cube(v3(0.05, 0.2, 0.05)), Xf::atv(head + v3(0.0, 0.07, hr * 1.06)), ml(dark));
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.08, 0.22, 0.22), 0.03), Xf::atv(head + v3(side * hr * 0.98, -0.12, 0.08)), ml(steel));
    }
    for i in 0..4 {
        let t = i as f32 / 3.0;
        m.add(ico(0.1 - 0.015 * i as f32, 1), Xf::atv(head + v3(0.0, hr * 1.05 + 0.05 + t * 0.05, 0.05 - t * 0.28)).s(0.6, 1.0, 1.3), Look::smooth(cloth).rough(0.8));
    }
    eyes(&mut m, head, hr, 0.115, -0.05, 0.055, c(pal::EYE));
    blush(&mut m, head, hr, 0.19, -0.12, skin);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        m.part(name, v3(0.245 * side, SHOULDER, 0.0));
        m.add(hemisphere(0.12, 10, 3), Xf::at(0.27 * side, SHOULDER - 0.02, 0.0).rz(-20.0 * side), ml(steel));
    }
    m.part("arm_l", v3(0.245, SHOULDER, 0.0));
    let sh = v3(0.38, SHOULDER - 0.28, 0.04);
    let shield: Vec<Vec2> = (0..20)
        .map(|i| {
            let t = i as f32 / 20.0 * std::f32::consts::TAU;
            let r = if t.sin() < 0.0 { 0.26 + 0.07 * (-t.sin()).powf(3.0) } else { 0.26 };
            Vec2::new(t.cos() * 0.24, t.sin() * r)
        })
        .collect();
    m.add(bevel_extrude(&shield, 0.06, 0.02), Xf::atv(sh).ry(90.0), Look::flat(cloth).rough(0.6).jit(0.02));
    m.add(lathe(&[(0.0, 0.0), (0.07, 0.0), (0.06, 0.03), (0.0, 0.05)], 10, false, false), Xf::atv(sh + v3(0.03, 0.0, 0.0)).rz(-90.0), ml(c(pal::GOLD)));
    m.part("arm_r", v3(-0.245, SHOULDER, 0.0));
    let hand = v3(-0.3, SHOULDER - 0.3, 0.01);
    m.add(cube(v3(0.06, 0.06, 0.2)), Xf::atv(hand + v3(0.0, 0.0, 0.0)), ml(c(pal::GOLD)));
    m.add(cylinder(0.025, 0.12, 6).centered(), Xf::atv(hand + v3(0.0, 0.0, -0.07)).rx(90.0), Look::flat(c(0x5b3a22)));
    let blade: Vec<Vec2> = vec![Vec2::new(-0.04, 0.0), Vec2::new(0.04, 0.0), Vec2::new(0.04, 0.5), Vec2::new(0.0, 0.58), Vec2::new(-0.04, 0.5)];
    m.add(bevel_extrude(&blade, 0.025, 0.008), Xf::atv(hand + v3(0.0, 0.0, 0.03)).rx(90.0).rz(90.0), ml(c(0xe6ecf2)));
    m.socket("hand_r", hand);
    m.socket("head", v3(0.0, 1.55, 0.0));
    biped_finish(m, 1.5, size)
}

pub fn robot(cx: &mut Ctx) -> Prefab {
    let accent = cx.col("color", pal::ORANGE);
    let glow = cx.col("glow", 0x5ff2ff);
    let size = cx.size();
    let mut m = cx.model();
    let white = c(0xeef1f4);
    let grey = c(0x6d7684);
    let ml = |cc: Vec3| Look::smooth(cc).metal(0.3).rough(0.35);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.12 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(cylinder(0.06, 0.3, 8), Xf::at(x, 0.12, 0.0), ml(grey));
        m.add(bevel_box(v3(0.17, 0.12, 0.25), 0.04), Xf::at(x, 0.06, 0.03), Look::flat(accent).rough(0.4));
        m.add(ico(0.07, 1), Xf::at(x, 0.4, 0.0), ml(grey));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    m.add(bevel_box(v3(0.5, 0.42, 0.38), 0.1), Xf::at(0.0, 0.63, 0.0), Look::flat(white).rough(0.35).jit(0.0));
    m.add(bevel_box(v3(0.36, 0.08, 0.3), 0.03), Xf::at(0.0, 0.41, 0.0), ml(grey));
    m.add(bevel_box(v3(0.2, 0.14, 0.03), 0.02), Xf::at(0.0, 0.65, 0.19), Look::flat(c(0x26303e)).rough(0.2));
    for (i, cc) in [glow, c(pal::YELLOW), accent].iter().enumerate() {
        m.add(cylinder(0.022, 0.02, 8), Xf::at(-0.05 + i as f32 * 0.05, 0.65, 0.2).rx(90.0), Look::flat(*cc).emit(2.0).no_occ().no_ao());
    }
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.3 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(ico(0.085, 1), Xf::at(x, SHOULDER, 0.0), Look::flat(accent).rough(0.4).jit(0.0));
        m.add(cylinder(0.045, 0.28, 8), Xf::at(x + 0.02 * side, SHOULDER - 0.32, 0.0), ml(grey));
        m.add(bevel_box(v3(0.12, 0.13, 0.12), 0.04), Xf::at(x + 0.02 * side, SHOULDER - 0.36, 0.0), Look::flat(white).rough(0.35).jit(0.0));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    m.add(cylinder(0.07, 0.08, 8), Xf::at(0.0, 0.84, 0.0), ml(grey));
    let hc = v3(0.0, 1.12, 0.0);
    m.add(bevel_box(v3(0.62, 0.5, 0.5), 0.14), Xf::atv(hc), Look::flat(white).rough(0.35).jit(0.0));
    m.add(bevel_box(v3(0.48, 0.32, 0.04), 0.06), Xf::atv(hc + v3(0.0, -0.01, 0.245)), Look::flat(c(0x1b2230)).rough(0.15));
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.1, 0.13, 0.03), 0.04), Xf::atv(hc + v3(0.1 * side, 0.01, 0.27)), Look::flat(glow).emit(2.5).no_occ().no_ao());
        m.add(cylinder(0.08, 0.06, 10).centered(), Xf::atv(hc + v3(0.33 * side, 0.0, 0.0)).rz(90.0), Look::flat(accent).rough(0.4));
    }
    m.add(cube(v3(0.12, 0.025, 0.03)), Xf::atv(hc + v3(0.0, -0.09, 0.27)), Look::flat(glow).emit(2.0).no_occ().no_ao());
    m.add(cylinder(0.018, 0.2, 6), Xf::atv(hc + v3(0.0, 0.24, 0.0)), ml(grey));
    m.add(ico(0.05, 1), Xf::atv(hc + v3(0.0, 0.46, 0.0)), Look::flat(c(pal::RED)).emit(1.5).no_occ().no_ao());
    m.socket("head", v3(0.0, 1.5, 0.0));
    biped_finish(m, 1.5, size)
}

pub fn wizard(cx: &mut Ctx) -> Prefab {
    let robe = cx.col("color", pal::PURPLE);
    let size = cx.size();
    let mut m = cx.model();
    let skin = c(pal::SKIN);
    let trim = c(pal::GOLD);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.1 * side;
        m.part(name, v3(x, HIP, 0.0));
        m.add(capsule(0.08, 0.4, 8, 3), Xf::at(x, 0.27, 0.0), Look::smooth(shade(robe, 0.7)));
        m.add(capsule(0.09, 0.3, 8, 3).xf(Xf::id().rx(90.0).s(1.0, 0.8, 1.0)), Xf::at(x, 0.08, 0.05), Look::smooth(c(0x5b3a22)));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    m.add(lathe(&[(0.0, 0.2), (0.3, 0.2), (0.32, 0.24), (0.26, 0.45), (0.22, 0.62), (0.15, 0.8), (0.06, 0.87), (0.0, 0.88)], 14, false, false), Xf::id(), Look::smooth(robe).rough(0.8));
    m.add(lathe(&[(0.305, 0.2), (0.33, 0.235), (0.32, 0.265)], 14, false, false), Xf::id(), Look::smooth(trim).metal(0.6).rough(0.35));
    m.add(lathe(&[(0.255, 0.46), (0.262, 0.49), (0.255, 0.52)], 14, false, false), Xf::id(), Look::smooth(trim).metal(0.6).rough(0.35));
    let hr = 0.32;
    let hy = 1.1;
    let head = v3(0.0, hy, 0.0);
    m.part("head", v3(0.0, NECK, 0.0));
    m.add(uv_sphere(hr, 16, 11), Xf::atv(head), Look::smooth(skin).rough(0.55));
    let beard = lathe(&[(0.0, -0.36), (0.07, -0.3), (0.17, -0.12), (0.22, 0.0), (0.0, 0.02)], 10, false, false);
    m.add(beard, Xf::atv(head + v3(0.0, -0.1, 0.17)).rx(-18.0).s(1.0, 1.0, 0.75), Look::smooth(c(0xf1f0ec)).rough(0.9));
    m.add(uv_sphere(0.06, 8, 6), Xf::atv(head + v3(0.0, -0.06, hr - 0.01)), Look::smooth(shade(skin, 0.92)));
    eyes(&mut m, head, hr, 0.115, 0.0, 0.05, c(pal::EYE));
    for side in [-1.0f32, 1.0] {
        let (p, _) = face_point(head, hr, 0.115 * side, 0.09);
        m.add(capsule(0.025, 0.12, 6, 2), Xf::atv(p + v3(0.0, 0.0, 0.02)).rz(90.0 + side * 12.0), Look::smooth(c(0xf1f0ec)).no_occ());
    }
    let brim = lathe(&[(0.0, 0.0), (0.5, 0.0), (0.52, 0.02), (0.48, 0.05), (0.0, 0.06)], 16, false, false);
    m.add(brim, Xf::atv(head + v3(0.0, 0.17, 0.0)).rx(-6.0), Look::smooth(robe).rough(0.8));
    let hat: Vec<Vec3> = (0..6).map(|i| {
        let t = i as f32 / 5.0;
        head + v3(0.0, 0.2 + t * 0.62, -t * t * 0.28)
    }).collect();
    let radii: Vec<f32> = (0..6).map(|i| 0.3 * (1.0 - i as f32 / 5.0).max(0.03)).collect();
    m.add(tube(&hat, &radii, 12), Xf::id(), Look::smooth(robe).rough(0.8));
    m.add(lathe(&[(0.3, 0.0), (0.31, 0.04), (0.29, 0.08)], 14, false, false), Xf::atv(head + v3(0.0, 0.22, 0.0)), Look::smooth(trim).metal(0.6).rough(0.35));
    m.add(bevel_extrude(&star_poly(5, 0.07, 0.03), 0.02, 0.006), Xf::atv(head + v3(0.08, 0.45, 0.18)).rx(-20.0), Look::flat(c(pal::YELLOW)).emit(1.0).no_occ());
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.24 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        m.add(lathe(&[(0.07, 0.0), (0.12, -0.3), (0.0, -0.31)], 10, false, false), Xf::at(x + 0.03 * side, SHOULDER, 0.0).rz(8.0 * side), Look::smooth(robe).rough(0.8));
        m.add(uv_sphere(0.075, 8, 6), Xf::at(x + 0.06 * side, SHOULDER - 0.33, 0.01), Look::smooth(skin));
    }
    m.part("arm_r", v3(-0.24, SHOULDER, 0.0));
    let hand = v3(-0.3, SHOULDER - 0.33, 0.01);
    m.add(lathe(&[(0.03, -0.7), (0.035, 0.0), (0.03, 0.45)], 6, true, true), Xf::atv(hand), Look::flat(c(pal::WOOD_DARK)));
    m.add(ico(0.09, 1), Xf::atv(hand + v3(0.0, 0.53, 0.0)), Look::flat(c(0x5ff2ff)).emit(2.5).rough(0.1).no_occ().no_ao());
    m.socket("muzzle", hand + v3(0.0, 0.53, 0.0));
    m.socket("head", v3(0.0, 1.95, 0.0));
    biped_finish(m, 1.6, size)
}

pub fn slime(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x67d35f);
    let size = cx.size();
    let mut m = cx.model();
    m.part("body", Vec3::ZERO);
    let prof = [(0.0, 0.0), (0.4, 0.0), (0.5, 0.06), (0.53, 0.18), (0.49, 0.36), (0.37, 0.53), (0.2, 0.66), (0.07, 0.72), (0.0, 0.73)];
    m.add(lathe(&prof, 18, false, false), Xf::id(), Look::smooth(col).rough(0.18).metal(0.05));
    m.add(lathe(&[(0.0, 0.0), (0.52, 0.0), (0.54, 0.035), (0.0, 0.04)], 18, false, false), Xf::id(), Look::smooth(shade(col, 0.8)).rough(0.3));
    let head = v3(0.0, 0.3, 0.0);
    let hr = 0.5;
    eyes(&mut m, head, hr, 0.15, 0.02, 0.075, c(pal::EYE));
    blush(&mut m, head, hr, 0.27, -0.07, col);
    mouth(&mut m, head, hr, -0.1, 0.045, c(0x2a4a20));
    m.add(uv_sphere(0.07, 10, 6), Xf::at(-0.2, 0.55, 0.18).rz(40.0).s(1.6, 0.8, 0.6), Look::smooth(c(0xffffff)).emit(0.5).rough(0.1).no_occ().no_ao());
    m.add(uv_sphere(0.035, 8, 5), Xf::at(-0.3, 0.45, 0.25), Look::smooth(c(0xffffff)).emit(0.5).rough(0.1).no_occ().no_ao());
    m.socket("head", v3(0.0, 0.85, 0.0));
    m.finish(Rig::Bobber, ColliderHint::Sphere { radius: 0.45, center: v3(0.0, 0.42, 0.0) }, 0, size)
}

pub fn bat(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x6b4fa0);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.9;
    let center = v3(0.0, cy, 0.0);
    let wing = shade(col, 0.7);
    m.part("body", center);
    m.add(uv_sphere(0.3, 14, 10), Xf::atv(center), Look::smooth(col).rough(0.7));
    m.add(uv_sphere(0.2, 12, 8), Xf::atv(center + v3(0.0, -0.08, 0.14)).s(1.0, 0.8, 0.7), Look::smooth(shade(col, 1.35)).rough(0.7));
    for side in [-1.0f32, 1.0] {
        m.add(cone(0.1, 0.24, 6).xf(Xf::id().s(1.0, 1.0, 0.5)), Xf::atv(center + v3(0.15 * side, 0.2, 0.0)).rz(-side * 22.0), Look::smooth(col).rough(0.7));
        m.add(cone(0.05, 0.15, 5).xf(Xf::id().s(1.0, 1.0, 0.4)), Xf::atv(center + v3(0.155 * side, 0.22, 0.04)).rz(-side * 22.0), Look::smooth(c(pal::PINK)).rough(0.7).no_occ());
        m.add(cone(0.022, 0.06, 4), Xf::atv(center + v3(0.06 * side, -0.13, 0.25)).rx(180.0), Look::flat(c(pal::WHITE)).no_occ());
        m.add(capsule(0.03, 0.12, 6, 2), Xf::atv(center + v3(0.08 * side, -0.32, 0.0)), Look::smooth(wing));
    }
    eyes(&mut m, center, 0.3, 0.1, 0.02, 0.06, c(pal::EYE));
    blush(&mut m, center, 0.3, 0.17, -0.07, col);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "wing_l" } else { "wing_r" };
        let piv = center + v3(0.24 * side, 0.03, -0.02);
        m.part(name, piv);
        let pts: Vec<Vec2> = vec![
            Vec2::new(0.0, 0.08),
            Vec2::new(0.28, 0.18),
            Vec2::new(0.62, 0.12),
            Vec2::new(0.55, -0.02),
            Vec2::new(0.44, -0.12),
            Vec2::new(0.34, -0.04),
            Vec2::new(0.24, -0.16),
            Vec2::new(0.14, -0.06),
            Vec2::new(0.0, -0.12),
        ];
        let pts: Vec<Vec2> = pts.iter().map(|p| Vec2::new(p.x * side, p.y)).collect();
        m.add(extrude(&pts, 0.03), Xf::atv(piv).rx(-90.0).rx(80.0), Look::flat(wing).rough(0.8).jit(0.04));
        m.add(cylinder(0.018, 0.3, 4).centered(), Xf::atv(piv + v3(0.14 * side, 0.0, 0.0)).rz(90.0).ry(side * -10.0), Look::flat(shade(col, 0.6)));
    }
    m.anim.flap_rate = 13.0;
    m.anim.bob = 0.12;
    m.finish(Rig::Flyer, ColliderHint::Sphere { radius: 0.35, center }, 0, size)
}

pub fn chicken(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xfaf6ee);
    let size = cx.size();
    let mut m = cx.model();
    let orange = c(0xf2a02e);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.08 * side;
        m.part(name, v3(x, 0.25, 0.0));
        m.add(cylinder(0.022, 0.22, 5), Xf::at(x, 0.03, 0.0), Look::flat(orange));
        for k in [-1.0f32, 0.0, 1.0] {
            m.add(cube(v3(0.03, 0.025, 0.11)), Xf::at(x + k * 0.025, 0.015, 0.04).ry(k * 30.0), Look::flat(orange));
        }
    }
    m.part("body", v3(0.0, 0.25, 0.0));
    let bc = v3(0.0, 0.42, -0.02);
    m.add(uv_sphere(0.24, 14, 10), Xf::atv(bc).s(1.0, 0.95, 1.2), Look::smooth(col).rough(0.8));
    for (i, a) in [-25.0f32, 0.0, 25.0].iter().enumerate() {
        m.add(uv_sphere(0.07, 8, 6), Xf::atv(bc + v3(a.to_radians().sin() * 0.06, 0.2 + i as f32 * 0.0, -0.26)).rz(*a).rx(-35.0).s(0.6, 1.6, 0.6), Look::smooth(col).rough(0.8));
    }
    m.part("head", v3(0.0, 0.58, 0.1));
    let head = v3(0.0, 0.7, 0.13);
    m.add(uv_sphere(0.15, 12, 9), Xf::atv(head), Look::smooth(col).rough(0.8));
    m.add(cone(0.055, 0.12, 6).xf(Xf::id().s(1.0, 1.0, 0.8)), Xf::atv(head + v3(0.0, -0.02, 0.13)).rx(90.0), Look::smooth(c(pal::YELLOW)).rough(0.5));
    for (i, z) in [0.05f32, -0.02, -0.09].iter().enumerate() {
        m.add(uv_sphere(0.045 - i as f32 * 0.005, 8, 6), Xf::atv(head + v3(0.0, 0.15 - i as f32 * 0.01, *z)), Look::smooth(c(pal::RED)).rough(0.6));
    }
    m.add(uv_sphere(0.035, 8, 6), Xf::atv(head + v3(0.0, -0.1, 0.11)).s(0.8, 1.3, 0.8), Look::smooth(c(pal::RED)).rough(0.6));
    eyes(&mut m, head, 0.15, 0.075, 0.03, 0.03, c(pal::EYE));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let piv = bc + v3(0.2 * side, 0.06, 0.0);
        m.part(name, piv);
        m.add(uv_sphere(0.1, 10, 6), Xf::atv(piv + v3(0.04 * side, -0.06, -0.02)).rx(20.0).s(0.45, 0.85, 1.3), Look::smooth(shade(col, 0.93)).rough(0.8));
    }
    m.anim.stride = 0.35;
    m.anim.run_speed = 3.0;
    m.finish(Rig::Biped, ColliderHint::Capsule { half_height: 0.15, radius: 0.25, center: v3(0.0, 0.42, 0.0) }, 0, size)
}

pub(crate) fn quad_legs(m: &mut Model, xs: f32, zf: f32, zb: f32, top: f32, r: f32, col: Vec3, hoof: Vec3) {
    for (name, x, z) in [("leg_fl", xs, zf), ("leg_fr", -xs, zf), ("leg_bl", xs, zb), ("leg_br", -xs, zb)] {
        m.part(name, v3(x, top, z));
        m.add(lathe(&[(r, 0.1), (r * 1.08, top + 0.05)], 8, false, true), Xf::at(x, 0.0, z), Look::smooth(col));
        m.add(lathe(&[(r * 1.05, 0.0), (r * 1.1, 0.03), (r * 1.02, 0.11)], 8, true, true), Xf::at(x, 0.0, z), Look::flat(hoof));
    }
}

pub fn cow(cx: &mut Ctx) -> Prefab {
    let spot = cx.col("color", 0x2a2a2e);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let white = c(0xf5f3ee);
    let pink = c(0xf2a7a7);
    quad_legs(&mut m, 0.24, 0.42, -0.45, 0.62, 0.085, white, c(0x3a3030));
    m.part("body", v3(0.0, 0.85, 0.0));
    let body = capsule(0.42, 1.45, 14, 4).xf(Xf::at(0.0, 0.88, -0.02).rx(90.0).s(1.0, 1.0, 0.92));
    let sp = s;
    let (spots, rest) = body.split(|cen, _| noise3(cen * 3.2, sp) > 0.18);
    m.add_geo(&rest, Look::flat(white).rough(0.8).jit(0.0).sm());
    m.add_geo(&spots, Look::flat(spot).rough(0.8).jit(0.0).sm());
    m.add(uv_sphere(0.12, 10, 6), Xf::at(0.0, 0.5, -0.25).s(1.0, 0.7, 1.0), Look::smooth(pink));
    m.part("tail", v3(0.0, 1.05, -0.75));
    m.add(cylinder(0.025, 0.5, 5), Xf::at(0.0, 0.6, -0.8).rx(8.0), Look::flat(white));
    m.add(ico(0.06, 1), Xf::at(0.0, 0.58, -0.81).s(1.0, 1.6, 1.0), Look::flat(spot));
    m.part("head", v3(0.0, 1.05, 0.62));
    let head = v3(0.0, 1.18, 0.85);
    m.add(uv_sphere(0.28, 14, 10), Xf::atv(head).s(1.0, 1.0, 1.05), Look::smooth(white).rough(0.8));
    m.add(bevel_box(v3(0.42, 0.24, 0.24), 0.1), Xf::atv(head + v3(0.0, -0.13, 0.2)), Look::flat(pink).rough(0.6).jit(0.0));
    for side in [-1.0f32, 1.0] {
        m.add(uv_sphere(0.03, 6, 4), Xf::atv(head + v3(0.08 * side, -0.1, 0.325)), Look::smooth(c(0x8a4a4a)).no_occ());
        m.add(cone(0.05, 0.18, 6), Xf::atv(head + v3(0.16 * side, 0.2, -0.02)).rz(-side * 40.0), Look::smooth(c(pal::CREAM)));
        m.add(uv_sphere(0.09, 8, 6), Xf::atv(head + v3(0.29 * side, 0.08, -0.04)).rz(side * 30.0).s(1.4, 0.5, 0.9), Look::smooth(white));
    }
    m.add(uv_sphere(0.1, 8, 6), Xf::atv(head + v3(0.08, 0.18, 0.12)).s(1.0, 0.7, 0.6), Look::smooth(spot).no_occ());
    eyes(&mut m, head, 0.28, 0.12, 0.05, 0.045, c(pal::EYE));
    let _ = r;
    m.anim.stride = 0.9;
    m.anim.run_speed = 4.0;
    m.finish(Rig::Quadruped, ColliderHint::Box { half: v3(0.45, 0.7, 1.0), center: v3(0.0, 0.7, 0.05) }, 0, size)
}

pub fn sheep(cx: &mut Ctx) -> Prefab {
    let wool = cx.col("color", 0xf7f5ef);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let face = c(0x3b3438);
    quad_legs(&mut m, 0.18, 0.3, -0.3, 0.45, 0.055, face, c(0x26222a));
    m.part("body", v3(0.0, 0.75, 0.0));
    m.add(ico(1.0, 2).jag(0.07, 3.0, s), Xf::at(0.0, 0.75, 0.0).s(0.46, 0.4, 0.58), Look::flat(wool).rough(1.0).jit(0.04));
    m.add(ico(1.0, 1).jag(0.1, 3.0, s + 1), Xf::at(0.0, 1.05, 0.4).s(0.24, 0.2, 0.22), Look::flat(wool).rough(1.0).jit(0.04));
    m.part("tail", v3(0.0, 0.85, -0.55));
    m.add(ico(0.1, 1), Xf::at(0.0, 0.85, -0.58), Look::flat(wool).rough(1.0));
    m.part("head", v3(0.0, 0.9, 0.42));
    let head = v3(0.0, 0.92, 0.6);
    m.add(uv_sphere(0.19, 12, 9), Xf::atv(head).s(0.9, 1.0, 1.1), Look::smooth(face).rough(0.7));
    for side in [-1.0f32, 1.0] {
        m.add(uv_sphere(0.08, 8, 6), Xf::atv(head + v3(0.2 * side, 0.03, -0.04)).rz(side * -25.0).s(1.5, 0.45, 0.8), Look::smooth(face));
    }
    m.add(ico(1.0, 1).jag(0.1, 3.0, s + 2), Xf::atv(head + v3(0.0, 0.16, -0.02)).s(0.17, 0.1, 0.15), Look::flat(wool).rough(1.0));
    eyes(&mut m, head, 0.19, 0.085, 0.04, 0.042, c(0xffffff));
    m.anim.stride = 0.7;
    m.finish(Rig::Quadruped, ColliderHint::Box { half: v3(0.42, 0.55, 0.7), center: v3(0.0, 0.55, 0.0) }, 0, size)
}

pub fn ghost(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xf2f6ff);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    m.ao_strength = 0.6;
    let base = 0.3;
    m.part("body", v3(0.0, base, 0.0));
    let prof = [(0.48, 0.0), (0.5, 0.25), (0.49, 0.55), (0.43, 0.8), (0.3, 0.98), (0.14, 1.07), (0.0, 1.09)];
    let g = lathe(&prof, 20, true, false).map(|p| {
        let a = p.z.atan2(p.x);
        let k = (1.0 - p.y / 0.3).clamp(0.0, 1.0);
        v3(p.x, p.y + (a * 6.0).sin() * 0.07 * k - 0.07 * k, p.z)
    });
    m.add(g, Xf::at(0.0, base, 0.0), Look::smooth(col).rough(0.4).emit(0.25));
    let head = v3(0.0, base + 0.62, 0.0);
    eyes(&mut m, head, 0.47, 0.15, 0.04, 0.075, c(pal::EYE));
    let (p, n) = face_point(head, 0.47, 0.0, -0.13);
    m.add(uv_sphere(0.05, 8, 6), Xf::atv(p - n * 0.01).rq(Quat::from_rotation_arc(Vec3::Z, n)).s(0.9, 1.2, 0.4), Look::smooth(c(0x30303a)).no_occ().no_ao());
    blush(&mut m, head, 0.47, 0.25, -0.08, col);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let piv = v3(0.43 * side, base + 0.45, 0.05);
        m.part(name, piv);
        m.add(uv_sphere(0.11, 10, 7), Xf::atv(piv + v3(0.07 * side, -0.03, 0.04)).rz(side * 40.0).s(0.7, 1.4, 0.7), Look::smooth(col).rough(0.4).emit(0.25));
    }
    m.anim.flap_rate = 3.0;
    m.anim.bob = 0.12;
    m.finish(Rig::Flyer, ColliderHint::Capsule { half_height: 0.15, radius: 0.48, center: v3(0.0, base + 0.55, 0.0) }, 0, size).without_shadow_cast().with_flags(0)
}

pub fn golem(cx: &mut Ctx) -> Prefab {
    let rock = cx.col("color", 0x8b8478);
    let glow = cx.col("glow", pal::LAVA);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let rl = |cc: Vec3| Look::flat(cc).rough(0.95).jit(0.08);
    let gl = Look::flat(glow).emit(3.0).no_occ().no_ao().jit(0.05);
    let moss = c(pal::MOSS);
    let hip = 1.1;
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.42 * side;
        m.part(name, v3(x, hip, 0.0));
        m.add(ico(1.0, 1).jag(0.15, 1.3, s + 1), Xf::at(x, 0.7, 0.0).s(0.32, 0.42, 0.32), rl(vary(rock, r, 3.0, 0.05)));
        m.add(ico(1.0, 1).jag(0.15, 1.3, s + 2).map(|p| v3(p.x, p.y.max(-0.6), p.z)), Xf::at(x, 0.24, 0.08).s(0.4, 0.34, 0.5), rl(vary(rock, r, 3.0, 0.05)));
    }
    m.part("body", v3(0.0, hip, 0.0));
    m.add(ico(1.0, 1).jag(0.12, 1.2, s + 3), Xf::at(0.0, 1.35, 0.0).s(0.75, 0.42, 0.55), rl(shade(rock, 0.9)));
    let torso = ico(1.0, 1).jag(0.12, 1.2, s + 4).xf(Xf::at(0.0, 2.05, 0.0).s(1.05, 0.75, 0.75));
    let (top, rest) = torso.split(|cen, n| n.y > 0.6 && cen.y > 2.4);
    m.add_geo(&rest, rl(rock));
    m.add_geo(&top, Look::flat(moss).jit(0.06));
    m.add(ico(0.26, 1).jag(0.2, 2.0, s + 5), Xf::at(0.0, 2.0, 0.6).s(1.0, 1.0, 0.5), gl);
    for i in 0..4 {
        let a = (i as f32 * 90.0 + 45.0).to_radians();
        m.add(cube(v3(0.05, 0.3, 0.04)), Xf::at(a.cos() * 0.35, 2.0 + a.sin() * 0.3, 0.68).rz(i as f32 * 90.0 + 45.0), gl);
    }
    m.part("head", v3(0.0, 2.55, 0.15));
    let head = v3(0.0, 2.78, 0.3);
    m.add(ico(1.0, 1).jag(0.12, 1.3, s + 6), Xf::atv(head).s(0.42, 0.36, 0.38), rl(vary(rock, r, 3.0, 0.04)));
    m.add(cube(v3(0.62, 0.1, 0.2)), Xf::atv(head + v3(0.0, 0.14, 0.27)).rx(-15.0), rl(shade(rock, 0.75)));
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.12, 0.08, 0.06), 0.02), Xf::atv(head + v3(0.15 * side, 0.03, 0.36)).rz(side * -12.0), gl);
    }
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let sh = v3(0.95 * side, 2.35, 0.0);
        m.part(name, sh);
        let shoulder = ico(1.0, 1).jag(0.15, 1.3, s + 7).xf(Xf::atv(sh + v3(0.12 * side, 0.08, 0.0)).s(0.45, 0.4, 0.42));
        let (mt, mr) = shoulder.split(|_, n| n.y > 0.55);
        m.add_geo(&mr, rl(vary(rock, r, 3.0, 0.05)));
        m.add_geo(&mt, Look::flat(moss).jit(0.06));
        m.add(ico(1.0, 1).jag(0.15, 1.3, s + 8), Xf::atv(sh + v3(0.25 * side, -0.55, 0.0)).s(0.27, 0.45, 0.27), rl(vary(rock, r, 3.0, 0.05)));
        m.add(ico(1.0, 1).jag(0.15, 1.3, s + 9), Xf::atv(sh + v3(0.3 * side, -1.2, 0.05)).s(0.4, 0.4, 0.42), rl(vary(shade(rock, 0.92), r, 3.0, 0.05)));
        m.add(cube(v3(0.04, 0.2, 0.04)), Xf::atv(sh + v3(0.22 * side, -0.55, 0.26)).rz(side * 20.0), gl);
    }
    m.anim.stride = 1.6;
    m.anim.run_speed = 4.0;
    m.socket("head", v3(0.0, 3.4, 0.0));
    m.socket("core", v3(0.0, 2.0, 0.75));
    m.finish(Rig::Biped, ColliderHint::Capsule { half_height: 0.75, radius: 0.85, center: v3(0.0, 1.6, 0.0) }, 0, size)
}
