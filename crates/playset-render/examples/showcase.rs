use glam::{Mat4, Quat, Vec3};
use playset_render::{wgpu, RenderOptions, Renderer, Tonemap};
use playset_scene::{flags, parse_color, presets, Camera, Frame, Instance, MeshData, PointLight, Vertex};
use std::collections::HashMap;

struct Rng(u64);

impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffffff) as f32 / 16777215.0
}

fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(xi, yi, seed);
    let b = hash2(xi + 1, yi, seed);
    let c = hash2(xi, yi + 1, seed);
    let d = hash2(xi + 1, yi + 1, seed);
    (a + (b - a) * u) + ((c + (d - c) * u) - (a + (b - a) * u)) * v
}

fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    let mut s = 0.0;
    let mut a = 0.5;
    let mut f = 1.0;
    for i in 0..4 {
        s += a * vnoise(x * f, y * f, seed + i);
        a *= 0.5;
        f *= 2.03;
    }
    s
}

fn col(name: &str) -> [f32; 4] {
    let c = parse_color(name).unwrap_or([1.0, 0.0, 1.0]);
    [c[0], c[1], c[2], 1.0]
}

fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, 1.0]
}

#[derive(Default)]
struct Mb {
    m: MeshData,
}

impl Mb {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4], mat: [f32; 4]) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        let base = self.m.vertices.len() as u32;
        for p in [a, b, c] {
            self.m.vertices.push(Vertex { pos: p.to_array(), normal: n, color, mat });
        }
        self.m.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 4], mat: [f32; 4]) {
        self.tri(a, b, c, color, mat);
        self.tri(a, c, d, color, mat);
    }
    fn boxm(&mut self, center: Vec3, half: Vec3, color: [f32; 4], mat: [f32; 4]) {
        let c = center;
        let h = half;
        let p = |x: f32, y: f32, z: f32| c + Vec3::new(x * h.x, y * h.y, z * h.z);
        self.quad(p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(1., -1., 1.), color, mat);
        self.quad(p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.), p(-1., -1., -1.), color, mat);
        self.quad(p(-1., 1., -1.), p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), color, mat);
        self.quad(p(-1., -1., 1.), p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), color, mat);
        self.quad(p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.), color, mat);
        self.quad(p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.), color, mat);
    }
    fn cyl(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, seg: usize, color: [f32; 4], mat: [f32; 4], cap: bool) {
        for i in 0..seg {
            let a0 = i as f32 / seg as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / seg as f32 * std::f32::consts::TAU;
            let d0 = Vec3::new(a0.cos(), 0.0, -a0.sin());
            let d1 = Vec3::new(a1.cos(), 0.0, -a1.sin());
            let b0 = base + d0 * r0;
            let b1 = base + d1 * r0;
            let t0 = base + Vec3::Y * h + d0 * r1;
            let t1 = base + Vec3::Y * h + d1 * r1;
            if r1 > 1e-4 {
                self.quad(b0, b1, t1, t0, color, mat);
                if cap {
                    self.tri(base + Vec3::Y * h, t0, t1, color, mat);
                }
            } else {
                self.tri(b0, b1, base + Vec3::Y * h, color, mat);
            }
            if cap {
                self.tri(base, b1, b0, color, mat);
            }
        }
    }
    fn blob(&mut self, center: Vec3, radius: Vec3, sub: u32, jitter: f32, seed: u64, color: [f32; 4], color2: [f32; 4], mat: [f32; 4]) {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let mut v: Vec<Vec3> = vec![
            Vec3::new(-1., t, 0.), Vec3::new(1., t, 0.), Vec3::new(-1., -t, 0.), Vec3::new(1., -t, 0.),
            Vec3::new(0., -1., t), Vec3::new(0., 1., t), Vec3::new(0., -1., -t), Vec3::new(0., 1., -t),
            Vec3::new(t, 0., -1.), Vec3::new(t, 0., 1.), Vec3::new(-t, 0., -1.), Vec3::new(-t, 0., 1.),
        ]
        .into_iter()
        .map(|p| p.normalize())
        .collect();
        let mut f: Vec<[usize; 3]> = vec![
            [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
            [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
        ];
        for _ in 0..sub {
            let mut cache: HashMap<(usize, usize), usize> = HashMap::new();
            let mut nf = Vec::new();
            for tri in f.iter() {
                let mut mid = |a: usize, b: usize, v: &mut Vec<Vec3>| -> usize {
                    let k = (a.min(b), a.max(b));
                    if let Some(&i) = cache.get(&k) {
                        return i;
                    }
                    v.push(((v[a] + v[b]) * 0.5).normalize());
                    cache.insert(k, v.len() - 1);
                    v.len() - 1
                };
                let a = mid(tri[0], tri[1], &mut v);
                let b = mid(tri[1], tri[2], &mut v);
                let c = mid(tri[2], tri[0], &mut v);
                nf.extend_from_slice(&[[tri[0], a, c], [tri[1], b, a], [tri[2], c, b], [a, b, c]]);
            }
            f = nf;
        }
        let mut rng = Rng(seed | 1);
        let pts: Vec<Vec3> = v.iter().map(|p| *p * (1.0 + rng.range(-jitter, jitter))).collect();
        for tri in f {
            let a = center + pts[tri[0]] * radius;
            let b = center + pts[tri[1]] * radius;
            let c = center + pts[tri[2]] * radius;
            let up = ((pts[tri[0]] + pts[tri[1]] + pts[tri[2]]) / 3.0).y * 0.5 + 0.5;
            let ao = 0.55 + 0.45 * up;
            let cc = mix4(color2, color, up.powf(0.8));
            self.tri(a, b, c, cc, [mat[0], mat[1], mat[2], ao]);
        }
    }
}

const MAT: [f32; 4] = [0.8, 0.0, 0.0, 1.0];

fn lit_windows(mut m: MeshData) -> MeshData {
    let warm = [1.0, 0.62, 0.3];
    for v in &mut m.vertices {
        if v.mat[2] > 0.01 && v.mat[2] < 0.2 && v.color[2] > v.color[0] {
            v.color = [warm[0], warm[1], warm[2], v.color[3]];
            v.mat[2] = 1.6;
        }
    }
    m
}

fn pf(name: &str, params: serde_json::Value) -> MeshData {
    let mut p = playset_mesh::Params::new();
    if let serde_json::Value::Object(m) = params {
        for (k, v) in m {
            p.insert(k, v);
        }
    }
    playset_mesh::prefab(name, &p).unwrap_or_else(|| panic!("prefab {name}")).merged()
}

fn inst(mesh: u32, pos: Vec3, rot_y: f32, scale: f32, fl: u32) -> Instance {
    Instance {
        mesh,
        model: Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::from_rotation_y(rot_y), pos).to_cols_array_2d(),
        tint: [1.0; 4],
        emissive: 0.0,
        flags: fl,
    }
}

