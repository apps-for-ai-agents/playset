#![allow(dead_code)]
use glam::{Quat, Vec3};
use playset_physics::*;

pub fn ground(w: &mut PhysicsWorld, min: Vec3, max: Vec3) -> BodyId {
    let c = (min + max) * 0.5;
    let h = (max - min) * 0.5;
    w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: h }, c))
}

pub fn flat() -> PhysicsWorld {
    let mut w = PhysicsWorld::new(Vec3::new(0.0, -9.81, 0.0));
    ground(&mut w, Vec3::new(-200.0, -2.0, -200.0), Vec3::new(200.0, 0.0, 200.0));
    w
}

pub fn spawn(w: &mut PhysicsWorld, ctrl: ControllerDesc, base: Vec3) -> BodyId {
    w.add_controller(ctrl, base, 0.0)
}

pub fn inp(m: Vec3, jump: bool, alt: bool) -> ControlInput {
    ControlInput { move_dir: m, aim: Vec3::ZERO, jump, jump_held: jump, alt }
}

pub fn run(w: &mut PhysicsWorld, id: BodyId, steps: u32, i: ControlInput) -> Vec<ContactEvent> {
    let mut ev = Vec::new();
    for _ in 0..steps {
        w.drive(id, &i);
        ev.extend(w.step(STEP));
    }
    ev
}

pub fn pos(w: &PhysicsWorld, id: BodyId) -> Vec3 {
    w.pose(id).unwrap().0
}

pub fn rot(w: &PhysicsWorld, id: BodyId) -> Quat {
    w.pose(id).unwrap().1
}

pub fn st(w: &PhysicsWorld, id: BodyId) -> ControllerState {
    w.controller_state(id).unwrap()
}

pub fn platformer() -> ControllerDesc {
    ControllerDesc::default_for("platformer").unwrap()
}

pub fn kart() -> ControllerDesc {
    ControllerDesc::default_for("kart").unwrap()
}
