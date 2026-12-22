use glam::{Mat4, Vec3};
use playset_scene::MeshData;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub mesh: MeshData,
    pub pivot: Vec3,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefab {
    pub parts: Vec<Part>,
    pub collider: ColliderHint,
    pub rig: Rig,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimState {
    pub time: f32,
    pub speed: f32,
    pub vertical_speed: f32,
    pub grounded: bool,
    pub turn: f32,
    pub action: f32,
}

pub fn prefab_names() -> Vec<&'static str> {
    Vec::new()
}

pub fn prefab(_name: &str, _params: &Params) -> Option<Prefab> {
    None
}

pub fn animate(_rig: Rig, _part: &str, _state: &AnimState) -> Mat4 {
    Mat4::IDENTITY
}