struct Scene {
    meshes: Vec<(u32, MeshData)>,
    frame: Frame,
}

fn island_height(x: f32, z: f32) -> f32 {
    let r = (x * x + z * z).sqrt();
    let base = 1.0 - (r / 15.5).powf(2.2);
    let n = fbm(x * 0.09 + 3.0, z * 0.09 - 1.0, 7) - 0.5;
    let hill = (-((x - 3.0).powi(2) + (z + 2.0).powi(2)) / 40.0).exp() * 2.6;
    let drop = ((r - 14.0) / 12.0).clamp(0.0, 1.0);
    (base * 2.2 + n * 2.0 + hill - drop * drop * 7.0).max(-9.0) - 0.4
}

fn terrain(size: f32, n: usize, hf: &dyn Fn(f32, f32) -> f32, colf: &dyn Fn(f32, Vec3, f32, f32) -> [f32; 4]) -> MeshData {
    let mut mb = Mb::default();
    let step = size / n as f32;
    let mut jit = Rng(99);
    let mut pts = vec![Vec3::ZERO; (n + 1) * (n + 1)];
    for j in 0..=n {
        for i in 0..=n {
            let mut x = -size * 0.5 + i as f32 * step;
            let mut z = -size * 0.5 + j as f32 * step;
            if i > 0 && i < n && j > 0 && j < n {
                x += jit.range(-0.3, 0.3) * step;
                z += jit.range(-0.3, 0.3) * step;
            }
            pts[j * (n + 1) + i] = Vec3::new(x, hf(x, z), z);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = pts[j * (n + 1) + i];
            let b = pts[j * (n + 1) + i + 1];
            let c = pts[(j + 1) * (n + 1) + i];
            let d = pts[(j + 1) * (n + 1) + i + 1];
            for (p, q, r) in [(a, c, b), (b, c, d)] {
                let nrm = (q - p).cross(r - p).normalize_or(Vec3::Y);
                let cen = (p + q + r) / 3.0;
                let cc = colf(cen.y, nrm, cen.x, cen.z);
                mb.tri(p, q, r, cc, [0.9, 0.0, 0.0, 1.0]);
            }
        }
    }
    mb.m
}

fn tree_round(seed: u64, leaf: &str, leaf2: &str) -> MeshData {
    let mut mb = Mb::default();
    mb.cyl(Vec3::ZERO, 0.22, 0.14, 1.5, 6, col("wood"), MAT, false);
    mb.blob(Vec3::new(0.0, 2.1, 0.0), Vec3::new(1.15, 1.05, 1.15), 1, 0.12, seed, col(leaf), col(leaf2), [0.85, 0.0, 0.0, 1.0]);
    mb.blob(Vec3::new(0.45, 2.75, 0.2), Vec3::new(0.7, 0.65, 0.7), 1, 0.12, seed + 3, col(leaf), col(leaf2), [0.85, 0.0, 0.0, 1.0]);
    mb.m
}

fn tree_pine(seed: u64) -> MeshData {
    let mut mb = Mb::default();
    let mut rng = Rng(seed | 1);
    mb.cyl(Vec3::ZERO, 0.2, 0.12, 0.9, 6, col("brown"), MAT, false);
    let dark = col("forest");
    let light = mix4(col("forest"), col("grass"), 0.45);
    for k in 0..3 {
        let y = 0.7 + k as f32 * 0.85;
        let r = 1.25 - k as f32 * 0.32 + rng.range(-0.05, 0.05);
        mb.cyl(Vec3::new(0.0, y, 0.0), r, 0.0, 1.35, 7, mix4(dark, light, 0.2 + k as f32 * 0.25), [0.85, 0.0, 0.0, 0.75 + k as f32 * 0.1], true);
    }
    mb.m
}

fn rock(seed: u64, tone: &str) -> MeshData {
    let mut mb = Mb::default();
    let c = col(tone);
    mb.blob(Vec3::new(0.0, 0.35, 0.0), Vec3::new(1.0, 0.7, 0.85), 0, 0.22, seed, mix4(c, [1.0; 4], 0.12), mix4(c, [0.0, 0.0, 0.0, 1.0], 0.25), [0.75, 0.0, 0.0, 1.0]);
    mb.m
}

fn hut() -> MeshData {
    let mut mb = Mb::default();
    let wall = col("cream");
    let roof = col("crimson");
    mb.boxm(Vec3::new(0.0, 0.9, 0.0), Vec3::new(1.2, 0.9, 1.0), wall, MAT);
    let h = 1.8;
    let a = Vec3::new(-1.45, h, -1.25);
    let b = Vec3::new(1.45, h, -1.25);
    let c = Vec3::new(1.45, h, 1.25);
    let d = Vec3::new(-1.45, h, 1.25);
    let ta = Vec3::new(-1.45, h + 1.1, 0.0);
    let tb = Vec3::new(1.45, h + 1.1, 0.0);
    mb.quad(d, c, tb, ta, roof, [0.7, 0.0, 0.0, 1.0]);
    mb.quad(b, a, ta, tb, roof, [0.7, 0.0, 0.0, 1.0]);
    mb.tri(a, d, ta, wall, MAT);
    mb.tri(c, b, tb, wall, MAT);
    mb.boxm(Vec3::new(0.0, 0.55, 1.01), Vec3::new(0.28, 0.55, 0.02), col("wood"), MAT);
    mb.boxm(Vec3::new(0.75, 1.1, 1.01), Vec3::new(0.22, 0.22, 0.02), col("amber"), [0.3, 0.0, 0.6, 1.0]);
    mb.m
}

fn dock() -> MeshData {
    let mut mb = Mb::default();
    let w = col("wood");
    for i in 0..7 {
        let z = i as f32 * 0.5;
        mb.boxm(Vec3::new(0.0, 0.32, z), Vec3::new(0.8, 0.05, 0.22), mix4(w, [0.0, 0.0, 0.0, 1.0], (i % 2) as f32 * 0.12), MAT);
    }
    for (x, z) in [(-0.7, 0.0), (0.7, 0.0), (-0.7, 3.0), (0.7, 3.0)] {
        mb.cyl(Vec3::new(x, -1.0, z), 0.1, 0.1, 1.55, 6, mix4(w, [0.0, 0.0, 0.0, 1.0], 0.3), MAT, true);
    }
    mb.m
}

