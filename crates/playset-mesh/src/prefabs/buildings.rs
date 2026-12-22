use super::*;

const WALLS: &[u32] = &[pal::WALL, pal::WALL_WHITE, pal::WALL_PINK, pal::WALL_BLUE, 0xf3dfb0];
const ROOFS: &[u32] = &[pal::ROOF_RED, pal::ROOF_BLUE, pal::ROOF_TERRA, pal::ROOF_GREEN, 0x8a5a9e];

fn window(m: &mut Model, at: Vec3, yaw: f32, w: f32, h: f32, shutter: Option<Vec3>) {
    let x = Xf::atv(at).ry(yaw);
    let frame = Look::flat(c(pal::WHITE)).rough(0.5).jit(0.02);
    let glass = Look::flat(c(0x3f6f9a)).rough(0.08).metal(0.2).emit(0.05).jit(0.0);
    m.add(cube(v3(w + 0.12, h + 0.12, 0.06)), x, frame);
    m.add_geo(&cube(v3(w, h, 0.04)).xf(Xf::at(0.0, 0.0, 0.025)).xf(x), glass);
    m.add_geo(&cube(v3(0.05, h, 0.03)).xf(Xf::at(0.0, 0.0, 0.05)).xf(x), frame);
    m.add_geo(&cube(v3(w, 0.05, 0.03)).xf(Xf::at(0.0, 0.0, 0.05)).xf(x), frame);
    m.add_geo(&cube(v3(w + 0.22, 0.06, 0.14)).xf(Xf::at(0.0, -h * 0.5 - 0.06, 0.06)).xf(x), frame);
    if let Some(sc) = shutter {
        for s in [-1.0f32, 1.0] {
            m.add_geo(&cube(v3(w * 0.5, h + 0.06, 0.04)).xf(Xf::at(s * (w * 0.75 + 0.08), 0.0, 0.04)).xf(x), Look::flat(sc).jit(0.03));
        }
    }
}

fn door_at(m: &mut Model, at: Vec3, yaw: f32, w: f32, h: f32, col: Vec3) {
    let x = Xf::atv(at).ry(yaw);
    m.add_geo(&cube(v3(w + 0.16, h + 0.1, 0.06)).xf(Xf::at(0.0, h * 0.5, 0.0)).xf(x), Look::flat(c(pal::WHITE)).rough(0.5));
    for i in 0..3 {
        let pw = w / 3.0;
        m.add_geo(&cube(v3(pw - 0.02, h - 0.02, 0.06)).xf(Xf::at(-w * 0.5 + pw * (i as f32 + 0.5), h * 0.5, 0.03)).xf(x), Look::flat(shade(col, 1.0 - 0.04 * i as f32)).jit(0.03));
    }
    m.add_geo(&ico(0.04, 0).xf(Xf::at(w * 0.32, h * 0.48, 0.09)).xf(x), Look::flat(c(pal::GOLD)).metal(0.8).rough(0.3).no_occ());
    m.add_geo(&bevel_box(v3(w + 0.4, 0.14, 0.45), 0.03).xf(Xf::at(0.0, 0.07, 0.2)).xf(x), Look::flat(c(pal::STONE)));
}

fn gable_roof(m: &mut Model, w: f32, d: f32, y: f32, rise: f32, over: f32, col: Vec3, wall: Vec3) {
    let half = d * 0.5 + over;
    let ang = (rise / (d * 0.5)).atan();
    let slope = half / ang.cos();
    for s in [-1.0f32, 1.0] {
        let cz = s * half * 0.5;
        let cy = y + rise * 0.5 + 0.06 - over * 0.5 * ang.tan();
        m.add(bevel_box(v3(w + over * 2.0, 0.14, slope + 0.05), 0.04), Xf::at(0.0, cy, cz).rx(s * ang.to_degrees()), Look::flat(col).jit(0.04));
        let rows = (slope / 0.35) as usize;
        for k in 1..rows {
            let t = k as f32 / rows as f32;
            let zz = s * half * t;
            let yy = y + rise - (rise + over * ang.tan()) * t + 0.15;
            m.add(cube(v3(w + over * 2.0 + 0.02, 0.035, 0.05)), Xf::at(0.0, yy, zz).rx(s * ang.to_degrees()), Look::flat(shade(col, 0.82)).no_occ());
        }
    }
    m.add(cube(v3(w + over * 2.0 + 0.06, 0.16, 0.16)), Xf::at(0.0, y + rise + 0.12, 0.0).rx(45.0), Look::flat(shade(col, 0.75)));
    let tri = vec![Vec2::new(-d * 0.5, 0.0), Vec2::new(d * 0.5, 0.0), Vec2::new(0.0, rise)];
    for s in [-1.0f32, 1.0] {
        m.add(extrude(&tri, 0.1), Xf::at(s * (w * 0.5 - 0.05), y, 0.0).ry(90.0), Look::flat(wall).jit(0.03));
    }
}

