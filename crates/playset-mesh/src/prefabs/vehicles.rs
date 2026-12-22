use super::characters::{eyes, face_point};
use super::*;
use glam::Quat;

fn wheel(m: &mut Model, name: &str, at: Vec3, r: f32, w: f32, rim: Vec3) {
    m.part(name, at);
    let prof = [(r * 0.6, -w * 0.5), (r * 0.9, -w * 0.5), (r, -w * 0.32), (r, w * 0.32), (r * 0.9, w * 0.5), (r * 0.6, w * 0.5)];
    let x = Xf::atv(at).rz(90.0);
    let out = if at.x >= 0.0 { 1.0f32 } else { -1.0 };
    m.add(lathe(&prof, 10, false, false), x, Look::flat(c(pal::RUBBER)).rough(0.9).jit(0.06));
    m.add(cylinder(r * 0.62, w * 0.86, 10).centered(), x, Look::flat(rim).metal(0.5).rough(0.35).jit(0.02));
    m.add(cylinder(r * 0.22, w * 0.98, 6).centered(), x, Look::flat(shade(rim, 0.7)).metal(0.6).rough(0.3));
    for k in 0..4 {
        let a = 45.0 + k as f32 * 90.0;
        m.add(cube(v3(0.02, r * 0.5, r * 0.12)), Xf::atv(at + v3(out * w * 0.44, 0.0, 0.0)).rx(a).tl(0.0, r * 0.25, 0.0), Look::flat(shade(rim, 0.6)).no_occ());
    }
}

fn vehicle_finish(mut m: Model, wheel_r: f32, size: Vec3) -> Prefab {
    m.anim.wheel_radius = wheel_r;
    let col = m.auto_box();
    m.finish(Rig::Vehicle, col, 0, size)
}

fn helmet_driver(m: &mut Model, at: Vec3, suit: Vec3, helmet: Vec3) {
    m.part("driver", at);
    m.add(lathe(&[(0.0, 0.0), (0.2, 0.02), (0.22, 0.15), (0.17, 0.32), (0.08, 0.4), (0.0, 0.41)], 10, false, false), Xf::atv(at), Look::smooth(suit));
    let head = at + v3(0.0, 0.6, 0.02);
    let shell = 0.24 * 1.12;
    m.add(uv_sphere(shell, 14, 10), Xf::atv(head).s(1.0, 0.98, 1.06), Look::smooth(helmet).rough(0.22).metal(0.15));
    m.add(uv_sphere(shell, 12, 6), Xf::atv(head + v3(0.0, -0.01, 0.07)).s(0.86, 0.5, 0.95), Look::smooth(c(0x18222e)).rough(0.08).metal(0.4));
    let crown = head + v3(0.0, 0.01, -0.012);
    let ridge = |w: f32, r: f32| vec![(r - 0.03, -w), (r + 0.006, -w * 0.5), (r + 0.006, w * 0.5), (r - 0.03, w)];
    m.add(lathe(&ridge(0.04, shell * 1.01), 16, false, false), Xf::atv(crown).rz(90.0).s(1.0, 1.0, 1.06), Look::smooth(c(pal::WHITE)).rough(0.3));
    for side in [-1.0f32, 1.0] {
        let pin = vec![(0.232, -0.012), (0.268, 0.0), (0.232, 0.012)];
        m.add(lathe(&pin, 16, false, false), Xf::atv(crown + v3(0.085 * side, 0.0, 0.0)).rz(90.0).s(1.0, 1.0, 1.06), Look::smooth(c(pal::WHITE)).rough(0.3));
    }
    m.add(lathe(&[(shell * 0.86, -0.03), (shell * 0.9, 0.0), (shell * 0.86, 0.03)], 14, false, false), Xf::atv(head + v3(0.0, -shell * 0.52, 0.0)), Look::smooth(c(0x2a2f38)).rough(0.6));
    for side in [-1.0f32, 1.0] {
        let sh = at + v3(0.19 * side, 0.3, 0.0);
        let hand = at + v3(0.17 * side, 0.22, 0.42);
        let mid = (sh + hand) * 0.5;
        let d = hand - sh;
        m.add(capsule(0.06, d.length() + 0.1, 6, 2), Xf::atv(mid).rq(Quat::from_rotation_arc(Vec3::Y, d.normalize())), Look::smooth(suit));
        m.add(uv_sphere(0.065, 6, 4), Xf::atv(hand), Look::smooth(c(pal::WHITE)));
    }
}