fn boat() -> MeshData {
    let mut mb = Mb::default();
    let hull = col("white");
    let stripe = col("blue");
    let pts = |y: f32, s: f32| [Vec3::new(-0.6 * s, y, -1.2 * s), Vec3::new(0.6 * s, y, -1.2 * s), Vec3::new(0.7 * s, y, 0.6 * s), Vec3::new(0.0, y, 1.5 * s), Vec3::new(-0.7 * s, y, 0.6 * s)];
    let top = pts(0.45, 1.0);
    let mid = pts(0.25, 0.92);
    let bot = pts(-0.05, 0.7);
    for i in 0..5 {
        let j = (i + 1) % 5;
        mb.quad(mid[i], mid[j], top[j], top[i], hull, [0.4, 0.0, 0.0, 1.0]);
        mb.quad(bot[i], bot[j], mid[j], mid[i], stripe, [0.4, 0.0, 0.0, 1.0]);
    }
    for i in 1..4 {
        mb.tri(top[0], top[i + 1], top[i], col("wood"), MAT);
    }
    mb.cyl(Vec3::new(0.0, 0.4, 0.1), 0.05, 0.04, 2.0, 5, col("wood"), MAT, true);
    mb.tri(Vec3::new(0.0, 0.7, 0.2), Vec3::new(0.0, 2.3, 0.15), Vec3::new(0.0, 0.75, 1.2), col("cream"), MAT);
    mb.tri(Vec3::new(0.0, 0.7, 0.2), Vec3::new(0.0, 0.75, 1.2), Vec3::new(0.0, 2.3, 0.15), col("cream"), MAT);
    mb.m
}

