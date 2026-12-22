use super::*;
use glam::Quat;

fn spinner(mut m: Model, size: Vec3, radius: f32, cy: f32, rate: f32) -> Prefab {
    m.anim.spin_rate = rate;
    m.anim.bob = 0.08;
    m.finish(Rig::Spinner, ColliderHint::Sphere { radius, center: v3(0.0, cy, 0.0) }, 0, size)
}

pub fn crate_(cx: &mut Ctx) -> Prefab {
    let user = cx.col_opt("color");
    let size = cx.size();
    let kind = cx.variant(3);
    let mut m = cx.model();
    let r = &mut cx.rng;
    let wood = user.unwrap_or_else(|| vary(c(pal::WOOD_LIGHT), r, 6.0, 0.08));
    let frame = if kind == 2 { c(pal::METAL) } else { shade(wood, 0.72) };
    let s = 1.0;
    let t = 0.14;
    m.add(cube(Vec3::splat(s - 0.06)), Xf::at(0.0, s * 0.5, 0.0), Look::flat(vary(wood, r, 3.0, 0.03)).jit(0.04));
    let e = s * 0.5 - t * 0.5;
    for a in 0..3 {
        for &(u, w) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let mut sz = Vec3::splat(t);
            sz[a] = s;
            let mut p = Vec3::ZERO;
            p[(a + 1) % 3] = u * e;
            p[(a + 2) % 3] = w * e;
            m.add(cube(sz), Xf::atv(p + v3(0.0, s * 0.5, 0.0)), Look::flat(vary(frame, r, 3.0, 0.04)));
        }
    }
    let dl = (s - 2.0 * t) * std::f32::consts::SQRT_2;
    let brace = if kind == 2 { shade(wood, 0.72) } else { frame };
    for sgn in [-1.0f32, 1.0] {
        if kind == 1 {
            for k in [-1.0f32, 1.0] {
                m.add(cube(v3(s - 2.0 * t, t * 0.8, 0.05)), Xf::at(0.0, s * 0.5 + k * 0.17, sgn * (s * 0.5 - 0.035)), Look::flat(vary(brace, r, 3.0, 0.04)));
                m.add(cube(v3(0.05, t * 0.8, s - 2.0 * t)), Xf::at(sgn * (s * 0.5 - 0.035), s * 0.5 + k * 0.17, 0.0), Look::flat(vary(brace, r, 3.0, 0.04)));
            }
        } else {
            m.add(cube(v3(t * 0.9, dl, 0.05)), Xf::at(0.0, s * 0.5, sgn * (s * 0.5 - 0.035)).rz(45.0 * sgn), Look::flat(vary(brace, r, 3.0, 0.04)));
            m.add(cube(v3(0.05, dl, t * 0.9)), Xf::at(sgn * (s * 0.5 - 0.035), s * 0.5, 0.0).rx(45.0 * sgn), Look::flat(vary(brace, r, 3.0, 0.04)));
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: Vec3::splat(0.5), center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn barrel(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let rad = |y: f32| 0.37 + 0.08 * (1.0 - ((y - 0.5) / 0.5).powi(2));
    let ys = [0.0, 0.16, 0.33, 0.5, 0.67, 0.84, 1.0];
    let mut prof: Vec<(f32, f32)> = ys.iter().map(|&y| (rad(y), y)).collect();
    prof.push((rad(1.0) - 0.05, 1.0));
    prof.push((rad(1.0) - 0.05, 0.95));
    let yaw = r.range(0.0, 30.0);
    m.add(lathe(&prof, 12, true, true), Xf::id().ry(yaw), Look::flat(vary(wood, r, 3.0, 0.03)).jit(0.06));
    let hoop = c(pal::IRON);
    for &y in &[0.12f32, 0.88] {
        let rr = rad(y) + 0.012;
        m.add(lathe(&[(rr, y - 0.04), (rr, y + 0.04)], 12, true, true), Xf::id().ry(yaw), Look::flat(hoop).metal(0.6).rough(0.45));
    }
    m.add(cylinder(rad(1.0) - 0.05, 0.002, 12), Xf::at(0.0, 0.952, 0.0).ry(yaw), Look::flat(shade(wood, 0.85)).jit(0.02));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.5, radius: 0.44, center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn coin(cx: &mut Ctx) -> Prefab {
    let gold = cx.col("color", pal::GOLD);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.4;
    m.part("spin", v3(0.0, cy, 0.0));
    let look = Look::flat(gold).metal(0.85).rough(0.28).emit(0.12).jit(0.03);
    let dark = Look::flat(shade(gold, 0.82)).metal(0.85).rough(0.3).emit(0.1).jit(0.02);
    m.add(cylinder(0.3, 0.07, 16).centered(), Xf::at(0.0, cy, 0.0).rx(90.0), look);
    m.add(torus(0.28, 0.035, 16, 5), Xf::at(0.0, cy, 0.0).rx(90.0), look);
    m.add(bevel_extrude(&star_poly(5, 0.15, 0.07), 0.1, 0.02), Xf::at(0.0, cy, 0.0), dark);
    spinner(m, size, 0.35, cy, 2.6)
}

pub fn gem(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x3dd6b0);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.35;
    m.part("spin", v3(0.0, cy, 0.0));
    let g = lathe(&[(0.0, 0.0), (0.27, 0.3), (0.3, 0.36), (0.19, 0.5), (0.0, 0.5)], 8, false, false).shift(v3(0.0, 0.1, 0.0));
    m.add(g, Xf::id(), Look::flat(col).rough(0.12).metal(0.1).emit(0.35).jit(0.1));
    spinner(m, size, 0.3, cy, 1.8)
}

pub fn heart(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.4;
    m.part("spin", v3(0.0, cy, 0.0));
    m.add(bevel_extrude(&heart_poly(0.3, 28), 0.2, 0.06), Xf::at(0.0, cy + 0.02, 0.0), Look::flat(col).rough(0.35).emit(0.15).jit(0.03));
    m.add(ico(0.05, 1), Xf::at(-0.13, cy + 0.12, 0.1).s(1.0, 1.3, 0.5), Look::smooth(c(0xffffff)).emit(0.6).no_occ().no_ao());
    spinner(m, size, 0.35, cy, 2.0)
}

pub fn key(cx: &mut Ctx) -> Prefab {
    let gold = cx.col("color", pal::GOLD);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.45;
    m.part("spin", v3(0.0, cy, 0.0));
    let look = Look::flat(gold).metal(0.85).rough(0.3).emit(0.12).jit(0.03);
    m.add(torus(0.12, 0.045, 14, 6), Xf::at(0.0, cy + 0.2, 0.0).rx(90.0), look);
    m.add(cylinder(0.04, 0.48, 8), Xf::at(0.0, cy - 0.33, 0.0), look);
    m.add(cube(v3(0.12, 0.05, 0.05)), Xf::at(0.07, cy - 0.27, 0.0), look);
    m.add(cube(v3(0.09, 0.05, 0.05)), Xf::at(0.055, cy - 0.16, 0.0), look);
    m.add(cylinder(0.065, 0.05, 10), Xf::at(0.0, cy + 0.04, 0.0), look);
    spinner(m, size, 0.35, cy, 2.0)
}

pub fn star(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::YELLOW);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    let cy = 0.45;
    m.part("spin", v3(0.0, cy, 0.0));
    m.add(bevel_extrude(&star_poly(5, 0.42, 0.19), 0.2, 0.06), Xf::at(0.0, cy, 0.0), Look::flat(col).rough(0.3).emit(0.3).jit(0.03));
    for sx in [-1.0f32, 1.0] {
        m.add(uv_sphere(0.04, 8, 6), Xf::at(sx * 0.07, cy + 0.03, 0.1).s(0.8, 1.35, 0.5), Look::smooth(c(pal::EYE)).rough(0.2).no_occ().no_ao());
    }
    spinner(m, size, 0.42, cy, 2.0)
}

pub fn chest(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let trim = cx.col("trim", pal::GOLD);
    let size = cx.size();
    let mut m = cx.model();
    let (w, h, d) = (1.0, 0.5, 0.68);
    let wl = Look::flat(wood).jit(0.05);
    let tl = Look::flat(trim).metal(0.8).rough(0.35).jit(0.02);
    m.add(bevel_box(v3(w, h, d), 0.03), Xf::at(0.0, h * 0.5, 0.0), wl);
    for sx in [-1.0f32, 1.0] {
        m.add(cube(v3(0.08, h + 0.01, d + 0.02)), Xf::at(sx * 0.3, h * 0.5, 0.0), tl);
    }
    m.add(cube(v3(w + 0.02, 0.06, d + 0.02)), Xf::at(0.0, 0.03, 0.0), Look::flat(shade(wood, 0.75)));
    m.add(bevel_box(v3(0.18, 0.2, 0.05), 0.015), Xf::at(0.0, h - 0.06, d * 0.5 + 0.02), tl);
    m.add(cylinder(0.025, 0.02, 6), Xf::at(0.0, h - 0.07, d * 0.5 + 0.04).rx(90.0), Look::flat(c(pal::BLACK)).no_occ());
    m.part("lid", v3(0.0, h, -d * 0.5));
    let semi: Vec<Vec2> = (0..=8)
        .map(|i| {
            let a = i as f32 / 8.0 * std::f32::consts::PI;
            Vec2::new(-a.cos() * d * 0.5, a.sin() * 0.26)
        })
        .collect();
    let lid = extrude(&semi, w).xf(Xf::at(0.0, h, 0.0).ry(90.0));
    m.add_geo(&lid, wl);
    for sx in [-1.0f32, 1.0] {
        let band = extrude(&semi.iter().map(|p| *p * 1.06).collect::<Vec<_>>(), 0.08).xf(Xf::at(sx * 0.3, h - 0.005, 0.0).ry(90.0));
        m.add_geo(&band, tl);
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, 0.38, d * 0.5), center: v3(0.0, 0.38, 0.0) }, 0, size)
}

