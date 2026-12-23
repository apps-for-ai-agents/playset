use super::*;
use glam::Quat;

fn trunk_col(cx: &Ctx, d: u32) -> Vec3 {
    cx.col("trunk", d)
}

fn cyl_col(h: f32, r: f32) -> ColliderHint {
    ColliderHint::Cylinder { half_height: h * 0.5, radius: r, center: v3(0.0, h * 0.5, 0.0) }
}

pub fn tree(cx: &mut Ctx) -> Prefab {
    let leaf = cx.col("color", pal::LEAF);
    let bark = trunk_col(cx, pal::TRUNK);
    let hk = cx.f("height", 1.0);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let th = 1.55 * r.range(0.9, 1.15) * hk;
    m.add(lathe(&[(0.32, 0.0), (0.22, 0.22), (0.17, th * 0.6), (0.13, th + 0.5)], 7, true, true), Xf::id().ry(r.range(0.0, 60.0)), Look::flat(bark));
    let ba = r.range(0.0, 360.0);
    m.add(cone(0.075, 0.75, 5), Xf::at(0.0, th * 0.55, 0.0).ry(ba).rz(-52.0), Look::flat(bark));
    let cy = th + 0.95;
    let mr = r.range(1.15, 1.32);
    m.add(ico(1.0, 1).jag(0.1, 1.3, s), Xf::at(r.sym(0.08), cy, r.sym(0.08)).s(mr, mr * 0.9, mr).ry(r.range(0.0, 90.0)), Look::flat(vary(leaf, r, 4.0, 0.04)));
    let a0 = r.range(0.0, 360.0);
    for i in 0..3u32 {
        let a = (a0 + i as f32 * 120.0 + r.sym(25.0)).to_radians();
        let rr = r.range(0.68, 0.86);
        let d = mr * r.range(0.62, 0.78);
        let y = cy + r.range(-0.5, 0.2);
        let col = vary(shade(leaf, 0.92 + 0.08 * i as f32 / 2.0), r, 6.0, 0.06);
        m.add(ico(1.0, 1).jag(0.12, 1.4, s + i + 1), Xf::at(a.cos() * d, y, a.sin() * d).su(rr).ry(r.range(0.0, 90.0)), Look::flat(col));
    }
    let h = cy + mr * 0.9;
    m.finish(Rig::None, cyl_col(h, 0.3), flags::WIND, size)
}

pub fn pine(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::PINE);
    let light = cx.col_opt("color").map(|c| shade(c, 1.25)).unwrap_or_else(|| c(pal::PINE_LIGHT));
    let bark = trunk_col(cx, pal::TRUNK_DARK);
    let tiers_p = cx.i("tiers", 0);
    let snow = cx.b("snow", false);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = if tiers_p > 0 { tiers_p.clamp(2, 6) as usize } else { 3 + r.int(2) };
    m.add(lathe(&[(0.24, 0.0), (0.16, 0.25), (0.1, 1.2)], 6, true, true), Xf::id(), Look::flat(bark));
    let r0 = 1.35 * r.range(0.92, 1.08);
    let h0 = 1.55 * r.range(0.95, 1.05);
    let mut y = 0.55;
    let mut top = 0.0;
    for i in 0..n {
        let k = i as f32 / (n - 1).max(1) as f32;
        let rr = r0 * (1.0 - 0.6 * k);
        let h = h0 * (1.0 - 0.28 * k);
        let cc = vary(mix(col, light, k * 0.75), r, 4.0, 0.04);
        let x = Xf::at(r.sym(0.04), y, r.sym(0.04)).ry(r.range(0.0, 40.0)).rx(r.sym(3.0)).rz(r.sym(3.0));
        m.add(lathe(&[(rr * 0.9, 0.0), (rr, 0.12), (rr * 0.45, h * 0.55), (0.0, h)], 9, true, false), x, Look::flat(cc));
        if snow {
            m.add(lathe(&[(rr * 0.47, h * 0.53), (rr * 0.5, h * 0.56), (0.0, h + 0.04)], 9, true, false), x, Look::flat(c(pal::SNOW)).jit(0.02));
        }
        top = y + h;
        y += h * 0.58;
    }
    m.finish(Rig::None, cyl_col(top, 0.3), flags::WIND, size)
}

pub fn palm(cx: &mut Ctx) -> Prefab {
    let leaf = cx.col("color", 0x5fb04a);
    let hk = cx.f("height", 1.0);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 4.1 * r.range(0.92, 1.1) * hk;
    let bend = r.range(0.6, 1.0);
    let psi = r.range(0.0, std::f32::consts::TAU);
    let p = |t: f32| v3(bend * t * t * psi.cos(), h * t, bend * t * t * psi.sin());
    let n = 6;
    for i in 0..n {
        let t0 = i as f32 / n as f32;
        let t1 = (i + 1) as f32 / n as f32;
        let a = p(t0);
        let b = p(t1);
        let d = b - a;
        let r0 = 0.2 - 0.075 * t0;
        let r1 = 0.2 - 0.075 * t1;
        let q = Quat::from_rotation_arc(Vec3::Y, d.normalize());
        let colh = if i % 2 == 0 { 0xa87b52 } else { 0x8f6440 };
        m.add(lathe(&[(r0, 0.0), (r1 * 0.86, d.length() * 1.02)], 6, i == 0, i == n - 1), Xf::atv(a).rq(q), Look::flat(c(colh)));
    }
    let top = p(1.0);
    let fr = 6;
    let a0 = r.range(0.0, 360.0);
    m.add(ico(0.22, 0), Xf::atv(top + Vec3::Y * 0.05).s(1.0, 0.7, 1.0), Look::flat(shade(leaf, 0.8)));
    for i in 0..fr {
        let a = (a0 + i as f32 * 360.0 / fr as f32 + r.sym(12.0)).to_radians();
        let dir = v3(a.cos(), 0.0, a.sin());
        let l = r.range(2.0, 2.5);
        let lift = r.range(0.45, 0.7);
        let path: Vec<Vec3> = (0..6)
            .map(|k| {
                let t = k as f32 / 5.0;
                top + dir * l * t + Vec3::Y * l * (lift * t - 1.05 * t * t)
            })
            .collect();
        let col = vary(leaf, r, 6.0, 0.08);
        m.add(leaf_geo(&path), Xf::id(), Look::flat(col).jit(0.03));
    }
    for i in 0..2 {
        let a = (a0 + 50.0 + i as f32 * 150.0).to_radians();
        m.add(ico(0.14, 0).jag(0.1, 2.0, s + i), Xf::atv(top + v3(a.cos() * 0.17, -0.13, a.sin() * 0.17)), Look::flat(c(0x6b4a2a)));
    }
    m.finish(Rig::None, cyl_col(h, 0.25), flags::WIND, size)
}

