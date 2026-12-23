use crate::geo::{Geo, Xf};
use crate::util::{c, hash_str, hash_u32, smoothstep, Rng};
use crate::{AnimParams, ColliderHint, Params, Part, Prefab, Rig, Socket};
use glam::Vec3;
use playset_scene::{flags, parse_color, MeshData, Vertex};

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub color: Vec3,
    pub rough: f32,
    pub metal: f32,
    pub emit: f32,
    pub smooth: bool,
    pub jitter: f32,
    pub occ: bool,
    pub ao: bool,
}

impl Look {
    pub fn flat(color: Vec3) -> Look {
        Look { color, rough: 0.85, metal: 0.0, emit: 0.0, smooth: false, jitter: 0.05, occ: true, ao: true }
    }
    pub fn smooth(color: Vec3) -> Look {
        Look { smooth: true, jitter: 0.0, rough: 0.6, ..Look::flat(color) }
    }
    pub fn hex(h: u32) -> Look {
        Look::flat(c(h))
    }
    pub fn rough(mut self, r: f32) -> Look {
        self.rough = r;
        self
    }
    pub fn metal(mut self, m: f32) -> Look {
        self.metal = m;
        self
    }
    pub fn emit(mut self, e: f32) -> Look {
        self.emit = e;
        self
    }
    pub fn jit(mut self, j: f32) -> Look {
        self.jitter = j;
        self
    }
    pub fn no_occ(mut self) -> Look {
        self.occ = false;
        self
    }
    pub fn no_ao(mut self) -> Look {
        self.ao = false;
        self
    }
    pub fn sm(mut self) -> Look {
        self.smooth = true;
        self.jitter = 0.0;
        self
    }
}

#[derive(Clone, Debug)]
struct Occ {
    c: Vec3,
    r: f32,
    prim: u32,
}

#[derive(Clone, Debug)]
pub struct PartBuf {
    pub name: String,
    pub pivot: Vec3,
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
    prim: Vec<u32>,
    noao: Vec<bool>,
}

pub struct Model {
    pub parts: Vec<PartBuf>,
    cur: usize,
    occ: Vec<Occ>,
    prim: u32,
    jseed: u32,
    pub ground_ao: bool,
    pub ao_strength: f32,
    pub sockets: Vec<Socket>,
    pub anim: AnimParams,
}

impl Model {
    pub fn new(seed: u64) -> Model {
        Model {
            parts: vec![PartBuf { name: "main".into(), pivot: Vec3::ZERO, verts: Vec::new(), idx: Vec::new(), prim: Vec::new(), noao: Vec::new() }],
            cur: 0,
            occ: Vec::new(),
            prim: 0,
            jseed: hash_u32(seed as u32 ^ (seed >> 32) as u32),
            ground_ao: true,
            ao_strength: 1.0,
            sockets: Vec::new(),
            anim: AnimParams::default(),
        }
    }

    pub fn part(&mut self, name: &str, pivot: Vec3) -> &mut Model {
        if let Some(i) = self.parts.iter().position(|p| p.name == name) {
            self.cur = i;
            self.parts[i].pivot = pivot;
        } else {
            self.parts.push(PartBuf { name: name.into(), pivot, verts: Vec::new(), idx: Vec::new(), prim: Vec::new(), noao: Vec::new() });
            self.cur = self.parts.len() - 1;
        }
        self
    }

    pub fn socket(&mut self, name: &str, pos: Vec3) {
        self.sockets.push(Socket { name: name.into(), pos: pos.to_array() });
    }

    pub fn add(&mut self, g: Geo, x: Xf, look: Look) -> &mut Model {
        let g = g.xf(x);
        self.add_geo(&g, look);
        self
    }

    pub fn mark(&self) -> usize {
        self.parts[self.cur].verts.len()
    }

    pub fn recolor(&mut self, from: usize, f: impl Fn(Vec3, Vec3) -> Vec3) {
        for v in self.parts[self.cur].verts[from..].iter_mut() {
            let c = f(Vec3::from(v.pos), Vec3::new(v.color[0], v.color[1], v.color[2]));
            v.color = [c.x, c.y, c.z, v.color[3]];
        }
    }