fn cloth(w: f32, h: f32, amp: f32) -> Geo {
    thick_surface(
        |u, v| {
            let x = u * w;
            let z = amp * (u * 4.2 - v * 0.8).sin() * u.powf(0.8);
            v3(x, -v * h, z)
        },
        8,
        2,
        0.025,
    )
}

pub fn flag(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let ph = cx.f("height", 3.0);
    let size = cx.size();
    let mut m = cx.model();
    m.add(lathe(&[(0.32, 0.0), (0.3, 0.12), (0.18, 0.2)], 8, true, true), Xf::id(), Look::flat(c(pal::STONE)));
    m.add(cylinder(0.045, ph, 8), Xf::id(), Look::flat(c(pal::SILVER)).metal(0.7).rough(0.35));
    m.add(ico(0.09, 1), Xf::at(0.0, ph + 0.06, 0.0), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3));
    m.part("cloth", v3(0.0, ph - 0.08, 0.0));
    m.add(cloth(1.15, 0.72, 0.09), Xf::at(0.04, ph - 0.08, 0.0), Look::flat(col).rough(0.9).jit(0.03));
    m.socket("top", v3(0.0, ph + 0.15, 0.0));
    m.finish(Rig::Swayer, ColliderHint::Cylinder { half_height: ph * 0.5, radius: 0.3, center: v3(0.0, ph * 0.5, 0.0) }, 0, size)
}

