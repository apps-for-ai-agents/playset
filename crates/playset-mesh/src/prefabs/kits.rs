use super::characters::{eyes, quad_legs};
use super::*;
use glam::Quat;

fn stage(cx: &Ctx) -> i64 {
    cx.i("stage", 3).clamp(0, 3)
}

fn crop_finish(m: Model, size: Vec3) -> Prefab {
    m.finish(Rig::None, ColliderHint::None, flags::WIND, size)
}

fn sprout(m: &mut Model, r: &mut Rng, at: Vec3, k: f32) {
    for i in 0..2 {
        let a = i as f32 * 180.0 + r.sym(20.0);
        let leaf = ico(1.0, 0).xf(Xf::id().s(0.05, 0.012, 0.1).t(0.0, 0.0, 0.07));
        m.add(leaf, Xf::atv(at + v3(0.0, 0.1 * k, 0.0)).ry(a).rx(-25.0).su(k), Look::flat(c(0x7fcc4f)).no_occ());
    }
    m.add(cylinder(0.01, 0.1 * k, 4), Xf::atv(at), Look::flat(c(0x6fb04a)).no_occ());
}

pub fn wheat(cx: &mut Ctx) -> Prefab {
    let st = stage(cx);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = 9;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + r.sym(0.3);
        let d = if i == 0 { 0.0 } else { r.range(0.08, 0.22) };
        let at = v3(a.cos() * d, 0.0, a.sin() * d);
        if st == 0 {
            if i % 2 == 0 {
                sprout(&mut m, r, at, 1.0);
            }
            continue;
        }
        let h = [0.0, 0.35, 0.7, 0.85][st as usize] * r.range(0.85, 1.1);
        let green = c(0x7fbf4a);
        let gold = c(0xe8c25a);
        let stalk = match st {
            1 => green,
            2 => mix(green, gold, 0.35),
            _ => gold,
        };
        let tilt = r.sym(8.0);
        let yaw = r.range(0.0, 360.0);
        let x = Xf::atv(at).ry(yaw).rz(tilt);
        m.add(cylinder(0.012, h, 4), x, Look::flat(stalk).no_occ());
        let leaf = cone(0.03, h * 0.6, 3).xf(Xf::id().s(1.0, 1.0, 0.3));
        m.add(leaf, Xf::atv(at).ry(yaw + 90.0).rz(tilt + 25.0), Look::flat(shade(stalk, 0.9)).no_occ());
        if st >= 2 {
            let head = x.point(v3(0.0, h, 0.0));
            let hc = if st == 2 { mix(green, gold, 0.55) } else { c(0xf0cf6a) };
            m.add(lathe(&[(0.0, 0.0), (0.035, 0.04), (0.04, 0.12), (0.0, 0.2)], 5, false, false), Xf::atv(head).ry(yaw).rz(tilt), Look::flat(hc).no_occ());
        }
    }
    crop_finish(m, size)
}

pub fn carrot(cx: &mut Ctx) -> Prefab {
    let st = stage(cx);
    let item = cx.b("item", false);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let orange = c(0xf2862e);
    let leafc = c(0x5fb84a);
    if st == 0 && !item {
        sprout(&mut m, r, Vec3::ZERO, 0.8);
        return crop_finish(m, size);
    }
    let k = if item { 1.0 } else { [0.0, 0.45, 0.75, 1.0][st as usize] };
    let base = if item { v3(0.0, 0.07, 0.0) } else { Vec3::ZERO };
    let lean = if item { Quat::from_rotation_z(-1.45) } else { Quat::IDENTITY };
    let nl = if st >= 2 || item { 7 } else { 4 };
    for i in 0..nl {
        let a = i as f32 / nl as f32 * 360.0 + r.sym(15.0);
        let len = r.range(0.25, 0.4) * k;
        let path: Vec<Vec3> = (0..4)
            .map(|j| {
                let t = j as f32 / 3.0;
                let q = Quat::from_rotation_y(a.to_radians());
                q * v3(t * len * 0.35, t * len, 0.0)
            })
            .collect();
        let path: Vec<Vec3> = path.iter().map(|p| base + lean * (*p + v3(0.0, 0.04, 0.0))).collect();
        m.add(tube(&path, &[0.012, 0.01, 0.008, 0.004], 3), Xf::id(), Look::flat(leafc).no_occ());
        let tip = path[3];
        m.add(ico(1.0, 0).xf(Xf::id().s(0.04 * k + 0.01, 0.025, 0.06 * k + 0.01)), Xf::atv(tip).ry(a), Look::flat(shade(leafc, 1.1)).no_occ());
    }
    if st >= 2 || item {
        let body = lathe(&[(0.0, -0.32), (0.04, -0.22), (0.075, -0.05), (0.08, 0.04), (0.0, 0.06)], 8, false, false);
        let x = if item { Xf::atv(base).rq(lean) } else { Xf::at(0.0, 0.0, 0.0).su(if st == 2 { 0.7 } else { 1.0 }) };
        m.add(body, x, Look::flat(orange).jit(0.05));
    }
    if item {
        let col = m.auto_box();
        return m.finish(Rig::None, col, 0, size);
    }
    crop_finish(m, size)
}