fn house_body(cx: &mut Ctx, w: f32, h: f32, d: f32, storeys: usize) -> Prefab {
    let roof = cx.col_opt("color");
    let wall_p = cx.col_opt("wall");
    let v = cx.variant(3);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let roof = roof.unwrap_or_else(|| c(*r.pick(ROOFS)));
    let wall = wall_p.unwrap_or_else(|| c(*r.pick(WALLS)));
    let shutter = if v == 1 { None } else { Some(c(*r.pick(&[0x4a73c9u32, 0x3f8a5a, 0xc0473a, 0x7a4e30]))) };
    m.add(bevel_box(v3(w + 0.2, 0.35, d + 0.2), 0.05), Xf::at(0.0, 0.17, 0.0), Look::flat(c(pal::STONE_DARK)).jit(0.06));
    m.add(bevel_box(v3(w, h, d), 0.04), Xf::at(0.0, h * 0.5 + 0.3, 0.0), Look::flat(wall).jit(0.025));
    let wood = c(pal::WOOD_DARK);
    if v == 1 {
        for sx in [-1.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                m.add(cube(v3(0.16, h, 0.16)), Xf::at(sx * (w * 0.5 - 0.05), h * 0.5 + 0.3, sz * (d * 0.5 - 0.05)), Look::flat(wood));
            }
        }
        for k in 1..=storeys {
            let y = 0.3 + h * k as f32 / storeys as f32 - 0.06;
            m.add(cube(v3(w + 0.04, 0.14, d + 0.04)), Xf::at(0.0, y, 0.0), Look::flat(wood));
        }
    }
    let top = h + 0.3;
    gable_roof(&mut m, w, d, top, d * if storeys > 1 { 0.5 } else { 0.42 }, 0.35, roof, wall);
    let cx_ = w * 0.25 * if r.chance(0.5) { 1.0 } else { -1.0 };
    m.add(bevel_box(v3(0.45, 1.4, 0.45), 0.03), Xf::at(cx_, top + d * 0.3, -d * 0.2), Look::flat(c(0xa8574a)).jit(0.05));
    m.add(bevel_box(v3(0.55, 0.12, 0.55), 0.03), Xf::at(cx_, top + d * 0.3 + 0.72, -d * 0.2), Look::flat(c(pal::STONE_DARK)));
    m.socket("chimney", v3(cx_, top + d * 0.3 + 0.8, -d * 0.2));
    let fz = d * 0.5 + 0.02;
    let door_x = if v == 2 { -w * 0.22 } else { 0.0 };
    door_at(&mut m, v3(door_x, 0.3, fz), 0.0, 0.85, 1.55, c(pal::WOOD));
    let sh = h / storeys as f32;
    for k in 0..storeys {
        let y = 0.3 + sh * (k as f32 + 0.55);
        let xs: Vec<f32> = if k == 0 {
            if v == 2 { vec![w * 0.22] } else { vec![-w * 0.3, w * 0.3] }
        } else {
            vec![-w * 0.27, 0.0, w * 0.27]
        };
        for x in xs {
            window(&mut m, v3(x, y, fz), 0.0, 0.55, 0.62, shutter);
        }
        for s in [-1.0f32, 1.0] {
            window(&mut m, v3(s * (w * 0.5 + 0.02), y, 0.0), s * 90.0, 0.55, 0.62, shutter);
        }
        window(&mut m, v3(w * 0.2, y, -fz), 180.0, 0.55, 0.62, shutter);
    }
    if v != 1 {
        let y = 0.3 + sh * 0.55 - 0.42;
        let xs = if v == 2 { vec![w * 0.22] } else { vec![-w * 0.3, w * 0.3] };
        for x in xs {
            m.add(cube(v3(0.75, 0.16, 0.2)), Xf::at(x, y, fz + 0.12), Look::flat(c(pal::WOOD)).jit(0.04));
            for k in 0..4 {
                let fc = c(*r.pick(pal::FLOWERS));
                m.add(ico(0.07, 0), Xf::at(x - 0.27 + k as f32 * 0.18, y + 0.12, fz + 0.14), Look::flat(fc).no_occ());
            }
        }
    }
    if v == 2 {
        m.add(bevel_box(v3(w * 0.6, 0.08, 0.9), 0.02), Xf::at(door_x, 2.05, fz + 0.4).rx(12.0), Look::flat(roof).jit(0.03));
        for s in [-1.0f32, 1.0] {
            m.add(cube(v3(0.1, 1.85, 0.1)), Xf::at(door_x + s * w * 0.27, 1.0, fz + 0.8), Look::flat(c(pal::WHITE)));
        }
    }
    let hh = top + d * 0.5;
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5 + 0.1, hh * 0.5, d * 0.5 + 0.1), center: v3(0.0, hh * 0.5, 0.0) }, 0, size)
}

