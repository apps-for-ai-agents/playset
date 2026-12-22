use super::*;
use glam::Quat;

fn rand_dir(r: &mut Rng) -> Vec3 {
    loop {
        let d = v3(r.sym(1.0), r.sym(1.0), r.sym(1.0));
        let l = d.length();
        if l > 0.2 && l <= 1.0 {
            return d / l;
        }
    }
}

pub fn asteroid(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x8f867c);
    let rad = cx.f("radius", 1.2).max(0.1);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let stretch = v3(r.range(1.05, 1.4), r.range(0.72, 0.92), r.range(0.82, 1.02));
    let ph = r.range(0.0, 40.0);
    let craters: Vec<(Vec3, f32, f32)> = (0..4 + r.int(4)).map(|_| (rand_dir(r), r.range(0.22, 0.5), r.range(0.07, 0.14))).collect();
    let cr = craters.clone();
    let disp = move |d: Vec3| -> (f32, f32) {
        let mut k = 1.0 + 0.2 * noise3(d * 1.2 + Vec3::splat(ph), s) + 0.07 * noise3(d * 3.3 + Vec3::splat(ph), s + 1);
        let mut inside = 0.0f32;
        for (c, a, dep) in &cr {
            let x = d.dot(*c).clamp(-1.0, 1.0).acos() / a;
            if x < 1.0 {
                k -= dep * (1.0 - x * x);
                inside = inside.max(1.0 - x);
            } else if x < 1.4 {
                k += dep * 0.45 * (1.0 - ((x - 1.2) / 0.2).abs());
            }
        }
        (k, inside)
    };
    let d2 = disp.clone();
    let g = ico(1.0, 3).map(move |p| {
        let d = p.normalize_or_zero();
        d * d2(d).0 * rad * stretch
    });
    let parts = g.bucket(3, |cen, _| {
        let d = (cen / (rad * stretch)).normalize_or_zero();
        let (_, inside) = disp(d);
        if inside > 0.35 {
            2
        } else if inside > 0.0 {
            1
        } else {
            0
        }
    });
    m.add_geo(&parts[0], Look::flat(col).jit(0.1).rough(0.95));
    m.add_geo(&parts[1], Look::flat(shade(col, 0.86)).jit(0.1).rough(0.95));
    m.add_geo(&parts[2], Look::flat(shade(col, 0.68)).jit(0.08).rough(0.95));
    for k in 0..2 + r.int(3) {
        let d = rand_dir(r);
        let base = d * disp(d).0 * rad * stretch;
        let rr = rad * r.range(0.08, 0.15);
        m.add(ico(rr, 0).jag(0.2, 2.0, s + 9 + k as u32), Xf::atv(base).ry(r.range(0.0, 90.0)), Look::flat(vary(shade(col, 1.08), r, 4.0, 0.06)).jit(0.08));
    }
    m.ground_ao = false;
    let (lo, hi) = m.bounds();
    let rr = ((hi - lo) * 0.5).min_element() * 0.95;
    m.finish(Rig::None, ColliderHint::Sphere { radius: rr, center: (lo + hi) * 0.5 }, 0, size)
}

fn ring_band(g: &mut Geo, r0: f32, r1: f32, seg: usize) {
    for side in [1.0f32, -1.0] {
        let n = Vec3::Y * side;
        for i in 0..seg {
            let a0 = i as f32 / seg as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / seg as f32 * std::f32::consts::TAU;
            let p = |r: f32, a: f32| v3(a.cos() * r, 0.0, a.sin() * r);
            let ids = [g.v(p(r0, a0), n), g.v(p(r1, a0), n), g.v(p(r1, a1), n), g.v(p(r0, a1), n)];
            if side > 0.0 {
                g.quad(ids[0], ids[3], ids[2], ids[1]);
            } else {
                g.quad(ids[0], ids[1], ids[2], ids[3]);
            }
        }
    }
}

