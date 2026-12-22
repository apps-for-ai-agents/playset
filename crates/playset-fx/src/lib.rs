use glam::Vec3;
use playset_scene::Particle;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmitOpts {
    pub color: Option<[f32; 3]>,
    pub scale: f32,
    pub count: Option<u32>,
    pub dir: Option<Vec3>,
}

pub struct Fx {
    pub seed: u64,
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Fx { seed }
    }
    pub fn preset_names() -> &'static [&'static str] {
        &[]
    }
    pub fn emit(&mut self, _preset: &str, _pos: Vec3, _opts: &EmitOpts) -> bool {
        false
    }
    pub fn update(&mut self, _dt: f32) {}
    pub fn particles(&self, _out: &mut Vec<Particle>) {}
}