    pub fn add_geo(&mut self, g: &Geo, look: Look) {
        let prim = self.prim;
        self.prim += 1;
        if look.occ && !g.pos.is_empty() {
            self.add_occluders(g, prim);
        }
        let col = look.color;
        let mat = [look.rough, look.metal, look.emit, 1.0];
        let p = &mut self.parts[self.cur];
        if look.smooth {
            let base = p.verts.len() as u32;
            for (pos, n) in g.pos.iter().zip(g.nrm.iter()) {
                p.verts.push(Vertex { pos: pos.to_array(), normal: n.to_array(), color: [col.x, col.y, col.z, 1.0], mat });
                p.prim.push(prim);
                p.noao.push(!look.ao);
            }
            for t in &g.tris {
                let a = g.pos[t[0] as usize];
                let b = g.pos[t[1] as usize];
                let cc = g.pos[t[2] as usize];
                if (b - a).cross(cc - a).length_squared() < 1e-14 {
                    continue;
                }
                p.idx.extend_from_slice(&[base + t[0], base + t[1], base + t[2]]);
            }
        } else {
            for (t, f) in g.tris.iter().zip(g.face.iter()) {
                let a = g.pos[t[0] as usize];
                let b = g.pos[t[1] as usize];
                let cc = g.pos[t[2] as usize];
                let n = (b - a).cross(cc - a);
                if n.length_squared() < 1e-14 {
                    continue;
                }
                let n = n.normalize();
                let h = hash_u32(self.jseed ^ prim.wrapping_mul(7919) ^ f.wrapping_mul(104_729));
                let k = |s: u32| ((hash_u32(h ^ s) >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                let lum = 1.0 + look.jitter * k(1);
                let tint = Vec3::new(1.0 + look.jitter * 0.35 * k(2), 1.0 + look.jitter * 0.35 * k(3), 1.0 + look.jitter * 0.35 * k(4));
                let cc2 = (col * lum * tint).max(Vec3::ZERO);
                let base = p.verts.len() as u32;
                for q in [a, b, cc] {
                    p.verts.push(Vertex { pos: q.to_array(), normal: n.to_array(), color: [cc2.x, cc2.y, cc2.z, 1.0], mat });
                    p.prim.push(prim);
                    p.noao.push(!look.ao);
                }
                p.idx.extend_from_slice(&[base, base + 1, base + 2]);
            }
        }
    }

    pub fn add_mesh(&mut self, mesh: &MeshData, m: glam::Affine3A) {
        let prim = self.prim;
        self.prim += 1;
        let nm = m.matrix3.inverse().transpose();
        let flip = m.matrix3.determinant() < 0.0;
        let mut hull = Geo::new();
        let p = &mut self.parts[self.cur];
        let base = p.verts.len() as u32;
        for v in &mesh.vertices {
            let pos = m.transform_point3(Vec3::from(v.pos));
            let n = Vec3::from(nm * glam::Vec3A::from(Vec3::from(v.normal))).normalize_or_zero();
            let mut w = *v;
            w.pos = pos.to_array();
            w.normal = n.to_array();
            p.verts.push(w);
            p.prim.push(prim);
            p.noao.push(true);
            hull.pos.push(pos);
        }
        for t in mesh.indices.chunks_exact(3) {
            if flip {
                p.idx.extend_from_slice(&[base + t[0], base + t[2], base + t[1]]);
            } else {
                p.idx.extend_from_slice(&[base + t[0], base + t[1], base + t[2]]);
            }
        }
        if !hull.pos.is_empty() {
            self.add_occluders(&hull, prim);
        }
    }

    fn add_occluders(&mut self, g: &Geo, prim: u32) {
        let (lo, hi) = g.bounds();
        let d = (hi - lo).max(Vec3::splat(0.001));
        if d.max_element() < 0.04 {
            return;
        }
        let step = d.min_element().max(d.max_element() / 3.0);
        let n = [(d.x / step).ceil().clamp(1.0, 3.0) as usize, (d.y / step).ceil().clamp(1.0, 3.0) as usize, (d.z / step).ceil().clamp(1.0, 3.0) as usize];
        let cell = Vec3::new(d.x / n[0] as f32, d.y / n[1] as f32, d.z / n[2] as f32);
        let r = 0.5 * (cell.x * cell.y * cell.z).cbrt();
        for i in 0..n[0] {
            for j in 0..n[1] {
                for k in 0..n[2] {
                    let c = lo + cell * Vec3::new(i as f32 + 0.5, j as f32 + 0.5, k as f32 + 0.5);
                    self.occ.push(Occ { c, r, prim });
                }
            }
        }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for p in &self.parts {
            for v in &p.verts {
                let q = Vec3::from(v.pos);
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
        if lo.x > hi.x {
            (Vec3::ZERO, Vec3::ZERO)
        } else {
            (lo, hi)
        }
    }

    pub fn tri_count(&self) -> usize {
        self.parts.iter().map(|p| p.idx.len() / 3).sum()
    }

    fn bake_ao(&mut self) {
        let (lo, hi) = self.bounds();
        let h = (hi.y - lo.y.min(0.0)).max(0.01);
        let hg = (0.3 * h).clamp(0.08, 0.6);
        let ground = self.ground_ao;
        let strength = self.ao_strength;
        let occ = std::mem::take(&mut self.occ);
        for p in self.parts.iter_mut() {
            for (i, v) in p.verts.iter_mut().enumerate() {
                if p.noao[i] {
                    continue;
                }
                let pos = Vec3::from(v.pos);
                let n = Vec3::from(v.normal);
                let prim = p.prim[i];
                let mut vis = 1.0f32;
                for o in &occ {
                    if o.prim == prim {
                        continue;
                    }
                    let d = o.c - pos;
                    let l = d.length();
                    if l < 1e-5 {
                        continue;
                    }
                    if l < o.r * 0.98 {
                        vis *= 1.0 - 0.35 * strength;
                        continue;
                    }
                    let ndl = n.dot(d / l).max(0.0);
                    let rr = (o.r / l).min(1.0);
                    vis *= 1.0 - strength * 0.9 * ndl * rr * rr;
                }
                if ground {
                    let y = pos.y.max(0.0);
                    let mut gk = 0.62 + 0.38 * smoothstep(0.0, hg, y);
                    if n.y < -0.3 {
                        gk *= 0.85 + 0.15 * smoothstep(0.0, hg * 2.0, y);
                    }
                    gk *= 0.9 + 0.1 * smoothstep(0.0, h, y);
                    vis *= 1.0 - (1.0 - gk) * strength;
                }
                v.mat[3] = vis.clamp(0.28, 1.0);
            }
        }
        self.occ = occ;
    }

    pub fn finish(mut self, rig: Rig, collider: ColliderHint, extra_flags: u32, size: Vec3) -> Prefab {
        self.bake_ao();
        let uniform = (size.x - size.y).abs() < 1e-6 && (size.y - size.z).abs() < 1e-6;
        let inv = Vec3::ONE / size;
        let mut parts = Vec::new();
        for p in self.parts.into_iter() {
            if p.idx.is_empty() {
                continue;
            }
            let mut verts = p.verts;
            for v in verts.iter_mut() {
                let q = (Vec3::from(v.pos) - p.pivot) * size;
                v.pos = q.to_array();
                if !uniform {
                    v.normal = (Vec3::from(v.normal) * inv).normalize_or_zero().to_array();
                }
            }
            parts.push(Part { name: p.name, mesh: MeshData { vertices: verts, indices: p.idx }, pivot: p.pivot * size });
        }
        let s_max = size.max_element();
        let s_xz = size.x.max(size.z);
        let collider = match collider {
            ColliderHint::Box { half, center } => ColliderHint::Box { half: half * size, center: center * size },
            ColliderHint::Sphere { radius, center } => ColliderHint::Sphere { radius: radius * s_max, center: center * size },
            ColliderHint::Capsule { half_height, radius, center } => ColliderHint::Capsule { half_height: half_height * size.y, radius: radius * s_xz, center: center * size },
            ColliderHint::Cylinder { half_height, radius, center } => ColliderHint::Cylinder { half_height: half_height * size.y, radius: radius * s_xz, center: center * size },
            ColliderHint::Hull { points } => ColliderHint::Hull { points: points.into_iter().map(|p| p * size).collect() },
            o => o,
        };
        let mut anim = self.anim;
        anim.scale *= size.y;
        let sockets = self.sockets.into_iter().map(|s| Socket { name: s.name, pos: (Vec3::from(s.pos) * size).to_array() }).collect();
        Prefab { parts, collider, rig, flags: flags::DEFAULT | extra_flags, anim, sockets }
    }

    pub fn auto_box(&self) -> ColliderHint {
        let (lo, hi) = self.bounds();
        ColliderHint::Box { half: (hi - lo) * 0.5, center: (hi + lo) * 0.5 }
    }

    pub fn auto_sphere(&self) -> ColliderHint {
        let (lo, hi) = self.bounds();
        let d = hi - lo;
        ColliderHint::Sphere { radius: d.max_element() * 0.5, center: (hi + lo) * 0.5 }
    }

    pub fn auto_capsule(&self) -> ColliderHint {
        let (lo, hi) = self.bounds();
        let d = hi - lo;
        let r = (d.x.min(d.z) * 0.5).min(d.y * 0.5);
        ColliderHint::Capsule { half_height: (d.y * 0.5 - r).max(0.0), radius: r, center: (hi + lo) * 0.5 }
    }

    pub fn auto_cyl(&self, radius: Option<f32>) -> ColliderHint {
        let (lo, hi) = self.bounds();
        let d = hi - lo;
        let r = radius.unwrap_or(d.x.max(d.z) * 0.5);
        ColliderHint::Cylinder { half_height: d.y * 0.5, radius: r, center: Vec3::new(0.0, (hi.y + lo.y) * 0.5, 0.0) }
    }
}

pub struct Ctx<'a> {
    pub p: &'a Params,
    pub seed: u64,
    pub rng: Rng,
    pub name: String,
}

impl<'a> Ctx<'a> {
    pub fn new(name: &str, p: &'a Params) -> Ctx<'a> {
        let seed = p.get("seed").and_then(|v| v.as_f64()).map(|v| v as i64 as u64).unwrap_or(0);
        Ctx { p, seed, rng: Rng::new(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ hash_str(name)), name: name.into() }
    }
    pub fn model(&self) -> Model {
        Model::new(self.seed ^ hash_str(&self.name))
    }
    pub fn f(&self, key: &str, d: f32) -> f32 {
        self.p.get(key).and_then(|v| v.as_f64()).map(|v| v as f32).unwrap_or(d)
    }
    pub fn i(&self, key: &str, d: i64) -> i64 {
        self.p.get(key).and_then(|v| v.as_f64()).map(|v| v.round() as i64).unwrap_or(d)
    }
    pub fn b(&self, key: &str, d: bool) -> bool {
        self.p.get(key).and_then(|v| v.as_bool().or_else(|| v.as_f64().map(|x| x != 0.0))).unwrap_or(d)
    }
    pub fn s(&self, key: &str) -> Option<&str> {
        self.p.get(key).and_then(|v| v.as_str())
    }
    pub fn has(&self, key: &str) -> bool {
        self.p.contains_key(key)
    }
    pub fn col(&self, key: &str, d: u32) -> Vec3 {
        self.p.get(key).and_then(json_color).unwrap_or_else(|| c(d))
    }
    pub fn col_opt(&self, key: &str) -> Option<Vec3> {
        self.p.get(key).and_then(json_color)
    }
    pub fn size(&self) -> Vec3 {
        match self.p.get("size").or_else(|| self.p.get("scale")) {
            Some(v) => json_vec3(v).map(|v| v.max(Vec3::splat(0.001))).unwrap_or(Vec3::ONE),
            None => Vec3::ONE,
        }
    }
    pub fn variant(&self, n: usize) -> usize {
        match self.p.get("variant") {
            Some(v) => v.as_f64().map(|x| (x.max(0.0) as usize) % n.max(1)).unwrap_or(0),
            None => (self.seed as usize) % n.max(1),
        }
    }
}

pub fn json_color(v: &serde_json::Value) -> Option<Vec3> {
    if let Some(s) = v.as_str() {
        return parse_color(s).map(Vec3::from);
    }
    if let Some(a) = v.as_array() {
        if a.len() >= 3 {
            let x: Vec<f32> = a.iter().take(3).map(|e| e.as_f64().unwrap_or(0.0) as f32).collect();
            let k = if x.iter().any(|&q| q > 1.0) { 255.0 } else { 1.0 };
            return Some(Vec3::new(
                playset_scene::srgb_to_linear((x[0] / k).clamp(0.0, 1.0)),
                playset_scene::srgb_to_linear((x[1] / k).clamp(0.0, 1.0)),
                playset_scene::srgb_to_linear((x[2] / k).clamp(0.0, 1.0)),
            ));
        }
    }
    None
}

pub fn json_vec3(v: &serde_json::Value) -> Option<Vec3> {
    if let Some(x) = v.as_f64() {
        return Some(Vec3::splat(x as f32));
    }
    if let Some(a) = v.as_array() {
        let x: Vec<f32> = a.iter().map(|e| e.as_f64().unwrap_or(0.0) as f32).collect();
        return match x.len() {
            1 => Some(Vec3::splat(x[0])),
            2 => Some(Vec3::new(x[0], x[1], x[0])),
            n if n >= 3 => Some(Vec3::new(x[0], x[1], x[2])),
            _ => None,
        };
    }
    if let Some(o) = v.as_object() {
        let g = |k: &str| o.get(k).and_then(|e| e.as_f64()).map(|e| e as f32);
        if let (Some(x), Some(y), Some(z)) = (g("x"), g("y"), g("z")) {
            return Some(Vec3::new(x, y, z));
        }
    }
    None
}
