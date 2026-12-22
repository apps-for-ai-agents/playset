use crate::{BodyId, Group};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectileDesc {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub gravity_scale: f32,
    pub owner: Option<BodyId>,
    pub group: Group,
    pub bounces: u32,
    pub restitution: f32,
    pub lifetime: f32,
    pub mass: f32,
    pub user: u64,
}

impl ProjectileDesc {
    pub fn new(pos: Vec3, vel: Vec3) -> Self {
        ProjectileDesc {
            pos,
            vel,
            radius: 0.1,
            gravity_scale: 0.0,
            owner: None,
            group: Group::Projectile,
            bounces: 0,
            restitution: 0.6,
            lifetime: 5.0,
            mass: 0.2,
            user: 0,
        }
    }
}

pub(crate) struct Projectile {
    pub desc: ProjectileDesc,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub alive: bool,
    pub bounces_left: u32,
    pub hits: u32,
    facing: Vec3,
}

impl Projectile {
    pub fn new(desc: ProjectileDesc) -> Self {
        Projectile {
            pos: desc.pos,
            vel: desc.vel,
            age: 0.0,
            alive: true,
            bounces_left: desc.bounces,
            hits: 0,
            facing: desc.vel.try_normalize().unwrap_or(Vec3::Z),
            desc,
        }
    }

    pub fn pose(&self) -> (Vec3, Quat) {
        let f = self.vel.try_normalize().unwrap_or(self.facing);
        (self.pos, Quat::from_rotation_arc(Vec3::Z, f))
    }
}
