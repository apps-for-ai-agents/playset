use super::*;
use glam::Quat;

fn fin(poly: &[(f32, f32)], thick: f32) -> Geo {
    let p: Vec<Vec2> = poly.iter().map(|&(z, y)| Vec2::new(z, y)).collect();
    extrude(&p, thick).xf(Xf::id().ry(-90.0))
}

pub fn fish(cx: &mut Ctx) -> Prefab {
    let kind = cx.variant(4);
    let defaults = [0xf47a20, 0x2f62d8, 0xf5a02e, 0x3fbf9f];
    let main = cx.col("color", defaults[kind]);
    let size = cx.size();
    let mut m = cx.model();
    let white = c(0xfbfaf6);
    let black = c(0x1c1c22);
    let prof: Vec<(f32, f32)> = (0..=21)
        .map(|i| {
            let t = i as f32 / 21.0;
            (0.133 * (std::f32::consts::PI * t.powf(0.85)).sin().max(0.0).powf(0.75), t * 0.47)
        })
        .collect();
    let body = lathe(&prof, 12, false, false).xf(Xf::at(0.0, 0.0, -0.25).rx(90.0)).xf(Xf::id().s(0.62, 1.0, 1.0));
    let fin_col = match kind {
        0 => main,
        1 => c(0xf7d33a),
        2 => mix(main, c(0xfff1d0), 0.35),
        _ => shade(main, 0.85),
    };
    m.part("body", Vec3::ZERO);
    match kind {
        0 => {
            let g = body.bucket(3, |cen, _| {
                let d = [0.12f32, -0.03, -0.18].iter().map(|z| (cen.z - z).abs()).fold(1.0, f32::min);
                if d < 0.028 {
                    1
                } else if d < 0.042 {
                    2
                } else {
                    0
                }
            });
            m.add_geo(&g[0], Look::smooth(main).rough(0.4));
            m.add_geo(&g[1], Look::smooth(white).rough(0.4));
            m.add_geo(&g[2], Look::smooth(black).rough(0.4));
        }
        1 => {
            let g = body.bucket(3, |cen, n| {
                if n.y > 0.15 && cen.z < 0.08 && cen.z > -0.2 && cen.y > 0.03 {
                    1
                } else if n.y < -0.4 {
                    2
                } else {
                    0
                }
            });
            m.add_geo(&g[0], Look::smooth(main).rough(0.4));
            m.add_geo(&g[1], Look::smooth(c(0x152355)).rough(0.4));
            m.add_geo(&g[2], Look::smooth(mix(main, white, 0.35)).rough(0.4));
        }
        2 => {
            let g = body.bucket(2, |_, n| if n.y < -0.35 { 1 } else { 0 });
            m.add_geo(&g[0], Look::smooth(main).rough(0.35));
            m.add_geo(&g[1], Look::smooth(mix(main, c(0xfff3c4), 0.5)).rough(0.35));
        }
        _ => {
            let g = body.bucket(3, |cen, n| {
                if n.y < -0.35 {
                    2
                } else if (cen.z * 38.0 + cen.y * 14.0).sin() > 0.45 && n.y > -0.2 {
                    1
                } else {
                    0
                }
            });
            m.add_geo(&g[0], Look::smooth(main).rough(0.4));
            m.add_geo(&g[1], Look::smooth(shade(main, 0.62)).rough(0.4));
            m.add_geo(&g[2], Look::smooth(mix(main, c(0xf4ffd8), 0.55)).rough(0.4));
        }
    }
    for side in [1.0f32, -1.0] {
        let e = v3(0.05 * side, 0.035, 0.13);
        m.add(uv_sphere(0.042, 9, 5), Xf::atv(e).s(0.6, 1.0, 1.0), Look::smooth(white).rough(0.2).no_occ());
        m.add(uv_sphere(0.029, 8, 4), Xf::atv(e + v3(0.018 * side, 0.0, 0.006)).s(0.5, 1.0, 1.0), Look::smooth(c(0x111116)).rough(0.15).no_occ().no_ao());
        m.add(ico(0.009, 0), Xf::atv(e + v3(0.033 * side, 0.012, 0.014)), Look::smooth(c(0xffffff)).emit(0.5).no_occ().no_ao());
    }
    m.add(uv_sphere(0.022, 6, 3), Xf::at(0.0, -0.015, 0.215).s(1.3, 0.7, 0.6), Look::smooth(c(0x6a2a30)).rough(0.5).no_occ());
    let dorsal: &[(f32, f32)] = if kind == 1 { &[(0.1, 0.0), (0.02, 0.07), (-0.14, 0.06), (-0.2, 0.0)] } else { &[(0.1, 0.0), (0.03, 0.1), (-0.06, 0.12), (-0.12, 0.05), (-0.15, 0.0)] };
    m.add(fin(dorsal, 0.016), Xf::at(0.0, 0.105, 0.0), Look::smooth(fin_col).rough(0.5));
    m.add(fin(&[(0.0, 0.0), (-0.04, -0.06), (-0.1, -0.05), (-0.09, 0.0)], 0.014), Xf::at(0.0, -0.1, -0.06), Look::smooth(fin_col).rough(0.5));
    for side in [1.0f32, -1.0] {
        let name = if side > 0.0 { "fin_l" } else { "fin_r" };
        let piv = v3(0.065 * side, -0.035, 0.06);
        m.part(name, piv);
        m.add(fin(&[(0.0, 0.0), (-0.07, 0.035), (-0.1, 0.0), (-0.06, -0.03)], 0.012), Xf::atv(piv).ry(side * 28.0).rz(-side * 15.0), Look::smooth(fin_col).rough(0.5));
    }
    let tp = v3(0.0, 0.0, -0.24);
    m.part("tail", tp);
    let big = if kind == 2 { 1.45 } else { 1.0 };
    let tail: Vec<(f32, f32)> = [(0.03, 0.0), (-0.05, 0.06), (-0.15, 0.13), (-0.12, 0.03), (-0.1, 0.0), (-0.12, -0.03), (-0.15, -0.13), (-0.05, -0.06)].iter().map(|&(z, y)| (z * big, y * big)).collect();
    let tg = fin(&tail, 0.018).xf(Xf::atv(tp));
    if kind == 0 {
        let g = tg.bucket(2, move |cen, _| if cen.z < tp.z - 0.11 { 1 } else { 0 });
        m.add_geo(&g[0], Look::smooth(fin_col).rough(0.5));
        m.add_geo(&g[1], Look::smooth(black).rough(0.5));
    } else {
        let g = tg.bucket(2, move |cen, _| if cen.z < tp.z - 0.12 * big { 1 } else { 0 });
        m.add_geo(&g[0], Look::smooth(fin_col).rough(0.5));
        m.add_geo(&g[1], Look::smooth(mix(fin_col, white, 0.35)).rough(0.5));
    }
    m.part("body", Vec3::ZERO);
    m.ground_ao = false;
    m.ao_strength = 0.7;
    let col = m.auto_box();
    m.finish(Rig::Swimmer, col, 0, size)
}