pub fn house(cx: &mut Ctx) -> Prefab {
    house_body(cx, 3.6, 2.2, 3.2, 1)
}

pub fn house_tall(cx: &mut Ctx) -> Prefab {
    house_body(cx, 3.2, 4.2, 3.0, 2)
}

pub fn hut(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::THATCH);
    let size = cx.size();
    let s = cx.seed as u32;
    let mut m = cx.model();
    let r = &mut cx.rng;
    m.add(lathe(&[(1.65, 0.0), (1.6, 0.25), (1.5, 1.7)], 10, true, false), Xf::id(), Look::flat(c(0xc9a273)).jit(0.05));
    for i in 0..10 {
        let a = (i as f32 * 36.0).to_radians();
        m.add(cube(v3(0.12, 1.75, 0.12)), Xf::at(a.cos() * 1.6, 0.87, a.sin() * 1.6).ry(-(i as f32 * 36.0)), Look::flat(c(pal::WOOD_DARK)));
    }
    let roof = lathe(&[(2.3, 1.35), (2.2, 1.6), (1.2, 2.6), (0.25, 3.4), (0.0, 3.55)], 12, true, false).map(|p| {
        if p.y < 1.45 {
            let a = p.z.atan2(p.x);
            v3(p.x, p.y + (a * 9.0).sin() * 0.06 + noise3(p * 3.0, s) * 0.05, p.z)
        } else {
            p
        }
    });
    m.add(roof, Xf::id(), Look::flat(col).jit(0.06).rough(1.0));
    m.add(lathe(&[(1.95, 1.62), (2.0, 1.68), (1.92, 1.75)], 12, false, false), Xf::id(), Look::flat(shade(col, 0.75)).no_occ());
    m.add(cone(0.12, 0.6, 5), Xf::at(0.0, 3.4, 0.0).rz(r.sym(6.0)), Look::flat(c(pal::WOOD_DARK)));
    let dw = 0.9;
    m.add(bevel_box(v3(dw, 1.4, 0.3), 0.03), Xf::at(0.0, 0.72, 1.48), Look::flat(c(0x2a2420)));
    m.add(bevel_box(v3(dw + 0.25, 0.14, 0.35), 0.03), Xf::at(0.0, 1.47, 1.5), Look::flat(c(pal::WOOD)));
    for s in [-1.0f32, 1.0] {
        m.add(bevel_box(v3(0.14, 1.45, 0.35), 0.03), Xf::at(s * (dw * 0.5 + 0.06), 0.72, 1.5), Look::flat(c(pal::WOOD)));
    }
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: 1.75, radius: 1.7, center: v3(0.0, 1.75, 0.0) }, 0, size)
}

fn stone_rows(m: &mut Model, r: &mut Rng, rad: impl Fn(f32) -> f32, y0: f32, y1: f32, base: Vec3, density: f32) {
    let rows = ((y1 - y0) / 0.42) as usize;
    for row in 0..rows {
        let y = y0 + 0.21 + row as f32 * 0.42;
        let rr = rad(y);
        let n = ((rr * std::f32::consts::TAU) / 0.6) as usize;
        for i in 0..n {
            if !r.chance(density) {
                continue;
            }
            let a = (i as f32 + if row % 2 == 0 { 0.5 } else { 0.0 }) / n as f32 * 360.0;
            let ar = a.to_radians();
            m.add(bevel_box(v3(0.5, 0.34, 0.1), 0.04), Xf::at(ar.cos() * rr, y, ar.sin() * rr).ry(-a + 90.0), Look::flat(vary(base, r, 3.0, 0.07)).no_occ());
        }
    }
}