fn leaf_geo(path: &[Vec3]) -> Geo {
    leaf(path, &[0.05, 0.34, 0.42, 0.36, 0.22, 0.02], Vec3::Y, 0.06)
}

pub fn birch(cx: &mut Ctx) -> Prefab {
    let leafc = cx.col("color", pal::BIRCH_LEAF);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let th = 3.3 * r.range(0.92, 1.1);
    let prof = [(0.24, 0.0), (0.16, 0.35), (0.12, th)];
    m.add(lathe(&prof, 6, true, true), Xf::id().ry(30.0), Look::flat(c(pal::BIRCH)).jit(0.03));
    let mark = c(0x34302c);
    for i in 0..9 {
        let y = 0.25 + (th - 0.5) * (i as f32 + r.range(0.1, 0.9)) / 9.0;
        let rad = if y < 0.35 { 0.24 - 0.23 * y } else { 0.16 - 0.04 * (y - 0.35) / (th - 0.35) };
        let a = r.range(0.0, 360.0);
        let w = r.range(0.12, 0.22);
        let (sa, ca) = a.to_radians().sin_cos();
        m.add(cube(v3(w, r.range(0.035, 0.06), 0.05)), Xf::at(ca * (rad - 0.005), y, sa * (rad - 0.005)).ry(-(a + 90.0)), Look::flat(mark).jit(0.02).no_occ());
    }
    for i in 0..2 {
        let a = r.range(0.0, 360.0) + i as f32 * 180.0;
        m.add(cone(0.05, 0.7, 4), Xf::at(0.0, th * (0.55 + 0.15 * i as f32), 0.0).ry(a).rz(-48.0), Look::flat(c(pal::BIRCH)));
    }
    let cy = th + 0.3;
    m.add(ico(1.0, 1).jag(0.12, 1.4, s), Xf::at(0.0, cy, 0.0).s(1.0, 1.4, 1.0).ry(r.range(0.0, 90.0)), Look::flat(vary(leafc, r, 5.0, 0.05)));
    for i in 0..2u32 {
        let a = (r.range(0.0, 360.0) + i as f32 * 160.0).to_radians();
        let col = vary(shade(leafc, 0.88 + 0.12 * i as f32), r, 6.0, 0.06);
        m.add(ico(1.0, 1).jag(0.12, 1.4, s + 9 + i), Xf::at(a.cos() * 0.65, cy - 0.55 + 0.35 * i as f32, a.sin() * 0.65).s(0.62, 0.9, 0.62), Look::flat(col));
    }
    let h = cy + 1.4;
    m.finish(Rig::None, cyl_col(h, 0.24), flags::WIND, size)
}

pub fn dead_tree(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::BARK_GREY);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 3.0 * r.range(0.9, 1.1);
    m.add(lathe(&[(0.34, 0.0), (0.22, 0.3), (0.15, h * 0.72), (0.04, h)], 6, true, false), Xf::id().rz(r.sym(4.0)), Look::flat(col));
    let n = 4;
    let a0 = r.range(0.0, 360.0);
    for i in 0..n {
        let y = h * (0.42 + 0.4 * i as f32 / n as f32) + r.sym(0.1);
        let yaw = a0 + i as f32 * 137.0;
        let pitch = r.range(38.0, 62.0);
        let len = r.range(0.9, 1.4) * (1.0 - 0.15 * i as f32);
        let x = Xf::at(0.0, y, 0.0).ry(yaw).rz(-pitch);
        m.add(cone(0.085 - 0.01 * i as f32, len, 5), x, Look::flat(col));
        let tip = x.point(v3(0.0, len * 0.55, 0.0));
        let x2 = Xf::atv(tip).ry(yaw + r.sym(50.0)).rz(-pitch * 0.4);
        m.add(cone(0.045, len * 0.55, 4), x2, Look::flat(col));
    }
    m.add(cone(0.12, 0.5, 4), Xf::at(0.0, 0.05, 0.0).ry(r.range(0.0, 90.0)).rz(-72.0), Look::flat(shade(col, 0.9)));
    m.add(cone(0.1, 0.45, 4), Xf::at(0.0, 0.05, 0.0).ry(r.range(150.0, 220.0)).rz(-75.0), Look::flat(shade(col, 0.9)));
    m.finish(Rig::None, cyl_col(h, 0.3), 0, size)
}