pub fn kart(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let suit = cx.col("suit", pal::BLUE);
    let helmet = cx.col_opt("helmet").unwrap_or_else(|| col.lerp(Vec3::ONE, 0.12));
    let driver = cx.b("driver", true);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0x2f333b);
    let metal = c(pal::METAL);
    let bl = Look::flat(col).rough(0.35).jit(0.02);
    m.part("body", v3(0.0, 0.3, 0.0));
    m.add(bevel_box(v3(0.95, 0.1, 1.75), 0.04), Xf::at(0.0, 0.17, 0.0), Look::flat(dark).rough(0.6));
    let nose = loft(
        &[
            (0.25, vec![Vec2::new(-0.42, 0.18), Vec2::new(0.42, 0.18), Vec2::new(0.4, 0.42), Vec2::new(-0.4, 0.42)]),
            (0.75, vec![Vec2::new(-0.4, 0.16), Vec2::new(0.4, 0.16), Vec2::new(0.36, 0.34), Vec2::new(-0.36, 0.34)]),
            (1.0, vec![Vec2::new(-0.33, 0.16), Vec2::new(0.33, 0.16), Vec2::new(0.3, 0.26), Vec2::new(-0.3, 0.26)]),
        ],
        true,
        true,
    );
    m.add(nose, Xf::id(), bl);
    m.add(cylinder(0.07, 1.25, 10).centered(), Xf::at(0.0, 0.22, 1.02).rz(90.0), Look::flat(dark).rough(0.5));
    m.add(cylinder(0.12, 0.012, 12).centered(), Xf::at(0.0, 0.31, 0.88).rx(70.0), Look::flat(c(pal::WHITE)).no_occ());
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.2, 0.26, 0.8), 0.07), Xf::at(side * 0.42, 0.33, -0.08), bl);
        m.add(bevel_box(v3(0.04, 0.08, 0.6), 0.015), Xf::at(side * 0.53, 0.36, -0.08), Look::flat(c(pal::WHITE)).no_occ());
    }
    m.add(bevel_box(v3(0.55, 0.12, 0.5), 0.04), Xf::at(0.0, 0.27, -0.2), Look::flat(dark));
    m.add(bevel_box(v3(0.55, 0.5, 0.12), 0.05), Xf::at(0.0, 0.5, -0.47).rx(-12.0), Look::flat(dark).rough(0.6));
    m.add(cylinder(0.025, 0.4, 6), Xf::at(0.0, 0.32, 0.46).rx(-40.0), Look::flat(metal).metal(0.6));
    m.add(torus(0.13, 0.025, 12, 5), Xf::at(0.0, 0.62, 0.32).rx(55.0), Look::flat(dark).rough(0.4));
    m.add(bevel_box(v3(0.5, 0.3, 0.32), 0.05), Xf::at(0.0, 0.38, -0.72), Look::flat(c(0x60666f)).metal(0.4).rough(0.45));
    for side in [-1.0f32, 1.0] {
        m.add(lathe(&[(0.045, 0.0), (0.05, 0.28), (0.065, 0.3)], 8, true, true), Xf::at(side * 0.12, 0.45, -0.82).rx(-110.0), Look::flat(metal).metal(0.8).rough(0.3));
        m.add(cube(v3(0.05, 0.35, 0.05)), Xf::at(side * 0.32, 0.62, -0.86).rx(-10.0), Look::flat(dark));
    }
    m.add(bevel_box(v3(1.1, 0.06, 0.32), 0.025), Xf::at(0.0, 0.8, -0.9).rx(-8.0), bl);
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.04, 0.2, 0.36), 0.015), Xf::at(side * 0.55, 0.75, -0.9), Look::flat(dark));
    }
    if driver {
        helmet_driver(&mut m, v3(0.0, 0.32, -0.25), suit, helmet);
    }
    wheel(&mut m, "wheel_fl", v3(0.55, 0.21, 0.62), 0.21, 0.2, metal);
    wheel(&mut m, "wheel_fr", v3(-0.55, 0.21, 0.62), 0.21, 0.2, metal);
    wheel(&mut m, "wheel_bl", v3(0.56, 0.25, -0.62), 0.25, 0.28, metal);
    wheel(&mut m, "wheel_br", v3(-0.56, 0.25, -0.62), 0.25, 0.28, metal);
    m.socket("driver", v3(0.0, 0.9, -0.25));
    m.socket("exhaust", v3(0.0, 0.5, -1.05));
    vehicle_finish(m, 0.23, size)
}