pub fn tower(cx: &mut Ctx) -> Prefab {
    let roof = cx.col("color", pal::ROOF_BLUE);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let stone = c(pal::STONE);
    let h = 7.0;
    let rad = |y: f32| 1.6 - 0.25 * (y / 7.0);
    m.add(lathe(&[(1.75, 0.0), (1.65, 0.4), (rad(h), h), (1.6, h + 0.35), (1.6, h + 0.6), (1.3, h + 0.6)], 12, true, true), Xf::id(), Look::flat(stone).jit(0.05));
    stone_rows(&mut m, r, |y| rad(y) - 0.005, 0.4, h, shade(stone, 0.9), 0.35);
    m.add(lathe(&[(2.0, 0.0), (1.95, 0.2), (0.0, 3.2)], 12, true, false), Xf::at(0.0, h + 0.55, 0.0), Look::flat(roof).jit(0.04));
    for i in 0..3 {
        let a = (i as f32 * 120.0 + 30.0).to_radians();
        let y = 2.2 + i as f32 * 1.6;
        let rr = rad(y);
        m.add(bevel_box(v3(0.35, 0.8, 0.2), 0.05), Xf::at(a.cos() * rr, y, a.sin() * rr).ry(-a.to_degrees() + 90.0), Look::flat(c(0x2a2a34)));
        m.add(bevel_box(v3(0.5, 0.08, 0.3), 0.02), Xf::at(a.cos() * (rr + 0.02), y - 0.44, a.sin() * (rr + 0.02)).ry(-a.to_degrees() + 90.0), Look::flat(shade(stone, 1.1)));
    }
    door_at(&mut m, v3(0.0, 0.0, 1.66), 0.0, 0.8, 1.6, c(pal::WOOD));
    m.add(cylinder(0.04, 1.2, 5), Xf::at(0.0, h + 3.6, 0.0), Look::flat(c(pal::WOOD_DARK)));
    m.add(thick_surface(|u, v| v3(u * 0.8, -v * 0.5, (u * 3.0).sin() * 0.06), 5, 1, 0.02), Xf::at(0.04, h + 4.75, 0.0), Look::flat(c(pal::RED)).no_occ());
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: h * 0.5 + 1.5, radius: 1.75, center: v3(0.0, h * 0.5 + 1.5, 0.0) }, 0, size)
}

