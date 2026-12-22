use super::characters::{face_point, HIP, NECK, SHOULDER};
use super::*;
use glam::Quat;

fn bone(m: &mut Model, a: Vec3, b: Vec3, r: f32, col: Vec3) {
    m.add(tube(&[a, b], &[r, r * 0.85], 5), Xf::id(), Look::smooth(col).rough(0.6));
}

fn knob(m: &mut Model, p: Vec3, r: f32, col: Vec3) {
    m.add(ico(r, 0), Xf::atv(p), Look::smooth(col).rough(0.6));
}

fn rib(m: &mut Model, y: f32, a: f32, b: f32, col: Vec3) {
    for side in [1.0f32, -1.0] {
        let path: Vec<Vec3> = (0..5)
            .map(|i| {
                let th = (i as f32 / 4.0) * 150f32.to_radians();
                v3(side * a * th.sin(), y - 0.03 * th.sin(), -0.05 + b * (1.0 - th.cos()) * 0.5)
            })
            .collect();
        m.add(tube(&path, &[0.024, 0.026, 0.022, 0.019, 0.016], 4), Xf::id(), Look::smooth(col).rough(0.6));
    }
}

pub fn skeleton(cx: &mut Ctx) -> Prefab {
    let bonec = cx.col("color", 0xeee4cc);
    let glow = cx.col("glow", 0x86f3ff);
    let kind = cx.variant(3);
    let size = cx.size();
    let mut m = cx.model();
    let joint = shade(bonec, 0.86);
    let dark = c(0x1d1a22);
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "leg_l" } else { "leg_r" };
        let x = 0.1 * side;
        m.part(name, v3(x, HIP, 0.0));
        bone(&mut m, v3(x, HIP + 0.02, 0.0), v3(x, 0.25, 0.01), 0.034, bonec);
        knob(&mut m, v3(x, 0.245, 0.012), 0.048, joint);
        bone(&mut m, v3(x, 0.24, 0.012), v3(x, 0.08, 0.0), 0.03, bonec);
        m.add(bevel_box(v3(0.11, 0.07, 0.2), 0.03), Xf::at(x, 0.04, 0.04), Look::smooth(bonec).rough(0.6));
    }
    m.part("body", v3(0.0, HIP, 0.0));
    m.add(uv_sphere(0.16, 8, 4), Xf::at(0.0, 0.48, -0.01).s(1.15, 0.55, 0.8), Look::smooth(bonec).rough(0.6));
    for (i, y) in [0.55f32, 0.63, 0.71, 0.78].iter().enumerate() {
        m.add(prism(6, 0.042 - i as f32 * 0.002, 0.05), Xf::at(0.0, *y, -0.055), Look::flat(joint).rough(0.6));
    }
    rib(&mut m, 0.77, 0.2, 0.22, bonec);
    rib(&mut m, 0.69, 0.195, 0.22, bonec);
    rib(&mut m, 0.61, 0.165, 0.19, bonec);
    m.add(bevel_box(v3(0.05, 0.22, 0.03), 0.012), Xf::at(0.0, 0.68, 0.165), Look::smooth(bonec).rough(0.6));
    m.add(tube(&[v3(-0.2, 0.8, 0.0), v3(0.0, 0.82, 0.05), v3(0.2, 0.8, 0.0)], &[0.022], 4), Xf::id(), Look::smooth(bonec).rough(0.6));
    m.add(prism(6, 0.035, 0.08), Xf::at(0.0, 0.81, -0.03), Look::flat(joint).rough(0.6));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "arm_l" } else { "arm_r" };
        let x = 0.215 * side;
        m.part(name, v3(x, SHOULDER, 0.0));
        knob(&mut m, v3(x, SHOULDER, 0.0), 0.045, joint);
        bone(&mut m, v3(x, SHOULDER, 0.0), v3(x + 0.04 * side, 0.6, 0.0), 0.028, bonec);
        knob(&mut m, v3(x + 0.04 * side, 0.6, 0.0), 0.036, joint);
        bone(&mut m, v3(x + 0.04 * side, 0.6, 0.0), v3(x + 0.06 * side, 0.45, 0.02), 0.024, bonec);
        m.add(ico(0.05, 0), Xf::at(x + 0.065 * side, 0.41, 0.025).s(0.8, 1.0, 1.0), Look::smooth(bonec).rough(0.6));
    }
    let hand_r = v3(-0.28, 0.41, 0.03);
    let steel = mix(c(0xaab2bc), c(0x9a6a45), 0.25);
    m.part("arm_r", v3(-0.215, SHOULDER, 0.0));
    let sx = Xf::atv(hand_r).rx(-20.0);
    m.add(bevel_box(v3(0.02, 0.075, 0.5), 0.008), sx.tl(0.0, 0.0, 0.33), Look::flat(steel).metal(0.7).rough(0.4));
    m.add(cone(0.038, 0.07, 4).xf(Xf::id().s(0.5, 1.0, 1.0).rx(90.0)), sx.tl(0.0, 0.0, 0.58), Look::flat(steel).metal(0.7).rough(0.4));
    m.add(cube(v3(0.04, 0.2, 0.035)), sx.tl(0.0, 0.0, 0.075), Look::flat(c(0x6b4a2e)).rough(0.6));
    m.add(cylinder(0.02, 0.12, 6).xf(Xf::id().rx(90.0)), sx.tl(0.0, 0.0, -0.06), Look::smooth(c(0x4a3020)).rough(0.7));
    m.add(ico(0.03, 0), sx.tl(0.0, 0.0, -0.07), Look::flat(c(pal::GOLD)).metal(0.7).rough(0.35));
    if kind == 1 {
        m.part("arm_l", v3(0.215, SHOULDER, 0.0));
        let at = v3(0.34, 0.5, 0.06);
        m.add(cylinder(0.19, 0.04, 10).centered().xf(Xf::id().rz(90.0)), Xf::atv(at), Look::flat(c(0x8a5a36)).jit(0.08).rough(0.8));
        m.add(torus(0.19, 0.018, 10, 3).xf(Xf::id().rz(90.0)), Xf::atv(at), Look::smooth(c(0x6c7078)).metal(0.7).rough(0.4).no_occ());
        m.add(hemisphere(0.06, 8, 2).xf(Xf::id().rz(-90.0)), Xf::atv(at + v3(0.02, 0.0, 0.0)), Look::smooth(c(0x8c9098)).metal(0.7).rough(0.35));
    }
    m.part("head", v3(0.0, NECK, 0.0));
    let hc = v3(0.0, 1.13, 0.0);
    let hr = 0.3;
    m.add(uv_sphere(hr, 10, 7), Xf::atv(hc).s(1.0, 0.95, 1.0), Look::smooth(bonec).rough(0.55));
    m.add(round_box_n(v3(0.36, 0.17, 0.3), 0.06, 1), Xf::at(0.0, 0.93, 0.03), Look::smooth(bonec).rough(0.55));
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.058;
        m.add(cube(v3(0.042, 0.05, 0.02)), Xf::at(x, 0.95, 0.185 - x.abs() * 0.12).ry(-x.signum() * x.abs() * 160.0), Look::flat(shade(bonec, 1.06)).rough(0.5).no_occ());
    }
    m.add(cube(v3(0.25, 0.012, 0.02)), Xf::at(0.0, 0.95, 0.18), Look::flat(dark).no_occ().no_ao());
    for side in [1.0f32, -1.0] {
        let (p, n) = face_point(hc, hr, 0.115 * side, -0.02);
        let q = Quat::from_rotation_arc(Vec3::Z, n);
        m.add(uv_sphere(0.085, 6, 3), Xf::atv(p - n * 0.025).rq(q).s(1.0, 1.1, 0.4), Look::smooth(dark).rough(0.9).no_occ().no_ao());
        m.add(ico(0.036, 0), Xf::atv(p + n * 0.012), Look::smooth(glow).emit(1.2).no_occ().no_ao());
    }
    let (p, n) = face_point(hc, hr, 0.0, -0.13);
    m.add(cone(0.035, 0.06, 3).xf(Xf::id().rx(180.0).s(1.0, 1.0, 0.4)), Xf::atv(p + n * 0.005).rq(Quat::from_rotation_arc(Vec3::Z, n)), Look::flat(dark).no_occ().no_ao());
    let (p, n) = face_point(hc, hr, 0.14, 0.17);
    m.add(cube(v3(0.008, 0.09, 0.01)), Xf::atv(p).rq(Quat::from_rotation_arc(Vec3::Z, n)).rz(25.0), Look::flat(shade(bonec, 0.6)).no_occ().no_ao());
    if kind == 2 {
        let iron = c(0x6d6a66);
        m.add(hemisphere(hr * 1.07, 11, 3), Xf::atv(hc + v3(0.0, 0.03, -0.01)).rx(-8.0), Look::smooth(iron).metal(0.6).rough(0.45));
        m.add(torus(hr * 1.07, 0.025, 11, 3), Xf::atv(hc + v3(0.0, 0.03, -0.01)).rx(-8.0), Look::smooth(shade(iron, 0.8)).metal(0.6).rough(0.45).no_occ());
        for side in [1.0f32, -1.0] {
            let path: Vec<Vec3> = (0..4)
                .map(|i| {
                    let t = i as f32 / 3.0;
                    hc + v3(side * (0.28 + 0.12 * t), 0.08 + 0.2 * t * t, -0.02 - 0.03 * t)
                })
                .collect();
            m.add(tube(&path, &[0.05, 0.04, 0.026, 0.006], 4), Xf::id(), Look::smooth(c(0xf3ead4)).rough(0.5));
        }
    }
    m.part("body", v3(0.0, HIP, 0.0));
    m.socket("hand_r", hand_r);
    m.socket("head", v3(0.0, 1.5, 0.0));
    m.anim.stride = 0.7;
    m.anim.run_speed = 4.0;
    let r = 0.3;
    m.finish(Rig::Biped, ColliderHint::Capsule { half_height: 0.75 - r, radius: r, center: v3(0.0, 0.75, 0.0) }, 0, size)
}

