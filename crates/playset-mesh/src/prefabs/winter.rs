use super::characters::face_point;
use super::*;
use glam::Quat;

pub fn snowman(cx: &mut Ctx) -> Prefab {
    let scarf = cx.col("color", 0xd8343a);
    let kind = cx.variant(3);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let snow = c(0xf3f7fc);
    let coal = Look::smooth(c(0x22222a)).rough(0.35);
    let stick = c(0x6b4a2e);
    let sl = Look::smooth(snow).rough(0.85);
    m.add(hemisphere(0.62, 12, 3).xf(Xf::id().s(1.0, 0.24, 1.0)), Xf::id(), sl);
    m.add(uv_sphere(0.46, 12, 8).jag(0.035, 2.5, s), Xf::at(0.0, 0.44, 0.0).s(1.0, 0.92, 1.0), sl);
    let mid = v3(0.0, 1.0, 0.0);
    m.add(uv_sphere(0.34, 12, 8).jag(0.03, 3.0, s + 1), Xf::atv(mid), sl);
    for y in [0.14f32, 0.01, -0.12] {
        let (p, n) = face_point(mid, 0.34, 0.0, y);
        m.add(ico(0.04, 0), Xf::atv(p + n * 0.01), coal);
    }
    for side in [1.0f32, -1.0] {
        let lift = r.range(0.15, 0.4);
        let a = v3(side * 0.28, 1.06, 0.0);
        let b = v3(side * 0.72, 1.12 + lift, 0.06);
        let path = [a, a.lerp(b, 0.5) + v3(0.0, 0.03, 0.0), b];
        m.add(tube(&path, &[0.028, 0.022, 0.012], 4), Xf::id(), Look::flat(stick).rough(0.8));
        let k = a.lerp(b, 0.65);
        m.add(tube(&[k, k + v3(side * 0.1, 0.13, 0.0), k + v3(side * 0.12, 0.17, 0.01)], &[0.014, 0.01, 0.005], 3), Xf::id(), Look::flat(stick).rough(0.8));
        let k = a.lerp(b, 0.85);
        m.add(tube(&[k, k + v3(side * 0.1, -0.05, 0.03)], &[0.011, 0.005], 3), Xf::id(), Look::flat(stick).rough(0.8));
    }
    let neck = v3(0.0, 1.31, 0.0);
    let band = torus(0.24, 0.065, 14, 5).xf(Xf::atv(neck));
    let stripes = band.bucket(2, move |cen, _| if (((cen.z.atan2(cen.x) + 3.2) / 6.4 * 10.0).floor() as i32) % 2 == 0 { 0 } else { 1 });
    let white = c(0xf5f1e8);
    m.add_geo(&stripes[0], Look::smooth(scarf).rough(0.85));
    m.add_geo(&stripes[1], Look::smooth(white).rough(0.85));
    let tail = thick_surface(|u, v| v3((u - 0.5) * 0.13, -v * 0.36, (v * 2.5).sin() * 0.03), 2, 4, 0.035);
    m.add(tail, Xf::at(0.13, 1.28, 0.24).rz(10.0).ry(15.0), Look::smooth(scarf).rough(0.85));
    m.add(cube(v3(0.13, 0.03, 0.04)), Xf::at(0.142, 0.93, 0.255).rz(10.0).ry(15.0), Look::flat(white).no_occ());
    m.part("crown", neck);
    let hc = v3(0.0, 1.56, 0.0);
    let hr = 0.26;
    m.add(uv_sphere(hr, 12, 9).jag(0.025, 3.0, s + 2), Xf::atv(hc), sl);
    for side in [1.0f32, -1.0] {
        let (p, n) = face_point(hc, hr, 0.09 * side, 0.06);
        m.add(ico(0.036, 1), Xf::atv(p + n * 0.005).s(0.9, 1.15, 0.8), coal);
        m.add(ico(0.01, 0), Xf::atv(p + n * 0.035 + v3(0.012 * side, 0.016, 0.0)), Look::smooth(c(0xffffff)).emit(0.4).no_occ().no_ao());
    }
    let (p, n) = face_point(hc, hr, 0.0, -0.01);
    m.add(cone(0.048, 0.26, 7), Xf::atv(p - n * 0.03).rq(Quat::from_rotation_arc(Vec3::Y, (n + v3(0.0, -0.15, 0.0)).normalize())), Look::smooth(c(0xf2862e)).rough(0.6));
    for i in 0..5 {
        let t = i as f32 / 4.0 * 2.0 - 1.0;
        let (p, n) = face_point(hc, hr, t * 0.095, -0.115 + 0.035 * t * t);
        m.add(ico(0.019, 0), Xf::atv(p + n * 0.004), coal);
    }
    let top = hc + v3(0.0, hr * 0.82, 0.0);
    match kind {
        0 => {
            let hat = c(0x26262c);
            let hx = Xf::atv(top).rz(-8.0).rx(-4.0);
            m.add(cylinder(0.27, 0.025, 16), hx, Look::smooth(hat).rough(0.5));
            m.add(cylinder(0.175, 0.3, 14), hx, Look::smooth(hat).rough(0.5));
            m.add(cylinder(0.18, 0.055, 14), hx.tl(0.0, 0.03, 0.0), Look::smooth(scarf).rough(0.6));
        }
        1 => {
            let hx = Xf::atv(top + v3(0.0, -0.08, 0.0)).rx(-6.0);
            m.add(hemisphere(0.27, 12, 4).xf(Xf::id().s(1.0, 1.15, 1.0)), hx, Look::smooth(scarf).rough(0.9));
            m.add(torus(0.262, 0.045, 14, 3), hx.tl(0.0, 0.02, 0.0), Look::smooth(white).rough(0.9));
            m.add(ico(0.085, 0).jag(0.15, 6.0, s + 4), hx.tl(0.0, 0.33, 0.0), Look::smooth(white).rough(0.95));
        }
        _ => {
            let tin = c(0x8e98a6);
            let hx = Xf::atv(top + v3(0.0, -0.04, 0.0)).rz(14.0);
            m.add(frustum(0.2, 0.15, 0.26, 12), hx, Look::flat(tin).metal(0.7).rough(0.4).jit(0.05));
            m.add(torus(0.2, 0.014, 12, 3), hx.tl(0.0, 0.01, 0.0), Look::smooth(shade(tin, 0.8)).metal(0.7).rough(0.4).no_occ());
            m.add(tube(&[v3(0.2, 0.05, 0.0), v3(0.0, -0.06, 0.24), v3(-0.2, 0.05, 0.0)], &[0.008], 3), hx, Look::flat(shade(tin, 0.7)).metal(0.7).no_occ());
        }
    }
    m.part("main", Vec3::ZERO);
    m.socket("head", v3(0.0, 2.05, 0.0));
    m.finish(Rig::Swayer, ColliderHint::Capsule { half_height: 0.5, radius: 0.46, center: v3(0.0, 0.95, 0.0) }, 0, size)
}