fn branch(m: &mut Model, r: &mut Rng, p: Vec3, dir: Vec3, len: f32, rad: f32, depth: u32, col: Vec3, tip: Vec3, sides: usize, flat: Option<Vec3>) {
    let bend = v3(r.sym(0.25), 0.15, r.sym(0.25));
    let mut bend = bend;
    if let Some(n) = flat {
        bend -= n * bend.dot(n);
    }
    let mid = p + dir * len * 0.5 + bend * len * 0.3;
    let end = p + (dir + bend * 0.4).normalize() * len;
    m.add(tube(&[p, mid, end], &[rad, rad * 0.85, rad * 0.7], sides), Xf::id(), Look::smooth(col).rough(0.75));
    if depth == 0 {
        if sides > 3 {
            m.add(ico(rad * 0.95, 0), Xf::atv(end), Look::smooth(tip).rough(0.7).no_occ());
        }
        return;
    }
    let nd = (end - mid).normalize();
    let kids = if r.chance(0.25) { 3 } else { 2 };
    for k in 0..kids {
        let spread = r.range(22.0, 40.0).to_radians();
        let axis = match flat {
            Some(n) => n,
            None => {
                let a = r.range(0.0, std::f32::consts::TAU) + k as f32 * 2.1;
                nd.any_orthonormal_vector() * a.cos() + nd.cross(nd.any_orthonormal_vector()) * a.sin()
            }
        };
        let sgn = if k % 2 == 0 { 1.0 } else { -1.0 };
        let mut d = Quat::from_axis_angle(axis.normalize(), spread * sgn) * nd;
        d = (d + Vec3::Y * 0.35).normalize();
        if let Some(n) = flat {
            d = (d - n * d.dot(n)).normalize();
        }
        let nl = len * r.range(0.68, 0.85);
        branch(m, r, end, d, nl, rad * 0.75, depth - 1, col, tip, sides, flat);
    }
}