pub fn car(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0x2f333b);
    let glass = Look::flat(c(0x27384a)).rough(0.08).metal(0.3).jit(0.0);
    m.part("body", v3(0.0, 0.6, 0.0));
    let bs = Look::smooth(col).rough(0.3);
    m.add(round_box(v3(1.62, 0.56, 3.0), 0.17), Xf::at(0.0, 0.66, 0.0), bs);
    m.add(round_box(v3(1.42, 0.62, 1.75), 0.2), Xf::at(0.0, 1.14, -0.22), bs);
    m.add(bevel_box(v3(1.2, 0.42, 0.05), 0.03), Xf::at(0.0, 1.13, 0.64).rx(-28.0), glass);
    m.add(bevel_box(v3(1.2, 0.38, 0.05), 0.03), Xf::at(0.0, 1.15, -1.09).rx(20.0), glass);
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.04, 0.36, 0.68), 0.03), Xf::at(side * 0.71, 1.17, 0.1), glass);
        m.add(bevel_box(v3(0.04, 0.36, 0.6), 0.03), Xf::at(side * 0.71, 1.17, -0.62), glass);
        m.add(bevel_box(v3(0.26, 0.16, 0.06), 0.03), Xf::at(side * 0.5, 0.72, 1.49), Look::flat(c(0xfff6d8)).emit(1.6).no_occ().no_ao());
        m.add(bevel_box(v3(0.24, 0.13, 0.06), 0.03), Xf::at(side * 0.55, 0.75, -1.49), Look::flat(c(0xff3030)).emit(1.4).no_occ().no_ao());
        m.add(round_box_n(v3(0.1, 0.08, 0.14), 0.03, 1), Xf::at(side * 0.82, 1.0, 0.5), Look::smooth(col).rough(0.3));
        m.add(cube(v3(0.04, 0.03, 0.14)), Xf::at(side * 0.815, 0.86, -0.1), Look::flat(dark).no_occ());
    }
    m.add(bevel_box(v3(1.7, 0.2, 0.16), 0.06), Xf::at(0.0, 0.43, 1.48), Look::flat(dark).rough(0.6));
    m.add(bevel_box(v3(1.7, 0.2, 0.16), 0.06), Xf::at(0.0, 0.43, -1.48), Look::flat(dark).rough(0.6));
    m.add(bevel_box(v3(0.6, 0.12, 0.04), 0.02), Xf::at(0.0, 0.6, 1.5), Look::flat(dark));
    m.add(bevel_box(v3(1.3, 0.06, 0.12), 0.02), Xf::at(0.0, 1.47, -0.22), Look::flat(dark));
    let rim = c(pal::SILVER);
    wheel(&mut m, "wheel_fl", v3(0.74, 0.34, 0.98), 0.34, 0.26, rim);
    wheel(&mut m, "wheel_fr", v3(-0.74, 0.34, 0.98), 0.34, 0.26, rim);
    wheel(&mut m, "wheel_bl", v3(0.74, 0.34, -0.98), 0.34, 0.26, rim);
    wheel(&mut m, "wheel_br", v3(-0.74, 0.34, -0.98), 0.34, 0.26, rim);
    m.socket("exhaust", v3(0.45, 0.35, -1.55));
    vehicle_finish(m, 0.34, size)
}

