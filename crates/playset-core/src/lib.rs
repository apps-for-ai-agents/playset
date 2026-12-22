use playset_scene::{AudioCmd, Frame, Input, MeshData, MeshId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub frame: u64,
    pub time: f32,
    pub won: bool,
    pub lost: bool,
    pub message: String,
    pub score: f64,
}

pub struct Core {
    pub status: Status,
    pub seed: u64,
}

impl Core {
    pub fn new(seed: u64) -> Self {
        Core { status: Status::default(), seed }
    }
    pub fn set_input(&mut self, _input: &Input) {}
    pub fn step(&mut self, dt: f32) {
        self.status.frame += 1;
        self.status.time += dt;
    }
    pub fn frame(&self) -> Frame {
        Frame::default()
    }
    pub fn take_new_meshes(&mut self) -> Vec<(MeshId, MeshData)> {
        Vec::new()
    }
    pub fn take_audio(&mut self) -> Vec<AudioCmd> {
        Vec::new()
    }
}