pub fn windmill(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::ROOF_RED);
    let sail = cx.col("sail", 0xf4efe2);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 5.5;
    m.add(lathe(&[(1.9, 0.0), (1.85, 0.35), (1.2, h)], 8, true, true), Xf::id().ry(22.5), Look::flat(c(pal::WALL)).jit(0.04));
    m.add(lathe(&[(1.95, 0.0), (1.95, 0.4)], 8, false, false), Xf::id().ry(22.5), Look::flat(c(pal::STONE)).jit(0.05));
    m.add(lathe(&[(1.45, 0.0), (1.42, 0.25), (1.0, 1.0), (0.4, 1.5), (0.0, 1.6)], 8, true, false), Xf::at(0.0, h - 0.05, 0.0).ry(22.5), Look::flat(col).jit(0.04));
    door_at(&mut m, v3(0.0, 0.3, 1.78), 0.0, 0.8, 1.5, c(pal::WOOD));
    for (y, a) in [(2.4f32, 0.0f32), (3.9, 45.0), (3.2, -110.0)] {
        let ar = (90.0 - a).to_radians();
        let rr = 1.9 - 0.7 * (y / h) + 0.02;
        window(&mut m, v3(ar.cos() * rr, y, ar.sin() * rr), a, 0.45, 0.55, Some(c(pal::WOOD)));
    }
    let hub = v3(0.0, h + 0.55, 1.45);
    m.add(cylinder(0.18, 0.6, 8), Xf::atv(hub - v3(0.0, 0.0, 0.5)).rx(90.0), Look::flat(c(pal::WOOD_DARK)));
    m.part("rotor", hub);
    m.add(lathe(&[(0.0, 0.0), (0.26, 0.02), (0.24, 0.2), (0.0, 0.28)], 8, false, false), Xf::atv(hub).rx(90.0), Look::flat(c(pal::WOOD_DARK)));
    let frame = c(pal::WOOD);
    for k in 0..4 {
        let ang = k as f32 * 90.0 + 10.0;
        let rot = Xf::atv(hub + v3(0.0, 0.0, 0.12)).rz(ang);
        m.add_geo(&cube(v3(0.13, 3.7, 0.12)).xf(Xf::at(0.0, 1.95, 0.0)).xf(rot), Look::flat(frame));
        for x in [0.12f32, 0.95] {
            m.add_geo(&cube(v3(0.05, 2.75, 0.06)).xf(Xf::at(x, 2.38, -0.02)).xf(rot), Look::flat(frame).no_occ());
        }
        for j in 0..5 {
            m.add_geo(&cube(v3(0.95, 0.05, 0.05)).xf(Xf::at(0.5, 1.05 + j as f32 * 0.66, -0.03)).xf(rot), Look::flat(shade(frame, 0.85)).no_occ());
        }
        let tone = vary(sail, r, 2.0, 0.025);
        let cloth = thick_surface(|u, v| {
            let w = 0.74 + 0.08 * v;
            v3(0.16 + w * u, 1.08 + 2.55 * v, 0.07 + 0.09 * (u * std::f32::consts::PI).sin() * (0.4 + 0.6 * (v * std::f32::consts::PI).sin()))
        }, 3, 5, 0.025);
        m.add_geo(&cloth.xf(rot), Look::flat(tone).rough(0.95).jit(0.03).no_occ());
        for j in 1..3 {
            let y = 1.08 + 2.55 * j as f32 / 3.0;
            m.add_geo(&cube(v3(0.84, 0.03, 0.03)).xf(Xf::at(0.55, y, 0.18)).xf(rot), Look::flat(shade(tone, 0.8)).no_occ());
        }
    }
    m.anim.spin_rate = 0.9;
    m.finish(Rig::Spinner, ColliderHint::Cylinder { half_height: (h + 1.6) * 0.5, radius: 1.9, center: v3(0.0, (h + 1.6) * 0.5, 0.0) }, 0, size)
}

fn merlons(m: &mut Model, r: &mut Rng, xs: &[f32], y: f32, z: f32, col: Vec3) {
    for &x in xs {
        m.add(bevel_box(v3(0.55, 0.6, 0.5), 0.04), Xf::at(x, y + 0.3, z), Look::flat(vary(col, r, 3.0, 0.05)));
    }
}

pub fn castle_wall(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::STONE);
    let len = cx.f("length", 6.0).max(2.0);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 3.5;
    let d = 1.4;
    m.add(bevel_box(v3(len, h, d), 0.05), Xf::at(0.0, h * 0.5, 0.0), Look::flat(col).jit(0.04));
    m.add(bevel_box(v3(len, 0.5, d + 0.3), 0.06), Xf::at(0.0, 0.25, 0.0), Look::flat(shade(col, 0.85)).jit(0.05));
    m.add(bevel_box(v3(len, 0.15, d + 0.2), 0.03), Xf::at(0.0, h - 0.05, 0.0), Look::flat(shade(col, 1.06)));
    let n = (len / 1.0) as usize;
    let xs: Vec<f32> = (0..n).map(|i| -len * 0.5 + 0.35 + (len - 0.7) * i as f32 / (n - 1).max(1) as f32).collect();
    merlons(&mut m, r, &xs, h, d * 0.5 - 0.15, col);
    let xb: Vec<f32> = xs.iter().step_by(2).copied().collect();
    merlons(&mut m, r, &xb, h, -d * 0.5 + 0.15, col);
    for sz in [-1.0f32, 1.0] {
        for row in 0..7 {
            let y = 0.7 + row as f32 * 0.42;
            let nn = (len / 0.7) as usize;
            for i in 0..nn {
                if !r.chance(0.3) {
                    continue;
                }
                let x = -len * 0.5 + (i as f32 + 0.5 + if row % 2 == 0 { 0.25 } else { -0.25 }) * len / nn as f32;
                if x.abs() > len * 0.5 - 0.3 {
                    continue;
                }
                m.add(bevel_box(v3(0.6, 0.34, 0.08), 0.03), Xf::at(x, y, sz * d * 0.5), Look::flat(vary(shade(col, 0.92), r, 3.0, 0.06)).no_occ());
            }
        }
    }
    m.socket("walk", v3(0.0, h, 0.0));
    m.finish(Rig::None, ColliderHint::Box { half: v3(len * 0.5, (h + 0.6) * 0.5, d * 0.5 + 0.15), center: v3(0.0, (h + 0.6) * 0.5, 0.0) }, 0, size)
}