pub fn checkpoint(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::BLUE);
    let w = cx.f("width", 8.0);
    let size = cx.size();
    let mut m = cx.model();
    let h = 4.0;
    let pl = Look::flat(col).jit(0.03);
    for sx in [-1.0f32, 1.0] {
        let x = sx * w * 0.5;
        m.add(bevel_box(v3(0.7, 0.3, 0.7), 0.05), Xf::at(x, 0.15, 0.0), Look::flat(c(pal::STONE_DARK)));
        for i in 0..5 {
            let cc = if i % 2 == 0 { col } else { c(pal::WHITE) };
            m.add(cylinder(0.24, h / 5.0, 10), Xf::at(x, 0.3 + i as f32 * (h - 0.3) / 5.0, 0.0), Look::flat(cc).jit(0.02));
        }
        m.add(ico(0.32, 1), Xf::at(x, h + 0.25, 0.0), Look::flat(c(pal::YELLOW)).emit(0.3));
    }
    let bw = w + 0.2;
    m.add(bevel_box(v3(bw, 0.9, 0.3), 0.06), Xf::at(0.0, h - 0.2, 0.0), pl);
    let nx = (bw / 0.45).round() as usize;
    let cw = (bw - 0.4) / nx as f32;
    for i in 0..nx {
        for j in 0..2 {
            if (i + j) % 2 == 0 {
                continue;
            }
            for sz in [-1.0f32, 1.0] {
                m.add(cube(v3(cw, 0.3, 0.02)), Xf::at(-bw * 0.5 + 0.2 + cw * (i as f32 + 0.5), h - 0.2 + (j as f32 - 0.5) * 0.32, sz * 0.155), Look::flat(c(pal::BLACK)).no_occ());
            }
        }
        for j in 0..2 {
            if (i + j) % 2 == 1 {
                continue;
            }
            for sz in [-1.0f32, 1.0] {
                m.add(cube(v3(cw, 0.3, 0.02)), Xf::at(-bw * 0.5 + 0.2 + cw * (i as f32 + 0.5), h - 0.2 + (j as f32 - 0.5) * 0.32, sz * 0.155), Look::flat(c(pal::WHITE)).no_occ());
            }
        }
    }
    m.socket("center", v3(0.0, h * 0.5, 0.0));
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}

pub fn sign(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let arrow = r.chance(0.5);
    m.add(bevel_box(v3(0.14, 1.5, 0.14), 0.02), Xf::at(0.0, 0.75, 0.0).ry(r.sym(4.0)), Look::flat(shade(wood, 0.8)));
    m.add(cone(0.1, 0.15, 4), Xf::at(0.0, 1.5, 0.0).ry(45.0), Look::flat(shade(wood, 0.8)));
    let board: Vec<Vec2> = if arrow {
        vec![Vec2::new(-0.55, -0.22), Vec2::new(0.4, -0.22), Vec2::new(0.62, 0.0), Vec2::new(0.4, 0.22), Vec2::new(-0.55, 0.22)]
    } else {
        vec![Vec2::new(-0.55, -0.3), Vec2::new(0.55, -0.3), Vec2::new(0.55, 0.3), Vec2::new(-0.55, 0.3)]
    };
    m.add(bevel_extrude(&board, 0.08, 0.025), Xf::at(if arrow { 0.15 } else { 0.0 }, 1.12, 0.1), Look::flat(vary(wood, r, 3.0, 0.03)));
    m.add(cube(v3(0.7, 0.05, 0.01)), Xf::at(if arrow { 0.08 } else { 0.0 }, 1.17, 0.145), Look::flat(shade(wood, 0.6)).no_occ());
    m.add(cube(v3(0.5, 0.05, 0.01)), Xf::at(if arrow { 0.0 } else { -0.05 }, 1.06, 0.145), Look::flat(shade(wood, 0.6)).no_occ());
    m.finish(Rig::None, ColliderHint::Box { half: v3(0.1, 0.75, 0.1), center: v3(0.0, 0.75, 0.0) }, 0, size)
}