pub fn ice_block(cx: &mut Ctx) -> Prefab {
    let ice = cx.col("color", 0x9fd6ee);
    let kind = cx.variant(3);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let d = [v3(1.0, 1.0, 1.0), v3(0.8, 1.35, 0.8), v3(1.35, 0.6, 1.0)][kind];
    let ph = r.range(0.0, 20.0);
    let g = bevel_box(d, 0.09).map(move |p| p + v3(noise3(p * 2.0 + Vec3::splat(ph), s), noise3(p * 2.0 + Vec3::splat(ph + 4.0), s + 1), noise3(p * 2.0 + Vec3::splat(ph + 8.0), s + 2)) * 0.03).xf(Xf::at(0.0, d.y * 0.5, 0.0));
    let parts = g.bucket(2, |_, n| if n.abs().max_element() > 0.96 { 0 } else { 1 });
    let start = m.mark();
    m.add_geo(&parts[0], Look::flat(ice).rough(0.12).metal(0.1).emit(0.06).jit(0.04));
    m.add_geo(&parts[1], Look::flat(mix(ice, c(0xffffff), 0.6)).rough(0.15).emit(0.08).jit(0.03));
    let deep = c(0x3f8fc4);
    let hy = d.y;
    m.recolor(start, move |p, col| {
        let t = (p.y / hy).clamp(0.0, 1.0);
        mix(mix(col, deep, 0.45), mix(col, c(0xffffff), 0.2), t.powf(0.7))
    });
    let crack = Look::flat(mix(ice, c(0x3f7fa8), 0.55)).rough(0.2).no_occ().no_ao();
    let face_z = d.z * 0.5 + 0.012;
    let c0 = v3(r.sym(d.x * 0.25), d.y * r.range(0.35, 0.65), face_z);
    let pts = [c0 + v3(-d.x * 0.3, d.y * 0.18, 0.0), c0, c0 + v3(d.x * 0.12, -d.y * 0.2, 0.0), c0 + v3(d.x * 0.3, -d.y * 0.26, 0.0)];
    m.add(tube(&pts, &[0.008], 3), Xf::id(), crack);
    m.add(tube(&[c0, c0 + v3(d.x * 0.2, d.y * 0.12, 0.0)], &[0.006], 3), Xf::id(), crack);
    let face_x = d.x * 0.5 + 0.012;
    let c1 = v3(face_x, d.y * r.range(0.3, 0.7), r.sym(d.z * 0.2));
    m.add(tube(&[c1 + v3(0.0, d.y * 0.2, -d.z * 0.25), c1, c1 + v3(0.0, -d.y * 0.22, d.z * 0.18)], &[0.007], 3), Xf::id(), crack);
    for k in 0..4 {
        let fx = if k % 2 == 0 { v3(r.sym(d.x * 0.35), d.y * r.range(0.2, 0.8), d.z * 0.5) } else { v3(d.x * 0.5, d.y * r.range(0.2, 0.8), r.sym(d.z * 0.35)) };
        m.add(ico(r.range(0.018, 0.03), 0), Xf::atv(fx), Look::flat(c(0xf4fbff)).rough(0.2).emit(0.15).no_occ().no_ao());
    }
    if kind != 1 || r.chance(0.5) {
        let capg = round_box_n(v3(d.x * 0.92, 0.09, d.z * 0.92), 0.04, 1).jag(0.12, 3.0, s + 5);
        m.add(capg, Xf::at(0.0, d.y + 0.02, 0.0), Look::smooth(c(0xf6fbff)).rough(0.9));
        for k in 0..3 + r.int(3) {
            let along = r.range(-0.4, 0.4);
            let p = if k % 2 == 0 { v3(along * d.x, d.y + 0.0, d.z * 0.47) } else { v3(d.x * 0.47, d.y + 0.0, along * d.z) };
            m.add(cone(0.035, r.range(0.12, 0.24), 5).xf(Xf::id().rx(180.0)), Xf::atv(p), Look::smooth(mix(ice, c(0xffffff), 0.5)).rough(0.15).emit(0.08).no_occ());
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: d * 0.5, center: v3(0.0, d.y * 0.5, 0.0) }, 0, size)
}
