use glam::{Vec2, Vec3};
use playset_physics::ControlInput;

use crate::world::{CtrlKind, EntityId};
use crate::Core;

pub fn kart_input(steer: f32, throttle: f32, drift: bool) -> ControlInput {
    ControlInput { move_dir: Vec3::new(steer.clamp(-1.0, 1.0), 0.0, throttle.clamp(-1.0, 1.0)), aim: Vec3::ZERO, jump: false, jump_held: false, alt: drift }
}

impl Core {
    pub fn move2(&self) -> Vec2 {
        let m = Vec2::from(self.input.move_dir);
        if m.length() > 1.0 {
            m.normalize()
        } else {
            m
        }
    }

    pub fn camera_relative(&self, m: Vec2) -> Vec3 {
        let yaw = self.cam.yaw;
        let fwd = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let right = fwd.cross(Vec3::Y);
        let v = right * m.x + fwd * m.y;
        if v.length() > 1.0 {
            v.normalize()
        } else {
            v
        }
    }

    pub fn pointer_ray(&self, p: [f32; 2]) -> (Vec3, Vec3) {
        let c = &self.last_camera;
        let eye = Vec3::from(c.eye);
        let fwd = (Vec3::from(c.target) - eye).normalize_or(Vec3::NEG_Z);
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(fwd);
        let aspect = self.viewport[0] / self.viewport[1].max(1.0);
        let th = (c.fov_y * 0.5).tan();
        let x = (p[0] * 2.0 - 1.0) * th * aspect;
        let y = (1.0 - p[1] * 2.0) * th;
        (eye, (fwd + right * x + up * y).normalize())
    }

    pub fn aim_world(&self, from: Vec3) -> Option<Vec3> {
        let a = Vec2::from(self.input.aim);
        if self.input.aim_active && a.length() > 0.15 {
            return Some(self.camera_relative(a.normalize()));
        }
        let p = self.input.pointer?;
        let (o, d) = self.pointer_ray(p);
        if d.y.abs() < 1e-4 {
            return None;
        }
        let t = (from.y - o.y) / d.y;
        if t <= 0.0 {
            return None;
        }
        let hit = o + d * t;
        let v = Vec3::new(hit.x - from.x, 0.0, hit.z - from.z);
        if v.length() < 0.05 {
            None
        } else {
            Some(v.normalize())
        }
    }

    pub fn drive_players(&mut self) {
        let ids: Vec<(EntityId, CtrlKind)> = self.store.iter().filter(|e| e.ctrl.is_some() && e.ai.is_none() && !e.dead && e.body_id.is_some()).map(|e| (e.id, e.ctrl.unwrap())).collect();
        let frozen = !self.race_running();
        let m = if frozen { glam::Vec2::ZERO } else { self.move2() };
        let jump_edge = self.input.jump && !self.prev_input.jump && !frozen;
        for (id, kind) in ids {
            let (body, pos, fwd) = {
                let e = self.store.get(id).unwrap();
                (e.body_id.unwrap(), e.pos, e.forward())
            };
            let input = match kind {
                CtrlKind::Kart => {
                    let mut throttle = m.y;
                    if self.input.fire && throttle.abs() < 0.1 && !frozen {
                        throttle = 1.0;
                    }
                    let mut c = kart_input(m.x, throttle, self.input.alt && !frozen);
                    c.jump = jump_edge;
                    c.jump_held = self.input.jump;
                    c
                }
                CtrlKind::Flyer => ControlInput { move_dir: Vec3::new(m.x, m.y, 0.0), aim: fwd, jump: jump_edge, jump_held: self.input.jump, alt: self.input.alt },
                _ => {
                    let dir = self.camera_relative(m);
                    let aim = if kind == CtrlKind::TwinStick { self.aim_world(pos).unwrap_or(if dir.length_squared() > 0.01 { dir.normalize() } else { fwd }) } else { dir };
                    ControlInput { move_dir: dir, aim, jump: jump_edge, jump_held: self.input.jump, alt: self.input.alt }
                }
            };
            self.physics.drive(body, &input);
            if let Some(e) = self.store.get_mut(id) {
                e.driven = true;
            }
        }
    }
}