pub fn fence(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let len = cx.f("length", 3.0).max(1.0);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = (len / 1.0).round().max(1.0) as usize;
    for i in 0..=n {
        let x = -len * 0.5 + len * i as f32 / n as f32;
        let h = 1.0 + r.sym(0.04);
        let yaw = r.sym(4.0);
        m.add(cube(v3(0.13, h, 0.13)), Xf::at(x, h * 0.5, 0.0).ry(yaw), Look::flat(vary(wood, r, 3.0, 0.05)));
        m.add(cone(0.092, 0.12, 4), Xf::at(x, h, 0.0).ry(45.0 + yaw), Look::flat(vary(wood, r, 3.0, 0.05)));
    }
    for &y in &[0.38f32, 0.75] {
        m.add(cube(v3(len + 0.1, 0.1, 0.06)), Xf::at(0.0, y + r.sym(0.02), 0.08).rz(r.sym(1.0)), Look::flat(vary(shade(wood, 1.06), r, 3.0, 0.04)));
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(len * 0.5, 0.5, 0.1), center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn lamp(cx: &mut Ctx) -> Prefab {
    let metal = cx.col("color", 0x3c4450);
    let glow = cx.col("glow", 0xffd27a);
    let size = cx.size();
    let mut m = cx.model();
    let ml = Look::flat(metal).metal(0.5).rough(0.45);
    m.add(lathe(&[(0.28, 0.0), (0.24, 0.15), (0.1, 0.3), (0.08, 0.32)], 8, true, true), Xf::id(), ml);
    m.add(cylinder(0.06, 3.0, 8), Xf::id(), ml);
    m.add(cylinder(0.11, 0.1, 8), Xf::at(0.0, 1.2, 0.0), ml);
    m.add(lathe(&[(0.1, 0.0), (0.16, 0.08), (0.14, 0.12)], 6, true, true), Xf::at(0.0, 2.95, 0.0), ml);
    m.add(lathe(&[(0.14, 0.0), (0.2, 0.42), (0.0, 0.42)], 6, true, false), Xf::at(0.0, 3.07, 0.0).ry(30.0), Look::flat(glow).emit(2.2).rough(0.3).no_occ().no_ao());
    for i in 0..6 {
        let a = (i as f32 * 60.0).to_radians();
        let q = Quat::from_rotation_y(-a);
        let p = v3(a.cos(), 0.0, a.sin()) * 0.17;
        m.add(cube(v3(0.03, 0.44, 0.03)), Xf::atv(p + v3(0.0, 3.29, 0.0)).rq(q), ml);
    }
    m.add(lathe(&[(0.28, 0.0), (0.22, 0.06), (0.0, 0.28)], 6, true, false), Xf::at(0.0, 3.49, 0.0).ry(30.0), ml);
    m.add(ico(0.05, 0), Xf::at(0.0, 3.8, 0.0), ml);
    m.socket("light", v3(0.0, 3.28, 0.0));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 1.9, radius: 0.2, center: v3(0.0, 1.9, 0.0) }, 0, size)
}

pub fn torch(cx: &mut Ctx) -> Prefab {
    let fire = cx.col("color", 0xff8a2a);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    m.add(lathe(&[(0.07, 0.0), (0.06, 1.1)], 6, true, true), Xf::id(), Look::flat(c(pal::WOOD_DARK)));
    m.add(cube(v3(0.15, 0.06, 0.15)), Xf::at(0.0, 0.75, 0.0).ry(45.0), Look::flat(c(pal::IRON)).metal(0.5));
    m.add(lathe(&[(0.07, 0.0), (0.16, 0.18), (0.18, 0.24), (0.15, 0.24)], 8, true, true), Xf::at(0.0, 1.06, 0.0), Look::flat(c(pal::IRON)).metal(0.6).rough(0.4));
    m.part("flame", v3(0.0, 1.26, 0.0));
    m.add(lathe(&[(0.0, 0.0), (0.15, 0.08), (0.12, 0.22), (0.0, 0.55)], 7, false, false), Xf::at(0.0, 1.22, 0.0).rz(r.sym(5.0)), Look::flat(fire).emit(2.4).no_occ().no_ao().jit(0.08));
    m.add(lathe(&[(0.0, 0.0), (0.09, 0.06), (0.07, 0.16), (0.0, 0.36)], 6, false, false), Xf::at(0.0, 1.25, 0.03).rz(r.sym(5.0)), Look::flat(c(0xffe37a)).emit(3.2).no_occ().no_ao());
    m.socket("light", v3(0.0, 1.45, 0.0));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.65, radius: 0.12, center: v3(0.0, 0.65, 0.0) }, 0, size)
}

pub fn bench(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let ml = Look::flat(c(0x3c4450)).metal(0.5).rough(0.45);
    for sx in [-1.0f32, 1.0] {
        let x = sx * 0.75;
        m.add(cube(v3(0.08, 0.45, 0.08)), Xf::at(x, 0.225, 0.18), ml);
        m.add(cube(v3(0.08, 0.9, 0.08)), Xf::at(x, 0.43, -0.2).rx(-12.0), ml);
        m.add(cube(v3(0.08, 0.06, 0.5)), Xf::at(x, 0.43, 0.0), ml);
        m.add(cube(v3(0.08, 0.06, 0.42)), Xf::at(x, 0.66, 0.02), ml);
    }
    for i in 0..3 {
        m.add(bevel_box(v3(1.8, 0.06, 0.13), 0.015), Xf::at(0.0, 0.48, 0.16 - i as f32 * 0.15), Look::flat(vary(wood, r, 3.0, 0.05)));
    }
    for i in 0..2 {
        m.add(bevel_box(v3(1.8, 0.13, 0.05), 0.015), Xf::at(0.0, 0.66 + i as f32 * 0.17, -0.25 - i as f32 * 0.035).rx(-12.0), Look::flat(vary(wood, r, 3.0, 0.05)));
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(0.9, 0.45, 0.3), center: v3(0.0, 0.45, 0.0) }, 0, size)
}

