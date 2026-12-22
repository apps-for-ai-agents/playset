use glam::Vec3;
use playset_scene::{MeshData, Vertex};

use crate::rng::Rng;

pub const PRIMITIVES: &[&str] = &["box", "cube", "sphere", "ball", "cylinder", "cone", "capsule", "plane", "ramp", "wedge"];

pub struct Builder {
    pub mesh: MeshData,
    pub color: [f32; 4],
    pub mat: [f32; 4],
}

impl Builder {
    pub fn new(color: [f32; 3]) -> Builder {
        Builder { mesh: MeshData::default(), color: [color[0], color[1], color[2], 1.0], mat: [0.75, 0.0, 0.0, 1.0] }
    }
    pub fn vert(&mut self, p: Vec3, n: Vec3) -> u32 {
        let i = self.mesh.vertices.len() as u32;
        self.mesh.vertices.push(Vertex { pos: p.into(), normal: n.into(), color: self.color, mat: self.mat });
        i
    }
    pub fn tri_flat(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let i = self.vert(a, n);
        self.vert(b, n);
        self.vert(c, n);
        self.mesh.indices.extend_from_slice(&[i, i + 1, i + 2]);
    }
    pub fn quad_flat(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let i = self.vert(a, n);
        self.vert(b, n);
        self.vert(c, n);
        self.vert(d, n);
        self.mesh.indices.extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn finish(self) -> MeshData {
        self.mesh
    }
}

pub fn cuboid(b: &mut Builder, center: Vec3, half: Vec3) {
    let c = |x: f32, y: f32, z: f32| center + Vec3::new(x * half.x, y * half.y, z * half.z);
    b.quad_flat(c(-1., -1., 1.), c(1., -1., 1.), c(1., 1., 1.), c(-1., 1., 1.));
    b.quad_flat(c(1., -1., -1.), c(-1., -1., -1.), c(-1., 1., -1.), c(1., 1., -1.));
    b.quad_flat(c(1., -1., 1.), c(1., -1., -1.), c(1., 1., -1.), c(1., 1., 1.));
    b.quad_flat(c(-1., -1., -1.), c(-1., -1., 1.), c(-1., 1., 1.), c(-1., 1., -1.));
    b.quad_flat(c(-1., 1., 1.), c(1., 1., 1.), c(1., 1., -1.), c(-1., 1., -1.));
    b.quad_flat(c(-1., -1., -1.), c(1., -1., -1.), c(1., -1., 1.), c(-1., -1., 1.));
}

pub fn grass_block_mesh() -> MeshData {
    let grass = playset_scene::parse_color("#93bd55").unwrap();
    let side = playset_scene::parse_color("#d2bf9c").unwrap();
    let under = playset_scene::parse_color("#a98a64").unwrap();
    let mut b = Builder::new(side);
    let c = |x: f32, y: f32, z: f32| Vec3::new(x * 0.5, y * 0.5, z * 0.5);
    let band = 0.76;
    b.color = [grass[0], grass[1], grass[2], 1.0];
    b.quad_flat(c(-1., 1., 1.), c(1., 1., 1.), c(1., 1., -1.), c(-1., 1., -1.));
    for (top, bot, col) in [(1.0f32, band, grass), (band, -1.0, side)] {
        let k = if col == grass { 0.92 } else { 1.0 };
        b.color = [col[0] * k, col[1] * k, col[2] * k, 1.0];
        b.quad_flat(c(-1., bot, 1.), c(1., bot, 1.), c(1., top, 1.), c(-1., top, 1.));
        b.quad_flat(c(1., bot, -1.), c(-1., bot, -1.), c(-1., top, -1.), c(1., top, -1.));
        b.quad_flat(c(1., bot, 1.), c(1., bot, -1.), c(1., top, -1.), c(1., top, 1.));
        b.quad_flat(c(-1., bot, -1.), c(-1., bot, 1.), c(-1., top, 1.), c(-1., top, -1.));
    }
    b.color = [under[0], under[1], under[2], 1.0];
    b.quad_flat(c(-1., -1., -1.), c(1., -1., -1.), c(1., -1., 1.), c(-1., -1., 1.));
    b.finish()
}

pub fn box_mesh(color: [f32; 3]) -> MeshData {
    let mut b = Builder::new(color);
    cuboid(&mut b, Vec3::ZERO, Vec3::splat(0.5));
    b.finish()
}

pub fn sphere_mesh(color: [f32; 3], radius: f32, smooth: bool) -> MeshData {
    let mut b = Builder::new(color);
    b.mat = [0.45, 0.0, 0.0, 1.0];
    let rings = 14;
    let segs = 24;
    let p = |r: usize, s: usize| {
        let th = std::f32::consts::PI * r as f32 / rings as f32;
        let ph = std::f32::consts::TAU * s as f32 / segs as f32;
        Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * radius
    };
    if smooth {
        for r in 0..=rings {
            for s in 0..=segs {
                let v = p(r, s);
                b.vert(v, v.normalize());
            }
        }
        for r in 0..rings {
            for s in 0..segs {
                let i0 = (r * (segs + 1) + s) as u32;
                let i1 = i0 + 1;
                let i2 = i0 + (segs + 1) as u32;
                let i3 = i2 + 1;
                b.mesh.indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
            }
        }
    } else {
        for r in 0..rings {
            for s in 0..segs {
                let (a, bb, c, d) = (p(r, s), p(r, s + 1), p(r + 1, s + 1), p(r + 1, s));
                if r == 0 {
                    b.tri_flat(a, c, d);
                } else if r == rings - 1 {
                    b.tri_flat(a, bb, d);
                } else {
                    b.quad_flat(a, bb, c, d);
                }
            }
        }
    }
    b.finish()
}

pub fn cylinder_mesh(color: [f32; 3], r_bottom: f32, r_top: f32, half_h: f32, segs: usize) -> MeshData {
    let mut b = Builder::new(color);
    let ring = |r: f32, y: f32, i: usize| {
        let a = std::f32::consts::TAU * i as f32 / segs as f32;
        Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..segs {
        let a0 = ring(r_bottom, -half_h, i);
        let a1 = ring(r_bottom, -half_h, i + 1);
        let b0 = ring(r_top, half_h, i);
        let b1 = ring(r_top, half_h, i + 1);
        if r_top > 0.0 {
            b.quad_flat(a1, a0, b0, b1);
            b.tri_flat(Vec3::new(0.0, half_h, 0.0), b1, b0);
        } else {
            b.tri_flat(a1, a0, b0);
        }
        b.tri_flat(Vec3::new(0.0, -half_h, 0.0), a0, a1);
    }
    b.finish()
}

pub fn capsule_mesh(color: [f32; 3], radius: f32, half_h: f32) -> MeshData {
    let mut b = Builder::new(color);
    let rings = 12;
    let segs = 18;
    let mut rows: Vec<(f32, f32)> = Vec::new();
    for r in 0..=rings / 2 {
        let th = std::f32::consts::FRAC_PI_2 * r as f32 / (rings / 2) as f32;
        rows.push((half_h + th.cos() * radius, th.sin() * radius));
    }
    for r in 0..=rings / 2 {
        let th = std::f32::consts::FRAC_PI_2 * r as f32 / (rings / 2) as f32;
        rows.push((-half_h - th.sin() * radius, th.cos() * radius));
    }
    let base = b.mesh.vertices.len() as u32;
    for &(y, rad) in &rows {
        for s in 0..=segs {
            let a = std::f32::consts::TAU * s as f32 / segs as f32;
            let p = Vec3::new(a.cos() * rad, y, a.sin() * rad);
            let c = Vec3::new(0.0, y.clamp(-half_h, half_h), 0.0);
            b.vert(p, (p - c).normalize_or(Vec3::Y));
        }
    }
    for r in 0..rows.len() - 1 {
        for s in 0..segs {
            let i0 = base + (r * (segs + 1) + s) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + (segs + 1) as u32;
            let i3 = i2 + 1;
            b.mesh.indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }
    b.finish()
}

pub fn ramp_mesh(color: [f32; 3]) -> MeshData {
    let mut b = Builder::new(color);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    b.quad_flat(v(-0.5, -0.5, 0.5), v(0.5, -0.5, 0.5), v(0.5, 0.5, -0.5), v(-0.5, 0.5, -0.5));
    b.quad_flat(v(0.5, -0.5, -0.5), v(-0.5, -0.5, -0.5), v(-0.5, 0.5, -0.5), v(0.5, 0.5, -0.5));
    b.tri_flat(v(0.5, -0.5, 0.5), v(0.5, -0.5, -0.5), v(0.5, 0.5, -0.5));
    b.tri_flat(v(-0.5, -0.5, -0.5), v(-0.5, -0.5, 0.5), v(-0.5, 0.5, -0.5));
    b.quad_flat(v(-0.5, -0.5, -0.5), v(0.5, -0.5, -0.5), v(0.5, -0.5, 0.5), v(-0.5, -0.5, 0.5));
    b.finish()
}

pub fn ground_mesh(color: [f32; 3], size: f32, seed: u64) -> MeshData {
    let mut b = Builder::new(color);
    b.mat = [0.95, 0.0, 0.0, 1.0];
    let n = ((size / 3.0).round() as usize).clamp(32, 120);
    let step = size / n as f32;
    let h = size / 2.0;
    let mut rng = Rng::new(seed ^ 0x9e11);
    let mut pts = vec![Vec3::ZERO; (n + 1) * (n + 1)];
    for z in 0..=n {
        for x in 0..=n {
            let edge = x == 0 || z == 0 || x == n || z == n;
            let mut p = Vec3::new(-h + x as f32 * step, 0.0, -h + z as f32 * step);
            if !edge {
                p.x += rng.signed() * 0.3 * step;
                p.z += rng.signed() * 0.3 * step;
            }
            pts[z * (n + 1) + x] = p;
        }
    }
    let warm = [color[0] * 1.14 + 0.015, color[1] * 1.08 + 0.01, color[2] * 0.9];
    let dark = [color[0] * 0.78, color[1] * 0.86, color[2] * 0.8];
    let mix = |a: [f32; 3], c: [f32; 3], t: f32| [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t, a[2] + (c[2] - a[2]) * t];
    let s = seed as u32;
    for z in 0..n {
        for x in 0..n {
            let a = pts[z * (n + 1) + x];
            let bq = pts[z * (n + 1) + x + 1];
            let c = pts[(z + 1) * (n + 1) + x];
            let d = pts[(z + 1) * (n + 1) + x + 1];
            for (p, q, r) in [(c, d, bq), (c, bq, a)] {
                let cen = (p + q + r) / 3.0;
                let v1 = crate::terrain::fbm(cen.x * 0.035 + 50.0, cen.z * 0.035 + 50.0, s.wrapping_add(11), 3);
                let v2 = crate::terrain::fbm(cen.x * 0.15 + 50.0, cen.z * 0.15 + 50.0, s.wrapping_add(29), 2);
                let mut col = mix(color, warm, ((v1 - 0.45) * 2.2).clamp(0.0, 1.0));
                col = mix(col, dark, ((v2 - 0.55) * 2.0).clamp(0.0, 0.7));
                let hsh = (cen.x * 12.9898 + cen.z * 78.233).sin() * 43758.547;
                let j = 0.95 + 0.1 * (hsh - hsh.floor());
                b.color = [col[0] * j, col[1] * j, col[2] * j, 1.0];
                b.tri_flat(p, q, r);
            }
        }
    }
    b.finish()
}

pub fn primitive(name: &str, color: [f32; 3]) -> Option<(MeshData, crate::spawn::LocalShape)> {
    use crate::spawn::LocalShape;
    Some(match name {
        "box" | "cube" | "block" => (box_mesh(color), LocalShape::Box { half: Vec3::splat(0.5), center: Vec3::ZERO }),
        "sphere" | "ball" | "orb" => (sphere_mesh(color, 0.5, true), LocalShape::Sphere { radius: 0.5, center: Vec3::ZERO }),
        "cylinder" | "pillar" | "column" => (cylinder_mesh(color, 0.5, 0.5, 0.5, 20), LocalShape::Cylinder { half_height: 0.5, radius: 0.5, center: Vec3::ZERO }),
        "cone" => (cylinder_mesh(color, 0.5, 0.0, 0.5, 20), LocalShape::Cone { half_height: 0.5, radius: 0.5, center: Vec3::ZERO }),
        "capsule" | "pill" => (capsule_mesh(color, 0.35, 0.45), LocalShape::Capsule { half_height: 0.45, radius: 0.35, center: Vec3::ZERO }),
        "plane" | "tile" | "floor" => {
            let mut b = Builder::new(color);
            cuboid(&mut b, Vec3::new(0.0, -0.05, 0.0), Vec3::new(0.5, 0.05, 0.5));
            (b.finish(), LocalShape::Box { half: Vec3::new(0.5, 0.05, 0.5), center: Vec3::new(0.0, -0.05, 0.0) })
        }
        "ramp" | "wedge" | "slope" => (ramp_mesh(color), LocalShape::Hull),
        _ => return None,
    })
}