pub fn pillar(cx: &mut Ctx) -> Prefab {
    let stone = cx.col("color", 0x9d988c);
    let kind = cx.variant(3);
    let h = cx.f("height", 3.0).max(0.8);
    let w = cx.f("width", 0.7).max(0.2);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let mortar = shade(stone, 0.45);
    let moss = c(0x5f8a3a);
    let st = |r: &mut Rng| Look::flat(vary(stone, r, 4.0, 0.07)).jit(0.06).rough(0.9);
    m.add(bevel_box(v3(w * 1.4, 0.2, w * 1.4), 0.03), Xf::at(0.0, 0.1, 0.0), st(r));
    m.add(bevel_box(v3(w * 1.2, 0.12, w * 1.2), 0.03), Xf::at(0.0, 0.26, 0.0), st(r));
    let top = if kind == 2 { h * r.range(0.35, 0.6) } else { h - 0.32 };
    let y0 = 0.32;
    let n = ((top - y0) / 0.5).ceil().max(1.0) as usize;
    let dh = (top - y0) / n as f32;
    if kind == 1 {
        m.add(cube(v3(w * 0.86, top - y0, w * 0.86)), Xf::at(0.0, (top + y0) * 0.5, 0.0), Look::flat(mortar).no_occ());
    } else {
        m.add(prism(10, w * 0.42, top - y0), Xf::at(0.0, y0, 0.0), Look::flat(mortar).no_occ());
    }
    for i in 0..n {
        let y = y0 + dh * i as f32 + 0.008;
        let last = i + 1 == n;
        if kind == 1 {
            let g = bevel_box(v3(w * r.range(0.95, 1.0), dh - 0.016, w * r.range(0.95, 1.0)), 0.04);
            m.add(g, Xf::at(r.sym(0.012), y + dh * 0.5, r.sym(0.012)).ry(r.sym(2.5)), st(r));
        } else {
            let rr = w * 0.5 * r.range(0.96, 1.02);
            let mut g = prism(12, rr, dh - 0.016);
            if kind == 2 && last {
                let hh = dh - 0.016;
                g = g.map(move |p| if p.y > hh * 0.5 { v3(p.x, hh * (0.45 + 0.5 * (0.5 + 0.5 * noise3(p * 9.0, s + 3))), p.z) } else { p });
            }
            m.add(g, Xf::at(r.sym(0.01), y, r.sym(0.01)).ry(r.range(0.0, 30.0)), st(r));
        }
    }
    if kind != 2 {
        m.add(bevel_box(v3(w * 1.15, 0.12, w * 1.15), 0.03), Xf::at(0.0, h - 0.26, 0.0), st(r));
        m.add(bevel_box(v3(w * 1.35, 0.2, w * 1.35), 0.03), Xf::at(0.0, h - 0.1, 0.0), st(r));
    } else {
        for k in 0..3 + r.int(2) {
            let a = r.range(0.0, std::f32::consts::TAU);
            let d = w * r.range(0.9, 1.5);
            let rr = w * r.range(0.12, 0.2);
            m.add(ico(rr, 0).jag(0.2, 2.0, s + 10 + k as u32), Xf::at(a.cos() * d, rr * 0.5, a.sin() * d).ry(r.range(0.0, 90.0)), st(r));
        }
        let a = r.range(0.0, std::f32::consts::TAU);
        let d = w * 1.6;
        m.add(prism(12, w * 0.48, 0.45), Xf::at(a.cos() * d, w * 0.48, a.sin() * d).ry(-a.to_degrees() + 90.0).rx(90.0).tl(0.0, -0.22, 0.0), st(r));
    }
    for k in 0..2 + r.int(3) {
        let a = r.range(0.0, std::f32::consts::TAU);
        let d = w * 0.62;
        m.add(ico(w * r.range(0.1, 0.16), 0).jag(0.2, 3.0, s + 30 + k as u32), Xf::at(a.cos() * d, 0.3, a.sin() * d).s(1.3, 0.45, 1.3), Look::flat(vary(moss, r, 6.0, 0.08)).jit(0.08).no_occ());
    }
    let hh = if kind == 2 { top } else { h };
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: hh * 0.5, radius: w * 0.6, center: v3(0.0, hh * 0.5, 0.0) }, 0, size)
}