pub fn pumpkin(cx: &mut Ctx) -> Prefab {
    let st = stage(cx);
    let col = cx.col("color", 0xf28a2e);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let leafc = c(0x5aa845);
    if st == 0 {
        sprout(&mut m, r, Vec3::ZERO, 1.0);
        return crop_finish(m, size);
    }
    let vine: Vec<Vec3> = (0..6).map(|i| {
        let t = i as f32 / 5.0;
        v3((t * 4.0).sin() * 0.15, 0.03, -0.1 + t * 0.6 - 0.3)
    }).collect();
    m.add(tube(&vine, &[0.02], 4), Xf::id(), Look::flat(c(0x6a9a3a)).no_occ());
    let leaves = if st == 1 { 3 } else { 4 };
    for i in 0..leaves {
        let p = vine[(i * 5 / leaves).min(5)];
        let a = r.range(0.0, 360.0);
        let leaf: Vec<Vec2> = (0..10).map(|k| {
            let t = k as f32 / 10.0 * std::f32::consts::TAU;
            let rr = 0.14 * (0.75 + 0.25 * (t * 5.0).cos());
            Vec2::new(t.cos() * rr, t.sin() * rr)
        }).collect();
        m.add(extrude(&leaf, 0.015), Xf::atv(p + v3(0.0, 0.1, 0.0)).ry(a).rx(-75.0), Look::flat(vary(leafc, r, 5.0, 0.06)).no_occ());
        m.add(cylinder(0.008, 0.1, 3), Xf::atv(p), Look::flat(c(0x6a9a3a)).no_occ());
    }
    if st >= 2 {
        let k = if st == 2 { 0.5 } else { 1.0 };
        let pc = if st == 2 { c(0x8cc04a) } else { col };
        let prof: Vec<(f32, f32)> = (0..=8).map(|j| {
            let t = j as f32 / 8.0;
            let a = t * std::f32::consts::PI;
            (if j == 0 || j == 8 { 0.0 } else { a.sin() * 0.36 }, -a.cos() * 0.24 + 0.24)
        }).collect();
        let ribs = 8.0f32;
        let rib = move |a: f32| 1.0 - 0.13 * (1.0 - (a * ribs * 0.5).sin().abs()).powi(2);
        let body = lathe(&prof, 24, false, false).map(move |p| {
            let a = p.z.atan2(p.x);
            let k = rib(a);
            v3(p.x * k, p.y * (0.96 + 0.04 * k), p.z * k)
        });
        let (crease, lobes) = body.split(move |cen, _| rib(cen.z.atan2(cen.x)) < 0.93);
        let at = Xf::at(0.05, 0.0, 0.1).su(k);
        m.add(lobes, at, Look::flat(pc).rough(0.5).jit(0.025));
        m.add(crease, at, Look::flat(shade(pc, 0.8)).rough(0.55).jit(0.02));
        m.add(lathe(&[(0.045, 0.0), (0.035, 0.1), (0.03, 0.14)], 5, false, true), Xf::at(0.05, 0.46 * k, 0.1).rz(-20.0), Look::flat(c(0x6b5a2a)));
    }
    crop_finish(m, size)
}

pub fn soil(cx: &mut Ctx) -> Prefab {
    let wet = cx.b("wet", false);
    let dims = cx.p.get("size").and_then(json_vec3).unwrap_or(v3(2.0, 0.2, 2.0));
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let base = if wet { c(0x4a3020) } else { c(pal::SOIL) };
    m.add(bevel_box(v3(dims.x, 0.16, dims.z), 0.05).jag(0.02, 2.0, s), Xf::at(0.0, 0.06, 0.0), Look::flat(base).jit(0.06).rough(if wet { 0.4 } else { 1.0 }));
    let rows = ((dims.z / 0.5).round() as usize).max(1);
    for k in 0..rows {
        let z = -dims.z * 0.5 + dims.z * (k as f32 + 0.5) / rows as f32;
        let ridge = capsule(0.13, dims.x - 0.1, 8, 2).xf(Xf::id().rz(90.0).s(1.0, 0.6, 1.0));
        m.add(ridge, Xf::at(0.0, 0.13, z), Look::flat(vary(shade(base, 1.12), r, 3.0, 0.05)).rough(if wet { 0.4 } else { 1.0 }));
    }
    m.socket("top", v3(0.0, 0.2, 0.0));
    m.finish(Rig::None, ColliderHint::Box { half: v3(dims.x * 0.5, 0.1, dims.z * 0.5), center: v3(0.0, 0.1, 0.0) }, 0, Vec3::ONE)
}

