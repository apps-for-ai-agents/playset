use glam::{Mat4, Vec3};
use playset_scene::MeshData;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod composite;
pub mod geo;
pub mod model;
mod prefabs;
pub mod rig;
pub mod util;

pub use composite::{composite, composite_report, Composite, SHAPES};
pub use rig::{animate_with, pose};

pub type Params = BTreeMap<String, serde_json::Value>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ColliderHint {
    None,
    Box { half: Vec3, center: Vec3 },
    Sphere { radius: f32, center: Vec3 },
    Capsule { half_height: f32, radius: f32, center: Vec3 },
    Cylinder { half_height: f32, radius: f32, center: Vec3 },
    Convex,
    TriMesh,
    Hull { points: Vec<Vec3> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rig {
    None,
    Biped,
    Quadruped,
    Vehicle,
    Flyer,
    Spinner,
    Bobber,
    Swayer,
    Swimmer,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub mesh: MeshData,
    pub pivot: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimParams {
    pub scale: f32,
    pub stride: f32,
    pub wheel_radius: f32,
    pub run_speed: f32,
    pub flap_rate: f32,
    pub spin_rate: f32,
    pub bob: f32,
}

impl Default for AnimParams {
    fn default() -> Self {
        AnimParams { scale: 1.0, stride: 0.9, wheel_radius: 0.3, run_speed: 4.5, flap_rate: 11.0, spin_rate: 2.0, bob: 0.1 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Socket {
    pub name: String,
    pub pos: [f32; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefab {
    pub parts: Vec<Part>,
    pub collider: ColliderHint,
    pub rig: Rig,
    pub flags: u32,
    pub anim: AnimParams,
    pub sockets: Vec<Socket>,
}

impl Prefab {
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for p in &self.parts {
            for v in &p.mesh.vertices {
                let q = Vec3::from(v.pos) + p.pivot;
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
        self.parts.iter().map(|p| p.mesh.indices.len() / 3).sum()
    }

    pub fn merged(&self) -> MeshData {
        let mut out = MeshData::default();
        for p in &self.parts {
            let base = out.vertices.len() as u32;
            for v in &p.mesh.vertices {
                let mut w = *v;
                w.pos = (Vec3::from(v.pos) + p.pivot).to_array();
                out.vertices.push(w);
            }
            out.indices.extend(p.mesh.indices.iter().map(|i| i + base));
        }
        out
    }

    pub fn socket(&self, name: &str) -> Option<Vec3> {
        self.sockets.iter().find(|s| s.name == name).map(|s| Vec3::from(s.pos))
    }

    pub fn pose(&self, state: &AnimState) -> Vec<Mat4> {
        rig::pose(self, state)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimState {
    pub time: f32,
    pub speed: f32,
    pub vertical_speed: f32,
    pub grounded: bool,
    pub turn: f32,
    pub action: f32,
    #[serde(default)]
    pub distance: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PrefabInfo {
    pub name: &'static str,
    pub category: &'static str,
    pub about: &'static str,
    pub params: &'static str,
}

pub fn prefab_names() -> Vec<&'static str> {
    prefabs::REGISTRY.iter().map(|(i, _)| i.name).collect()
}

pub fn prefab_info() -> Vec<PrefabInfo> {
    prefabs::REGISTRY.iter().map(|(i, _)| *i).collect()
}

pub fn prefab_aliases() -> &'static [(&'static str, &'static str)] {
    prefabs::ALIASES
}

pub fn resolve_name(name: &str) -> Option<&'static str> {
    let n = name.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    if let Some((i, _)) = prefabs::REGISTRY.iter().find(|(i, _)| i.name == n) {
        return Some(i.name);
    }
    prefabs::ALIASES.iter().find(|(a, _)| *a == n).map(|(_, t)| *t)
}

pub fn prefab(name: &str, params: &Params) -> Option<Prefab> {
    let n = resolve_name(name)?;
    let (_, f) = prefabs::REGISTRY.iter().find(|(i, _)| i.name == n)?;
    let mut ctx = model::Ctx::new(n, params);
    Some(f(&mut ctx))
}

pub fn suggest(name: &str) -> Vec<&'static str> {
    let n = name.to_ascii_lowercase();
    let mut v: Vec<(usize, &'static str)> = prefabs::REGISTRY
        .iter()
        .map(|(i, _)| i.name)
        .chain(prefabs::ALIASES.iter().map(|(a, _)| *a))
        .map(|k| (edit_distance(&n, k), k))
        .collect();
    v.sort();
    v.into_iter().take(4).map(|(_, k)| resolve_name(k).unwrap_or(k)).collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

pub fn animate(rig: Rig, part: &str, state: &AnimState) -> Mat4 {
    rig::animate_with(rig, part, state, &AnimParams::default())
}

pub fn water(width: f32, depth: f32, cells: u32, color: Option<[f32; 3]>) -> Prefab {
    prefabs::water_prefab(width, depth, cells, color.map(Vec3::from))
}
