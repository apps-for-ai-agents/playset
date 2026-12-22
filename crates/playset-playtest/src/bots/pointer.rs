use super::{enemies, Bot, Ctx};
use crate::sim::Obs;
use crate::world::{World, SPOT, TARGET};
use glam::Vec3;
use playset_scene::{Camera, Input};

pub const ASPECT: f32 = 16.0 / 9.0;

pub fn project(cam: &Camera, p: Vec3) -> Option<[f32; 2]> {
    let eye = Vec3::from(cam.eye);
    let f = (Vec3::from(cam.target) - eye).normalize_or_zero();
    let r = f.cross(Vec3::from(cam.up)).normalize_or_zero();
    let u = r.cross(f);
    let v = p - eye;
    let (x, y, z) = (v.dot(r), v.dot(u), v.dot(f));
    let (nx, ny) = if cam.ortho_height > 0.0 {
        let h = cam.ortho_height * 0.5;
        (x / (h * ASPECT), y / h)
    } else {
        if z <= cam.near {
            return None;
        }
        let t = (cam.fov_y * 0.5).tan();
        (x / (z * t * ASPECT), y / (z * t))
    };
    if nx.abs() > 1.0 || ny.abs() > 1.0 {
        return None;
    }
    Some([(nx + 1.0) * 0.5, (1.0 - ny) * 0.5])
}

#[derive(Default)]
pub struct Pointer {
    cool: u32,
    down: u32,
    spot_i: usize,
}

impl Bot for Pointer {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(cam) = seen.camera.as_ref() else { return input };
        if self.down > 0 {
            self.down -= 1;
            input.pointer_down = true;
        }
        if self.cool > 0 {
            self.cool -= 1;
            return input;
        }
        let goal = world.goals.first().map(|g| g.pos).unwrap_or(Vec3::ZERO);
        let mut pick: Option<Vec3> = seen
            .entities
            .iter()
            .filter(|e| e.has_any(TARGET))
            .chain(enemies(seen))
            .min_by(|a, b| (a.pos - goal).length().partial_cmp(&(b.pos - goal).length()).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.pos);
        if pick.is_none() || ctx.rng.chance(0.5) {
            let spots: Vec<Vec3> = seen.entities.iter().filter(|e| e.has_any(SPOT)).map(|e| e.pos).collect();
            if !spots.is_empty() {
                self.spot_i = (self.spot_i + 1) % spots.len();
                pick = Some(spots[self.spot_i]);
            }
        }
        if let Some(p) = pick.and_then(|p| project(cam, p)) {
            let e = ctx.skill.click_error;
            input.pointer = Some([(p[0] + ctx.rng.normal() * e).clamp(0.0, 1.0), (p[1] + ctx.rng.normal() * e).clamp(0.0, 1.0)]);
            input.pointer_down = true;
            self.down = 2;
            self.cool = ctx.skill.decide_frames * 3;
        }
        input
    }
}