fn island_scene() -> Scene {
    let mut meshes = Vec::new();
    let sand = col("sand");
    let grass = col("grass");
    let grass2 = mix4(col("lime"), col("grass"), 0.5);
    let rockc = col("stone");
    let colf = move |h: f32, n: Vec3, x: f32, z: f32| -> [f32; 4] {
        let var = fbm(x * 0.3, z * 0.3, 3);
        if n.y < 0.72 {
            return mix4(rockc, [0.4, 0.35, 0.3, 1.0], 0.3 * var);
        }
        if h < 0.35 {
            return mix4(sand, [1.0, 1.0, 1.0, 1.0], 0.08 * var);
        }
        if h < 0.6 {
            return mix4(sand, grass, (h - 0.35) / 0.25);
        }
        mix4(grass, grass2, var)
    };
    meshes.push((1, terrain(64.0, 80, &island_height, &colf)));
    meshes.push((2, pf("tree", serde_json::json!({"seed": 5}))));
    meshes.push((3, pf("tree", serde_json::json!({"seed": 9, "variant": 1}))));
    meshes.push((4, pf("pine", serde_json::json!({"seed": 4}))));
    meshes.push((5, pf("rock", serde_json::json!({"seed": 11}))));
    meshes.push((6, pf("boulder", serde_json::json!({"seed": 17}))));
    meshes.push((7, pf("hut", serde_json::json!({"seed": 2}))));
    meshes.push((8, dock()));
    meshes.push((9, pf("boat", serde_json::json!({"color": "white"}))));
    meshes.push((10, pf("bush", serde_json::json!({"seed": 3}))));
    meshes.push((11, pf("flowers", serde_json::json!({"seed": 8}))));
    meshes.push((12, pf("palm", serde_json::json!({"seed": 1}))));
    let mut fr = Frame::default();
    fr.env = presets::environment("sunset").unwrap();
    fr.env.water_level = Some(0.0);
    fr.instances.push(inst(1, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    let mut rng = Rng(42);
    let mut placed: Vec<Vec3> = Vec::new();
    for _ in 0..400 {
        if placed.len() >= 26 {
            break;
        }
        let x = rng.range(-13.0, 13.0);
        let z = rng.range(-13.0, 13.0);
        let h = island_height(x, z);
        if !(0.8..3.6).contains(&h) || placed.iter().any(|p| (p.x - x).powi(2) + (p.z - z).powi(2) < 4.5) {
            continue;
        }
        if (x - 1.0).powi(2) + (z - 4.5).powi(2) < 12.0 {
            continue;
        }
        let kind = 2 + (rng.f() * 3.0) as u32;
        let s = rng.range(0.75, 1.25);
        fr.instances.push(inst(kind, Vec3::new(x, h - 0.1, z), rng.range(0.0, 6.28), s, flags::DEFAULT | flags::WIND));
        placed.push(Vec3::new(x, h, z));
    }
    for _ in 0..30 {
        let x = rng.range(-12.0, 12.0);
        let z = rng.range(-12.0, 12.0);
        let h = island_height(x, z);
        if !(0.7..3.0).contains(&h) || (x - 1.0).powi(2) + (z - 4.5).powi(2) < 9.0 {
            continue;
        }
        let k = if rng.f() < 0.55 { 10 } else { 11 };
        fr.instances.push(inst(k, Vec3::new(x, h - 0.05, z), rng.range(0.0, 6.28), rng.range(0.8, 1.2), flags::DEFAULT | flags::WIND));
    }
    for (x, z) in [(-11.0, 6.0), (9.5, 8.0), (-6.0, 10.5)] {
        let h = island_height(x, z);
        if h > 0.2 {
            fr.instances.push(inst(12, Vec3::new(x, h - 0.1, z), rng.range(0.0, 6.28), 1.0, flags::DEFAULT | flags::WIND));
        }
    }
    for _ in 0..14 {
        let a = rng.range(0.0, 6.28);
        let r = rng.range(9.0, 14.5);
        let x = a.cos() * r;
        let z = a.sin() * r;
        let h = island_height(x, z);
        let kind = 5 + (rng.f() * 2.0) as u32;
        fr.instances.push(inst(kind, Vec3::new(x, h - 0.25, z), rng.range(0.0, 6.28), rng.range(0.5, 1.4), flags::DEFAULT));
    }
    let hx = 1.0;
    let hz = 4.5;
    fr.instances.push(inst(7, Vec3::new(hx, island_height(hx, hz) - 0.05, hz), 0.35, 1.0, flags::DEFAULT));
    fr.instances.push(inst(8, Vec3::new(6.5, 0.0, 11.0), 0.6, 1.0, flags::DEFAULT));
    fr.instances.push(inst(9, Vec3::new(10.2, 0.02, 14.5), 1.9, 1.0, flags::DEFAULT));
    fr.env.sun_dir = Vec3::new(-0.26, -0.27, 0.927).normalize().to_array();
    fr.camera = Camera { eye: [27.0, 9.5, 33.0], target: [0.0, 2.2, 0.0], up: [0.0, 1.0, 0.0], fov_y: 38f32.to_radians(), near: 0.3, far: 800.0, ortho_height: 0.0 };
    fr.time = 3.0;
    Scene { meshes, frame: fr }
}

fn kart_mesh(body: &str) -> MeshData {
    let mut mb = Mb::default();
    let b = col(body);
    let dark = col("charcoal");
    mb.boxm(Vec3::new(0.0, 0.35, 0.0), Vec3::new(0.62, 0.14, 1.05), b, [0.35, 0.1, 0.0, 1.0]);
    mb.boxm(Vec3::new(0.0, 0.52, 0.75), Vec3::new(0.45, 0.06, 0.3), b, [0.35, 0.1, 0.0, 1.0]);
    mb.boxm(Vec3::new(0.0, 0.62, -0.35), Vec3::new(0.32, 0.25, 0.08), dark, MAT);
    mb.boxm(Vec3::new(0.0, 0.45, -0.95), Vec3::new(0.7, 0.05, 0.14), b, [0.35, 0.1, 0.0, 1.0]);
    mb.boxm(Vec3::new(0.0, 0.62, 0.2), Vec3::new(0.18, 0.2, 0.18), col("white"), MAT);
    mb.blob(Vec3::new(0.0, 1.0, 0.2), Vec3::splat(0.26), 1, 0.0, 3, col("gold"), col("amber"), [0.3, 0.0, 0.0, 1.0]);
    for (x, z) in [(-0.62, 0.65), (0.62, 0.65), (-0.66, -0.7), (0.66, -0.7)] {
        let r = if z < 0.0 { 0.3 } else { 0.25 };
        let mut w = Mb::default();
        w.cyl(Vec3::new(0.0, -0.14, 0.0), r, r, 0.28, 10, dark, [0.9, 0.0, 0.0, 1.0], true);
        let rot = Mat4::from_translation(Vec3::new(x, r, z)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        for v in w.m.vertices.iter_mut() {
            v.pos = rot.transform_point3(Vec3::from(v.pos)).to_array();
            v.normal = rot.transform_vector3(Vec3::from(v.normal)).to_array();
        }
        let base = mb.m.vertices.len() as u32;
        mb.m.vertices.extend(w.m.vertices);
        mb.m.indices.extend(w.m.indices.iter().map(|i| i + base));
    }
    mb.m
}

fn track_scene() -> Scene {
    let mut meshes = Vec::new();
    let a = 46.0;
    let b = 24.0;
    let pt = |t: f32| Vec3::new(a * t.cos(), 0.0, b * t.sin() + 6.0 * (2.0 * t).sin());
    let mut mb = Mb::default();
    let n = 160;
    let asphalt = col("charcoal");
    let half = 5.0;
    for i in 0..n {
        let t0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let t1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let p0 = pt(t0);
        let p1 = pt(t1);
        let d0 = (pt(t0 + 0.01) - p0).normalize();
        let d1 = (pt(t1 + 0.01) - p1).normalize();
        let s0 = d0.cross(Vec3::Y).normalize();
        let s1 = d1.cross(Vec3::Y).normalize();
        let y = 0.03;
        let tone = mix4(asphalt, [0.4, 0.42, 0.45, 1.0], 0.15 + 0.05 * hash2(i as i32, 0, 1));
        mb.quad(p0 - s0 * half + Vec3::Y * y, p1 - s1 * half + Vec3::Y * y, p1 + s1 * half + Vec3::Y * y, p0 + s0 * half + Vec3::Y * y, tone, [0.75, 0.0, 0.0, 1.0]);
        let curb = if i % 2 == 0 { col("red") } else { col("white") };
        for side in [-1.0f32, 1.0] {
            let i0 = p0 + s0 * side * half;
            let i1 = p1 + s1 * side * half;
            let o0 = p0 + s0 * side * (half + 0.9);
            let o1 = p1 + s1 * side * (half + 0.9);
            let lift = Vec3::Y * 0.12;
            if side > 0.0 {
                mb.quad(i0 + lift, i1 + lift, o1 + lift, o0 + lift, curb, [0.6, 0.0, 0.0, 1.0]);
            } else {
                mb.quad(o0 + lift, o1 + lift, i1 + lift, i0 + lift, curb, [0.6, 0.0, 0.0, 1.0]);
            }
        }
        if i < 2 {
            for k in 0..8 {
                let f0 = -half + k as f32 * (2.0 * half / 8.0);
                let f1 = f0 + 2.0 * half / 8.0;
                let c = if (k + i) % 2 == 0 { col("white") } else { col("black") };
                let l = Vec3::Y * 0.05;
                mb.quad(p0 + s0 * f0 + l, p1 + s1 * f0 + l, p1 + s1 * f1 + l, p0 + s0 * f1 + l, c, [0.6, 0.0, 0.0, 1.0]);
            }
        }
    }
    meshes.push((1, mb.m));
    let mut g = Mb::default();
    let gc = col("grass");
    g.quad(Vec3::new(-300.0, 0.0, -300.0), Vec3::new(-300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, -300.0), gc, [0.95, 0.0, 0.0, 1.0]);
    meshes.push((2, g.m));
    meshes.push((3, pf("kart", serde_json::json!({"color": "crimson"}))));
    meshes.push((4, pf("kart", serde_json::json!({"color": "blue", "seed": 2}))));
    meshes.push((5, pf("tree", serde_json::json!({"seed": 21}))));
    meshes.push((6, pf("pine", serde_json::json!({"seed": 8}))));
    meshes.push((7, pf("tyres", serde_json::json!({}))));
    meshes.push((8, pf("traffic_cone", serde_json::json!({}))));
    meshes.push((10, pf("bush", serde_json::json!({"seed": 5}))));
    let mut arch = Mb::default();
    arch.boxm(Vec3::new(-6.6, 2.5, 0.0), Vec3::new(0.35, 2.5, 0.35), col("white"), MAT);
    arch.boxm(Vec3::new(6.6, 2.5, 0.0), Vec3::new(0.35, 2.5, 0.35), col("white"), MAT);
    arch.boxm(Vec3::new(0.0, 5.2, 0.0), Vec3::new(7.0, 0.6, 0.3), col("red"), MAT);
    meshes.push((9, arch.m));

    let mut fr = Frame::default();
    fr.env = presets::environment("day").unwrap();
    fr.env.ground = [gc[0], gc[1], gc[2]];
    fr.instances.push(inst(2, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    fr.instances.push(inst(1, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    let tk = 0.62f32;
    let kp = pt(tk);
    let kd = (pt(tk + 0.01) - kp).normalize();
    let yaw = kd.x.atan2(kd.z);
    let s = kd.cross(Vec3::Y).normalize();
    fr.instances.push(inst(3, kp + s * 1.6, yaw, 1.0, flags::DEFAULT));
    let kp2 = pt(tk + 0.06);
    let kd2 = (pt(tk + 0.07) - kp2).normalize();
    fr.instances.push(inst(4, kp2 - s * 1.8, kd2.x.atan2(kd2.z), 1.0, flags::DEFAULT));
    let p0 = pt(0.0);
    fr.instances.push(inst(9, p0, std::f32::consts::FRAC_PI_2, 1.0, flags::DEFAULT));
    let mut rng = Rng(7);
    for _ in 0..160 {
        let t = rng.range(0.0, 6.28);
        let off = rng.range(8.5, 26.0) * if rng.f() < 0.5 { -1.0 } else { 1.0 };
        let p = pt(t);
        let d = (pt(t + 0.01) - p).normalize();
        let sd = d.cross(Vec3::Y).normalize();
        let pos = p + sd * off;
        let roll = rng.f();
        let k = if roll < 0.4 { 5 } else if roll < 0.75 { 6 } else { 10 };
        fr.instances.push(inst(k, pos, rng.range(0.0, 6.28), rng.range(0.8, 1.5), flags::DEFAULT | flags::WIND));
    }
    for i in 0..10 {
        let t = 0.9 + i as f32 * 0.04;
        let p = pt(t);
        let d = (pt(t + 0.01) - p).normalize();
        let sd = d.cross(Vec3::Y).normalize();
        fr.instances.push(inst(7, p + sd * 7.2, 0.0, 1.0, flags::DEFAULT));
    }
    for i in 0..6 {
        let t = 0.42 + i as f32 * 0.02;
        let p = pt(t);
        let d = (pt(t + 0.01) - p).normalize();
        let sd = d.cross(Vec3::Y).normalize();
        fr.instances.push(inst(8, p - sd * 6.3, 0.0, 1.0, flags::DEFAULT));
    }
    let eye = kp - kd * 7.5 + Vec3::Y * 3.2 + s * 1.0;
    fr.camera = Camera { eye: eye.to_array(), target: (kp + kd * 6.0 + Vec3::Y * 0.8).to_array(), up: [0.0, 1.0, 0.0], fov_y: 55f32.to_radians(), near: 0.2, far: 600.0, ortho_height: 0.0 };
    fr.time = 1.0;
    Scene { meshes, frame: fr }
}

fn house(wall: &str, roof: &str, seed: u64) -> MeshData {
    let mut mb = Mb::default();
    let mut rng = Rng(seed | 1);
    let w = rng.range(1.6, 2.2);
    let d = rng.range(1.5, 1.9);
    let h = rng.range(1.8, 2.8);
    mb.boxm(Vec3::new(0.0, h * 0.5, 0.0), Vec3::new(w, h * 0.5, d), col(wall), MAT);
    let a = Vec3::new(-w - 0.25, h, -d - 0.25);
    let b = Vec3::new(w + 0.25, h, -d - 0.25);
    let c = Vec3::new(w + 0.25, h, d + 0.25);
    let dd = Vec3::new(-w - 0.25, h, d + 0.25);
    let ta = Vec3::new(-w - 0.25, h + 1.4, 0.0);
    let tb = Vec3::new(w + 0.25, h + 1.4, 0.0);
    mb.quad(dd, c, tb, ta, col(roof), [0.7, 0.0, 0.0, 1.0]);
    mb.quad(b, a, ta, tb, col(roof), [0.7, 0.0, 0.0, 1.0]);
    mb.tri(a, dd, ta, col(wall), MAT);
    mb.tri(c, b, tb, col(wall), MAT);
    let lit = [1.0, 0.62, 0.25, 1.0];
    for k in 0..3 {
        let x = -w * 0.6 + k as f32 * w * 0.6;
        let on = rng.f() < 0.8;
        let m = if on { [0.3, 0.0, 1.0, 1.0] } else { [0.3, 0.0, 0.0, 1.0] };
        let c = if on { lit } else { col("navy") };
        mb.boxm(Vec3::new(x, h * 0.62, d + 0.01), Vec3::new(0.26, 0.3, 0.02), c, m);
    }
    mb.boxm(Vec3::new(w * 0.55, 0.6, -d - 0.01), Vec3::new(0.3, 0.6, 0.02), col("wood"), MAT);
    mb.m
}

fn night_scene() -> Scene {
    let mut meshes = Vec::new();
    let mut g = Mb::default();
    let gc = mix4(mix4(col("grass"), col("forest"), 0.6), col("slate"), 0.35);
    g.quad(Vec3::new(-300.0, 0.0, -300.0), Vec3::new(-300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, -300.0), gc, [0.95, 0.0, 0.0, 1.0]);
    meshes.push((1, g.m));
    let mut road = Mb::default();
    road.quad(Vec3::new(-3.0, 0.02, -60.0), Vec3::new(-3.0, 0.02, 60.0), Vec3::new(3.0, 0.02, 60.0), Vec3::new(3.0, 0.02, -60.0), col("slate"), [0.6, 0.0, 0.0, 1.0]);
    for k in 0..24 {
        let z = -60.0 + k as f32 * 5.0;
        road.quad(Vec3::new(-0.12, 0.03, z), Vec3::new(-0.12, 0.03, z + 2.2), Vec3::new(0.12, 0.03, z + 2.2), Vec3::new(0.12, 0.03, z), col("cream"), [0.6, 0.0, 0.0, 1.0]);
    }
    meshes.push((2, road.m));
    let palette = ["crimson", "navy", "teal", "charcoal", "brown", "slate"];
    for (i, r) in palette.iter().enumerate() {
        let name = if i % 3 == 2 { "house_tall" } else { "house" };
        meshes.push((10 + i as u32, lit_windows(pf(name, serde_json::json!({"seed": 31 + i * 7, "color": r})))));
    }
    meshes.push((20, pf("lamp", serde_json::json!({}))));
    meshes.push((21, pf("tree", serde_json::json!({"seed": 13}))));
    meshes.push((22, pf("pine", serde_json::json!({"seed": 19}))));
    let mut fr = Frame::default();
    fr.env = presets::environment("night").unwrap();
    fr.instances.push(inst(1, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    fr.instances.push(inst(2, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    let mut rng = Rng(3);
    for k in 0..8 {
        let z = -28.0 + k as f32 * 7.5;
        for side in [-1.0f32, 1.0] {
            let id = 10 + ((k * 2 + if side > 0.0 { 1 } else { 0 }) % 6) as u32;
            let rot = if side > 0.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
            fr.instances.push(inst(id, Vec3::new(side * 8.5, 0.0, z + rng.range(-0.8, 0.8)), rot, 1.0, flags::DEFAULT));
        }
        if k % 2 == 0 {
            for side in [-1.0f32, 1.0] {
                let p = Vec3::new(side * 3.8, 0.0, z + 3.5);
                let rot = if side > 0.0 { std::f32::consts::PI } else { 0.0 };
                fr.instances.push(inst(20, p, rot, 1.0, flags::DEFAULT));
                let bulb = p + Vec3::new(0.0, 3.25, 0.0);
                fr.lights.push(PointLight { pos: bulb.to_array(), color: [1.0, 0.62, 0.32], intensity: 6.5, range: 12.0 });
            }
        }
    }
    for _ in 0..40 {
        let side = if rng.f() < 0.5 { -1.0 } else { 1.0 };
        let p = Vec3::new(side * rng.range(13.0, 30.0), 0.0, rng.range(-40.0, 30.0));
        let k = if rng.f() < 0.4 { 21 } else { 22 };
        fr.instances.push(inst(k, p, rng.range(0.0, 6.28), rng.range(0.9, 1.6), flags::DEFAULT | flags::WIND));
    }
    fr.camera = Camera { eye: [5.5, 5.5, 26.0], target: [-1.0, 1.5, 4.0], up: [0.0, 1.0, 0.0], fov_y: 45f32.to_radians(), near: 0.2, far: 400.0, ortho_height: 0.0 };
    fr.time = 2.0;
    Scene { meshes, frame: fr }
}

fn fx_scene() -> Scene {
    use playset_fx::{EmitOpts, Fx};
    let mut meshes = Vec::new();
    let mut g = Mb::default();
    let gc = col("grass");
    g.quad(Vec3::new(-300.0, 0.0, -300.0), Vec3::new(-300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, -300.0), gc, [0.95, 0.0, 0.0, 1.0]);
    meshes.push((1, g.m));
    meshes.push((2, pf("crate", serde_json::json!({}))));
    meshes.push((3, pf("rock_flat", serde_json::json!({"seed": 4}))));
    meshes.push((4, pf("tree", serde_json::json!({"seed": 77}))));
    meshes.push((5, pf("pine", serde_json::json!({"seed": 61}))));
    let mut fr = Frame::default();
    fr.env = presets::environment("day").unwrap();
    fr.env.ground = [gc[0], gc[1], gc[2]];
    fr.instances.push(inst(1, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    for (x, z) in [(-7.0, -3.0), (-6.0, -4.0), (8.0, -5.0), (2.5, -6.0)] {
        fr.instances.push(inst(2, Vec3::new(x, 0.0, z), 0.3, 1.0, flags::DEFAULT));
    }
    fr.instances.push(inst(3, Vec3::new(-4.5, 0.0, 1.5), 0.0, 1.0, flags::DEFAULT));
    let mut rng = Rng(5);
    for _ in 0..24 {
        let a = rng.range(0.0, 6.28);
        let r = rng.range(14.0, 30.0);
        if (a.sin() * r - 8.0) > 0.0 {
            continue;
        }
        fr.instances.push(inst(4 + (rng.f() * 2.0) as u32, Vec3::new(a.cos() * r, 0.0, a.sin() * r - 8.0), rng.range(0.0, 6.0), rng.range(0.9, 1.4), flags::DEFAULT | flags::WIND));
    }
    let mut fx = Fx::new(9);
    let d = EmitOpts::default();
    fx.start("fire", Vec3::new(-4.5, 0.5, 1.5), &d, 0.0);
    fx.start("smoke", Vec3::new(6.0, 0.2, -1.0), &d, 0.0);
    fx.start("magic", Vec3::new(3.2, 0.0, 2.6), &d, 0.0);
    fx.start("snow", Vec3::new(0.0, 0.0, 0.0), &EmitOpts { scale: 0.6, ..Default::default() }, 0.0);
    let dt = 1.0 / 60.0;
    for step in 0..150 {
        if step == 100 {
            fx.emit("explosion", Vec3::new(0.0, 0.0, -2.0), &d);
        }
        if step == 60 {
            fx.emit("confetti", Vec3::new(-1.5, 0.2, 3.0), &d);
        }
        if step == 125 {
            fx.emit("coin_burst", Vec3::new(-2.6, 1.0, 4.5), &d);
            fx.emit("hit", Vec3::new(5.2, 1.0, 3.0), &EmitOpts { color: Some([1.0, 0.6, 0.3]), ..Default::default() });
        }
        if step == 135 {
            fx.emit("splash", Vec3::new(1.5, 0.0, 5.0), &d);
            fx.emit("sparkle", Vec3::new(-6.0, 1.5, 3.5), &d);
        }
        fx.update(dt);
    }
    fx.particles(&mut fr.particles);
    fr.lights.push(PointLight { pos: [-4.5, 1.4, 1.5], color: [1.0, 0.6, 0.3], intensity: 6.0, range: 7.0 });
    fr.camera = Camera { eye: [0.0, 5.0, 15.0], target: [0.0, 1.2, 0.0], up: [0.0, 1.0, 0.0], fov_y: 50f32.to_radians(), near: 0.2, far: 400.0, ortho_height: 0.0 };
    fr.time = 2.5;
    Scene { meshes, frame: fr }
}

fn hud_scene() -> Scene {
    use playset_fx::{EmitOpts, Fx};
    use playset_scene::{Anchor, HudItem};
    let mut sc = track_scene();
    let fr = &mut sc.frame;
    let red = fr.instances[2].model;
    let blue = fr.instances[3].model;
    let red_m = glam::Mat4::from_cols_array_2d(&red);
    let blue_m = glam::Mat4::from_cols_array_2d(&blue);
    let rp = red_m.w_axis.truncate();
    let rf = red_m.z_axis.truncate().normalize();
    let bp = blue_m.w_axis.truncate();
    sc.meshes.push((20, pf("coin", serde_json::json!({}))));
    let mut fx = Fx::new(3);
    let d = EmitOpts::default();
    fx.start("boost", rp - rf * 1.1 + Vec3::Y * 0.45, &EmitOpts { dir: Some(-rf), ..Default::default() }, 0.0);
    fx.start("skid", rp - rf * 0.9 + red_m.x_axis.truncate().normalize() * 0.6, &d, 0.0);
    for i in 0..5 {
        let p = rp + rf * (9.0 + i as f32 * 3.2) + Vec3::Y * 0.9;
        fr.instances.push(inst(20, p, i as f32 * 0.7, 1.0, flags::DEFAULT));
    }
    let dt = 1.0 / 60.0;
    for step in 0..70 {
        if step == 52 {
            fx.emit("coin_burst", rp + rf * 5.5 + Vec3::Y * 1.0, &d);
        }
        fx.update(dt);
    }
    fx.particles(&mut fr.particles);
    let white = [1.0, 1.0, 1.0, 1.0];
    let soft = [1.0, 1.0, 1.0, 0.8];
    let gold = [1.0, 0.72, 0.18, 1.0];
    let t = |text: &str, anchor: Anchor, offset: [f32; 2], size: f32, color: [f32; 4]| HudItem::Text { text: text.into(), anchor, offset, size, color, shadow: true, align: anchor };
    fr.hud = vec![
        HudItem::WorldText { pos: (bp + Vec3::Y * 1.9).to_array(), text: "Pip".into(), size: 22.0, color: white },
        HudItem::WorldBar { pos: (bp + Vec3::Y * 1.55).to_array(), width: 1.2, value: 0.62, color: [0.35, 0.75, 1.0, 1.0] },
        HudItem::WorldText { pos: (rp + rf * 5.5 + Vec3::Y * 2.0).to_array(), text: "+100".into(), size: 34.0, color: gold },
        t("LAP", Anchor::TopLeft, [30.0, 22.0], 17.0, soft),
        t("2/3", Anchor::TopLeft, [28.0, 40.0], 46.0, white),
        t("1:23.45", Anchor::Top, [0.0, 22.0], 38.0, white),
        t("POS", Anchor::TopRight, [-30.0, 22.0], 17.0, soft),
        t("1st", Anchor::TopRight, [-28.0, 40.0], 46.0, gold),
        HudItem::Rect { anchor: Anchor::BottomRight, offset: [-24.0, -24.0], size: [300.0, 118.0], color: [0.02, 0.03, 0.08, 0.45], radius: 18.0 },
        t("87", Anchor::BottomRight, [-150.0, -62.0], 58.0, white),
        t("km/h", Anchor::BottomRight, [-48.0, -70.0], 20.0, soft),
        HudItem::Bar { anchor: Anchor::BottomRight, offset: [-48.0, -40.0], size: [252.0, 16.0], value: 0.72, color: [1.0, 0.55, 0.15, 1.0], back: [0.02, 0.02, 0.03, 0.55], radius: 8.0 },
        t("BOOST", Anchor::BottomLeft, [30.0, -58.0], 17.0, soft),
        HudItem::Bar { anchor: Anchor::BottomLeft, offset: [30.0, -30.0], size: [210.0, 18.0], value: 0.4, color: [0.4, 0.9, 0.5, 1.0], back: [0.02, 0.02, 0.03, 0.55], radius: 9.0 },
        HudItem::Text { text: "Final lap!".into(), anchor: Anchor::Center, offset: [0.0, -150.0], size: 58.0, color: gold, shadow: true, align: Anchor::Center },
        HudItem::Text { text: "Coins x12  Best 1:21.07".into(), anchor: Anchor::Top, offset: [0.0, 66.0], size: 21.0, color: soft, shadow: true, align: Anchor::Top },
    ];
    sc
}

fn kart_scene(boost: bool) -> Scene {
    use playset_fx::{EmitOpts, Fx};
    let mut sc = track_scene();
    let a = 46.0;
    let b = 24.0;
    let pt = |t: f32| Vec3::new(a * t.cos(), 0.0, b * t.sin() + 6.0 * (2.0 * t).sin());
    let mut t = 0.5f32;
    let speed = if boost { 27.0 } else { 21.0 };
    let dt = 1.0 / 60.0;
    let mut fx = Fx::new(21);
    let mut pos = pt(t);
    let mut fwd = Vec3::Z;
    let mut eye = Vec3::ZERO;
    let mut cam_f = Vec3::Z;
    for step in 0..50 {
        let d = (pt(t + 0.001) - pt(t)).length() / 0.001;
        t += speed * dt / d.max(1.0);
        pos = pt(t);
        fwd = (pt(t + 0.01) - pos).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let drift_yaw = if boost { 0.0 } else { 0.32 };
        let body_f = (Quat::from_rotation_y(drift_yaw) * fwd).normalize();
        let rear = pos - body_f * 0.9 + Vec3::Y * 0.15;
        eye = pos - fwd * 5.2 + Vec3::Y * 2.0;
        cam_f = (pos + fwd * 4.0 + Vec3::Y * 0.6 - eye).normalize();
        if boost {
            for s in [-0.16f32, 0.16] {
                fx.emit("boost_flame", pos - body_f * 1.05 + Vec3::Y * 0.42 + right * s, &EmitOpts { dir: Some(-body_f), ..Default::default() });
            }
            fx.emit("speed_lines", eye, &EmitOpts { dir: Some(cam_f), ..Default::default() });
        } else {
            for s in [-0.6f32, 0.6] {
                fx.emit("drift_sparks", rear + right * s, &EmitOpts { color: Some([1.0, 0.6, 0.15]), dir: Some(-body_f + Vec3::Y * 0.45 + right * s * 0.4), ..Default::default() });
            }
            if step % 3 == 0 {
                fx.emit("skid", rear, &EmitOpts { scale: 0.6, ..Default::default() });
            }
        }
        fx.update(dt);
    }
    let yaw_off = if boost { 0.0 } else { 0.32 };
    let yaw = fwd.x.atan2(fwd.z) + yaw_off;
    sc.frame.instances[2] = inst(3, pos, yaw, 1.0, flags::DEFAULT);
    let p2 = pt(t + 0.13);
    let f2 = (pt(t + 0.14) - p2).normalize();
    sc.frame.instances[3] = inst(4, p2 + f2.cross(Vec3::Y).normalize() * 1.5, f2.x.atan2(f2.z), 1.0, flags::DEFAULT);
    fx.particles(&mut sc.frame.particles);
    sc.frame.camera = Camera { eye: eye.to_array(), target: (eye + cam_f * 10.0).to_array(), up: [0.0, 1.0, 0.0], fov_y: if boost { 68f32 } else { 60f32 }.to_radians(), near: 0.2, far: 600.0, ortho_height: 0.0 };
    sc
}

fn bench_scene() -> Scene {
    use playset_fx::{EmitOpts, Fx};
    let mut meshes = Vec::new();
    let mut g = Mb::default();
    let gc = col("grass");
    g.quad(Vec3::new(-300.0, 0.0, -300.0), Vec3::new(-300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, 300.0), Vec3::new(300.0, 0.0, -300.0), gc, [0.95, 0.0, 0.0, 1.0]);
    meshes.push((1, g.m));
    let kinds = ["tree", "pine", "rock", "crate", "bush", "coin", "barrel", "house"];
    for (i, k) in kinds.iter().enumerate() {
        meshes.push((2 + i as u32, pf(k, serde_json::json!({"seed": i}))));
    }
    let mut fr = Frame::default();
    fr.env = presets::environment("day").unwrap();
    fr.env.ground = [gc[0], gc[1], gc[2]];
    fr.instances.push(inst(1, Vec3::ZERO, 0.0, 1.0, flags::DEFAULT));
    let mut rng = Rng(11);
    let n = 45;
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 - n as f32 * 0.5) * 4.0 + rng.range(-1.0, 1.0);
            let z = (j as f32 - n as f32 + 4.0) * 4.0 + rng.range(-1.0, 1.0);
            let k = 2 + (rng.f() * kinds.len() as f32) as u32 % kinds.len() as u32;
            let f = if k <= 3 || k == 6 { flags::DEFAULT | flags::WIND } else { flags::DEFAULT };
            fr.instances.push(inst(k, Vec3::new(x, 0.0, z), rng.range(0.0, 6.28), if k == 9 { 0.5 } else { rng.range(0.8, 1.2) }, f));
        }
    }
    let mut fx = Fx::new(5);
    let d = EmitOpts::default();
    for i in 0..40 {
        let p = Vec3::new(-40.0 + (i % 20) as f32 * 4.0, 0.5, -8.0 - (i / 20) as f32 * 14.0 - (i % 3) as f32 * 3.0);
        fx.start(if i % 2 == 0 { "fire" } else { "magic" }, p, &d, 0.0);
    }
    fx.start("snow", Vec3::new(0.0, 0.0, -20.0), &EmitOpts { scale: 2.5, ..Default::default() }, 0.0);
    fx.start("rain", Vec3::new(0.0, 0.0, -10.0), &d, 0.0);
    let dt = 1.0 / 60.0;
    let mut steps = 0;
    while fx.count() < 2100 && steps < 1200 {
        fx.update(dt);
        steps += 1;
    }
    fx.particles(&mut fr.particles);
    {
        use playset_scene::{Anchor, HudItem};
        let t = |text: &str, anchor: Anchor, offset: [f32; 2], size: f32| HudItem::Text { text: text.into(), anchor, offset, size, color: [1.0; 4], shadow: true, align: anchor };
        fr.hud = vec![
            t("LAP", Anchor::TopLeft, [30.0, 22.0], 17.0),
            t("2/3", Anchor::TopLeft, [28.0, 40.0], 46.0),
            t("1:23.45", Anchor::Top, [0.0, 22.0], 38.0),
            t("POS", Anchor::TopRight, [-30.0, 22.0], 17.0),
            t("1st", Anchor::TopRight, [-28.0, 40.0], 46.0),
            t("87", Anchor::BottomRight, [-60.0, -40.0], 58.0),
            HudItem::Bar { anchor: Anchor::BottomLeft, offset: [30.0, -30.0], size: [210.0, 18.0], value: 0.4, color: [0.4, 0.9, 0.5, 1.0], back: [0.02, 0.02, 0.03, 0.55], radius: 9.0 },
        ];
        for i in 0..6 {
            fr.hud.push(HudItem::WorldText { pos: [-10.0 + i as f32 * 4.0, 3.0, -6.0], text: format!("CPU {}", i + 1), size: 22.0, color: [1.0; 4] });
            fr.hud.push(HudItem::WorldBar { pos: [-10.0 + i as f32 * 4.0, 2.6, -6.0], width: 1.2, value: 0.7, color: [0.95, 0.3, 0.3, 1.0] });
        }
    }
    fr.camera = Camera { eye: [0.0, 14.0, 22.0], target: [0.0, 0.0, -30.0], up: [0.0, 1.0, 0.0], fov_y: 55f32.to_radians(), near: 0.2, far: 600.0, ortho_height: 0.0 };
    fr.time = 3.0;
    Scene { meshes, frame: fr }
}

fn save_png(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let f = std::fs::File::create(path).expect("create png");
    let bw = std::io::BufWriter::new(f);
    let mut enc = png::Encoder::new(bw, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().expect("png header");
    wr.write_image_data(rgba).expect("png data");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = "showcase-out".to_string();
    let mut size = (1920u32, 1080u32);
    let mut scenes: Vec<String> = Vec::new();
    let mut opts = RenderOptions::default();
    let mut env_override: Option<String> = None;
    let mut frames = 0u32;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out = args[i + 1].clone();
                i += 1;
            }
            "--size" => {
                let p: Vec<u32> = args[i + 1].split('x').map(|x| x.parse().unwrap()).collect();
                size = (p[0], p[1]);
                i += 1;
            }
            "--gl" => opts.backends = Some(wgpu::Backends::GL),
            "--profile" => opts.profile = true,
            "--frames" => {
                frames = args[i + 1].parse().unwrap_or(120);
                i += 1;
            }
            "--shadow" => {
                opts.shadow_size = args[i + 1].parse().unwrap_or(2048);
                i += 1;
            }
            "--no-msaa" => opts.msaa = 1,
            "--no-ssao" => opts.ssao = false,
            "--agx" => opts.tonemap = Tonemap::AgX,
            "--aces" => opts.tonemap = Tonemap::Aces,
            "--env" => {
                env_override = Some(args[i + 1].clone());
                i += 1;
            }
            s => scenes.push(s.to_string()),
        }
        i += 1;
    }
    if scenes.is_empty() {
        scenes = vec!["island".into(), "track".into(), "night".into(), "fx".into()];
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut r = Renderer::new_offscreen_blocking(size.0, size.1, opts).expect("renderer");
    eprintln!("backend: {}", r.backend_name());
    for name in scenes {
        let mut sc = match name.as_str() {
            "island" => island_scene(),
            "track" => track_scene(),
            "night" => night_scene(),
            "fx" => fx_scene(),
            "hud" => hud_scene(),
            "bench" => bench_scene(),
            "drift" => kart_scene(false),
            "boost" => kart_scene(true),
            _ => {
                eprintln!("unknown scene {name}");
                continue;
            }
        };
        if let Some(e) = &env_override {
            let wl = sc.frame.env.water_level;
            sc.frame.env = presets::environment(e).unwrap();
            sc.frame.env.water_level = wl;
        }
        for (id, m) in sc.meshes.iter() {
            r.upload_mesh(*id, m);
        }
        let t0 = std::time::Instant::now();
        r.render(&sc.frame);
        let img = r.capture();
        let el = t0.elapsed();
        let suffix = env_override.as_ref().map(|e| format!("-{e}")).unwrap_or_default();
        let path = format!("{out}/{name}{suffix}.png");
        save_png(&path, size.0, size.1, &img);
        eprintln!("{path}: {:?} stats {:?} first frame {:.1} ms", r.backend_name(), r.stats, el.as_secs_f64() * 1000.0);
        if frames > 0 {
            for _ in 0..10 {
                r.render(&sc.frame);
            }
            r.wait_idle();
            let t1 = std::time::Instant::now();
            for _ in 0..frames {
                r.render(&sc.frame);
                r.wait_idle();
            }
            let ms = t1.elapsed().as_secs_f64() * 1000.0 / frames as f64;
            eprintln!("wall ms per frame ({}x{}, {} instances, {} particles, {} hud): {:.2}", size.0, size.1, sc.frame.instances.len(), sc.frame.particles.len(), sc.frame.hud.len(), ms);
        }
        if r.options().profile {
            for _ in 0..30 {
                r.render(&sc.frame);
                let _ = r.gpu_timings();
            }
            let mut acc: HashMap<String, f64> = HashMap::new();
            let mut total = 0.0;
            let n = 60;
            for _ in 0..n {
                r.render(&sc.frame);
                if let Some(t) = r.gpu_timings() {
                    for (k, v) in t.passes {
                        *acc.entry(k).or_default() += v;
                    }
                    total += t.total_ms;
                }
            }
            let mut keys: Vec<_> = acc.keys().cloned().collect();
            keys.sort();
            let parts: Vec<String> = keys.iter().map(|k| format!("{k} {:.3}", acc[k] / n as f64)).collect();
            eprintln!("gpu ms ({}x{}): total {:.3} | {}", size.0, size.1, total / n as f64, parts.join(", "));
        }
        for (id, _) in sc.meshes.iter() {
            r.remove_mesh(*id);
        }
    }
}
