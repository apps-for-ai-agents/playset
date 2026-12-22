use super::{Bot, Ctx};
use crate::sim::{move_input, Obs};
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;
use std::collections::HashMap;

#[derive(Default)]
pub struct Monkey {
    dir: Vec3,
    hold: f32,
    visits: HashMap<(i32, i32), u32>,
    buttons: (bool, bool, bool, bool),
    pointer: Option<[f32; 2]>,
}

impl Bot for Monkey {
    fn act(&mut self, seen: &Obs, _world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let me = seen.player_ent();
        if let Some(p) = me {
            let key = ((p.pos.x / 2.0).floor() as i32, (p.pos.z / 2.0).floor() as i32);
            *self.visits.entry(key).or_insert(0) += 1;
        }
        self.hold -= ctx.dt;
        if self.hold <= 0.0 {
            self.hold = ctx.rng.range(0.2, 2.0);
            let mut best = (u32::MAX, Vec3::X);
            if let (Some(p), true) = (me, ctx.rng.chance(0.6)) {
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let q = p.pos + d * 4.0;
                    let v = *self.visits.get(&((q.x / 2.0).floor() as i32, (q.z / 2.0).floor() as i32)).unwrap_or(&0);
                    if v < best.0 {
                        best = (v, d);
                    }
                }
                self.dir = best.1;
            } else {
                let a = ctx.rng.range(0.0, std::f32::consts::TAU);
                self.dir = if ctx.rng.chance(0.1) { Vec3::ZERO } else { Vec3::new(a.cos(), 0.0, a.sin()) };
            }
            self.buttons = (ctx.rng.chance(0.35), ctx.rng.chance(0.4), ctx.rng.chance(0.15), ctx.rng.chance(0.1));
            self.pointer = if ctx.rng.chance(0.3) { Some([ctx.rng.f32(), ctx.rng.f32()]) } else { None };
        }
        input.move_dir = move_input(self.dir, seen.camera.as_ref());
        input.jump = self.buttons.0 && ctx.rng.chance(0.5);
        input.fire = self.buttons.1;
        input.action = self.buttons.2 && ctx.rng.chance(0.2);
        input.alt = self.buttons.3;
        input.aim = input.move_dir;
        input.aim_active = self.buttons.1;
        if let Some(p) = self.pointer {
            input.pointer = Some(p);
            input.pointer_down = ctx.rng.chance(0.3);
        }
        input
    }
}
