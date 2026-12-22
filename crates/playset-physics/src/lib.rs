use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

mod character;
mod conv;
mod movers;
mod projectile;
mod reach;
mod shapes;
mod tuning;
mod vehicles;
mod world;

pub use projectile::ProjectileDesc;
pub use reach::{capabilities, capabilities_with, Reach};
pub use shapes::{convex_from_mesh, heightfield_from_fn, trimesh_from_mesh};
pub use tuning::{
    FlyerTuning, KartTuning, MarbleTuning, MoverTuning, PlatformerTuning, Tuning,
};
pub use world::{JointDesc, JointId, PhysicsWorld, ShapeHit};

pub const STEP: f32 = 1.0 / 60.0;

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
    Compound { parts: Vec<(Shape, Vec3, Quat)> },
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

impl ControllerDesc {
    pub fn default_for(name: &str) -> Option<ControllerDesc> {
        Some(match name {
            "platformer" => ControllerDesc::Platformer { speed: 7.0, jump_height: 2.2, air_control: 0.65 },
            "kart" => ControllerDesc::Kart { top_speed: 22.0, accel: 18.0, turn: 2.6, drift: true },
            "marble" => ControllerDesc::Marble { torque: 14.0, max_speed: 14.0, jump_height: 1.6 },
            "twinstick" => ControllerDesc::TwinStick { speed: 7.5, dash: 4.5 },
            "topdown" => ControllerDesc::TopDown { speed: 5.5 },
            "flyer" => ControllerDesc::Flyer { speed: 18.0, turn: 1.6 },
            _ => return None,
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            ControllerDesc::Platformer { .. } => "platformer",
            ControllerDesc::Kart { .. } => "kart",
            ControllerDesc::Marble { .. } => "marble",
            ControllerDesc::TwinStick { .. } => "twinstick",
            ControllerDesc::TopDown { .. } => "topdown",
            ControllerDesc::Flyer { .. } => "flyer",
        }
    }

    pub fn is_vehicle(&self) -> bool {
        matches!(self, ControllerDesc::Kart { .. } | ControllerDesc::Flyer { .. })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ControlInput {
    pub move_dir: Vec3,
    pub aim: Vec3,
    pub jump: bool,
    pub jump_held: bool,
    pub alt: bool,
}

pub fn stick_to_move(ctrl: &ControllerDesc, stick: [f32; 2], camera_yaw: f32) -> Vec3 {
    let sx = stick[0].clamp(-1.0, 1.0);
    let sy = stick[1].clamp(-1.0, 1.0);
    match ctrl {
        ControllerDesc::Kart { .. } => Vec3::new(sx, 0.0, sy),
        ControllerDesc::Flyer { .. } => Vec3::new(sx, sy, 0.0),
        _ => {
            let fwd = Vec3::new(camera_yaw.sin(), 0.0, camera_yaw.cos());
            let right = fwd.cross(Vec3::Y);
            let v = fwd * sy + right * sx;
            if v.length() > 1.0 {
                v.normalize()
            } else {
                v
            }
        }
    }
}

pub fn yaw_of(dir: Vec3) -> f32 {
    dir.x.atan2(dir.z)
}

pub fn yaw_dir(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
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
    pub facing: f32,
    pub steer: f32,
    pub drift_level: u8,
    pub drift_dir: f32,
    pub dashing: bool,
    pub dash_ready: bool,
    pub invulnerable: bool,
    pub air_jumps_left: u8,
    pub wall_hit: f32,
    pub wall_normal: Vec3,
    pub surface: Surface,
    pub on_platform: bool,
    pub skidding: bool,
    pub throttle: f32,
    pub aim: f32,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Group {
    #[default]
    World,
    Player,
    Enemy,
    Projectile,
    Pickup,
    Trigger,
}

impl Group {
    pub const ALL: [Group; 6] = [Group::World, Group::Player, Group::Enemy, Group::Projectile, Group::Pickup, Group::Trigger];

    pub fn bit(self) -> u32 {
        1 << (self as u32)
    }

    pub fn filter(self) -> u32 {
        let w = Group::World.bit();
        let p = Group::Player.bit();
        let e = Group::Enemy.bit();
        let pr = Group::Projectile.bit();
        let pk = Group::Pickup.bit();
        let t = Group::Trigger.bit();
        match self {
            Group::World => w | p | e | pr | pk | t,
            Group::Player => w | p | e | pr | pk | t,
            Group::Enemy => w | p | e | pr | t,
            Group::Projectile => w | p | e,
            Group::Pickup => w | p,
            Group::Trigger => w | p | e,
        }
    }

    pub fn from_name(s: &str) -> Option<Group> {
        Some(match s {
            "world" => Group::World,
            "player" => Group::Player,
            "enemy" => Group::Enemy,
            "projectile" => Group::Projectile,
            "pickup" => Group::Pickup,
            "trigger" => Group::Trigger,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Default,
    Offroad,
    Boost,
    Ice,
    Bouncy,
}

impl Surface {
    pub fn from_name(s: &str) -> Option<Surface> {
        Some(match s {
            "default" | "road" => Surface::Default,
            "offroad" | "grass" | "sand" | "dirt" => Surface::Offroad,
            "boost" => Surface::Boost,
            "ice" => Surface::Ice,
            "bouncy" | "trampoline" => Surface::Bouncy,
            _ => return None,
        })
    }
}