pub fn well(cx: &mut Ctx) -> Prefab {
    let roof = cx.col("color", pal::ROOF_RED);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let n = 10;
    for row in 0..3 {
        for i in 0..n {
            let a = (i as f32 + 0.5 * (row % 2) as f32) / n as f32 * 360.0;
            let ar = a.to_radians();
            let p = v3(ar.cos() * 0.82, 0.14 + row as f32 * 0.25, ar.sin() * 0.82);
            m.add(bevel_box(v3(0.48, 0.24, 0.24), 0.04), Xf::atv(p).ry(-a + 90.0 + r.sym(3.0)), Look::flat(vary(c(pal::STONE), r, 4.0, 0.07)));
        }
    }
    m.add(lathe(&[(0.75, 0.0), (0.75, 0.6)], 10, false, false), Xf::id(), Look::flat(c(pal::STONE_DARK)));
    m.add(cylinder(0.75, 0.45, 10), Xf::id(), Look::flat(c(0x2a7fa0)).rough(0.1).no_occ());
    for sx in [-1.0f32, 1.0] {
        m.add(cube(v3(0.12, 1.75, 0.12)), Xf::at(sx * 0.82, 1.0, 0.0), Look::flat(c(pal::WOOD_DARK)));
    }
    m.add(cylinder(0.06, 1.9, 8).centered(), Xf::at(0.0, 1.45, 0.0).rz(90.0), Look::flat(c(pal::WOOD)));
    m.add(cube(v3(0.05, 0.25, 0.05)), Xf::at(1.0, 1.37, 0.0), Look::flat(c(pal::IRON)));
    m.add(cylinder(0.015, 0.4, 4), Xf::at(0.0, 1.05, 0.0), Look::flat(c(0xc9a46a)).no_occ());
    m.add(lathe(&[(0.1, 0.0), (0.13, 0.2)], 8, true, false), Xf::at(0.0, 0.85, 0.0), Look::flat(c(pal::WOOD)).no_occ());
    for sz in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(2.1, 0.07, 0.95), 0.02), Xf::at(0.0, 2.07, sz * 0.36).rx(sz * 35.0), Look::flat(vary(roof, r, 3.0, 0.03)));
    }
    m.add(cube(v3(2.15, 0.1, 0.1)), Xf::at(0.0, 2.35, 0.0).rx(45.0), Look::flat(shade(roof, 0.8)));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.5, radius: 0.95, center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn cannon(cx: &mut Ctx) -> Prefab {
    let metal = cx.col("color", 0x3a3f4a);
    let size = cx.size();
    let mut m = cx.model();
    let wl = Look::flat(c(pal::WOOD)).jit(0.05);
    for sx in [-1.0f32, 1.0] {
        let side: Vec<Vec2> = vec![Vec2::new(-0.55, 0.0), Vec2::new(0.5, 0.0), Vec2::new(0.5, 0.25), Vec2::new(0.05, 0.62), Vec2::new(-0.3, 0.62), Vec2::new(-0.55, 0.3)];
        m.add(bevel_extrude(&side, 0.1, 0.02), Xf::at(sx * 0.25, 0.12, 0.0).ry(-90.0), wl);
        m.add(cylinder(0.3, 0.1, 12).centered(), Xf::at(sx * 0.38, 0.3, 0.15).rz(90.0), Look::flat(c(pal::WOOD_DARK)));
        m.add(cylinder(0.1, 0.12, 8).centered(), Xf::at(sx * 0.4, 0.3, 0.15).rz(90.0), Look::flat(c(pal::IRON)).metal(0.6));
    }
    m.add(cylinder(0.05, 0.9, 6).centered(), Xf::at(0.0, 0.3, 0.15).rz(90.0), Look::flat(c(pal::IRON)));
    m.part("recoil", v3(0.0, 0.7, 0.0));
    let ml = Look::flat(metal).metal(0.7).rough(0.35).jit(0.02);
    let barrel = lathe(&[(0.0, -0.55), (0.16, -0.53), (0.25, -0.42), (0.26, -0.2), (0.2, 0.6), (0.2, 0.68), (0.25, 0.72), (0.25, 0.82), (0.15, 0.82), (0.15, 0.7)], 12, false, true);
    let bx = Xf::at(0.0, 0.7, 0.0).rx(75.0);
    m.add(barrel, bx, ml);
    m.add(ico(0.1, 1), bx.then(Xf::id()).t(0.0, 0.0, 0.0), ml);
    let tip = bx.point(v3(0.0, -0.62, 0.0));
    m.add(ico(0.08, 1), Xf::atv(tip), ml);
    m.add(cylinder(0.07, 0.6, 6).centered(), Xf::at(0.0, 0.7, 0.0).rz(90.0), ml);
    let muzzle = bx.point(v3(0.0, 0.85, 0.0));
    m.socket("muzzle", muzzle);
    m.finish(Rig::None, ColliderHint::Box { half: v3(0.5, 0.5, 0.7), center: v3(0.0, 0.5, 0.0) }, 0, size)
}

pub fn bomb(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0x2b2f3a);
    let size = cx.size();
    let mut m = cx.model();
    m.add(uv_sphere(0.42, 16, 12), Xf::at(0.0, 0.42, 0.0), Look::smooth(col).rough(0.3).metal(0.3));
    m.add(lathe(&[(0.13, 0.0), (0.13, 0.12), (0.1, 0.14)], 10, false, true), Xf::at(0.0, 0.78, 0.0).rz(-12.0), Look::flat(c(pal::METAL)).metal(0.7).rough(0.35));
    let path: Vec<Vec3> = (0..6).map(|i| {
        let t = i as f32 / 5.0;
        v3(0.04 + t * 0.18, 0.9 + t * 0.22 - t * t * 0.08, t * 0.03)
    }).collect();
    m.add(tube(&path, &[0.03], 5), Xf::id(), Look::flat(c(0xc9a46a)).no_occ());
    m.add(ico(0.06, 1), Xf::atv(path[5] + v3(0.02, 0.02, 0.0)), Look::flat(c(0xffd04a)).emit(3.0).no_occ().no_ao());
    m.add(ico(0.06, 1), Xf::at(-0.15, 0.6, 0.3).s(1.0, 1.5, 0.6), Look::smooth(c(0xffffff)).emit(0.2).rough(0.2).no_occ().no_ao());
    m.socket("fuse", path[5]);
    m.finish(Rig::None, ColliderHint::Sphere { radius: 0.42, center: v3(0.0, 0.42, 0.0) }, 0, size)
}