pub fn planet(cx: &mut Ctx) -> Prefab {
    let kind = cx.variant(4);
    let defaults = [0xe0b27a, 0x7fa8e0, 0x3f7fd0, 0x4a3434];
    let main = cx.col("color", defaults[kind]);
    let rad = cx.f("radius", 3.0).max(0.2);
    let ring = cx.b("ring", kind == 0 || kind == 1);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let tilt = Xf::id().rz(r.range(12.0, 24.0)).rx(r.range(-10.0, 10.0));
    let ph = r.range(0.0, 30.0);
    let sphere = if kind >= 2 { ico(rad, 3).xf(tilt) } else { uv_sphere(rad, 30, 18).xf(tilt) };
    let up = tilt.0.transform_vector3(Vec3::Y).normalize();
    let wob = move |p: Vec3| noise3(p / rad * 1.8 + Vec3::splat(ph), s);
    match kind {
        0 | 1 => {
            let pal: Vec<Vec3> = if kind == 0 {
                vec![main, mix(main, c(0xfff3dc), 0.55), shade(main, 0.78), mix(main, c(0xb8693e), 0.5), mix(main, c(0xfff3dc), 0.3), shade(main, 0.9)]
            } else {
                vec![main, mix(main, c(0xffffff), 0.5), shade(main, 0.8), mix(main, c(0x9fe0f0), 0.45), mix(main, c(0xffffff), 0.25)]
            };
            let nb = 11.0 + r.range(0.0, 4.0);
            let n = pal.len();
            let spot = (Quat::from_rotation_y(r.range(0.0, 6.28)) * v3(0.0, -0.32, 0.95).normalize(), 0.22);
            let spot_d = tilt.0.transform_vector3(spot.0).normalize();
            let groups = sphere.bucket(n + 1, move |cen, _| {
                let d = cen.normalize_or_zero();
                if kind == 0 && d.dot(spot_d) > (1.0 - spot.1 * spot.1 * 0.5) {
                    return n;
                }
                let lat = d.dot(up);
                let v = (lat + 1.0) * 0.5 * nb + 0.55 * wob(cen * v3(1.0, 2.5, 1.0)) + 0.25 * (lat * 9.0 + ph).sin();
                (v.floor().rem_euclid(n as f32)) as usize
            });
            for (i, g) in groups.iter().enumerate() {
                let col = if i == n { mix(c(0xc0502e), main, 0.25) } else { pal[i] };
                m.add_geo(g, Look::smooth(col).rough(0.85));
            }
        }
        2 => {
            let green = c(0x6cbf5a);
            let sand = c(0xd9c08a);
            let groups = sphere.bucket(4, move |cen, _| {
                let d = cen.normalize_or_zero();
                if d.dot(up).abs() > 0.84 {
                    return 3;
                }
                let h = wob(cen) + 0.35 * noise3(cen / rad * 4.0, s + 2);
                if h > 0.42 {
                    2
                } else if h > 0.08 {
                    1
                } else {
                    0
                }
            });
            m.add_geo(&groups[0], Look::smooth(main).rough(0.35));
            m.add_geo(&groups[1], Look::smooth(green).rough(0.9));
            m.add_geo(&groups[2], Look::smooth(sand).rough(0.9));
            m.add_geo(&groups[3], Look::smooth(c(0xf4f8fb)).rough(0.8));
            let shell = ico(rad * 1.045, 3).xf(tilt);
            let cl = shell.bucket(2, move |cen, _| if noise3(cen / rad * 2.6 + Vec3::splat(ph + 7.0), s + 5) > 0.32 { 1 } else { 0 });
            m.add_geo(&cl[1], Look::smooth(c(0xffffff)).rough(0.9).no_occ());
        }
        _ => {
            let groups = sphere.bucket(4, move |cen, _| {
                let h = noise3(cen / rad * 1.8 + Vec3::splat(ph), s + 3);
                if h.abs() < 0.07 {
                    2
                } else if h.abs() < 0.14 {
                    3
                } else if h > 0.3 {
                    1
                } else {
                    0
                }
            });
            m.add_geo(&groups[0], Look::flat(main).jit(0.08).rough(0.95));
            m.add_geo(&groups[1], Look::flat(shade(main, 0.7)).jit(0.08).rough(0.95));
            m.add_geo(&groups[2], Look::flat(c(0xffa040)).emit(1.0).no_occ().no_ao());
            m.add_geo(&groups[3], Look::flat(c(0xc8401e)).emit(0.45).jit(0.06).no_occ());
        }
    }
    if ring {
        let bands = [(1.35, 1.55, 0.75), (1.58, 1.9, 1.0), (1.97, 2.05, 0.6), (2.08, 2.35, 0.88)];
        let rc = if kind == 1 { mix(main, c(0xffffff), 0.6) } else { mix(main, c(0xfff3dc), 0.4) };
        for (i, (a, b, k)) in bands.iter().enumerate() {
            let mut g = Geo::new();
            ring_band(&mut g, rad * a, rad * b, 56);
            let col = if i % 2 == 0 { shade(rc, *k) } else { mix(rc, c(0xb8693e), 0.25 * k) };
            m.add(g, tilt, Look::flat(col).rough(0.8).no_occ());
        }
    }
    m.ground_ao = false;
    m.finish(Rig::None, ColliderHint::Sphere { radius: rad, center: Vec3::ZERO }, 0, size)
}