pub fn bush(cx: &mut Ctx) -> Prefab {
    let leaf = cx.col("color", pal::LEAF2);
    let berries = cx.b("berries", cx.seed % 3 == 1);
    let bc = cx.col("berry", 0xe0383e);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let main = v3(0.0, 0.48, 0.0);
    m.add(ico(1.0, 1).jag(0.1, 1.5, s), Xf::atv(main).s(0.66, 0.56, 0.62).ry(r.range(0.0, 90.0)), Look::flat(vary(leaf, r, 4.0, 0.05)));
    let a0 = r.range(0.0, 360.0);
    for i in 0..3u32 {
        let a = (a0 + i as f32 * 120.0 + r.sym(20.0)).to_radians();
        let rr = r.range(0.4, 0.5);
        m.add(ico(1.0, 1).jag(0.12, 1.5, s + 1 + i), Xf::at(a.cos() * 0.5, rr * 0.75, a.sin() * 0.5).s(rr, rr * 0.85, rr).ry(r.range(0.0, 90.0)), Look::flat(vary(shade(leaf, 0.95), r, 6.0, 0.07)));
    }
    if berries {
        for _ in 0..6 {
            let a = r.range(0.0, std::f32::consts::TAU);
            let el = r.range(0.2, 1.0);
            let d = v3(a.cos() * el.cos(), el.sin(), a.sin() * el.cos());
            let p = main + d * v3(0.68, 0.58, 0.64);
            m.add(ico(0.06, 0), Xf::atv(p), Look::flat(bc).rough(0.35).no_occ());
        }
    }
    let col = m.auto_box();
    m.finish(Rig::None, col, flags::WIND, size)
}

fn rock_base(seed: u32, subdiv: u32, jag: f32, floor: f32) -> Geo {
    ico(1.0, subdiv).jag(jag, 1.25, seed).map(move |p| v3(p.x, p.y.max(floor), p.z))
}

fn add_rock(m: &mut Model, g: Geo, col: Vec3, moss: Option<Vec3>) {
    let (lo, hi) = g.bounds();
    let hgt = hi.y - lo.y;
    match moss {
        Some(mc) => {
            let (top, rest) = g.split(|cen, n| n.y > 0.62 && cen.y > lo.y + hgt * 0.45);
            m.add_geo(&rest, Look::flat(col).jit(0.07).rough(0.95));
            m.add_geo(&top, Look::flat(mc).jit(0.06).rough(1.0));
        }
        None => m.add_geo(&g, Look::flat(col).jit(0.07).rough(0.95)),
    }
}

pub fn rock(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROCK);
    let moss = if cx.b("moss", false) { Some(cx.col("moss_color", pal::MOSS)) } else { None };
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let g = rock_base(s, 1, 0.24, -0.45).xf(Xf::id().s(0.78 * r.range(0.9, 1.1), 0.58 * r.range(0.9, 1.15), 0.66).ry(r.range(0.0, 180.0))).grounded().shift(v3(0.0, -0.04, 0.0));
    add_rock(&mut m, g, vary(col, r, 4.0, 0.04), moss);
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn rock_flat(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROCK_WARM);
    let moss = if cx.b("moss", cx.seed % 2 == 1) { Some(cx.col("moss_color", pal::MOSS)) } else { None };
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let g = rock_base(s + 3, 1, 0.2, -0.35).xf(Xf::id().s(1.3, 0.36, 1.0).ry(r.range(0.0, 180.0))).grounded().shift(v3(0.0, -0.03, 0.0));
    add_rock(&mut m, g, vary(col, r, 4.0, 0.04), moss);
    let g2 = rock_base(s + 4, 0, 0.2, -0.4).xf(Xf::id().s(0.35, 0.22, 0.3).ry(r.range(0.0, 180.0))).grounded().shift(v3(1.15, -0.02, 0.45));
    add_rock(&mut m, g2, vary(col, r, 4.0, 0.06), None);
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn rock_tall(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROCK_DARK);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let g = rock_base(s + 7, 1, 0.18, -0.6)
        .map(|p| {
            let t = ((p.y + 1.0) * 0.5).clamp(0.0, 1.0);
            let k = 1.0 - 0.55 * t;
            v3(p.x * k, p.y, p.z * k)
        })
        .xf(Xf::id().s(0.6, 1.55, 0.55).ry(r.range(0.0, 180.0)).rz(r.sym(5.0)))
        .grounded()
        .shift(v3(0.0, -0.05, 0.0));
    add_rock(&mut m, g, vary(col, r, 4.0, 0.04), None);
    let g2 = rock_base(s + 8, 0, 0.2, -0.5).xf(Xf::id().s(0.35, 0.3, 0.3)).grounded().shift(v3(0.5, -0.03, 0.2));
    add_rock(&mut m, g2, vary(col, r, 4.0, 0.05), None);
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn boulder(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROCK);
    let moss = if cx.b("moss", true) { Some(cx.col("moss_color", pal::MOSS)) } else { None };
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let g = rock_base(s + 11, 1, 0.2, -0.55).xf(Xf::id().s(1.35, 1.05, 1.15).ry(r.range(0.0, 180.0))).grounded().shift(v3(0.0, -0.08, 0.0));
    add_rock(&mut m, g, vary(col, r, 4.0, 0.04), moss);
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn cliff(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROCK_WARM);
    let w = cx.f("width", 4.0);
    let h = cx.f("height", 3.0);
    let grass = cx.b("grass", true);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let layers = 3;
    let lh = h / layers as f32;
    let depth = 2.4;
    let mut k = 0u32;
    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let lw = w * (1.0 - 0.16 * t);
        let n = 2;
        let tone = if i % 2 == 0 { col } else { shade(col, 0.88) };
        for j in 0..n {
            k += 1;
            let cw = lw / n as f32 * r.range(1.05, 1.25);
            let x = -lw * 0.5 + lw * (j as f32 + 0.5) / n as f32 + r.sym(0.15);
            let ch = lh * r.range(1.02, 1.22);
            let cd = depth * (1.0 - 0.14 * t) * r.range(0.85, 1.0);
            let g = chunk(v3(cw, ch, cd), 0.16, s + k)
                .xf(Xf::at(x, lh * i as f32 + ch * 0.5 - 0.04, r.sym(0.18) - 0.12 * i as f32).ry(r.sym(6.0)));
            let cc = vary(tone, r, 3.0, 0.04);
            if grass && i == layers - 1 {
                let (top, rest) = g.split(|_, nn| nn.y > 0.62);
                m.add_geo(&rest, Look::flat(cc).jit(0.07).rough(0.95));
                m.add_geo(&top, Look::flat(vary(c(pal::GRASS), r, 4.0, 0.04)).jit(0.05));
            } else {
                m.add_geo(&g, Look::flat(cc).jit(0.07).rough(0.95));
            }
        }
    }
    for i in 0..2 {
        let g = rock_base(s + 20 + i, 0, 0.2, -0.5).xf(Xf::id().s(0.5, 0.4, 0.45)).grounded().shift(v3(w * 0.42 * if i == 0 { 1.0 } else { -0.8 }, -0.03, 1.2));
        add_rock(&mut m, g, vary(col, r, 3.0, 0.05), None);
    }
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