pub fn spring(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.add(bevel_box(v3(1.2, 0.14, 1.2), 0.04), Xf::at(0.0, 0.07, 0.0), Look::flat(c(pal::METAL_DARK)).metal(0.4).rough(0.5));
    let turns = 3.5;
    let path: Vec<Vec3> = (0..=42).map(|i| {
        let t = i as f32 / 42.0;
        let a = t * turns * std::f32::consts::TAU;
        v3(a.cos() * 0.32, 0.14 + t * 0.3, a.sin() * 0.32)
    }).collect();
    m.add(tube(&path, &[0.04], 5), Xf::id(), Look::flat(c(pal::SILVER)).metal(0.8).rough(0.3).jit(0.0));
    m.part("top", v3(0.0, 0.44, 0.0));
    m.add(lathe(&[(0.52, 0.0), (0.55, 0.05), (0.52, 0.12), (0.0, 0.14)], 14, true, false), Xf::at(0.0, 0.44, 0.0), Look::flat(col).rough(0.4).jit(0.03));
    m.add(cylinder(0.25, 0.01, 14), Xf::at(0.0, 0.575, 0.0), Look::flat(c(pal::YELLOW)).no_occ());
    m.socket("top", v3(0.0, 0.6, 0.0));
    m.finish(Rig::None, ColliderHint::Box { half: v3(0.6, 0.3, 0.6), center: v3(0.0, 0.3, 0.0) }, 0, size)
}

pub fn spikes(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::SILVER);
    let w = cx.f("width", 1.0).max(0.5);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    m.add(bevel_box(v3(w * 2.0, 0.14, 2.0), 0.04), Xf::at(0.0, 0.07, 0.0), Look::flat(c(pal::METAL_DARK)).metal(0.3).rough(0.6));
    let nx = (w * 3.0).round() as usize;
    for i in 0..nx {
        for k in 0..3 {
            let x = -w + w * 2.0 * (i as f32 + 0.5) / nx as f32;
            let z = -1.0 + 2.0 * (k as f32 + 0.5) / 3.0;
            m.add(cone(0.17, 0.55 + r.sym(0.04), 4), Xf::at(x, 0.12, z).ry(45.0), Look::flat(col).metal(0.8).rough(0.3).jit(0.05));
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w, 0.3, 1.0), center: v3(0.0, 0.3, 0.0) }, 0, size)
}

pub fn button(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    m.add(lathe(&[(0.62, 0.0), (0.6, 0.1), (0.5, 0.14), (0.44, 0.14)], 16, true, true), Xf::id(), Look::flat(c(pal::METAL_DARK)).metal(0.4).rough(0.5));
    m.part("cap", v3(0.0, 0.1, 0.0));
    m.add(lathe(&[(0.42, 0.0), (0.42, 0.12), (0.36, 0.2), (0.0, 0.22)], 16, true, false), Xf::at(0.0, 0.1, 0.0), Look::flat(col).rough(0.35).emit(0.1).jit(0.02));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.15, radius: 0.6, center: v3(0.0, 0.15, 0.0) }, 0, size)
}

pub fn door(cx: &mut Ctx) -> Prefab {
    let wood = cx.col("color", pal::WOOD);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let (w, h) = (1.2, 2.2);
    let fl = Look::flat(c(pal::STONE));
    m.add(bevel_box(v3(0.3, h + 0.15, 0.4), 0.04), Xf::at(-w * 0.5 - 0.15, (h + 0.15) * 0.5, 0.0), fl);
    m.add(bevel_box(v3(0.3, h + 0.15, 0.4), 0.04), Xf::at(w * 0.5 + 0.15, (h + 0.15) * 0.5, 0.0), fl);
    m.add(bevel_box(v3(w + 0.9, 0.35, 0.45), 0.05), Xf::at(0.0, h + 0.3, 0.0), fl);
    m.part("door", v3(-w * 0.5, 0.0, 0.0));
    let planks = 4;
    for i in 0..planks {
        let pw = w / planks as f32;
        m.add(cube(v3(pw - 0.015, h - 0.02, 0.1)), Xf::at(-w * 0.5 + pw * (i as f32 + 0.5), h * 0.5, 0.0), Look::flat(vary(wood, r, 3.0, 0.05)));
    }
    let il = Look::flat(c(pal::IRON)).metal(0.6).rough(0.4);
    for &y in &[0.4f32, h - 0.4] {
        m.add(cube(v3(w * 0.8, 0.09, 0.03)), Xf::at(-w * 0.1, y, 0.065), il);
        m.add(cube(v3(w * 0.8, 0.09, 0.03)), Xf::at(-w * 0.1, y, -0.065), il);
    }
    m.add(ico(0.06, 1), Xf::at(w * 0.35, h * 0.48, 0.1), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3));
    m.add(ico(0.06, 1), Xf::at(w * 0.35, h * 0.48, -0.1), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3));
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, h * 0.5, 0.06), center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}