pub fn watering_can(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x3fa58c);
    let size = cx.size();
    let mut m = cx.model();
    let l = Look::flat(col).metal(0.5).rough(0.35).jit(0.02);
    m.add(lathe(&[(0.0, 0.0), (0.2, 0.0), (0.22, 0.03), (0.2, 0.38), (0.15, 0.42), (0.0, 0.43)], 14, false, false), Xf::id(), l);
    m.add(lathe(&[(0.205, 0.08), (0.212, 0.1), (0.205, 0.12)], 14, false, false), Xf::id(), Look::flat(shade(col, 0.75)).metal(0.5));
    let spout: Vec<Vec3> = (0..5).map(|i| {
        let t = i as f32 / 4.0;
        v3(0.0, 0.12 + t * 0.35, 0.15 + t * 0.32)
    }).collect();
    m.add(tube(&spout, &[0.045, 0.04, 0.035, 0.03, 0.03], 7), Xf::id(), l);
    m.add(lathe(&[(0.03, 0.0), (0.08, 0.09), (0.08, 0.1), (0.0, 0.11)], 10, false, false), Xf::atv(spout[4]).rx(60.0), Look::flat(c(pal::GOLD)).metal(0.7).rough(0.3));
    let handle: Vec<Vec3> = (0..7).map(|i| {
        let a = i as f32 / 6.0 * std::f32::consts::PI;
        v3(0.0, 0.42 + a.sin() * 0.16, -a.cos() * 0.17 - 0.02)
    }).collect();
    m.add(tube(&handle, &[0.025], 6), Xf::id(), l);
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn scarecrow(cx: &mut Ctx) -> Prefab {
    let shirt = cx.col("color", 0xc0473a);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let wood = Look::flat(c(pal::WOOD_DARK));
    let straw = c(0xe6c35c);
    m.add(cube(v3(0.1, 1.9, 0.1)), Xf::at(0.0, 0.95, 0.0), wood);
    m.add(cube(v3(1.5, 0.09, 0.09)), Xf::at(0.0, 1.35, 0.0), wood);
    m.add(lathe(&[(0.0, 0.95), (0.28, 0.98), (0.25, 1.2), (0.2, 1.45), (0.0, 1.48)], 10, false, false), Xf::id(), Look::flat(shirt).jit(0.06));
    for i in 0..4 {
        let y = 1.0 + i as f32 * 0.12;
        m.add(lathe(&[(0.265 - i as f32 * 0.015, y), (0.27 - i as f32 * 0.015, y + 0.03)], 10, false, false), Xf::id(), Look::flat(c(0x3a2c4a)).no_occ());
    }
    for side in [-1.0f32, 1.0] {
        m.add(lathe(&[(0.09, 0.0), (0.11, 0.5)], 7, true, true), Xf::at(side * 0.2, 1.35, 0.0).rz(-90.0 * side), Look::flat(shirt).jit(0.06));
        for k in 0..4 {
            let a = k as f32 * 90.0 + r.sym(20.0);
            m.add(cone(0.035, 0.2, 3), Xf::at(side * 0.7, 1.35, 0.0).rz(-90.0 * side).rx(a).rz(r.sym(25.0)), Look::flat(straw).no_occ());
        }
    }
    for k in 0..6 {
        let a = k as f32 * 60.0;
        let ar = (a as f32).to_radians();
        m.add(cone(0.04, 0.22, 3), Xf::at(ar.cos() * 0.18, 0.98, ar.sin() * 0.18).rx(180.0).rz(r.sym(15.0)), Look::flat(straw).no_occ());
    }
    let head = v3(0.0, 1.72, 0.0);
    m.add(uv_sphere(0.24, 12, 8), Xf::atv(head).s(1.0, 1.05, 0.95), Look::flat(c(0xd8bc8a)).jit(0.04));
    eyes(&mut m, head, 0.24, 0.08, 0.04, 0.04, c(pal::EYE));
    let (p, _n) = super::characters::face_point(head, 0.235, 0.0, -0.08);
    for k in 0..5 {
        let x = -0.08 + k as f32 * 0.04;
        m.add(cube(v3(0.012, 0.04, 0.01)), Xf::atv(p + v3(x, 0.0, -0.005 - (x * x) * 2.0)).ry(x * 200.0), Look::flat(c(pal::EYE)).no_occ());
    }
    m.add(cube(v3(0.17, 0.012, 0.01)), Xf::atv(p + v3(0.0, 0.0, 0.0)), Look::flat(c(pal::EYE)).no_occ());
    m.add(lathe(&[(0.0, 0.0), (0.42, 0.0), (0.44, 0.02), (0.4, 0.04), (0.0, 0.04)], 12, false, false), Xf::atv(head + v3(0.0, 0.14, 0.0)).rz(6.0), Look::flat(straw).jit(0.06));
    m.add(lathe(&[(0.21, 0.0), (0.19, 0.2), (0.0, 0.26)], 10, true, false), Xf::atv(head + v3(0.0, 0.16, 0.0)).rz(6.0), Look::flat(straw).jit(0.06));
    m.add(lathe(&[(0.205, 0.02), (0.2, 0.07)], 10, false, false), Xf::atv(head + v3(0.0, 0.16, 0.0)).rz(6.0), Look::flat(c(pal::RED)).no_occ());
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 1.0, radius: 0.25, center: v3(0.0, 1.0, 0.0) }, 0, size)
}