pub fn castle_tower(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::STONE);
    let roof = cx.b("roof", true);
    let rc = cx.col("roof_color", pal::ROOF_RED);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let h = 6.0;
    let rad = 1.7;
    m.add(lathe(&[(rad + 0.25, 0.0), (rad + 0.1, 0.6), (rad, 1.0), (rad, h), (rad + 0.35, h + 0.4), (rad + 0.35, h + 0.55), (rad - 0.1, h + 0.55)], 12, true, true), Xf::id(), Look::flat(col).jit(0.05));
    stone_rows(&mut m, r, |_| rad - 0.005, 1.0, h, shade(col, 0.9), 0.3);
    let n = 10;
    for i in 0..n {
        let a = (i as f32 / n as f32 * 360.0).to_radians();
        m.add(bevel_box(v3(0.55, 0.65, 0.45), 0.04), Xf::at(a.cos() * (rad + 0.15), h + 0.85, a.sin() * (rad + 0.15)).ry(-a.to_degrees() + 90.0), Look::flat(vary(col, r, 3.0, 0.05)));
    }
    for i in 0..3 {
        let a = (i as f32 * 120.0 + 60.0).to_radians();
        let y = 2.4 + i as f32 * 1.3;
        m.add(bevel_box(v3(0.22, 0.7, 0.2), 0.04), Xf::at(a.cos() * rad, y, a.sin() * rad).ry(-a.to_degrees() + 90.0), Look::flat(c(0x2a2a34)));
    }
    if roof {
        m.add(lathe(&[(rad + 0.1, 0.0), (rad, 0.15), (0.0, 3.0)], 12, true, false), Xf::at(0.0, h + 0.55, 0.0), Look::flat(rc).jit(0.04));
        m.add(cylinder(0.04, 1.2, 5), Xf::at(0.0, h + 3.4, 0.0), Look::flat(c(pal::WOOD_DARK)));
        m.add(thick_surface(|u, v| v3(u * 0.9, -v * 0.55, (u * 3.0).sin() * 0.07), 5, 1, 0.02), Xf::at(0.04, h + 4.55, 0.0), Look::flat(rc).no_occ());
    }
    m.socket("top", v3(0.0, h + 0.55, 0.0));
    m.finish(Rig::None, ColliderHint::Cylinder { half_height: (h + 1.2) * 0.5, radius: rad + 0.3, center: v3(0.0, (h + 1.2) * 0.5, 0.0) }, 0, size)
}

pub fn bridge(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::WOOD);
    let len = cx.f("length", 7.0).max(2.0);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let w = 2.4;
    let rise = len * 0.12;
    let y = |z: f32| 0.35 + rise * (1.0 - (2.0 * z / len).powi(2));
    let n = (len / 0.3) as usize;
    for i in 0..n {
        let z = -len * 0.5 + (i as f32 + 0.5) * len / n as f32;
        let dz = 0.01;
        let slope = ((y(z + dz) - y(z - dz)) / (2.0 * dz)).atan().to_degrees();
        m.add(bevel_box(v3(w + r.sym(0.08), 0.1, len / n as f32 - 0.03), 0.015), Xf::at(r.sym(0.03), y(z), z).rx(-slope).ry(r.sym(1.5)), Look::flat(vary(col, r, 3.0, 0.06)));
    }
    let beam = |m: &mut Model, x: f32, yo: f32, rad: f32, look: Look| {
        let path: Vec<Vec3> = (0..=10).map(|i| {
            let z = -len * 0.5 + len * i as f32 / 10.0;
            v3(x, y(z) + yo, z)
        }).collect();
        m.add(tube(&path, &[rad], 5), Xf::id(), look);
    };
    for sx in [-1.0f32, 1.0] {
        beam(&mut m, sx * (w * 0.5 - 0.15), -0.15, 0.1, Look::flat(shade(col, 0.75)));
        beam(&mut m, sx * (w * 0.5 + 0.02), 0.95, 0.06, Look::flat(shade(col, 1.05)));
        let posts = (len / 1.2) as usize + 1;
        for i in 0..=posts {
            let z = -len * 0.5 + 0.1 + (len - 0.2) * i as f32 / posts as f32;
            m.add(cube(v3(0.12, 1.05, 0.12)), Xf::at(sx * (w * 0.5 + 0.02), y(z) + 0.45, z), Look::flat(shade(col, 0.85)));
        }
    }
    for sz in [-1.0f32, 1.0] {
        for sx in [-1.0f32, 1.0] {
            m.add(cylinder(0.14, 0.6, 6), Xf::at(sx * (w * 0.5 - 0.1), -0.25, sz * (len * 0.5 - 0.2)), Look::flat(shade(col, 0.7)));
        }
    }
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}