pub fn portal(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::PURPLE);
    let size = cx.size();
    let mut m = cx.model();
    let cy = 1.55;
    let sl = Look::flat(c(pal::STONE_DARK));
    m.add(bevel_box(v3(1.4, 0.3, 0.9), 0.06), Xf::at(-1.15, 0.15, 0.0), sl);
    m.add(bevel_box(v3(1.4, 0.3, 0.9), 0.06), Xf::at(1.15, 0.15, 0.0), sl);
    m.add(bevel_box(v3(0.5, 0.6, 0.6), 0.05), Xf::at(-1.35, 0.55, 0.0), sl);
    m.add(bevel_box(v3(0.5, 0.6, 0.6), 0.05), Xf::at(1.35, 0.55, 0.0), sl);
    m.add(torus(1.3, 0.17, 24, 7), Xf::at(0.0, cy, 0.0).rx(90.0), Look::flat(c(pal::STONE)).jit(0.07));
    for i in 0..8 {
        let a = (i as f32 * 45.0 + 22.5).to_radians();
        m.add(ico(0.12, 0), Xf::at(a.cos() * 1.3, cy + a.sin() * 1.3, 0.12), Look::flat(col).emit(2.0).no_occ().no_ao());
    }
    m.part("rotor", v3(0.0, cy, 0.0));
    for i in 0..6 {
        let a0 = i as f32 * 60.0;
        let pts: Vec<Vec2> = (0..=6).map(|k| {
            let t = k as f32 / 6.0;
            let a = (a0 + t * 70.0).to_radians();
            Vec2::new(a.cos(), a.sin()) * (0.05 + 1.12 * t)
        }).chain((0..=6).rev().map(|k| {
            let t = k as f32 / 6.0;
            let a = (a0 + t * 70.0 - 28.0).to_radians();
            Vec2::new(a.cos(), a.sin()) * (0.05 + 1.12 * t)
        })).collect();
        let cc = if i % 2 == 0 { shade(col, 1.25) } else { shade(col, 0.95) };
        m.add(extrude(&pts, 0.04), Xf::at(0.0, cy, 0.0), Look::flat(cc).emit(1.4).no_occ().no_ao().jit(0.0));
    }
    m.add(cylinder(1.16, 0.02, 24).centered(), Xf::at(0.0, cy, 0.0).rx(90.0), Look::flat(shade(col, 0.55)).emit(0.8).no_occ().no_ao());
    m.socket("center", v3(0.0, cy, 0.0));
    m.anim.spin_rate = 1.4;
    m.finish(Rig::Spinner, ColliderHint::TriMesh, 0, size)
}

pub fn target(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let cy = 1.15;
    for sx in [-1.0f32, 1.0] {
        m.add(cube(v3(0.09, 1.7, 0.09)), Xf::at(sx * 0.35, 0.8, -0.2).rz(sx * 10.0).rx(-12.0), Look::flat(c(pal::WOOD)));
    }
    m.add(cube(v3(0.09, 1.3, 0.09)), Xf::at(0.0, 0.62, -0.55).rx(30.0), Look::flat(c(pal::WOOD)));
    let rings = [(0.75, pal::WHITE), (0.6, 0), (0.45, pal::WHITE), (0.3, 0), (0.15, pal::YELLOW)];
    for (i, (rr, cc)) in rings.iter().enumerate() {
        let colr = if *cc == 0 { col } else { c(*cc) };
        m.add(cylinder(*rr, 0.12 + i as f32 * 0.02, 20).shift(v3(0.0, -0.06, 0.0)), Xf::at(0.0, cy, 0.0).rx(90.0), Look::flat(colr).jit(0.02).no_occ());
    }
    m.add(lathe(&[(0.78, -0.07), (0.8, 0.0), (0.78, 0.07)], 20, true, true), Xf::at(0.0, cy, 0.0).rx(90.0), Look::flat(c(0xc9a46a)));
    m.socket("center", v3(0.0, cy, 0.12));
    m.finish(Rig::None, ColliderHint::Box { half: v3(0.8, 0.95, 0.12), center: v3(0.0, 0.95, 0.0) }, 0, size)
}

pub fn traffic_cone(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xf26a1b);
    let size = cx.size();
    let mut m = cx.model();
    m.add(bevel_box(v3(0.5, 0.05, 0.5), 0.02), Xf::at(0.0, 0.025, 0.0), Look::flat(col).rough(0.6));
    m.add(lathe(&[(0.2, 0.0), (0.03, 0.7), (0.0, 0.72)], 12, true, false), Xf::at(0.0, 0.05, 0.0), Look::flat(col).rough(0.5).jit(0.02));
    let rr = |y: f32| 0.2 - 0.17 * y / 0.7 + 0.006;
    for &(y0, y1) in &[(0.2f32, 0.3f32), (0.42, 0.5)] {
        m.add(lathe(&[(rr(y0), y0), (rr(y1), y1)], 12, false, false), Xf::at(0.0, 0.05, 0.0), Look::flat(c(pal::WHITE)).rough(0.3).emit(0.1).no_occ());
    }
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 0.38, radius: 0.22, center: v3(0.0, 0.38, 0.0) }, 0, size)
}

pub fn tyres(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RUBBER);
    let n = cx.i("count", 3).clamp(1, 6) as usize;
    let painted = cx.b("painted", false);
    let paint = cx.col("paint", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let th = 0.25;
    let (ri, ro) = (0.19f32, 0.42f32);
    let prof = [(ri, 0.0), (ro - 0.05, 0.0), (ro - 0.01, 0.035), (ro, th * 0.5), (ro - 0.01, th - 0.035), (ro - 0.05, th), (ri, th), (ri - 0.015, th * 0.5), (ri, 0.0)];
    let seg = 14;
    for i in 0..n {
        let y = i as f32 * (th + 0.005);
        let at = Xf::at(r.sym(0.035), y, r.sym(0.035)).ry(r.range(0.0, 40.0));
        let g = lathe(&prof, seg, false, false);
        let (tread, side) = g.split(|cen, nrm| nrm.y.abs() < 0.6 && cen.length_squared() > 0.0 && Vec2::new(cen.x, cen.z).length() > ro - 0.03);
        let (blocks, grooves) = tread.split(|cen, _| {
            let a = cen.z.atan2(cen.x) / std::f32::consts::TAU * (seg * 2) as f32;
            (a.floor() as i32).rem_euclid(2) == 0
        });
        let band = if painted && i % 2 == 0 { paint } else if painted { c(pal::WHITE) } else { col };
        m.add_geo(&side.xf(at), Look::flat(col).rough(0.9).jit(0.04));
        m.add_geo(&blocks.xf(at), Look::flat(band).rough(0.85).jit(0.03));
        m.add_geo(&grooves.xf(at), Look::flat(shade(band, 0.6)).rough(0.95).jit(0.02));
    }
    let h = (th + 0.005) * n as f32;
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: h * 0.5, radius: ro, center: v3(0.0, h * 0.5, 0.0) }, 0, size)
}