fn solar_panel(m: &mut Model, at: Vec3, len: f32, w: f32, cells: usize, along: Vec3) {
    let frame = c(0xc9ced6);
    let cell = c(0x23408f);
    let q = Quat::from_rotation_arc(Vec3::X, along.normalize());
    let x = Xf::atv(at).rq(q);
    m.add(cube(v3(len, 0.03, w)), x.tl(len * 0.5, 0.0, 0.0), Look::flat(frame).metal(0.6).rough(0.4));
    let cl = (len - 0.04 * (cells as f32 + 1.0)) / cells as f32;
    for i in 0..cells {
        let cxp = 0.04 + cl * 0.5 + i as f32 * (cl + 0.04);
        m.add(cube(v3(cl, 0.045, w - 0.06)), x.tl(cxp, 0.0, 0.0), Look::flat(cell).metal(0.35).rough(0.2).jit(0.05).no_occ());
    }
}

pub fn satellite(cx: &mut Ctx) -> Prefab {
    let foil = cx.col("color", 0xf0c050);
    let size = cx.size();
    let mut m = cx.model();
    let white = c(0xeceef2);
    let grey = c(0x8d939c);
    m.part("spin", Vec3::ZERO);
    m.add(prism(8, 0.36, 0.72), Xf::at(0.0, -0.36, 0.0), Look::flat(foil).metal(0.45).rough(0.35).jit(0.16));
    m.add(prism(8, 0.38, 0.06), Xf::at(0.0, 0.36, 0.0), Look::flat(white).rough(0.5));
    m.add(prism(8, 0.38, 0.06), Xf::at(0.0, -0.42, 0.0), Look::flat(white).rough(0.5));
    for side in [1.0f32, -1.0] {
        m.add(cylinder(0.03, 0.45, 6).xf(Xf::id().rz(-90.0 * side)), Xf::at(0.33 * side, 0.0, 0.0), Look::smooth(grey).metal(0.7).rough(0.35));
        solar_panel(&mut m, v3(0.75 * side, 0.0, 0.0), 1.5, 0.62, 4, v3(side, 0.0, 0.0));
    }
    let dish = lathe(&[(0.0, 0.0), (0.12, 0.016), (0.22, 0.055), (0.3, 0.1), (0.34, 0.13)], 14, false, false);
    let dx = Xf::at(0.0, 0.5, 0.0).rx(-35.0);
    m.add(dish.clone().flipped(), dx, Look::smooth(white).rough(0.4).no_occ());
    m.add(dish, dx.tl(0.0, -0.014, 0.0), Look::smooth(shade(white, 0.8)).rough(0.4));
    m.add(cylinder(0.035, 0.14, 6), Xf::at(0.0, 0.39, 0.0), Look::smooth(grey).metal(0.7));
    m.add(cylinder(0.012, 0.22, 4), dx.tl(0.0, 0.0, 0.0), Look::flat(grey).metal(0.7).no_occ());
    m.add(uv_sphere(0.035, 6, 4), dx.tl(0.0, 0.22, 0.0), Look::smooth(grey).metal(0.7).no_occ());
    m.add(cylinder(0.01, 0.5, 4), Xf::at(0.2, -0.42, 0.15).rx(180.0).rz(20.0), Look::flat(grey).no_occ());
    m.add(cylinder(0.01, 0.4, 4), Xf::at(-0.2, -0.42, -0.15).rx(180.0).rz(-25.0), Look::flat(grey).no_occ());
    m.add(ico(0.03, 0), Xf::at(0.0, -0.48, 0.0), Look::flat(c(0xff4040)).emit(1.0).no_occ().no_ao());
    m.add(cube(v3(0.12, 0.12, 0.08)), Xf::at(0.0, 0.0, 0.37), Look::flat(c(0x2b2f38)).metal(0.4).rough(0.3));
    m.add(uv_sphere(0.045, 8, 4), Xf::at(0.0, 0.0, 0.42), Look::smooth(c(0x6fd0ff)).emit(0.5).rough(0.1).no_occ());
    m.socket("light", v3(0.0, -0.48, 0.0));
    m.anim.spin_rate = 0.35;
    m.anim.bob = 0.04;
    m.ground_ao = false;
    let col = m.auto_box();
    m.finish(Rig::Spinner, col, 0, size)
}