fn chunk(sz: Vec3, jag: f32, seed: u32) -> Geo {
    let mut g = Geo::new();
    for (axis, sign) in [(0usize, 1.0f32), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)] {
        let face = plane(1.0, 1.0, 2, 2);
        let q = match (axis, sign > 0.0) {
            (1, true) => Quat::IDENTITY,
            (1, false) => Quat::from_rotation_x(std::f32::consts::PI),
            (0, true) => Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
            (0, false) => Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            (_, true) => Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            (_, false) => Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        };
        let mut off = Vec3::ZERO;
        off[axis] = 0.5 * sign;
        g.append(&face.xf(Xf::atv(off).rq(q)));
    }
    let g = g.map(|p| {
        let a = p.abs();
        let edge = (a.x > 0.49) as i32 + (a.y > 0.49) as i32 + (a.z > 0.49) as i32;
        if edge >= 2 {
            p * 0.9
        } else {
            p
        }
    });
    g.jag(jag, 2.2, seed).map(move |p| p * sz)
}

pub fn grass(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::GRASS);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let dark = shade(col, 0.78);
    for _ in 0..9 {
        let a = r.range(0.0, std::f32::consts::TAU);
        let d = r.f().sqrt() * 0.17;
        let h = r.range(0.28, 0.55);
        let tilt = (10.0 + 22.0 * d / 0.17 + r.sym(5.0)).to_radians();
        let dir = v3(a.cos(), 0.0, a.sin());
        let q = Quat::from_axis_angle(dir.cross(Vec3::Y).normalize() * -1.0, tilt);
        let cc = vary(mix(col, dark, r.f()), r, 5.0, 0.05);
        m.add(cone(r.range(0.035, 0.05), h, 3), Xf::at(dir.x * d, -0.02, dir.z * d).rq(q).ry(r.range(0.0, 120.0)), Look::flat(cc).jit(0.03));
    }
    m.finish(Rig::None, ColliderHint::None, flags::WIND, size).without_shadow_cast()
}

pub fn flowers(cx: &mut Ctx) -> Prefab {
    let user = cx.col_opt("color");
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = 3 + r.int(3);
    let lobes = 5.0;
    let petal: Vec<Vec2> = (0..15)
        .map(|i| {
            let t = i as f32 / 15.0 * std::f32::consts::TAU;
            let rr = 0.1 * (0.45 + 0.55 * (lobes * 0.5 * t).cos().abs().powf(0.7));
            Vec2::new(t.cos() * rr, t.sin() * rr)
        })
        .collect();
    let head = extrude(&petal, 0.018).xf(Xf::id().rx(-90.0)).map(|p| {
        let d = Vec2::new(p.x, p.z).length();
        p + Vec3::Y * (d * d * 7.0)
    });
    let base = *r.pick(pal::FLOWERS);
    for i in 0..n {
        let a = r.range(0.0, std::f32::consts::TAU);
        let d = if i == 0 { 0.0 } else { r.range(0.12, 0.3) };
        let (x, z) = (a.cos() * d, a.sin() * d);
        let hgt = r.range(0.22, 0.42);
        let lean = r.sym(10.0);
        m.add(cylinder(0.016, hgt, 4), Xf::at(x, 0.0, z).rz(lean), Look::flat(c(pal::GRASS_DARK)).no_occ());
        let top = v3(x - (lean.to_radians()).sin() * hgt, hgt, z);
        let pc = user.unwrap_or_else(|| c(if r.chance(0.6) { base } else { *r.pick(pal::FLOWERS) }));
        let tilt = r.sym(22.0);
        m.add(head.clone(), Xf::atv(top).ry(r.range(0.0, 360.0)).rx(tilt), Look::flat(vary(pc, r, 4.0, 0.05)).rough(0.7).no_occ());
        let center = if pc.x > 0.6 && pc.y > 0.5 && pc.z < 0.2 { c(0x9a5a2a) } else { c(pal::YELLOW) };
        m.add(ico(0.035, 0), Xf::atv(top + Vec3::Y * 0.02).rx(tilt).s(1.0, 0.7, 1.0), Look::flat(center).no_occ());
        let la = r.range(0.0, 360.0);
        m.add(leaf(&[v3(0.0, 0.0, 0.0), v3(0.07, 0.03, 0.0), v3(0.13, 0.08, 0.0)], &[0.0, 0.05, 0.0], Vec3::Y, 0.01), Xf::at(x, hgt * 0.35, z).ry(la), Look::flat(c(pal::GRASS)).no_occ());
    }
    for _ in 0..4 {
        let a = r.range(0.0, std::f32::consts::TAU);
        let dir = v3(a.cos(), 0.0, a.sin());
        let q = Quat::from_axis_angle(dir.cross(Vec3::Y).normalize() * -1.0, r.range(0.6, 1.0));
        m.add(cone(0.05, 0.2, 3).xf(Xf::id().s(1.0, 1.0, 0.35)), Xf::at(dir.x * 0.05, 0.0, dir.z * 0.05).rq(q), Look::flat(c(pal::GRASS)).no_occ());
    }
    m.finish(Rig::None, ColliderHint::None, flags::WIND, size)
}