pub fn truck(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::BLUE);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0x2f333b);
    let glass = Look::flat(c(0x27384a)).rough(0.08).metal(0.3).jit(0.0);
    let bl = Look::flat(col).rough(0.35).jit(0.015);
    m.part("body", v3(0.0, 0.8, 0.0));
    let bs = Look::smooth(col).rough(0.3);
    m.add(round_box(v3(1.85, 0.62, 1.6), 0.16), Xf::at(0.0, 0.95, 1.25), bs);
    m.add(round_box(v3(1.75, 0.78, 1.5), 0.18), Xf::at(0.0, 1.55, 0.15), bs);
    m.add(bevel_box(v3(1.5, 0.5, 0.05), 0.03), Xf::at(0.0, 1.6, 0.9).rx(-18.0), glass);
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.04, 0.45, 1.0), 0.03), Xf::at(side * 0.875, 1.62, 0.2), glass);
        m.add(bevel_box(v3(0.3, 0.18, 0.06), 0.03), Xf::at(side * 0.6, 1.02, 2.05), Look::flat(c(0xfff6d8)).emit(1.6).no_occ().no_ao());
        m.add(bevel_box(v3(0.18, 0.22, 0.06), 0.03), Xf::at(side * 0.75, 1.0, -1.98), Look::flat(c(0xff3030)).emit(1.4).no_occ().no_ao());
        m.add(bevel_box(v3(0.1, 0.55, 2.0), 0.04), Xf::at(side * 0.87, 1.05, -0.95), bl);
    }
    m.add(bevel_box(v3(1.85, 0.25, 2.1), 0.06), Xf::at(0.0, 0.72, -0.95), bl);
    m.add(bevel_box(v3(1.8, 0.5, 0.1), 0.04), Xf::at(0.0, 1.05, -1.95), bl);
    m.add(bevel_box(v3(1.6, 0.05, 1.9), 0.02), Xf::at(0.0, 0.86, -0.95), Look::flat(c(pal::WOOD)).jit(0.05));
    m.add(bevel_box(v3(1.95, 0.25, 0.25), 0.08), Xf::at(0.0, 0.62, 2.05), Look::flat(dark));
    m.add(bevel_box(v3(1.1, 0.3, 0.05), 0.03), Xf::at(0.0, 0.98, 2.06), Look::flat(c(pal::SILVER)).metal(0.7));
    let rb = Look::flat(dark).metal(0.4).rough(0.4);
    for side in [-1.0f32, 1.0] {
        m.add(cylinder(0.05, 0.75, 8), Xf::at(side * 0.75, 1.3, -0.65), rb);
    }
    m.add(cylinder(0.05, 1.5, 8).centered(), Xf::at(0.0, 2.05, -0.65).rz(90.0), rb);
    for (i, cc) in [pal::YELLOW, pal::YELLOW, pal::ORANGE].iter().enumerate() {
        m.add(bevel_box(v3(0.12, 0.07, 0.07), 0.02), Xf::at(-0.3 + i as f32 * 0.3, 1.97, 0.2), Look::flat(c(*cc)).emit(0.8).no_occ());
    }
    let rim = c(pal::SILVER);
    wheel(&mut m, "wheel_fl", v3(0.88, 0.45, 1.25), 0.45, 0.38, rim);
    wheel(&mut m, "wheel_fr", v3(-0.88, 0.45, 1.25), 0.45, 0.38, rim);
    wheel(&mut m, "wheel_bl", v3(0.88, 0.45, -1.15), 0.45, 0.38, rim);
    wheel(&mut m, "wheel_br", v3(-0.88, 0.45, -1.15), 0.45, 0.38, rim);
    vehicle_finish(m, 0.45, size)
}