pub fn barn(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", 0xb83a32);
    let size = cx.size();
    let mut m = cx.model();
    let (w, h, d) = (4.5, 3.0, 5.5);
    let white = c(pal::WHITE);
    m.add(bevel_box(v3(w + 0.15, 0.3, d + 0.15), 0.04), Xf::at(0.0, 0.15, 0.0), Look::flat(c(pal::STONE_DARK)));
    m.add(bevel_box(v3(w, h, d), 0.04), Xf::at(0.0, h * 0.5 + 0.3, 0.0), Look::flat(col).jit(0.03));
    let top = h + 0.3;
    let p0 = Vec2::new(-w * 0.5, 0.0);
    let p1 = Vec2::new(-w * 0.36, 1.15);
    let p2 = Vec2::new(0.0, 1.9);
    let gable = vec![p0, Vec2::new(w * 0.5, 0.0), Vec2::new(w * 0.36, 1.15), p2, p1];
    for s in [-1.0f32, 1.0] {
        m.add(extrude(&gable, 0.1), Xf::at(0.0, top, s * (d * 0.5 - 0.05)), Look::flat(col).jit(0.03));
    }
    let roofc = c(0x5b6170);
    for (a, b) in [(p0, p1), (p1, p2)] {
        for sx in [-1.0f32, 1.0] {
            let aa = Vec2::new(a.x * sx, a.y);
            let bb = Vec2::new(b.x * sx, b.y);
            let mid = (aa + bb) * 0.5;
            let dir = bb - aa;
            let n = Vec2::new(-dir.y, dir.x).normalize() * if sx > 0.0 { -1.0 } else { 1.0 };
            let ang = dir.y.atan2(dir.x).to_degrees();
            m.add(bevel_box(v3(dir.length() + 0.25, 0.12, d + 0.6), 0.04), Xf::at(mid.x + n.x * 0.06, top + mid.y + n.y.abs() * 0.06, 0.0).rz(ang), Look::flat(roofc).jit(0.04));
        }
    }
    let fz = d * 0.5 + 0.03;
    let dw = 2.0;
    let dh = 2.3;
    m.add(cube(v3(dw, dh, 0.06)), Xf::at(0.0, 0.3 + dh * 0.5, fz), Look::flat(shade(col, 0.85)));
    let tl = Look::flat(white).rough(0.6);
    m.add(cube(v3(dw + 0.2, 0.14, 0.08)), Xf::at(0.0, 0.3 + dh, fz + 0.02), tl);
    m.add(cube(v3(dw + 0.2, 0.14, 0.08)), Xf::at(0.0, 0.37, fz + 0.02), tl);
    for s in [-1.0f32, 0.0, 1.0] {
        m.add(cube(v3(0.12, dh, 0.08)), Xf::at(s * dw * 0.5, 0.3 + dh * 0.5, fz + 0.02), tl);
    }
    let diag = (dw * 0.5f32).hypot(dh);
    for s in [-1.0f32, 1.0] {
        let ang = (dw * 0.5 / dh).atan().to_degrees();
        m.add(cube(v3(0.1, diag, 0.07)), Xf::at(s * dw * 0.25, 0.3 + dh * 0.5, fz + 0.03).rz(s * ang), tl);
        m.add(cube(v3(0.1, diag, 0.07)), Xf::at(s * dw * 0.25, 0.3 + dh * 0.5, fz + 0.03).rz(-s * ang), tl);
    }
    m.add(cube(v3(0.9, 0.8, 0.06)), Xf::at(0.0, top + 0.75, fz), Look::flat(shade(col, 0.8)));
    m.add(cube(v3(1.05, 0.95, 0.05)), Xf::at(0.0, top + 0.75, fz - 0.01), tl);
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            m.add(cube(v3(0.14, h, 0.14)), Xf::at(sx * (w * 0.5 - 0.04), h * 0.5 + 0.3, sz * (d * 0.5 - 0.04)), tl);
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, (h + 2.2) * 0.5, d * 0.5), center: v3(0.0, (h + 2.2) * 0.5, 0.0) }, 0, size)
}

