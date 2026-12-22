use super::*;

fn strata(base: Vec3) -> [Vec3; 6] {
    [base, mix(base, c(0xe8a060), 0.38), shade(base, 0.86), mix(base, c(0xf2c090), 0.3), shade(base, 0.94), mix(base, c(0x8a3a20), 0.3)]
}

fn ring_band(a: &[Vec3], b: &[Vec3]) -> Geo {
    let n = a.len();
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
}

fn shrub(m: &mut Model, r: &mut Rng, at: Vec3, k: f32, s: u32) {
    let col = vary(c(0x7d8f45), r, 6.0, 0.08);
    m.add(ico(0.22 * k, 0).jag(0.25, 3.0, s), Xf::atv(at + Vec3::Y * 0.12 * k).s(1.0, 0.7, 1.0), Look::flat(col).jit(0.1));
}

struct Butte {
    at: Vec3,
    rad: f32,
    h: f32,
    stretch: f32,
    tiered: bool,
    seed: u32,
}

fn butte(m: &mut Model, r: &mut Rng, b: &Butte, base: Vec3) -> (Vec<Vec3>, Vec<Vec3>) {
    let st = strata(base);
    let n = 24usize;
    let tau = std::f32::consts::TAU;
    let s = b.seed;
    let h = b.h;
    let ph = r.range(0.0, 40.0);
    let foot: Vec<f32> = (0..n)
        .map(|j| {
            let a = j as f32 / n as f32 * tau;
            1.0 + 0.24 * noise3(v3(a.cos() * 1.6 + ph, a.sin() * 1.6, 0.3), s) + 0.06 * (a * 3.0 + ph).sin()
        })
        .collect();
    let ring = |y: f32, k: f32, jit: f32| -> Vec<Vec3> {
        (0..n)
            .map(|j| {
                let a = j as f32 / n as f32 * tau;
                let d = v3(a.cos() * b.stretch, 0.0, a.sin() / b.stretch);
                let groove = noise3(v3(a.cos() * 3.2 + ph, y / h * 0.9, a.sin() * 3.2), s + 1);
                b.at + d * b.rad * k * foot[j] * (1.0 + jit * groove) + Vec3::Y * y
            })
            .collect()
    };
    let talus = [ring(0.0, 1.5, 0.14), ring(h * 0.06, 1.25, 0.12), ring(h * 0.13, 1.05, 0.1)];
    for i in 0..2 {
        let g = ring_band(&talus[i], &talus[i + 1]);
        let col = if i == 0 { mix(base, c(0xecc89a), 0.55) } else { mix(base, c(0xe8b480), 0.35) };
        m.add_geo(&g, Look::flat(col).jit(0.08).rough(0.95));
    }
    let ledge = h * r.range(0.45, 0.58);
    let top_k = r.range(0.5, 0.62);
    let mut rows: Vec<(Vec<Vec3>, Vec3)> = vec![(talus[2].clone(), st[0])];
    let mut y = h * 0.13;
    let mut k = 1.0f32;
    let mut layer = r.int(6);
    let mut done_ledge = false;
    let cap_col = shade(base, 0.66);
    let flat_col = mix(shade(base, 0.85), c(0xd9a070), 0.35);
    while y < h * 0.93 {
        let t = h * r.range(0.06, 0.15);
        let ny = (y + t).min(h * 0.93);
        let col = st[layer % 6];
        layer += 1 + r.int(2);
        if b.tiered && !done_ledge && ny >= ledge {
            rows.push((ring(ledge, k, 0.1), col));
            rows.push((ring(ledge + 0.04, k * 0.9, 0.1), flat_col));
            rows.push((ring(ledge + 0.12, top_k * 1.06, 0.1), flat_col));
            k = top_k;
            y = ledge + 0.12;
            done_ledge = true;
            continue;
        }
        k *= 0.99;
        let bulge = if layer % 3 == 0 { 1.02 } else { 1.0 };
        rows.push((ring(ny, k * bulge, 0.1), col));
        y = ny;
    }
    rows.push((ring(h, k * 0.995, 0.1), cap_col));
    let last = rows.last().unwrap().0.clone();
    let lip: Vec<Vec3> = last.iter().map(|p| b.at + (*p - b.at) * v3(0.95, 1.0, 0.95) + Vec3::Y * 0.1).collect();
    rows.push((lip.clone(), cap_col));
    for i in 0..rows.len() - 1 {
        let g = ring_band(&rows[i].0, &rows[i + 1].0);
        m.add_geo(&g, Look::flat(rows[i + 1].1).jit(0.05).rough(0.95));
    }
    let mut top = Geo::new();
    let cen = lip.iter().fold(Vec3::ZERO, |a, q| a + *q) / n as f32 + Vec3::Y * 0.05;
    for j in 0..n {
        let j1 = (j + 1) % n;
        let a = top.v(cen, Vec3::Y);
        let bb = top.v(lip[j1], Vec3::Y);
        let cc = top.v(lip[j], Vec3::Y);
        let f = top.new_face();
        top.tri(a, bb, cc, f);
    }
    top.fix_winding();
    m.add_geo(&top, Look::flat(mix(cap_col, c(0xc9824e), 0.3)).jit(0.06).rough(0.95));
    (lip, talus[0].clone())
}