pub fn platform(cx: &mut Ctx) -> Prefab {
    let style = cx.s("style").unwrap_or("grass").to_string();
    let dims = cx.p.get("size").and_then(json_vec3).unwrap_or(v3(4.0, 1.0, 4.0)).max(Vec3::splat(0.2));
    let user = cx.col_opt("color");
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    let (w, h, d) = (dims.x, dims.y, dims.z);
    match style.as_str() {
        "stone" => {
            let col = user.unwrap_or_else(|| c(pal::STONE));
            m.add(bevel_box(v3(w, h, d), 0.08), Xf::at(0.0, h * 0.5, 0.0), Look::flat(shade(col, 0.85)).jit(0.06));
            let nx = (w / 1.0).round().max(1.0) as usize;
            let nz = (d / 1.0).round().max(1.0) as usize;
            for i in 0..nx {
                for k in 0..nz {
                    let tw = w / nx as f32;
                    let td = d / nz as f32;
                    m.add(bevel_box(v3(tw - 0.06, 0.08, td - 0.06), 0.025), Xf::at(-w * 0.5 + tw * (i as f32 + 0.5), h + 0.02, -d * 0.5 + td * (k as f32 + 0.5)), Look::flat(vary(col, r, 3.0, 0.06)));
                }
            }
        }
        "wood" => {
            let col = user.unwrap_or_else(|| c(pal::WOOD));
            let n = (d / 0.4).round().max(1.0) as usize;
            for k in 0..n {
                let pd = d / n as f32;
                m.add(bevel_box(v3(w + r.sym(0.06), 0.14, pd - 0.03), 0.02), Xf::at(r.sym(0.03), h - 0.07, -d * 0.5 + pd * (k as f32 + 0.5)), Look::flat(vary(col, r, 3.0, 0.07)));
            }
            for sx in [-1.0f32, 1.0] {
                m.add(cube(v3(0.16, 0.16, d)), Xf::at(sx * (w * 0.5 - 0.3), h - 0.22, 0.0), Look::flat(shade(col, 0.75)));
            }
        }
        "ice" => {
            let col = user.unwrap_or_else(|| c(0xbfe8f7));
            m.add(bevel_box(v3(w, h, d), 0.12).jag(0.02, 1.0, s), Xf::at(0.0, h * 0.5, 0.0), Look::flat(col).rough(0.1).metal(0.1).jit(0.05));
            m.add(bevel_box(v3(w + 0.04, 0.12, d + 0.04), 0.05), Xf::at(0.0, h - 0.04, 0.0), Look::flat(c(pal::SNOW)).jit(0.02));
        }
        _ => {
            let col = user.unwrap_or_else(|| c(pal::GRASS));
            let dirt = c(pal::DIRT);
            m.add(bevel_box(v3(w - 0.1, h * 0.8, d - 0.1), 0.1).jag(0.03, 1.2, s), Xf::at(0.0, h * 0.42, 0.0), Look::flat(dirt).jit(0.07));
            m.add(bevel_box(v3(w, 0.28, d), 0.09), Xf::at(0.0, h - 0.14, 0.0), Look::flat(col).jit(0.04));
            let per = ((w + d) * 2.0 / 0.9) as usize;
            for i in 0..per {
                let t = (i as f32 + r.f() * 0.5) / per as f32 * (2.0 * (w + d));
                let (x, z, yaw) = if t < w {
                    (-w * 0.5 + t, d * 0.5, 0.0)
                } else if t < w + d {
                    (w * 0.5, d * 0.5 - (t - w), 90.0)
                } else if t < 2.0 * w + d {
                    (w * 0.5 - (t - w - d), -d * 0.5, 180.0)
                } else {
                    (-w * 0.5, -d * 0.5 + (t - 2.0 * w - d), 270.0)
                };
                if r.chance(0.55) {
                    let len = r.range(0.12, 0.3);
                    m.add(cone(0.13, len, 4).xf(Xf::id().rx(180.0).s(1.0, 1.0, 0.45)), Xf::at(x, h - 0.26, z).ry(yaw), Look::flat(shade(col, 0.92)).no_occ());
                }
            }
        }
    }
    m.socket("top", v3(0.0, h, 0.0));
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, h * 0.5, d * 0.5), center: v3(0.0, h * 0.5, 0.0) }, 0, Vec3::ONE)
}

pub fn marble(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::BLUE);
    let size = cx.size();
    let mut m = cx.model();
    m.ground_ao = false;
    m.add(uv_sphere(0.5, 18, 12), Xf::id(), Look::smooth(col).rough(0.15).metal(0.05));
    m.add(lathe(&[(0.503, -0.09), (0.505, 0.0), (0.503, 0.09)], 18, false, false), Xf::id().rz(20.0), Look::smooth(c(pal::WHITE)).rough(0.15).no_occ());
    m.add(lathe(&[(0.503, -0.05), (0.505, 0.0), (0.503, 0.05)], 18, false, false), Xf::id().rx(70.0).rz(-30.0), Look::smooth(c(pal::YELLOW)).rough(0.15).no_occ());
    m.finish(Rig::None, ColliderHint::Sphere { radius: 0.5, center: Vec3::ZERO }, 0, size)
}