pub fn market_stall(cx: &mut Ctx) -> Prefab {
    let col = cx.col("color", pal::RED);
    let size = cx.size();
    let mut m = cx.model();
    let r = &mut cx.rng;
    let wood = c(pal::WOOD);
    let (w, d) = (2.6, 1.4);
    m.add(bevel_box(v3(w, 0.9, 0.9), 0.03), Xf::at(0.0, 0.45, 0.25), Look::flat(wood).jit(0.05));
    m.add(bevel_box(v3(w + 0.1, 0.08, 1.0), 0.02), Xf::at(0.0, 0.94, 0.25), Look::flat(shade(wood, 1.1)));
    for i in 0..4 {
        m.add(cube(v3(w * 0.98, 0.03, 0.02)), Xf::at(0.0, 0.2 + i as f32 * 0.2, 0.71), Look::flat(shade(wood, 0.8)).no_occ());
    }
    for sx in [-1.0f32, 1.0] {
        m.add(cube(v3(0.1, 2.5, 0.1)), Xf::at(sx * (w * 0.5 - 0.05), 1.25, -d * 0.5 + 0.2), Look::flat(shade(wood, 0.85)));
        m.add(cube(v3(0.1, 2.2, 0.1)), Xf::at(sx * (w * 0.5 - 0.05), 1.1, d * 0.5 + 0.05), Look::flat(shade(wood, 0.85)));
    }
    let stripes = 8;
    for i in 0..stripes {
        let x = -w * 0.5 - 0.1 + (w + 0.2) * (i as f32 + 0.5) / stripes as f32;
        let cc = if i % 2 == 0 { col } else { c(pal::WHITE) };
        let sw = (w + 0.2) / stripes as f32;
        let aw = thick_surface(move |u, v| v3(x - sw * 0.5 + u * sw, 2.5 - v * 0.55 + (v * 3.14).sin() * 0.04, -d * 0.5 + 0.1 + v * (d + 0.4)), 1, 3, 0.04);
        m.add(aw, Xf::id(), Look::flat(cc).rough(0.85).jit(0.02));
        let flap: Vec<Vec2> = vec![Vec2::new(-sw * 0.5, 0.0), Vec2::new(sw * 0.5, 0.0), Vec2::new(sw * 0.5, -0.18), Vec2::new(0.0, -0.28), Vec2::new(-sw * 0.5, -0.18)];
        m.add(extrude(&flap, 0.03), Xf::at(x, 1.95, d * 0.5 + 0.5), Look::flat(cc).rough(0.85));
    }
    let fruits = [0xe5484d, 0xf28a2e, 0xffd23f, 0x6fbf4a, 0x8e5ac6];
    for k in 0..3 {
        let bx = -0.8 + k as f32 * 0.8;
        m.add(bevel_box(v3(0.6, 0.2, 0.45), 0.02), Xf::at(bx, 1.08, 0.3), Look::flat(c(pal::WOOD_LIGHT)).jit(0.04));
        let fc = c(fruits[r.int(fruits.len())]);
        for j in 0..7 {
            let p = v3(bx + r.sym(0.2), 1.22 + (j / 4) as f32 * 0.06, 0.3 + r.sym(0.14));
            m.add(ico(0.075, 1), Xf::atv(p), Look::flat(vary(fc, r, 6.0, 0.08)).rough(0.5).no_occ());
        }
    }
    m.finish(Rig::None, ColliderHint::Box { half: v3(w * 0.5, 1.3, d * 0.5 + 0.2), center: v3(0.0, 1.3, 0.1) }, 0, size)
}