pub fn coral(cx: &mut Ctx) -> Prefab {
    let kind = cx.variant(4);
    let defaults = [0xf2708a, 0xf07ab8, 0xa24bc2, 0xf2883a];
    let col = cx.col("color", defaults[kind]);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let rock = c(0xa89f92);
    let tip = mix(col, c(0xfff4e8), 0.45);
    m.add(ico(0.32, 1).jag(0.2, 2.0, s).xf(Xf::id().s(1.3, 0.45, 1.1)), Xf::at(0.0, 0.06, 0.0), Look::flat(vary(rock, r, 4.0, 0.06)).jit(0.08));
    match kind {
        0 => {
            for k in 0..4 {
                let a = k as f32 * 1.57 + r.sym(0.4);
                let d = (v3(a.cos() * 0.45, 1.0, a.sin() * 0.45)).normalize();
                branch(&mut m, r, v3(a.cos() * 0.1, 0.12, a.sin() * 0.1), d, 0.26, 0.06, 2, col, tip, 4, None);
            }
        }
        1 => {
            let stem = c(0xf3b68c);
            m.add(frustum(0.2, 0.17, 0.24, 12), Xf::at(0.0, 0.08, 0.0), Look::smooth(stem).rough(0.7));
            m.add(cylinder(0.17, 0.02, 12), Xf::at(0.0, 0.31, 0.0), Look::flat(shade(col, 0.55)).no_occ());
            m.part("sway", v3(0.0, 0.3, 0.0));
            let mut body = Geo::new();
            let mut tips = Geo::new();
            for (ring, (rr, cnt)) in [(0.05f32, 6usize), (0.11, 10), (0.165, 14)].iter().enumerate() {
                for q in 0..*cnt {
                    let a = (q as f32 + 0.5 * ring as f32) / *cnt as f32 * std::f32::consts::TAU + r.sym(0.15);
                    let out = v3(a.cos(), 0.0, a.sin());
                    let l = r.range(0.85, 1.15) * (1.0 - ring as f32 * 0.12);
                    let p0 = v3(0.0, 0.31, 0.0) + out * *rr;
                    let p1 = p0 + out * (0.04 + 0.05 * ring as f32) * l + Vec3::Y * 0.13 * l;
                    let p2 = p1 + out * (0.05 + 0.05 * ring as f32) * l + Vec3::Y * (0.08 - 0.03 * ring as f32) * l + v3(r.sym(0.02), 0.0, r.sym(0.02));
                    body.append(&tube(&[p0, p1], &[0.028, 0.024], 4));
                    tips.append(&tube(&[p1, p2], &[0.024, 0.01], 4));
                }
            }
            m.add_geo(&body, Look::smooth(col).rough(0.6));
            m.add_geo(&tips, Look::smooth(tip).rough(0.6).no_occ());
            m.part("main", Vec3::ZERO);
        }
        2 => {
            m.part("sway", v3(0.0, 0.12, 0.0));
            let n = Quat::from_rotation_y(r.range(0.0, 3.14)) * Vec3::Z;
            m.add(cylinder(0.03, 0.12, 5), Xf::at(0.0, 0.08, 0.0), Look::smooth(shade(col, 0.8)).rough(0.8));
            for k in 0..3 {
                let side = n.cross(Vec3::Y).normalize();
                let d = (Vec3::Y + side * (k as f32 - 1.0) * 0.55).normalize();
                branch(&mut m, r, v3(0.0, 0.18, 0.0), d, 0.3, 0.022, 3, col, tip, 3, Some(n));
            }
            m.part("main", Vec3::ZERO);
        }
        _ => {
            let count = 7 + r.int(4);
            for k in 0..count {
                let a = k as f32 / count as f32 * std::f32::consts::TAU + r.sym(0.3);
                let d = if k == 0 { 0.0 } else { r.range(0.1, 0.26) };
                let h = r.range(0.25, 0.6) * if k == 0 { 1.25 } else { 1.0 };
                let rr = r.range(0.05, 0.075);
                let col = if k % 3 == 2 { mix(col, c(0xb46ae0), 0.6) } else { col };
                let p = v3(a.cos() * d, 0.1, a.sin() * d);
                let tilt = Xf::atv(p).rz(a.cos() * d * 60.0).rx(-a.sin() * d * 60.0);
                m.add(frustum(rr * 0.9, rr * 1.15, h, 8), tilt, Look::smooth(vary(col, r, 6.0, 0.06)).rough(0.7));
                m.add(torus(rr * 1.1, rr * 0.25, 8, 3), tilt.tl(0.0, h, 0.0), Look::smooth(tip).rough(0.7).no_occ());
                m.add(cylinder(rr * 0.85, 0.01, 8), tilt.tl(0.0, h - 0.002, 0.0), Look::flat(shade(col, 0.4)).no_occ().no_ao());
            }
        }
    }
    for k in 0..2 + r.int(3) {
        let a = r.range(0.0, std::f32::consts::TAU);
        let d = r.range(0.3, 0.45);
        m.add(ico(r.range(0.03, 0.06), 0).jag(0.2, 3.0, s + 10 + k as u32), Xf::at(a.cos() * d, 0.02, a.sin() * d), Look::flat(c(0xe8dcc0)).jit(0.06));
    }
    m.finish(Rig::Swayer, ColliderHint::Convex, 0, size)
}