pub fn boat(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.part("body", v3(0.0, 0.3, 0.0));
    let stations = [(-1.75f32, 0.8f32, 0.68f32, 0.18f32), (-1.1, 0.88, 0.68, 0.04), (-0.2, 0.92, 0.72, 0.0), (0.7, 0.82, 0.8, 0.04), (1.35, 0.54, 0.9, 0.17), (1.82, 0.16, 1.0, 0.42), (1.98, 0.03, 1.03, 0.62)];
    let sec = |w: f32, h: f32, k: f32| -> Vec<Vec2> {
        let d = h - k;
        let half = [Vec2::new(w, h), Vec2::new(w * 1.01, h - d * 0.28), Vec2::new(w * 1.0, h - d * 0.4), Vec2::new(w * 0.92, h - d * 0.68), Vec2::new(w * 0.62, k + d * 0.08), Vec2::new(0.0, k)];
        let mut out: Vec<Vec2> = half.iter().map(|p| Vec2::new(-p.x, p.y)).collect();
        out.extend(half.iter().rev().skip(1).copied());
        out
    };
    let secs: Vec<(f32, Vec<Vec2>)> = stations.iter().map(|&(z, w, h, k)| (z, sec(w, h, k))).collect();
    let hull = loft(&secs, true, true);
    let white = c(pal::WHITE);
    let navy = c(0x23324a);
    let station_at = |z: f32| -> (f32, f32) {
        let mut i = 0;
        while i + 2 < stations.len() && stations[i + 1].0 < z {
            i += 1;
        }
        let (z0, _, h0, k0) = stations[i];
        let (z1, _, h1, k1) = stations[i + 1];
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        (h0 + (h1 - h0) * t, k0 + (k1 - k0) * t)
    };
    let (deck, rest) = hull.split(|_, n| n.y > 0.85);
    let (top, rest) = rest.split(|cen, _| {
        let (h, k) = station_at(cen.z);
        cen.y > h - (h - k) * 0.29
    });
    let (stripe, bottom) = rest.split(|cen, _| {
        let (h, k) = station_at(cen.z);
        cen.y > h - (h - k) * 0.41
    });
    m.add_geo(&top, Look::flat(white).rough(0.35).jit(0.015));
    m.add_geo(&stripe, Look::flat(col).rough(0.4).jit(0.015));
    m.add_geo(&bottom, Look::flat(navy).rough(0.45).jit(0.02));
    m.add_geo(&deck, Look::flat(c(pal::WOOD_LIGHT)).jit(0.05));
    for side in [-1.0f32, 1.0] {
        let rail: Vec<Vec3> = stations.iter().take(6).map(|&(z, w, h, _)| v3(side * (w - 0.03), h + 0.04, z)).collect();
        m.add(tube(&rail, &[0.05], 5), Xf::id(), Look::smooth(c(pal::WOOD)).rough(0.5));
        for z in [-0.9f32, 0.3] {
            let (h, _) = station_at(z);
            m.add(capsule(0.07, 0.3, 6, 2), Xf::at(side * 0.95, h - 0.22, z), Look::smooth(c(0xf2f2f2)).rough(0.6));
        }
    }
    let cab = Look::smooth(white).rough(0.35);
    m.add(round_box(v3(1.15, 0.62, 1.0), 0.12), Xf::at(0.0, 1.02, -0.3), cab);
    m.add(round_box_n(v3(1.3, 0.1, 1.2), 0.05, 1), Xf::at(0.0, 1.37, -0.32), Look::smooth(col).rough(0.4));
    let glass = Look::flat(c(0x27384a)).rough(0.08).metal(0.3).jit(0.0).no_occ();
    m.add(round_box_n(v3(0.95, 0.3, 0.06), 0.03, 1), Xf::at(0.0, 1.12, 0.2).rx(-12.0), glass);
    for side in [-1.0f32, 1.0] {
        for z in [-0.55f32, -0.15] {
            m.add(round_box_n(v3(0.06, 0.22, 0.26), 0.05, 1), Xf::at(side * 0.565, 1.12, z), glass);
        }
    }
    let ring = torus(0.17, 0.05, 12, 5).xf(Xf::id().rz(90.0));
    let (ra, rb) = ring.split(|cen, _| ((cen.z.atan2(cen.y) / std::f32::consts::FRAC_PI_2).floor() as i32).rem_euclid(2) == 0);
    let ring_at = Xf::at(0.6, 1.0, -0.45);
    m.add(ra, ring_at, Look::flat(c(pal::ORANGE)).rough(0.6).no_occ());
    m.add(rb, ring_at, Look::flat(white).rough(0.6).no_occ());
    m.add(cylinder(0.025, 0.4, 5), Xf::at(0.0, 1.42, -0.6), Look::flat(c(pal::METAL)).metal(0.6));
    m.add(ico(0.05, 1), Xf::at(0.0, 1.84, -0.6), Look::flat(c(0xff5040)).emit(1.5).no_occ().no_ao());
    for x in [-0.4f32, 0.4] {
        m.add(round_box_n(v3(0.45, 0.16, 0.4), 0.05, 1), Xf::at(x, 0.8, -1.25), Look::smooth(c(0x3a8fb7)).rough(0.6));
    }
    m.add(round_box(v3(0.38, 0.5, 0.36), 0.1), Xf::at(0.0, 0.88, -1.92), Look::smooth(c(0x2f333b)).rough(0.35));
    m.add(round_box_n(v3(0.3, 0.08, 0.3), 0.03, 1), Xf::at(0.0, 1.14, -1.92), Look::smooth(col).rough(0.35));
    m.add(cylinder(0.05, 0.55, 6), Xf::at(0.0, 0.08, -1.98), Look::flat(c(pal::METAL)).metal(0.6));
    m.part("prop", v3(0.0, 0.14, -2.02));
    for k in 0..3 {
        m.add(cube(v3(0.07, 0.2, 0.02)), Xf::at(0.0, 0.14, -2.02).rz(k as f32 * 120.0).tl(0.0, 0.1, 0.0), Look::flat(c(pal::GOLD)).metal(0.8));
    }
    m.socket("waterline", v3(0.0, 0.3, 0.0));
    m.anim.wheel_radius = 0.3;
    m.finish(Rig::Vehicle, ColliderHint::Box { half: v3(0.85, 0.5, 1.75), center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn airplane(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::YELLOW);
    let accent = cx.col("accent", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let fy = 1.0;
    m.part("body", v3(0.0, fy, 0.0));
    let bl = Look::smooth(col).rough(0.35);
    m.add(lathe(&[(0.06, -2.0), (0.22, -1.6), (0.42, -0.6), (0.48, 0.3), (0.46, 1.0), (0.36, 1.45), (0.0, 1.55)], 14, true, false), Xf::at(0.0, fy, 0.0).rx(90.0), bl);
    m.add(lathe(&[(0.465, 0.95), (0.47, 1.0), (0.44, 1.12)], 14, false, false), Xf::at(0.0, fy, 0.0).rx(90.0), Look::smooth(accent).rough(0.35));
    m.add(bevel_box(v3(4.6, 0.1, 0.85), 0.04), Xf::at(0.0, fy - 0.2, 0.25), Look::flat(col).rough(0.35).jit(0.0));
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.5, 0.11, 0.86), 0.04), Xf::at(side * 2.05, fy - 0.2, 0.25), Look::flat(accent).rough(0.35).jit(0.0));
        m.add(cylinder(0.035, 0.5, 6), Xf::at(side * 0.7, fy - 0.72, 0.4), Look::flat(c(pal::METAL_DARK)));
        m.add(cylinder(0.14, 0.1, 10).centered(), Xf::at(side * 0.7, fy - 0.8, 0.4).rz(90.0), Look::flat(c(pal::RUBBER)));
    }
    m.add(bevel_box(v3(1.7, 0.07, 0.48), 0.03), Xf::at(0.0, fy + 0.05, -1.78), Look::flat(col).jit(0.0));
    let fin: Vec<Vec2> = vec![Vec2::new(-0.35, 0.0), Vec2::new(0.25, 0.0), Vec2::new(-0.05, 0.7), Vec2::new(-0.35, 0.72)];
    m.add(bevel_extrude(&fin, 0.07, 0.02), Xf::at(0.0, fy + 0.1, -1.68).ry(90.0), Look::flat(accent).jit(0.0));
    m.add(uv_sphere(0.33, 12, 8), Xf::at(0.0, fy + 0.4, -0.15).s(0.8, 0.65, 1.4), Look::smooth(c(0x8fd0ee)).rough(0.06).metal(0.2));
    m.part("prop", v3(0.0, fy, 1.58));
    m.add(lathe(&[(0.16, 0.0), (0.12, 0.15), (0.0, 0.28)], 10, true, false), Xf::at(0.0, fy, 1.5).rx(90.0), Look::smooth(accent).rough(0.3));
    for k in 0..2 {
        m.add(bevel_box(v3(0.13, 1.5, 0.04), 0.02), Xf::at(0.0, fy, 1.62).rz(k as f32 * 90.0 + 15.0), Look::flat(c(0x3a3a40)).rough(0.5));
    }
    m.socket("exhaust", v3(0.0, fy, -2.0));
    m.anim.wheel_radius = 0.14;
    m.finish(Rig::Vehicle, ColliderHint::Box { half: v3(2.3, 0.6, 1.8), center: v3(0.0, fy, 0.0) }, 0, size)
}