fn tower_base(m: &mut Model, r: &mut Rng, h: f32, rad: f32, stone: Vec3) {
    m.add(lathe(&[(rad * 1.15, 0.0), (rad * 1.12, 0.3), (rad, 0.4), (rad * 0.88, h)], 8, true, true), Xf::id().ry(22.5), Look::flat(stone).jit(0.07));
    let rows = (h / 0.45) as usize;
    for row in 1..rows {
        let y = row as f32 * 0.45 + 0.2;
        let rr = rad + (rad * 0.88 - rad) * (y / h);
        for i in 0..8 {
            if r.chance(0.45) {
                continue;
            }
            let a = (i as f32 * 45.0 + 22.5 + if row % 2 == 0 { 22.5 } else { 0.0 }).to_radians();
            let p = v3(a.cos() * rr * 0.97, y, a.sin() * rr * 0.97);
            m.add(bevel_box(v3(0.36, 0.2, 0.1), 0.03), Xf::atv(p).ry(-a.to_degrees() + 90.0), Look::flat(vary(shade(stone, 0.88), r, 3.0, 0.06)).no_occ());
        }
    }
}

fn level(cx: &Ctx) -> i64 {
    cx.i("level", 1).clamp(1, 3)
}

pub fn tower_arrow(cx: &mut Ctx) -> Prefab {
    let roof = cx.col("color", pal::ROOF_BLUE);
    let lv = level(cx);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 1.6 + lv as f32 * 0.5;
    tower_base(&mut m, r, h, 0.9, c(pal::STONE));
    let wood = c(pal::WOOD);
    m.add(bevel_box(v3(2.0, 0.16, 2.0), 0.04), Xf::at(0.0, h + 0.08, 0.0), Look::flat(shade(wood, 0.85)));
    for i in 0..4 {
        let a = i as f32 * 90.0;
        let ar = a.to_radians();
        for k in 0..3 {
            let off = (k as f32 - 1.0) * 0.6;
            let p = v3(ar.cos() * 0.92 - ar.sin() * off, h + 0.38, ar.sin() * 0.92 + ar.cos() * off);
            m.add(cube(v3(0.12, 0.45, 0.12)), Xf::atv(p), Look::flat(wood));
        }
        m.add(cube(v3(1.95, 0.1, 0.08)), Xf::at(ar.cos() * 0.93, h + 0.55, ar.sin() * 0.93).ry(-a + 90.0), Look::flat(shade(wood, 1.1)));
    }
    for (x, z) in [(-0.85f32, -0.85f32), (0.85, -0.85), (0.85, 0.85), (-0.85, 0.85)] {
        m.add(cube(v3(0.12, 1.2, 0.12)), Xf::at(x, h + 0.75, z), Look::flat(shade(wood, 0.8)));
    }
    m.add(lathe(&[(1.55, 0.0), (1.5, 0.12), (0.0, 1.2)], 4, true, false), Xf::at(0.0, h + 1.3, 0.0).ry(45.0), Look::flat(roof).jit(0.04));
    if lv >= 2 {
        m.add(cylinder(0.03, 0.8, 4), Xf::at(0.0, h + 2.45, 0.0), Look::flat(c(pal::WOOD_DARK)));
        m.add(thick_surface(|u, v| v3(u * 0.55, -v * 0.3, (u * 3.0).sin() * 0.04), 4, 1, 0.02), Xf::at(0.03, h + 3.2, 0.0), Look::flat(roof).no_occ());
    }
    if lv >= 3 {
        m.add(lathe(&[(1.22, 0.0), (1.25, 0.12), (1.22, 0.24)], 8, false, false), Xf::at(0.0, h * 0.55, 0.0).ry(22.5), Look::flat(c(pal::GOLD)).metal(0.6).rough(0.35));
    }
    let crossbow = v3(0.0, h + 0.62, 0.3);
    m.add(cube(v3(0.08, 0.08, 0.7)), Xf::atv(crossbow), Look::flat(c(pal::WOOD_DARK)));
    m.add(torus(0.35, 0.025, 10, 4).map(|p| if p.z < -0.05 { v3(p.x, p.y, -0.05) } else { p }), Xf::atv(crossbow + v3(0.0, 0.0, 0.2)).rx(0.0), Look::flat(c(pal::WOOD_DARK)));
    m.socket("muzzle", crossbow + v3(0.0, 0.1, 0.4));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: (h + 2.5) * 0.5, radius: 1.0, center: v3(0.0, (h + 2.5) * 0.5, 0.0) }, 0, size)
}

