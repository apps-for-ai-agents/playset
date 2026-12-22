use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BodyId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyKind {
    Static,
    Dynamic,
    Kinematic,
    Sensor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Box { half: Vec3 },
    Sphere { radius: f32 },
    Capsule { half_height: f32, radius: f32 },
    Cylinder { half_height: f32, radius: f32 },
    Cone { half_height: f32, radius: f32 },
    Convex { points: Vec<Vec3> },
    TriMesh { vertices: Vec<Vec3>, indices: Vec<[u32; 3]> },
    Heightfield { heights: Vec<f32>, rows: usize, cols: usize, size: Vec3 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyDesc {
    pub kind: BodyKind,
    pub shape: Shape,
    pub pos: Vec3,
    pub rot: Quat,
    pub density: f32,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub lock_rotation: bool,
    pub ccd: bool,
    pub gravity_scale: f32,
    pub user: u64,
}

impl BodyDesc {
    pub fn new(kind: BodyKind, shape: Shape, pos: Vec3) -> Self {
        BodyDesc {
            kind,
            shape,
            pos,
            rot: Quat::IDENTITY,
            density: 1.0,
            friction: 0.7,
            restitution: 0.1,
            linear_damping: 0.0,
            angular_damping: 0.1,
            lock_rotation: false,
            ccd: false,
            gravity_scale: 1.0,
            user: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ControllerDesc {
    Platformer { speed: f32, jump_height: f32, air_control: f32 },
    Kart { top_speed: f32, accel: f32, turn: f32, drift: bool },
    Marble { torque: f32, max_speed: f32, jump_height: f32 },
    TwinStick { speed: f32, dash: f32 },
    TopDown { speed: f32 },
    Flyer { speed: f32, turn: f32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ControlInput {
    pub move_dir: Vec3,
    pub aim: Vec3,
    pub jump: bool,
    pub jump_held: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ControllerState {
    pub grounded: bool,
    pub speed: f32,
    pub vertical_speed: f32,
    pub drifting: bool,
    pub boost: f32,
    pub just_jumped: bool,
    pub just_landed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ContactEvent {
    Started { a: BodyId, b: BodyId, impulse: f32, point: Vec3 },
    Stopped { a: BodyId, b: BodyId },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RayHit {
    pub body: BodyId,
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
}

pub struct PhysicsWorld {
    pub gravity: Vec3,
}

impl PhysicsWorld {
    pub fn new(gravity: Vec3) -> Self {
        PhysicsWorld { gravity }
    }
    pub fn add(&mut self, _desc: &BodyDesc) -> BodyId {
        todo!()
    }
    pub fn remove(&mut self, _id: BodyId) {
        todo!()
    }
    pub fn set_controller(&mut self, _id: BodyId, _ctrl: ControllerDesc) {
        todo!()
    }
    pub fn drive(&mut self, _id: BodyId, _input: &ControlInput) {
        todo!()
    }
    pub fn controller_state(&self, _id: BodyId) -> Option<ControllerState> {
        todo!()
    }
    pub fn step(&mut self, _dt: f32) -> Vec<ContactEvent> {
        todo!()
    }
    pub fn pose(&self, _id: BodyId) -> Option<(Vec3, Quat)> {
        todo!()
    }
    pub fn set_pose(&mut self, _id: BodyId, _pos: Vec3, _rot: Quat) {
        todo!()
    }
    pub fn velocity(&self, _id: BodyId) -> Option<Vec3> {
        todo!()
    }
    pub fn set_velocity(&mut self, _id: BodyId, _vel: Vec3) {
        todo!()
    }
    pub fn apply_impulse(&mut self, _id: BodyId, _impulse: Vec3) {
        todo!()
    }
    pub fn raycast(&self, _origin: Vec3, _dir: Vec3, _max: f32, _exclude: Option<BodyId>) -> Option<RayHit> {
        todo!()
    }
    pub fn overlap_sphere(&self, _center: Vec3, _radius: f32) -> Vec<BodyId> {
        todo!()
    }
}