pub fn spaceship(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xe9edf2);
    let accent = cx.col("accent", pal::BLUE);
    let glow = cx.col("glow", 0x5ff2ff);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let fy = 0.7;
    m.part("body", v3(0.0, fy, 0.0));
    let bl = Look::flat(col).rough(0.3).metal(0.2).jit(0.03);
    m.add(lathe(&[(0.0, -1.6), (0.48, -1.5), (0.56, -0.6), (0.44, 0.6), (0.22, 1.5), (0.0, 1.95)], 8, false, false), Xf::at(0.0, fy, 0.0).rx(90.0).ry(0.0).rz(22.5), bl);
    for side in [-1.0f32, 1.0] {
        let w: Vec<Vec2> = vec![Vec2::new(0.3, -1.3), Vec2::new(2.0, -1.6), Vec2::new(2.15, -1.15), Vec2::new(0.4, 0.4)];
        let w: Vec<Vec2> = w.iter().map(|p| Vec2::new(p.x * side, p.y)).collect();
        m.add(bevel_extrude(&w, 0.1, 0.03), Xf::at(0.0, fy - 0.1, 0.0).rx(90.0), Look::flat(accent).rough(0.35).metal(0.3).jit(0.02));
        m.add(bevel_box(v3(0.12, 0.12, 0.5), 0.03), Xf::at(side * 2.1, fy - 0.1, -1.35), bl);
        m.add(ico(0.06, 0), Xf::at(side * 2.1, fy - 0.1, -1.08), Look::flat(c(if side > 0.0 { 0x40ff70 } else { 0xff4040 })).emit(3.0).no_occ().no_ao());
        let ex = v3(side * 0.62, fy, -1.3);
        m.add(lathe(&[(0.22, -0.4), (0.26, -0.3), (0.24, 0.5), (0.15, 0.7)], 10, true, true), Xf::atv(ex).rx(90.0), Look::flat(c(0x6d7684)).metal(0.6).rough(0.35));
        m.add(cylinder(0.18, 0.02, 10), Xf::atv(ex + v3(0.0, 0.0, -0.42)).rx(-90.0), Look::flat(glow).emit(4.0).no_occ().no_ao());
        m.add(lathe(&[(0.0, 0.0), (0.16, 0.05), (0.0, 0.5)], 8, false, false), Xf::atv(ex + v3(0.0, 0.0, -0.43)).rx(-90.0), Look::flat(glow).emit(3.0).no_occ().no_ao());
    }
    let fin: Vec<Vec2> = vec![Vec2::new(-0.4, 0.0), Vec2::new(0.3, 0.0), Vec2::new(-0.2, 0.6), Vec2::new(-0.45, 0.62)];
    m.add(bevel_extrude(&fin, 0.08, 0.025), Xf::at(0.0, fy + 0.35, -1.1).ry(90.0), Look::flat(accent).jit(0.0));
    m.add(uv_sphere(0.3, 12, 8), Xf::at(0.0, fy + 0.3, 0.35).s(0.85, 0.6, 1.6), Look::smooth(c(0x2fb0e8)).rough(0.05).metal(0.3).emit(0.15));
    m.socket("exhaust", v3(0.0, fy, -1.9));
    m.socket("muzzle", v3(0.0, fy, 2.0));
    m.anim.wheel_radius = 0.3;
    m.finish(Rig::Vehicle, ColliderHint::Box { half: v3(2.2, 0.45, 1.9), center: v3(0.0, fy, 0.0) }, 0, size)
}