pub fn tower_cannon(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x5b6170);
    let lv = level(cx);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 1.3 + lv as f32 * 0.4;
    tower_base(&mut m, r, h, 1.0, c(pal::STONE_DARK));
    m.add(lathe(&[(1.0, 0.0), (1.12, 0.2), (1.12, 0.35), (0.9, 0.35)], 8, true, true), Xf::at(0.0, h, 0.0).ry(22.5), Look::flat(c(pal::STONE)));
    for i in 0..8 {
        let a = (i as f32 * 45.0).to_radians();
        m.add(bevel_box(v3(0.3, 0.3, 0.22), 0.03), Xf::at(a.cos() * 1.0, h + 0.5, a.sin() * 1.0).ry(-a.to_degrees() + 90.0), Look::flat(vary(c(pal::STONE), r, 3.0, 0.05)));
    }
    m.part("turret", v3(0.0, h + 0.35, 0.0));
    let ml = Look::flat(col).metal(0.5).rough(0.4).jit(0.03);
    m.add(lathe(&[(0.0, 0.0), (0.62, 0.0), (0.6, 0.3), (0.42, 0.55), (0.0, 0.6)], 10, false, false), Xf::at(0.0, h + 0.35, 0.0), ml);
    let bp = v3(0.0, h + 0.7, 0.2);
    m.add(lathe(&[(0.0, 0.0), (0.24, 0.02), (0.22, 0.6), (0.27, 0.65), (0.27, 0.85), (0.18, 0.85), (0.18, 0.7)], 10, false, true), Xf::atv(bp).rx(80.0), Look::flat(c(0x30343c)).metal(0.7).rough(0.35));
    let muzzle = bp + Quat::from_rotation_x(80f32.to_radians()) * v3(0.0, 0.85, 0.0);
    if lv >= 2 {
        m.add(bevel_box(v3(0.9, 0.08, 0.5), 0.02), Xf::at(0.0, h + 0.62, -0.25), Look::flat(c(pal::GOLD)).metal(0.6));
    }
    m.socket("muzzle", muzzle);
    m.finish(Rig::Vehicle, ColliderHint::Cylinder { half_height: (h + 1.0) * 0.5, radius: 1.1, center: v3(0.0, (h + 1.0) * 0.5, 0.0) }, 0, size)
}