pub fn space_station(cx: &mut Ctx) -> Prefab {
    let accent = cx.col("color", 0xd9573b);
    let size = cx.size();
    let mut m = cx.model();
    let white = c(0xe9ebef);
    let grey = c(0x9aa1ab);
    let dark = c(0x3a3f4a);
    let win = Look::flat(c(0xffe7a0)).emit(0.9).no_occ().no_ao();
    m.add(cylinder(0.32, 3.2, 12), Xf::at(0.0, -1.6, 0.0), Look::smooth(white).rough(0.5));
    for y in [-1.2f32, -0.4, 0.6, 1.3] {
        m.add(cylinder(0.36, 0.12, 12), Xf::at(0.0, y, 0.0), Look::smooth(grey).metal(0.5).rough(0.4));
    }
    m.add(uv_sphere(0.62, 14, 9), Xf::id(), Look::smooth(white).rough(0.45));
    m.add(torus(0.63, 0.05, 16, 4), Xf::id(), Look::smooth(accent).rough(0.5));
    for k in 0..6 {
        let a = k as f32 / 6.0 * std::f32::consts::TAU;
        m.add(cube(v3(0.1, 0.07, 0.02)), Xf::at(a.sin() * 0.6, 0.2, a.cos() * 0.6).ry(a.to_degrees()), win);
    }
    m.add(cylinder(0.2, 0.3, 10), Xf::at(0.0, 1.6, 0.0), Look::smooth(grey).metal(0.5));
    m.add(torus(0.22, 0.05, 12, 4), Xf::at(0.0, 1.9, 0.0), Look::smooth(accent).rough(0.5));
    m.add(ico(0.04, 0), Xf::at(0.0, 1.98, 0.0), Look::flat(c(0xff4040)).emit(1.0).no_occ().no_ao());
    for (y, ang) in [(-1.45f32, 0.0f32), (1.15, 90.0)] {
        for side in [1.0f32, -1.0] {
            let along = Quat::from_rotation_y(ang.to_radians()) * v3(side, 0.0, 0.0);
            m.add(cylinder(0.025, 0.6, 4).xf(Xf::id().rz(-90.0)), Xf::atv(v3(0.0, y, 0.0) + along * 0.3).ry(ang + if side < 0.0 { 180.0 } else { 0.0 }), Look::flat(grey).metal(0.6));
            solar_panel(&mut m, v3(0.0, y, 0.0) + along * 0.6, 1.8, 0.7, 5, along);
        }
    }
    m.add(cylinder(0.012, 0.7, 4), Xf::at(0.12, -1.6, 0.1).rx(180.0), Look::flat(grey).no_occ());
    m.part("spin", Vec3::ZERO);
    let rr = 2.4;
    m.add(torus(rr, 0.3, 36, 8), Xf::id(), Look::smooth(white).rough(0.45));
    m.add(torus(rr + 0.27, 0.06, 36, 4), Xf::id(), Look::smooth(accent).rough(0.5).no_occ());
    for k in 0..24 {
        let a = (k as f32 + 0.5) / 24.0 * std::f32::consts::TAU;
        m.add(cube(v3(0.2, 0.1, 0.02)), Xf::at(a.sin() * (rr + 0.3), 0.12, a.cos() * (rr + 0.3)).ry(a.to_degrees()), win);
    }
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        let d = v3(a.sin(), 0.0, a.cos());
        m.add(cylinder(0.07, rr - 0.85, 6).xf(Xf::id().rx(90.0)), Xf::atv(d * 0.6).ry(a.to_degrees()), Look::smooth(grey).metal(0.5).rough(0.4));
    }
    m.add(cylinder(0.75, 0.16, 16).centered(), Xf::id(), Look::smooth(dark).metal(0.4).rough(0.4));
    m.anim.spin_rate = 0.25;
    m.anim.bob = 0.0;
    m.ground_ao = false;
    m.socket("dock", v3(0.0, 1.95, 0.0));
    m.finish(Rig::Spinner, ColliderHint::Cylinder { half_height: 2.0, radius: rr + 0.3, center: Vec3::ZERO }, 0, size)
}