pub fn tank(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x6f8a4a);
    let size = cx.size();
    let mut m = cx.model();
    let dark = c(0x3a3d42);
    let bl = Look::flat(col).rough(0.6).jit(0.04);
    m.part("body", v3(0.0, 0.6, 0.0));
    m.add(bevel_box(v3(1.8, 0.55, 2.7), 0.12), Xf::at(0.0, 0.78, 0.0), bl);
    m.add(bevel_box(v3(1.5, 0.25, 0.6), 0.1), Xf::at(0.0, 0.62, 1.3).rx(-30.0), bl);
    for side in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.55, 0.68, 3.1), 0.26), Xf::at(side * 1.0, 0.38, 0.0), Look::flat(dark).rough(0.8).jit(0.03));
        m.add(bevel_box(v3(0.62, 0.06, 3.0), 0.02), Xf::at(side * 1.0, 0.75, 0.0), bl);
        for k in 0..5 {
            let z = -1.1 + k as f32 * 0.55;
            m.add(cylinder(0.2, 0.08, 10).centered(), Xf::at(side * 1.28, 0.36, z).rz(90.0), Look::flat(c(0x8a8f96)).metal(0.4));
            m.add(cylinder(0.08, 0.1, 6).centered(), Xf::at(side * 1.29, 0.36, z).rz(90.0), Look::flat(dark));
        }
    }
    m.part("turret", v3(0.0, 1.05, -0.1));
    m.add(lathe(&[(0.0, 0.0), (0.78, 0.0), (0.8, 0.12), (0.68, 0.4), (0.4, 0.55), (0.0, 0.57)], 12, false, false), Xf::at(0.0, 1.05, -0.1), bl);
    m.add(cylinder(0.22, 0.1, 10), Xf::at(-0.25, 1.6, -0.25), Look::flat(shade(col, 0.85)));
    m.add(cylinder(0.015, 0.9, 4), Xf::at(0.45, 1.4, -0.55).rx(-10.0), Look::flat(dark));
    for side in [-1.0f32, 1.0] {
        m.add(bevel_extrude(&star_poly(5, 0.14, 0.06), 0.02, 0.005), Xf::at(side * 0.74, 1.28, -0.1).ry(side * 90.0).rx(-25.0 * side * 0.0), Look::flat(c(pal::WHITE)).no_occ());
    }
    m.part("gun", v3(0.0, 1.3, 0.45));
    m.add(cylinder(0.11, 1.6, 10), Xf::at(0.0, 1.3, 0.45).rx(90.0), Look::flat(shade(col, 0.9)).rough(0.5));
    m.add(cylinder(0.16, 0.3, 10), Xf::at(0.0, 1.3, 1.95).rx(90.0), Look::flat(dark).metal(0.3));
    m.add(bevel_box(v3(0.4, 0.35, 0.3), 0.06), Xf::at(0.0, 1.3, 0.5), bl);
    m.socket("muzzle", v3(0.0, 1.3, 2.3));
    m.anim.wheel_radius = 0.2;
    m.finish(Rig::Vehicle, ColliderHint::Box { half: v3(1.3, 0.8, 1.6), center: v3(0.0, 0.8, 0.0) }, 0, size)
}