pub fn mushroom(cx: &mut Ctx) -> Prefab {
    let user = cx.col_opt("color");
    let size = cx.size();
    let kind = cx.variant(4);
    let mut m = cx.model();
    let r = &mut cx.rng;
    let capc = user.unwrap_or_else(|| c([0xe04a3f, 0xe04a3f, 0xb7773f, 0x8a63d2][kind]));
    let spots = if kind != 2 { 6 } else { 0 };
    let two = kind % 2 == 1 || r.chance(0.3);
    let one = |m: &mut Model, r: &mut Rng, at: Vec3, k: f32, yaw: f32| {
        m.add(lathe(&[(0.11, 0.0), (0.13, 0.04), (0.1, 0.2), (0.085, 0.36)], 8, true, false), Xf::atv(at).su(k).ry(yaw), Look::flat(c(pal::CREAM)).no_ao());
        let cap = lathe(&[(0.07, 0.33), (0.36, 0.33), (0.385, 0.38), (0.33, 0.48), (0.2, 0.565), (0.0, 0.6)], 10, true, false).xf(Xf::atv(at).su(k).ry(yaw));
        let (under, top) = cap.split(|_, n| n.y < -0.5);
        m.add_geo(&top, Look::flat(capc).rough(0.5));
        m.add_geo(&under, Look::flat(c(0xf1dfc0)));
        for i in 0..spots {
            let a = (yaw + i as f32 * 60.0 + r.sym(15.0)).to_radians();
            let (rr, y, ang) = if i % 2 == 0 { (0.3, 0.46, 50.0f32) } else { (0.16, 0.57, 25.0) };
            let p = at + v3(a.cos() * rr, y, a.sin() * rr) * k;
            let nrm = v3(a.cos() * ang.to_radians().sin(), ang.to_radians().cos(), a.sin() * ang.to_radians().sin());
            let q = Quat::from_rotation_arc(Vec3::Y, nrm);
            m.add(ico(0.05 * k, 0), Xf::atv(p).rq(q).s(1.0, 0.35, 1.0), Look::flat(c(pal::WHITE)).no_occ());
        }
    };
    let y0 = r.range(0.0, 60.0);
    one(&mut m, r, Vec3::ZERO, 1.0, y0);
    if two {
        let a = r.range(0.0, std::f32::consts::TAU);
        let y1 = r.range(0.0, 60.0);
        one(&mut m, r, v3(a.cos() * 0.42, 0.0, a.sin() * 0.42), 0.55, y1);
    }
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn log(cx: &mut Ctx) -> Prefab {
    let bark = cx.col("color", pal::TRUNK);
    let l = cx.f("length", 2.0);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let rad = 0.3;
    let y = rad * 0.95;
    m.add(lathe(&[(rad, 0.0), (rad * 0.96, l)], 8, false, false), Xf::at(-l * 0.5, y, 0.0).rz(-90.0).ry(r.range(0.0, 45.0)), Look::flat(bark));
    for sx in [-1.0f32, 1.0] {
        let x = Xf::at(sx * l * 0.5, y, 0.0).rz(-90.0).ry(22.5);
        m.add(cylinder(rad * 0.98, 0.001, 8).centered(), x, Look::flat(c(pal::WOOD_LIGHT)).jit(0.03));
        m.add(cylinder(rad * 0.55, 0.012, 8).centered(), x.t(sx * 0.003, 0.0, 0.0), Look::flat(c(0xc28f5c)).no_occ());
        m.add(cylinder(rad * 0.2, 0.02, 6).centered(), x.t(sx * 0.006, 0.0, 0.0), Look::flat(c(0xa87548)).no_occ());
    }
    m.add(cone(0.08, 0.35, 5), Xf::at(r.sym(0.4), y + rad * 0.6, 0.0).rz(-30.0).ry(r.range(0.0, 360.0)), Look::flat(bark));
    m.add(ico(1.0, 1).jag(0.15, 2.0, cx.seed as u32), Xf::at(r.sym(0.3), y + rad * 0.86, 0.02).s(0.42, 0.08, 0.22), Look::flat(c(pal::MOSS)).no_occ());
    let col = m.auto_box();
    m.finish(Rig::None, col, 0, size)
}

pub fn stump(cx: &mut Ctx) -> Prefab {
    let bark = cx.col("color", pal::TRUNK);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    m.add(lathe(&[(0.5, 0.0), (0.38, 0.12), (0.34, 0.5)], 8, true, false), Xf::id().ry(r.range(0.0, 45.0)), Look::flat(bark));
    m.add(cylinder(0.33, 0.02, 8), Xf::at(0.0, 0.49, 0.0).ry(22.5), Look::flat(c(pal::WOOD_LIGHT)).jit(0.02));
    m.add(cylinder(0.2, 0.025, 8), Xf::at(0.0, 0.49, 0.0).ry(22.5), Look::flat(c(0xc28f5c)).no_occ());
    m.add(cylinder(0.07, 0.03, 6), Xf::at(0.0, 0.49, 0.0), Look::flat(c(0xa87548)).no_occ());
    let a0 = r.range(0.0, 360.0);
    for i in 0..4 {
        let a = a0 + i as f32 * 90.0 + r.sym(20.0);
        m.add(cone(0.12, 0.5, 4).xf(Xf::id().s(1.0, 1.0, 0.7)), Xf::at(0.0, 0.08, 0.0).ry(a).rz(-78.0), Look::flat(shade(bark, 0.92)));
    }
    let col = m.auto_cyl(Some(0.4));
    m.finish(Rig::None, col, 0, size)
}

pub fn cloud(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xfbfcff);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    m.ground_ao = false;
    m.ao_strength = 0.5;
    let r = &mut cx.rng;
    let n = 5 + r.int(2);
    let mut g = Geo::new();
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let x = (t - 0.5) * 3.0 + r.sym(0.2);
        let rr = (1.05 - (t - 0.5).abs() * 0.9) * r.range(0.85, 1.1);
        let y = r.range(-0.1, 0.25) + rr * 0.2;
        let b = ico(1.0, 1).jag(0.08, 1.5, s + i as u32).map(|p| v3(p.x, p.y.max(-0.35), p.z)).xf(Xf::at(x, y, r.sym(0.3)).s(rr, rr * 0.8, rr * 0.85));
        g.append(&b);
    }
    m.add(g.grounded(), Xf::id(), Look::flat(col).rough(1.0).jit(0.015));
    m.finish(Rig::None, ColliderHint::None, 0, size).without_shadow_cast()
}