pub fn tower_magic(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::PURPLE);
    let lv = level(cx);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 2.2 + lv as f32 * 0.5;
    m.add(lathe(&[(0.95, 0.0), (0.9, 0.25), (0.6, 0.45), (0.5, h - 0.3), (0.75, h), (0.7, h + 0.15)], 6, true, true), Xf::id(), Look::flat(c(0xb9b2c8)).jit(0.07));
    for i in 0..3 {
        let y = 0.8 + i as f32 * (h - 1.2) / 3.0;
        let a = r.range(0.0, 360.0);
        let ar = a.to_radians();
        m.add(bevel_box(v3(0.12, 0.3, 0.08), 0.03), Xf::at(ar.cos() * 0.52, y, ar.sin() * 0.52).ry(-a + 90.0), Look::flat(col).emit(1.6).no_occ().no_ao());
    }
    for i in 0..3 {
        let a = (i as f32 * 120.0).to_radians();
        m.add(cone(0.12, 0.7, 4), Xf::at(a.cos() * 0.55, h + 0.1, a.sin() * 0.55).rz(a.cos() * -12.0).rx(a.sin() * 12.0), Look::flat(c(0xb9b2c8)));
    }
    let cy = h + 1.05;
    m.part("spin", v3(0.0, cy, 0.0));
    m.add(lathe(&[(0.0, -0.45), (0.28, 0.0), (0.0, 0.5)], 6, false, false), Xf::at(0.0, cy, 0.0), Look::flat(shade(col, 1.3)).emit(2.2).rough(0.1).jit(0.12).no_ao());
    m.add(torus(0.55, 0.025, 20, 4), Xf::at(0.0, cy, 0.0).rx(20.0), Look::flat(c(pal::GOLD)).emit(0.6).metal(0.8).no_ao());
    if lv >= 2 {
        m.add(torus(0.7, 0.02, 20, 4), Xf::at(0.0, cy, 0.0).rz(30.0), Look::flat(c(pal::GOLD)).emit(0.6).metal(0.8).no_ao());
    }
    m.socket("muzzle", v3(0.0, cy, 0.0));
    m.anim.spin_rate = 1.2;
    m.anim.bob = 0.1;
    m.finish(Rig::Spinner, ColliderHint::Cylinder { half_height: h * 0.5, radius: 0.9, center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}

pub fn creep(cx: &mut Ctx) -> Prefab {
    let v = cx.variant(3);
    let col = cx.col("color", [0xe5484d, 0x8e5ac6, 0x4cbb5a][v]);
    let size = cx.size();
    let mut m = cx.model();
    match v {
        0 => {
            quad_legs(&mut m, 0.2, 0.16, -0.18, 0.2, 0.05, c(0x2b2d33), c(0x2b2d33));
            m.part("body", v3(0.0, 0.25, 0.0));
            m.add(hemisphere(0.38, 12, 4), Xf::at(0.0, 0.16, -0.04).s(1.0, 0.85, 1.15), Look::smooth(col).rough(0.25));
            let seam: Vec<Vec3> = (0..7).map(|i| {
                let a = (i as f32 / 6.0) * std::f32::consts::PI;
                v3(0.0, 0.16 + a.sin() * 0.38 * 0.85 + 0.005, -0.04 + a.cos() * 0.38 * 1.15)
            }).collect();
            m.add(tube(&seam, &[0.012], 4), Xf::id(), Look::flat(shade(col, 0.55)).no_occ());
            for (x, y, z) in [(-0.17f32, 0.4f32, -0.12f32), (0.16, 0.42, 0.04), (0.1, 0.37, -0.28), (-0.12, 0.38, 0.14)] {
                m.add(uv_sphere(0.055, 7, 4), Xf::at(x, y, z).s(1.0, 0.45, 1.0), Look::smooth(c(pal::BLACK)).no_occ());
            }
            m.part("head", v3(0.0, 0.25, 0.32));
            let head = v3(0.0, 0.27, 0.4);
            m.add(uv_sphere(0.17, 11, 8), Xf::atv(head), Look::smooth(c(0x2b2d33)).rough(0.4));
            eyes(&mut m, head, 0.17, 0.07, 0.03, 0.045, c(0xffffff));
            for side in [-1.0f32, 1.0] {
                m.add(cylinder(0.012, 0.2, 4), Xf::atv(head + v3(0.05 * side, 0.12, 0.0)).rz(-side * 25.0).rx(-20.0), Look::flat(c(0x2b2d33)).no_occ());
                m.add(ico(0.03, 0), Xf::atv(head + v3(0.14 * side, 0.29, 0.06)), Look::flat(c(0x2b2d33)).no_occ());
            }
            m.anim.stride = 0.35;
            m.finish(Rig::Quadruped, ColliderHint::Sphere { radius: 0.35, center: v3(0.0, 0.32, 0.0) }, 0, size)
        }
        1 => {
            m.part("body", Vec3::ZERO);
            let prof = [(0.0, 0.0), (0.32, 0.0), (0.4, 0.08), (0.38, 0.3), (0.25, 0.5), (0.0, 0.6)];
            m.add(lathe(&prof, 14, false, false), Xf::id(), Look::smooth(col).rough(0.3));
            for side in [-1.0f32, 1.0] {
                m.add(cone(0.08, 0.25, 6), Xf::at(side * 0.18, 0.48, 0.0).rz(-side * 30.0), Look::smooth(shade(col, 0.7)));
            }
            eyes(&mut m, v3(0.0, 0.25, 0.0), 0.38, 0.12, 0.03, 0.065, c(pal::EYE));
            super::characters::mouth(&mut m, v3(0.0, 0.25, 0.0), 0.38, -0.09, 0.05, c(0x30203a));
            m.finish(Rig::Bobber, ColliderHint::Sphere { radius: 0.35, center: v3(0.0, 0.3, 0.0) }, 0, size)
        }
        _ => {
            for side in [1.0f32, -1.0] {
                let name = if side > 0.0 { "leg_l" } else { "leg_r" };
                m.part(name, v3(0.09 * side, 0.22, 0.0));
                m.add(capsule(0.06, 0.24, 6, 2), Xf::at(0.09 * side, 0.12, 0.0), Look::smooth(shade(col, 0.8)));
                m.add(capsule(0.065, 0.18, 6, 2).xf(Xf::id().rx(90.0)), Xf::at(0.09 * side, 0.05, 0.04), Look::smooth(c(0x4a3a2a)));
            }
            m.part("body", v3(0.0, 0.22, 0.0));
            m.add(uv_sphere(0.2, 12, 8), Xf::at(0.0, 0.36, 0.0).s(1.0, 1.0, 0.9), Look::smooth(c(0x8a6a4a)).rough(0.7));
            m.part("head", v3(0.0, 0.5, 0.0));
            let head = v3(0.0, 0.7, 0.02);
            m.add(uv_sphere(0.24, 14, 10), Xf::atv(head), Look::smooth(col).rough(0.6));
            for side in [-1.0f32, 1.0] {
                m.add(cone(0.08, 0.3, 6).xf(Xf::id().s(1.0, 1.0, 0.4)), Xf::atv(head + v3(0.22 * side, 0.05, 0.0)).rz(-side * 75.0), Look::smooth(col).rough(0.6));
            }
            eyes(&mut m, head, 0.24, 0.085, 0.0, 0.05, c(pal::EYE));
            super::characters::mouth(&mut m, head, 0.24, -0.1, 0.04, c(0x30203a));
            for side in [1.0f32, -1.0] {
                let name = if side > 0.0 { "arm_l" } else { "arm_r" };
                m.part(name, v3(0.18 * side, 0.45, 0.0));
                m.add(capsule(0.05, 0.22, 6, 2), Xf::at(0.21 * side, 0.36, 0.0).rz(side * 12.0), Look::smooth(col));
            }
            m.part("arm_r", v3(-0.18, 0.45, 0.0));
            m.add(lathe(&[(0.02, -0.1), (0.03, 0.2), (0.07, 0.3), (0.06, 0.38), (0.0, 0.42)], 6, true, false), Xf::at(-0.24, 0.26, 0.05).rx(70.0), Look::flat(c(pal::WOOD)));
            m.anim.stride = 0.4;
            m.finish(Rig::Biped, ColliderHint::Capsule { half_height: 0.2, radius: 0.25, center: v3(0.0, 0.45, 0.0) }, 0, size)
        }
    }
}

pub fn ball(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::BLACK);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let rad = 0.35;
    let t = (1.0 + 5f32.sqrt()) * 0.5;
    let verts: Vec<Vec3> = [(-1.0, t, 0.0), (1.0, t, 0.0), (-1.0, -t, 0.0), (1.0, -t, 0.0), (0.0, -1.0, t), (0.0, 1.0, t), (0.0, -1.0, -t), (0.0, 1.0, -t), (t, 0.0, -1.0), (t, 0.0, 1.0), (-t, 0.0, -1.0), (-t, 0.0, 1.0)]
        .iter()
        .map(|&(x, y, z)| Vec3::new(x, y, z).normalize())
        .collect();
    let g = ico(rad, 2);
    let (pent, rest) = g.split(|cen, _| {
        let d = cen.normalize();
        verts.iter().any(|v| v.dot(d) > 0.94)
    });
    m.add_geo(&rest, Look::flat(c(pal::WHITE)).rough(0.45).jit(0.015));
    m.add_geo(&pent, Look::flat(col).rough(0.45).jit(0.015));
    m.finish(Rig::None, ColliderHint::Sphere { radius: rad, center: Vec3::ZERO }, 0, size)
}