pub fn dungeon_floor(cx: &mut Ctx) -> Prefab {
    let stone = cx.col("color", 0x8d8f96);
    let n = cx.i("tiles", 4).clamp(1, 8) as usize;
    let ts = cx.f("tile", 1.0).max(0.2);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let w = n as f32 * ts;
    let gap = ts * 0.05;
    m.add(cube(v3(w, 0.08, w)), Xf::at(0.0, 0.04, 0.0), Look::flat(c(0x3a383d)).rough(1.0).no_occ());
    let moss = c(0x5f8a3a);
    for k in 0..n {
        for i in 0..n {
            let cxp = -w * 0.5 + (i as f32 + 0.5) * ts;
            let czp = -w * 0.5 + (k as f32 + 0.5) * ts;
            let th = 0.07 + r.range(-0.01, 0.015);
            let col = vary(stone, r, 4.0, 0.08);
            let roll = r.range(0.0, 1.0);
            if roll < 0.06 && n > 1 {
                for q in 0..3 {
                    let rr = ts * r.range(0.08, 0.14);
                    m.add(ico(rr, 0).jag(0.2, 2.0, s + q + (k * n + i) as u32 * 7), Xf::at(cxp + r.sym(ts * 0.3), 0.08 + rr * 0.3, czp + r.sym(ts * 0.3)), Look::flat(vary(stone, r, 4.0, 0.08)).jit(0.06));
                }
                continue;
            }
            if roll < 0.2 {
                let along_x = r.chance(0.5);
                let cut = r.range(0.35, 0.65);
                for half in 0..2 {
                    let (a, b) = if half == 0 { (0.0, cut) } else { (cut, 1.0) };
                    let len = (b - a) * (ts - gap) - gap * 0.6;
                    let mid = -0.5 * (ts - gap) + (a + b) * 0.5 * (ts - gap);
                    let (sx, sz, ox, oz) = if along_x { (len, ts - gap, mid, 0.0) } else { (ts - gap, len, 0.0, mid) };
                    m.add(bevel_box(v3(sx, th, sz), 0.022), Xf::at(cxp + ox, 0.08 + th * 0.5, czp + oz).ry(r.sym(2.0)).rx(r.sym(1.5)).rz(r.sym(1.5)), Look::flat(vary(col, r, 2.0, 0.04)).jit(0.05).rough(0.9));
                }
            } else {
                m.add(bevel_box(v3(ts - gap, th, ts - gap), 0.025), Xf::at(cxp + r.sym(0.01), 0.08 + th * 0.5, czp + r.sym(0.01)).ry(r.sym(1.5)).rx(r.sym(0.8)).rz(r.sym(0.8)), Look::flat(col).jit(0.05).rough(0.9));
            }
            if r.chance(0.18) {
                let px = cxp + ts * 0.5 * if r.chance(0.5) { 1.0 } else { -1.0 };
                let pz = czp + r.sym(ts * 0.4);
                m.add(ico(ts * 0.07, 0).jag(0.2, 3.0, s + 90 + (k * n + i) as u32), Xf::at(px.clamp(-w * 0.5 + 0.05, w * 0.5 - 0.05), 0.09, pz).s(1.0, 0.4, 2.2), Look::flat(vary(moss, r, 6.0, 0.08)).no_occ());
            }
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, 0.075, w * 0.5), center: v3(0.0, 0.075, 0.0) }, 0, size)
}
