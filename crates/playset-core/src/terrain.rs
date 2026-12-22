use glam::{Vec2, Vec3};
use playset_physics::{BodyDesc, BodyKind, Shape};
use playset_scene::{flags, MeshData, Vertex};

use crate::world::{BodyMode, EntityId};
use crate::Core;

pub const TERRAIN_STYLES: &[&str] = &["island", "hills", "flat"];

#[derive(Clone, Debug)]
pub struct Terrain {
    pub style: String,
    pub size: f32,
    pub res: usize,
    pub heights: Vec<f32>,
    pub water: Option<f32>,
    pub seed: u64,
    pub radius: f32,
    pub entity: Option<EntityId>,
    pub grass: [f32; 3],
    pub sand: [f32; 3],
}

fn hash(ix: i32, iz: i32, seed: u32) -> f32 {
    let mut h = (ix as u32).wrapping_mul(0x8da6b343) ^ (iz as u32).wrapping_mul(0xd8163841) ^ seed.wrapping_mul(0xcb1ab31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

fn vnoise(x: f32, z: f32, seed: u32) -> f32 {
    let (ix, iz) = (x.floor() as i32, z.floor() as i32);
    let (fx, fz) = (x - ix as f32, z - iz as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(fx), s(fz));
    let a = hash(ix, iz, seed);
    let b = hash(ix + 1, iz, seed);
    let c = hash(ix, iz + 1, seed);
    let d = hash(ix + 1, iz + 1, seed);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

pub fn fbm(x: f32, z: f32, seed: u32, oct: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut f = 1.0;
    let mut norm = 0.0;
    for o in 0..oct {
        sum += vnoise(x * f, z * f, seed + o * 17) * amp;
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn raw_height(style: &str, x: f32, z: f32, radius: f32, seed: u32) -> f32 {
    match style {
        "island" => {
            let ang = z.atan2(x);
            let wob = 1.0 + 0.10 * (fbm(ang.cos() * 1.3 + 4.0, ang.sin() * 1.3 - 2.0, seed + 5, 3) - 0.5) * 2.0;
            let r = Vec2::new(x, z).length() / (radius * wob);
            let land = 1.6 + fbm(x * 0.018, z * 0.018, seed, 4) * 2.6;
            let hills = smooth(0.5, 0.12, r) * (6.0 + fbm(x * 0.03 + 7.0, z * 0.03, seed + 9, 3) * 10.0);
            let shore = smooth(1.0, 0.86, r);
            let sea = -0.8 - ((r - 0.98) * 26.0).clamp(0.0, 9.0);
            sea + (land + hills - sea) * shore
        }
        "hills" => {
            let r = Vec2::new(x, z).length() / radius;
            let rise = smooth(0.55, 1.0, r) * 14.0 * fbm(x * 0.02, z * 0.02, seed + 3, 3);
            (fbm(x * 0.025, z * 0.025, seed, 4) - 0.5) * 2.4 + rise
        }
        _ => 0.0,
    }
}

impl Terrain {
    pub fn new(style: &str, size: f32, res: usize, seed: u64) -> Terrain {
        let radius = size * 0.4;
        let n = res + 1;
        let mut heights = vec![0.0; n * n];
        for j in 0..n {
            for i in 0..n {
                let (x, z) = Terrain::grid_xz(size, res, i, j);
                heights[j * n + i] = raw_height(style, x, z, radius, seed as u32);
            }
        }
        let water = if style == "island" { Some(0.0) } else { None };
        Terrain {
            style: style.to_string(),
            size,
            res,
            heights,
            water,
            seed,
            radius,
            entity: None,
            grass: playset_scene::parse_color("#6a8a3f").unwrap(),
            sand: playset_scene::parse_color("#e8d39a").unwrap(),
        }
    }

    fn grid_xz(size: f32, res: usize, i: usize, j: usize) -> (f32, f32) {
        let step = size / res as f32;
        (-size * 0.5 + i as f32 * step, -size * 0.5 + j as f32 * step)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let n = self.res + 1;
        let step = self.size / self.res as f32;
        let fx = ((x + self.size * 0.5) / step).clamp(0.0, self.res as f32 - 1e-3);
        let fz = ((z + self.size * 0.5) / step).clamp(0.0, self.res as f32 - 1e-3);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let h = |a: usize, b: usize| self.heights[b * n + a];
        if u + v <= 1.0 {
            h(i, j) + (h(i + 1, j) - h(i, j)) * u + (h(i, j + 1) - h(i, j)) * v
        } else {
            h(i + 1, j + 1) + (h(i, j + 1) - h(i + 1, j + 1)) * (1.0 - u) + (h(i + 1, j) - h(i + 1, j + 1)) * (1.0 - v)
        }
    }

    pub fn flatten_path(&mut self, pts: &[Vec3], half: f32, falloff: f32) {
        if pts.len() < 2 {
            return;
        }
        let n = self.res + 1;
        for j in 0..n {
            for i in 0..n {
                let (x, z) = Terrain::grid_xz(self.size, self.res, i, j);
                let p = Vec2::new(x, z);
                let mut best = (f32::MAX, 0.0f32);
                for w in pts.windows(2) {
                    let (a, b) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x, w[1].z));
                    let ab = b - a;
                    if (p - a).length_squared() > (ab.length() + half + falloff).powi(2) {
                        continue;
                    }
                    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    let d = p.distance(a + ab * t);
                    if d < best.0 {
                        best = (d, w[0].y + (w[1].y - w[0].y) * t);
                    }
                }
                if best.0 > half + falloff {
                    continue;
                }
                let target = best.1 - 0.12;
                let k = 1.0 - smooth(half, half + falloff, best.0);
                let h = &mut self.heights[j * n + i];
                *h = *h + (target - *h) * k;
                if best.0 < half + 1.5 {
                    *h = h.min(target);
                }
            }
        }
    }

    pub fn mesh(&self) -> MeshData {
        fn jitter_of(p: Vec3) -> f32 {
            let h = (p.x * 12.9898 + p.z * 78.233).sin() * 43758.547;
            h - h.floor()
        }
        let n = self.res + 1;
        let mut m = MeshData::default();
        let rock = playset_scene::parse_color("#8a8279").unwrap();
        let wet = playset_scene::parse_color("#c9b27a").unwrap();
        let grass2 = playset_scene::parse_color("#8c9a50").unwrap();
        let grass3 = playset_scene::parse_color("#557a3a").unwrap();
        let water = self.water.unwrap_or(f32::NEG_INFINITY);
        let mut jit = crate::rng::Rng::new(self.seed ^ 0x7e11a);
        let step = self.size / self.res as f32;
        let mut pts = vec![Vec3::ZERO; n * n];
        for j in 0..n {
            for i in 0..n {
                let (mut x, mut z) = Terrain::grid_xz(self.size, self.res, i, j);
                let edge = i == 0 || j == 0 || i == self.res || j == self.res;
                if !edge {
                    x += jit.range(-0.22, 0.22) * step;
                    z += jit.range(-0.22, 0.22) * step;
                }
                pts[j * n + i] = Vec3::new(x, self.heights[j * n + i], z);
            }
        }
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] };
        for j in 0..self.res {
            for i in 0..self.res {
                let a = pts[j * n + i];
                let b = pts[j * n + i + 1];
                let c = pts[(j + 1) * n + i];
                let d = pts[(j + 1) * n + i + 1];
                for (p, q, r) in [(a, c, b), (b, c, d)] {
                    let nrm = (q - p).cross(r - p).normalize_or(Vec3::Y);
                    let cen = (p + q + r) / 3.0;
                    let var = fbm(cen.x * 0.08, cen.z * 0.08, self.seed as u32 + 77, 2);
                    let h = cen.y - water.max(-50.0);
                    let col = if nrm.y < 0.74 && h > 1.2 {
                        mix(rock, [0.42, 0.38, 0.34], 0.35 * var)
                    } else if self.water.is_some() && h < 0.15 {
                        mix(wet, self.sand, (h + 1.0).clamp(0.0, 1.0))
                    } else if self.water.is_some() && h < 0.9 {
                        mix(self.sand, [1.0, 1.0, 1.0], 0.05 * var)
                    } else if self.water.is_some() && h < 1.4 {
                        mix(self.sand, self.grass, (h - 0.9) / 0.5)
                    } else {
                        let fine = fbm(cen.x * 0.45, cen.z * 0.45, self.seed as u32 + 131, 2);
                        let g = mix(self.grass, grass2, (var * 1.1).clamp(0.0, 1.0));
                        let g = mix(g, grass3, ((fine - 0.45) * 1.6).clamp(0.0, 0.6));
                        let lift = 0.94 + 0.12 * jitter_of(cen);
                        [g[0] * lift, g[1] * lift, g[2] * lift]
                    };
                    let base = m.vertices.len() as u32;
                    for v in [p, q, r] {
                        m.vertices.push(Vertex { pos: v.into(), normal: nrm.into(), color: [col[0], col[1], col[2], 1.0], mat: [0.92, 0.0, 0.0, 1.0] });
                    }
                    m.indices.extend([base, base + 1, base + 2]);
                }
            }
        }
        m
    }
}

impl Core {
    pub fn build_terrain(&mut self) {
        let Some(t) = self.terrain.as_mut() else { return };
        if let Some(old) = t.entity.take() {
            self.destroy(old);
        }
        let t = self.terrain.as_ref().unwrap();
        let mesh = t.mesh();
        let n = t.res + 1;
        let shape = Shape::Heightfield { heights: t.heights.clone(), rows: n, cols: n, size: Vec3::new(t.size, 1.0, t.size) };
        let (lo, hi) = mesh.bounds();
        let mid = self.meshes.add(mesh);
        let id = self.store.alloc();
        let mut e = crate::world::Entity::new(id, "terrain", Vec3::ZERO);
        e.visual.push(crate::world::VisualPart { mesh: mid, local: glam::Mat4::IDENTITY, skel: None, idx: 0, flags: 0, tint: [1.0; 4] });
        e.flags = flags::RECEIVE_SHADOW;
        e.center = (Vec3::from(lo) + Vec3::from(hi)) * 0.5;
        e.half = (Vec3::from(hi) - Vec3::from(lo)) * 0.5;
        e.body = BodyMode::Static;
        let tid = self.tag_id("ground");
        e.tags.push(tid);
        let mut d = BodyDesc::new(BodyKind::Static, shape, Vec3::ZERO);
        d.user = id.0 as u64;
        d.friction = 0.9;
        let b = self.physics.add(&d);
        self.body_ent.insert(b, id);
        e.body_id = Some(b);
        self.store.insert(e);
        self.ground = Some(id);
        if let Some(t) = self.terrain.as_mut() {
            t.entity = Some(id);
        }
    }

    pub fn island_ring(&self, n: usize) -> Vec<Vec3> {
        let Some(t) = &self.terrain else { return Vec::new() };
        let mut rng = crate::rng::Rng::new(t.seed ^ 0x51a);
        let ph = rng.range(0.0, 6.28);
        let ph2 = rng.range(0.0, 6.28);
        let mut out = Vec::new();
        for k in 0..n {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            let mut r = t.radius * (0.78 + 0.05 * (2.0 * a + ph).sin() + 0.03 * (3.0 * a + ph2).sin());
            for _ in 0..12 {
                let h = t.height(a.cos() * r, a.sin() * r);
                if h < 1.3 {
                    r -= t.radius * 0.03;
                } else if h > 7.0 {
                    r += t.radius * 0.03;
                } else {
                    break;
                }
            }
            out.push(Vec3::new(a.cos() * r, 0.0, a.sin() * r));
        }
        out
    }

    pub fn terrain_height(&self, x: f32, z: f32) -> Option<f32> {
        self.terrain.as_ref().map(|t| t.height(x, z))
    }
}