pub fn mesa(cx: &mut Ctx) -> Prefab {
    let base = cx.col("color", 0xc4562e);
    let size = cx.size();
    let s = cx.seed as u32;
    let rh = cx.rng.range(5.0, 8.0);
    let h = cx.f("height", rh).max(1.0);
    let rr = cx.rng.range(3.0, 4.5);
    let rad = cx.f("radius", rr).max(0.5);
    let mut m = cx.model();
    let r = &mut cx.rng;
    let st = strata(base);
    let tiered = r.chance(0.4);
    let stretch = r.range(0.7, 1.35);
    let (lip, foot) = butte(&mut m, r, &Butte { at: Vec3::ZERO, rad, h, stretch, tiered, seed: s }, base);
    if !tiered && r.chance(0.6) {
        let a = r.range(0.0, std::f32::consts::TAU);
        let at = v3(a.cos() * stretch, 0.0, a.sin() / stretch) * rad * r.range(1.75, 2.1);
        let sb = Butte { at, rad: rad * r.range(0.2, 0.3), h: h * r.range(0.6, 0.9), stretch: 1.0, tiered: false, seed: s + 7 };
        butte(&mut m, r, &sb, base);
    }
    let n = lip.len();
    let top_y = lip.iter().map(|p| p.y).fold(0.0, f32::max);
    for q in 0..2 + r.int(3) {
        let j = r.int(n);
        let p = lip[j] * v3(r.range(0.2, 0.75), 1.0, r.range(0.2, 0.75));
        shrub(&mut m, r, v3(p.x, top_y - 0.03, p.z), 0.8 + rad * 0.06, s + 20 + q as u32);
    }
    for q in 0..6 + r.int(5) {
        let j = r.int(n);
        let p = foot[j] * r.range(0.72, 0.95);
        let rr = rad * r.range(0.05, 0.12);
        m.add(ico(rr, 0).jag(0.2, 2.0, s + 40 + q as u32), Xf::atv(v3(p.x, rr * 0.3, p.z)).ry(r.range(0.0, 90.0)), Look::flat(vary(st[q % 6], r, 3.0, 0.05)).jit(0.06));
    }
    for q in 0..2 + r.int(3) {
        let j = r.int(n);
        let p = foot[j] * r.range(1.02, 1.2);
        shrub(&mut m, r, v3(p.x, 0.0, p.z), 0.9, s + 60 + q as u32);
    }
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}

pub fn arch_rock(cx: &mut Ctx) -> Prefab {
    let base = cx.col("color", 0xc4562e);
    let size = cx.size();
    let s = cx.seed as u32;
    let rs = cx.rng.range(5.0, 7.5);
    let span = cx.f("span", rs).max(1.0);
    let rk = cx.rng.range(0.7, 0.95);
    let rise = cx.f("height", span * rk).max(1.0);
    let mut m = cx.model();
    let r = &mut cx.rng;
    let st = strata(base);
    let thick = span * r.range(0.09, 0.12);
    let lean = r.sym(0.25);
    let np = 15;
    let path: Vec<Vec3> = (0..np)
        .map(|i| {
            let t = i as f32 / (np - 1) as f32;
            let a = std::f32::consts::PI * (1.0 - t);
            let x = a.cos() * span * 0.5;
            let y = a.sin().powf(0.8) * rise;
            v3(x, y.max(0.0), lean * (a.sin()) * thick)
        })
        .collect();
    let radii: Vec<f32> = (0..np)
        .map(|i| {
            let t = i as f32 / (np - 1) as f32;
            let e = (t - 0.5).abs() * 2.0;
            thick * (0.72 + 0.6 * e * e * e)
        })
        .collect();
    let ph = r.range(0.0, 30.0);
    let g = tube(&path, &radii, 7).map(move |p| {
        let f = p * 0.8 + Vec3::splat(ph);
        let d = v3(noise3(f, s), noise3(f + Vec3::splat(5.0), s + 1), noise3(f + Vec3::splat(9.0), s + 2)) * thick * 0.3 + v3(0.0, 0.0, noise3(p * 2.6, s + 3) * thick * 0.12);
        let q = p + d;
        v3(q.x, q.y.max(0.0), q.z * 1.3)
    });
    let bands = 6 + r.int(3);
    let bh = rise * 1.2 / bands as f32;
    let off = r.range(0.0, 1.0);
    let groups = g.bucket(6, move |cen, _| (((cen.y / bh) + off + 0.18 * (cen.x * 0.7).sin()).floor().rem_euclid(6.0)) as usize);
    for (i, gg) in groups.iter().enumerate() {
        m.add_geo(gg, Look::flat(st[i]).jit(0.07).rough(0.95));
    }
    for side in [1.0f32, -1.0] {
        let x = side * span * 0.5;
        let fr = thick * 1.35;
        let foot = frustum(fr * 1.2, fr * 0.85, rise * 0.22, 8).jag(0.12, 1.4, s + if side > 0.0 { 5 } else { 6 });
        m.add(foot, Xf::at(x, 0.0, 0.0).s(1.0, 1.0, 1.25), Look::flat(st[2]).jit(0.07).rough(0.95));
        for k in 0..3 {
            let rr = thick * r.range(0.25, 0.45);
            let p = v3(x + r.sym(fr * 1.4), rr * 0.4, r.sym(fr * 1.6));
            m.add(ico(rr, 0).jag(0.2, 2.0, s + 30 + k + if side > 0.0 { 0 } else { 10 }), Xf::atv(p).ry(r.range(0.0, 90.0)), Look::flat(vary(st[(k as usize + 1) % 6], r, 3.0, 0.05)).jit(0.06));
        }
        let zz = r.sym(fr);
        shrub(&mut m, r, v3(x + side * fr * 1.6, 0.0, zz), 1.0, s + 50 + if side > 0.0 { 0 } else { 1 });
    }
    m.finish(Rig::None, ColliderHint::TriMesh, 0, size)
}