pub fn goal(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::WHITE);
    let w = cx.f("width", 5.0);
    let size = cx.size();
    let mut m = cx.model();
    let h = 2.0;
    let d = 1.6;
    let pl = Look::flat(col).rough(0.4).metal(0.2);
    for sx in [-1.0f32, 1.0] {
        m.add(cylinder(0.08, h, 10), Xf::at(sx * w * 0.5, 0.0, 0.0), pl);
        m.add(cylinder(0.04, (h * h + d * d).sqrt(), 6), Xf::at(sx * w * 0.5, h, 0.0).rx(-180.0 + (d / h).atan().to_degrees()), pl);
        m.add(cylinder(0.04, d, 6).centered(), Xf::at(sx * w * 0.5, 0.04, -d * 0.5).rx(90.0), pl);
    }
    m.add(cylinder(0.08, w + 0.16, 10).centered(), Xf::at(0.0, h, 0.0).rz(90.0), pl);
    m.add(cylinder(0.04, w, 6).centered(), Xf::at(0.0, 0.04, -d).rz(90.0), pl);
    let net = Look::flat(c(0xe8eef2)).rough(0.9).no_occ();
    let step = 0.25;
    let nx = (w / step).round() as usize;
    for i in 1..nx {
        let x = -w * 0.5 + w * i as f32 / nx as f32;
        let len = (h * h + d * d).sqrt();
        m.add(cylinder(0.012, len, 3), Xf::at(x, h, 0.0).rx(-180.0 + (d / h).atan().to_degrees()), net);
    }
    let ny = (h / step).round() as usize;
    for j in 1..ny {
        let y = h * j as f32 / ny as f32;
        let z = -d * (1.0 - y / h);
        m.add(cylinder(0.012, w, 3).centered(), Xf::at(0.0, y, z).rz(90.0), net);
        for sx in [-1.0f32, 1.0] {
            m.add(cylinder(0.012, -z, 3), Xf::at(sx * w * 0.5, y, 0.0).rx(-90.0), net);
        }
    }
    for k in 1..((d / step) as usize) {
        let z = -d * k as f32 / (d / step);
        let hh = h * (1.0 + z / d);
        for sx in [-1.0f32, 1.0] {
            m.add(cylinder(0.012, hh, 3), Xf::at(sx * w * 0.5, 0.0, z), net);
        }
    }
    m.socket("center", v3(0.0, h * 0.5, -d * 0.4));
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}