pub fn mountain(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x8d93a8);
    let snow = cx.b("snow", true);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    m.ao_strength = 0.6;
    let r = &mut cx.rng;
    let h = 16.0 * r.range(0.9, 1.15);
    let rad = 14.0;
    let rings = 6;
    let prof: Vec<(f32, f32)> = (0..=rings)
        .map(|j| {
            let t = j as f32 / rings as f32;
            (if j == rings { 0.0 } else { rad * (1.0 - t).powf(1.1) }, h * t)
        })
        .collect();
    let g = lathe(&prof, 10, true, false).map(|p| {
        let t = p.y / h;
        let n1 = noise3(p * 0.16, s);
        let n2 = noise3(p * 0.16 + Vec3::splat(9.1), s + 3);
        let radial = v3(p.x, 0.0, p.z);
        let rr = radial.length();
        let d = if rr > 1e-3 { radial / rr } else { Vec3::ZERO };
        let side = d.cross(Vec3::Y);
        let y = if p.y > 1e-3 { p.y + n2 * 1.6 * (1.0 - t * 0.3) } else { 0.0 };
        p + d * n1 * rad * 0.16 * (1.0 - t) + side * n2 * rad * 0.08 * (1.0 - t) + Vec3::Y * (y - p.y)
    });
    let (lo, hi) = g.bounds();
    let hh = hi.y - lo.y;
    let line = r.range(0.56, 0.66);
    let (top, rest) = g.split(|cen, n| snow && cen.y > hh * line + noise3(cen * 0.3, s + 7) * 1.5 && n.y > 0.05);
    let (low, mid) = rest.split(|cen, n| cen.y < hh * 0.16 && n.y > 0.45);
    m.add_geo(&mid, Look::flat(col).jit(0.06).rough(0.95));
    m.add_geo(&low, Look::flat(mix(col, c(pal::GRASS_DARK), 0.6)).jit(0.06));
    m.add_geo(&top, Look::flat(c(pal::SNOW)).jit(0.03));
    m.finish(Rig::None, ColliderHint::Convex, 0, size)
}

pub fn cactus(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x5fa84a);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 2.2 * r.range(0.9, 1.1);
    let look = Look::flat(vary(col, r, 4.0, 0.04)).jit(0.04);
    m.add(lathe(&[(0.27, 0.0), (0.29, 0.12), (0.29, h - 0.3), (0.21, h - 0.08), (0.0, h)], 8, true, false), Xf::id().ry(22.5), look);
    for (side, y, up) in [(1.0f32, 0.85, 0.6), (-1.0, 1.25, 0.45)] {
        let reach = 0.55;
        m.add(lathe(&[(0.15, 0.0), (0.15, reach)], 8, false, false), Xf::at(0.0, y, 0.0).rz(-90.0 * side).ry(22.5), look);
        m.add(ico(0.152, 1), Xf::at(reach * side, y, 0.0), look);
        m.add(lathe(&[(0.15, 0.0), (0.15, up), (0.1, up + 0.12), (0.0, up + 0.16)], 8, false, false), Xf::at(reach * side, y, 0.0).ry(22.5), look);
    }
    if r.chance(0.6) {
        m.add(ico(0.07, 0), Xf::at(0.0, h + 0.02, 0.0).s(1.4, 0.6, 1.4), Look::flat(c(0xf07aa0)).no_occ());
    }
    m.finish(Rig::None, cyl_col(h, 0.3), 0, size)
}