pub fn bowling_pin(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let prof = [(0.0, 0.0), (0.085, 0.0), (0.11, 0.08), (0.135, 0.2), (0.125, 0.3), (0.08, 0.42), (0.06, 0.48), (0.068, 0.54), (0.072, 0.6), (0.05, 0.67), (0.0, 0.69)];
    m.add(lathe(&prof, 16, false, false), Xf::id(), Look::smooth(c(pal::WHITE)).rough(0.25));
    let band = |y0: f32, y1: f32| -> Geo {
        let rr = |y: f32| {
            let mut best = 0.0;
            for w in prof.windows(2) {
                if y >= w[0].1 && y <= w[1].1 {
                    let t = (y - w[0].1) / (w[1].1 - w[0].1).max(1e-5);
                    best = w[0].0 + (w[1].0 - w[0].0) * t;
                }
            }
            best + 0.004
        };
        lathe(&[(rr(y0), y0), (rr((y0 + y1) * 0.5), (y0 + y1) * 0.5), (rr(y1), y1)], 16, false, false)
    };
    m.add(band(0.44, 0.465), Xf::id(), Look::smooth(col).rough(0.25).no_occ());
    m.add(band(0.485, 0.51), Xf::id(), Look::smooth(col).rough(0.25).no_occ());
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.345, radius: 0.13, center: v3(0.0, 0.345, 0.0) }, 0, size)
}

pub fn golf_hole(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x6cc24a);
    let size = cx.size();
    let mut m = cx.model();
    m.add(lathe(&[(1.5, 0.0), (1.45, 0.03), (0.14, 0.04)], 20, false, false), Xf::id(), Look::flat(col).jit(0.02));
    m.add(lathe(&[(0.14, 0.04), (0.11, 0.04), (0.11, -0.12)], 14, false, true), Xf::id(), Look::flat(c(pal::WHITE)).rough(0.4));
    m.add(cylinder(0.11, 0.01, 14), Xf::at(0.0, -0.13, 0.0), Look::flat(c(0x1a1a1e)));
    m.socket("cup", v3(0.0, 0.0, 0.0));
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}

pub fn golf_flag(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.add(lathe(&[(0.14, 0.04), (0.11, 0.04), (0.11, -0.12)], 14, false, true), Xf::id(), Look::flat(c(pal::WHITE)).rough(0.4));
    m.add(lathe(&[(0.5, 0.0), (0.45, 0.03), (0.14, 0.04)], 16, false, false), Xf::id(), Look::flat(c(0x6cc24a)).jit(0.02));
    for i in 0..6 {
        let cc = if i % 2 == 0 { c(pal::WHITE) } else { c(pal::RED) };
        m.add(cylinder(0.025, 0.4, 6), Xf::at(0.0, -0.1 + i as f32 * 0.4, 0.0), Look::flat(cc).rough(0.4));
    }
    m.part("cloth", v3(0.0, 2.2, 0.0));
    let tri = thick_surface(|u, v| v3(u * 0.8, -v * 0.5 * (1.0 - u) - u * 0.25 + 0.0, (u * 3.5).sin() * 0.05 * u), 6, 2, 0.02);
    m.add(tri, Xf::at(0.03, 2.25, 0.0), Look::flat(col).rough(0.8));
    m.finish(Rig::Swayer, ColliderHint::Cylinder { half_height: 1.1, radius: 0.05, center: v3(0.0, 1.1, 0.0) }, 0, size)
}

pub fn domino(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xf4efe2);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let (w, h, d) = (0.5, 1.0, 0.16);
    let dark = col.length() > 0.6;
    let pip = if dark { c(pal::BLACK) } else { c(pal::WHITE) };
    m.add(bevel_box(v3(w, h, d), 0.04), Xf::at(0.0, h * 0.5, 0.0), Look::flat(col).rough(0.3).jit(0.0));
    m.add(cube(v3(w * 0.75, 0.02, 0.01)), Xf::at(0.0, h * 0.5, d * 0.5 + 0.002), Look::flat(pip).no_occ());
    let layouts: [&[(f32, f32)]; 7] = [
        &[],
        &[(0.0, 0.0)],
        &[(-1.0, -1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
        &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
    ];
    for half in 0..2 {
        let n = r.int(7);
        let cy = if half == 0 { h * 0.25 } else { h * 0.75 };
        for (px, py) in layouts[n] {
            m.add(cylinder(0.035, 0.012, 8), Xf::at(px * 0.12, cy + py * 0.12, d * 0.5).rx(90.0), Look::flat(pip).no_occ());
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, h * 0.5, d * 0.5), center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}

pub fn plank(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::WOOD_LIGHT);
    let len = cx.f("length", 2.0);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let (w, h) = (0.35, 0.08);
    m.add(bevel_box(v3(len, h, w), 0.015), Xf::at(0.0, h * 0.5, 0.0), Look::flat(vary(col, r, 3.0, 0.04)).jit(0.04));
    for k in 0..3 {
        let z = -w * 0.3 + k as f32 * w * 0.3;
        m.add(cube(v3(len * r.range(0.3, 0.7), 0.004, 0.01)), Xf::at(r.sym(len * 0.15), h + 0.001, z + r.sym(0.03)), Look::flat(shade(col, 0.82)).no_occ());
    }
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            m.add(cylinder(0.012, 0.006, 6), Xf::at(sx * (len * 0.5 - 0.08), h, sz * w * 0.25), Look::flat(c(pal::IRON)).metal(0.6).no_occ());
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(len * 0.5, h * 0.5, w * 0.5), center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}