pub fn floating_island(cx: &mut Ctx) -> Prefab {
    let grass = cx.col("color", pal::GRASS);
    let earth = cx.col("earth", 0x8a5a3b);
    let rock = cx.col("rock", pal::ROCK_WARM);
    let rad = cx.f("radius", 3.0).max(0.5);
    let decor = cx.b("decor", true);
    let size = cx.size();
    let s = cx.seed as u32;
    let r0 = cx.rng.range(1.0, 1.6);
    let depth = cx.f("depth", rad * r0).max(0.3);
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = 20usize;
    let tau = std::f32::consts::TAU;
    let ph = r.range(0.0, 50.0);
    let stretch = r.range(0.82, 1.18);
    let rough = r.range(0.1, 0.2);
    let rim: Vec<f32> = (0..n)
        .map(|j| {
            let a = j as f32 / n as f32 * tau;
            1.0 + rough * noise3(v3(a.cos() * 1.3 + ph, a.sin() * 1.3, 0.5), s) + 0.04 * (a * 3.0 + ph).sin()
        })
        .collect();
    let dir = |j: usize| -> Vec3 {
        let a = (j % n) as f32 / n as f32 * tau;
        v3(a.cos() * stretch, 0.0, a.sin() / stretch)
    };
    let lip = 0.2 + rad * 0.02;
    let tip_off = v3(r.sym(rad * 0.18), 0.0, r.sym(rad * 0.18));
    let rings: [(f32, f32, f32); 7] = [
        (0.0, 1.0, 0.0),
        (-lip, 1.03, 0.0),
        (-lip - 0.1, 0.98, 0.03),
        (-lip - 0.1 - depth * 0.18, 0.86, 0.1),
        (-lip - 0.1 - depth * 0.38, 0.68, 0.14),
        (-lip - 0.1 - depth * 0.58, 0.46, 0.16),
        (-lip - 0.1 - depth * 0.78, 0.24, 0.18),
    ];
    let mut pts: Vec<Vec<Vec3>> = Vec::new();
    for (i, &(y, k, jit)) in rings.iter().enumerate() {
        let pull = (i as f32 / 6.0).powf(1.5);
        let row: Vec<Vec3> = (0..n)
            .map(|j| {
                let d = dir(j);
                let wob = 1.0 + jit * 2.0 * noise3(v3(j as f32 * 0.8, i as f32 * 1.9, ph), s + 3);
                let drip = if i == 1 { -0.1 * (noise3(v3(j as f32 * 1.3, ph, 2.0), s + 5) * 2.0).max(0.0) } else { 0.0 };
                let yj = y + drip + if i >= 3 { depth * 0.07 * noise3(v3(j as f32 * 1.1, i as f32, ph + 9.0), s + 7) } else { 0.0 };
                d * rad * k * rim[j] * wob + tip_off * pull + Vec3::Y * yj
            })
            .collect();
        pts.push(row);
    }
    let tip = tip_off + Vec3::Y * (-lip - 0.1 - depth);
    let band = |a: &[Vec3], b: &[Vec3]| -> Geo {
        let mut g = Geo::new();
        for j in 0..n {
            let j1 = (j + 1) % n;
            let cen = (a[j] + a[j1] + b[j] + b[j1]) * 0.25;
            let out = v3(cen.x, 0.0, cen.z).normalize_or_zero();
            let ids = [g.v(a[j], out), g.v(a[j1], out), g.v(b[j1], out), g.v(b[j], out)];
            g.quad(ids[0], ids[1], ids[2], ids[3]);
        }
        g.fix_winding();
        g
    };
    let mut top = Geo::new();
    let mid: Vec<Vec3> = (0..n).map(|j| dir(j) * rad * 0.55 * rim[j] + Vec3::Y * 0.06).collect();
    let center = Vec3::Y * 0.1;
    for j in 0..n {
        let j1 = (j + 1) % n;
        let c0 = top.v(center, Vec3::Y);
        let a0 = top.v(mid[j], Vec3::Y);
        let a1 = top.v(mid[j1], Vec3::Y);
        let f = top.new_face();
        top.tri(c0, a0, a1, f);
        let b0 = top.v(pts[0][j], Vec3::Y);
        let b1 = top.v(pts[0][j1], Vec3::Y);
        top.quad(a0, b0, b1, a1);
    }
    top.fix_winding();
    m.add_geo(&top, Look::flat(grass).jit(0.05));
    let dirt = shade(earth, 0.8);
    let cols = [vary(shade(grass, 0.86), r, 3.0, 0.03), dirt, earth, mix(earth, rock, 0.35), mix(earth, rock, 0.7), rock];
    for i in 0..6 {
        let g = band(&pts[i], &pts[i + 1]);
        m.add_geo(&g, Look::flat(cols[i]).jit(0.1).rough(0.95));
    }
    let mut cone_g = Geo::new();
    for j in 0..n {
        let j1 = (j + 1) % n;
        let cen = (pts[6][j] + pts[6][j1] + tip) / 3.0;
        let out = (v3(cen.x, 0.0, cen.z).normalize_or_zero() - Vec3::Y * 0.6).normalize();
        let a = cone_g.v(pts[6][j], out);
        let b = cone_g.v(pts[6][j1], out);
        let t = cone_g.v(tip, out);
        let f = cone_g.new_face();
        cone_g.tri(a, b, t, f);
    }
    cone_g.fix_winding();
    m.add_geo(&cone_g, Look::flat(shade(rock, 0.9)).jit(0.1).rough(0.95));
    let lumps = 3 + r.int(3);
    for k in 0..lumps {
        let j = (r.int(n) + k * 5) % n;
        let ring = 3 + r.int(3);
        let p = pts[ring][j];
        let out = v3(p.x - tip_off.x, 0.0, p.z - tip_off.z).normalize_or_zero();
        let rr = rad * r.range(0.1, 0.17);
        m.add(ico(rr, 1).jag(0.14, 1.6, s + 40 + k as u32), Xf::atv(p - out * rr * 0.45).ry(r.range(0.0, 90.0)).s(1.0, r.range(0.7, 1.2), 1.0), Look::flat(vary(mix(earth, rock, 0.55 + 0.1 * (ring as f32 - 3.0)), r, 3.0, 0.05)).jit(0.08));
    }
    if r.chance(0.5) {
        let j = r.int(n);
        let p = pts[5][j] * v3(0.8, 1.0, 0.8) + tip_off * 0.2;
        let h = depth * r.range(0.3, 0.45);
        m.add(cone(rad * 0.13, h, 5).jag(0.1, 2.0, s + 50), Xf::atv(p + Vec3::Y * 0.1).rx(180.0), Look::flat(shade(rock, 0.85)).jit(0.08));
    }
    let roots = 3 + r.int(3);
    for k in 0..roots {
        let j = (r.int(n) + k * 3) % n;
        let ring = 2 + r.int(3);
        let p0 = pts[ring][j] * v3(0.96, 1.0, 0.96);
        let out = v3(p0.x, 0.0, p0.z).normalize_or_zero();
        let len = r.range(0.6, 1.3) * (0.6 + rad * 0.18);
        let side = out.cross(Vec3::Y);
        let sw = r.sym(0.2);
        let path: Vec<Vec3> = (0..5)
            .map(|q| {
                let t = q as f32 / 4.0;
                p0 + out * (0.1 * t) + side * (sw * (t * 3.0).sin()) + Vec3::Y * (-len * t)
            })
            .collect();
        let th = 0.05 + rad * 0.012;
        m.add(tube(&path, &[th, th * 0.8, th * 0.6, th * 0.4, th * 0.15], 5), Xf::id(), Look::flat(c(0x5c3b26)).jit(0.05).no_occ());
    }
    for k in 0..r.int(3) {
        let a = r.range(0.0, tau);
        let f = r.range(0.35, 0.6);
        let p = tip_off * 0.5 + v3(a.cos(), 0.0, a.sin()) * rad * f - Vec3::Y * (depth * r.range(0.75, 1.05) + lip);
        let rr = rad * r.range(0.05, 0.08);
        m.add(ico(rr, 0).jag(0.2, 2.0, s + 60 + k as u32), Xf::atv(p).ry(r.range(0.0, 90.0)), Look::flat(vary(rock, r, 3.0, 0.05)).jit(0.06));
    }
    if decor {
        m.part("decor", Vec3::ZERO);
        let h_at = |f: f32| -> f32 { if f < 0.55 { 0.1 - 0.04 * f / 0.55 } else { 0.06 * (1.0 - (f - 0.55) / 0.45) } };
        let spot = |r: &mut Rng, lo: f32, hi: f32| -> Vec3 {
            let a = r.range(0.0, tau);
            let f = r.range(lo, hi);
            v3(a.cos() * stretch, 0.0, a.sin() / stretch) * rad * f + Vec3::Y * (h_at(f) - 0.02)
        };
        if rad >= 1.8 && r.chance(0.75) {
            let mut tp = crate::Params::new();
            tp.insert("seed".into(), serde_json::json!(s.wrapping_mul(7) % 1000));
            let kind = if r.chance(0.3) { "pine" } else { "tree" };
            if let Some(t) = crate::prefab(kind, &tp) {
                let sc = (0.45 + rad * 0.1).min(1.0);
                let at = spot(r, 0.15, 0.45);
                m.add_mesh(&t.merged(), glam::Affine3A::from_scale_rotation_translation(Vec3::splat(sc), glam::Quat::from_rotation_y(r.range(0.0, tau)), at));
            }
        }
        for k in 0..2 + r.int(3) {
            let base = spot(r, 0.3, 0.8);
            if k % 3 == 1 {
                let rr = r.range(0.12, 0.22) * (0.6 + rad * 0.15);
                m.add(ico(rr, 0).jag(0.12, 2.0, s + 20 + k as u32), Xf::atv(base + Vec3::Y * rr * 0.3).s(1.0, 0.7, 1.0), Look::flat(vary(rock, r, 3.0, 0.05)));
            } else if k % 3 == 2 {
                let br = r.range(0.25, 0.4) * (0.7 + rad * 0.1);
                let col = vary(c(pal::LEAF), r, 5.0, 0.05);
                m.add(ico(br, 1).jag(0.1, 1.5, s + 30 + k as u32), Xf::atv(base + Vec3::Y * br * 0.5).s(1.0, 0.8, 1.0), Look::flat(col));
            } else {
                for b in 0..3 {
                    let ang = r.range(0.0, 360.0);
                    let tilt = 15.0 + 12.0 * b as f32;
                    m.add(cone(0.05, r.range(0.22, 0.34), 3).xf(Xf::id().s(1.0, 1.0, 0.35)), Xf::atv(base).ry(ang).rx(tilt), Look::flat(vary(shade(grass, 0.85), r, 4.0, 0.05)).no_occ());
                }
            }
        }
    }
    m.ground_ao = false;
    let thick = (depth * 0.6).max(0.6);
    let points = pts[0].iter().flat_map(|p| [v3(p.x, 0.07, p.z), v3(p.x, 0.07 - thick, p.z)]).collect();
    m.finish(Rig::None, ColliderHint::Hull { points }, 0, size)
}
