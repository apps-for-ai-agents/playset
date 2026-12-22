use super::{alive_targets, goals, xz, Bot, Ctx, GiveUp, Progress};
use crate::nav::Link;
use crate::sim::{move_input, Obs};
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;

#[derive(Default)]
pub struct Marble {
    given_up: Vec<u32>,
    visited: Vec<u32>,
    progress: Progress,
    hold_jump: u32,
}

impl Bot for Marble {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        let now = seen.time;
        let pos = me.pos;
        let target = alive_targets(seen, &self.given_up)
            .map(|e| (e.id, e.pos, e.half, e.label()))
            .min_by(|a, b| (a.1 - pos).length().partial_cmp(&(b.1 - pos).length()).unwrap_or(std::cmp::Ordering::Equal))
            .or_else(|| goals(seen).find(|g| !self.given_up.contains(&g.id) && !self.visited.contains(&g.id)).map(|g| (g.id, g.pos, g.half, g.label())))
            .or_else(|| goals(seen).find(|g| !self.given_up.contains(&g.id)).map(|g| (g.id, g.pos, g.half, g.label())));
        let Some((tid, tpos, thalf, tname)) = target else { return input };
        self.progress.set(Some(tid), now);
        let feet = Vec3::new(pos.x, me.bottom(), pos.z);
        let mut way = tpos;
        let mut jump_edge = false;
        let mut next_turn = 0.0f32;
        if let (Some(c), Some(s)) = (world.caps.as_ref(), world.nav.surface_at(feet)) {
            let touch = world.nav.touch_set(tpos, thalf, me.half, c);
            if !touch.contains(&s) {
                if let Some(path) = world.nav.path(s, &touch) {
                    if let Some(e) = path.first() {
                        let near_take = xz(e.from_pt - pos).length() < 0.8;
                        way = if near_take || e.kind == Link::Walk { e.to_pt } else { e.from_pt };
                        jump_edge = e.kind == Link::Jump && near_take;
                        if let Some(e2) = path.get(1) {
                            let d1 = xz(e.to_pt - e.from_pt).normalize_or_zero();
                            let d2 = xz(e2.from_pt - e.to_pt).normalize_or_zero();
                            next_turn = 1.0 - d1.dot(d2).max(-1.0);
                        }
                    }
                }
            }
        } else if let Some(path) = world.grid.path(pos, tpos) {
            if let Some(p) = path.first() {
                way = *p;
            }
        }
        let dist_goal = (tpos - pos).length();
        if self.progress.update(dist_goal, now) > 10.0 {
            ctx.gave_up.push(GiveUp { target: tid, name: tname, target_pos: tpos, at: pos, time: now, closest: self.progress.best });
            self.given_up.push(tid);
            return input;
        }
        if goals(seen).any(|g| g.id == tid) && dist_goal < 1.5 {
            self.visited.push(tid);
        }
        let caps = world.caps.clone();
        let vmax = caps.as_ref().map(|c| c.top_speed).unwrap_or(8.0).max(1.0);
        let accel = caps.as_ref().map(|c| c.accel).unwrap_or(10.0).max(1.0);
        let to = xz(way - pos);
        let d = to.length();
        let slow = 1.0 - 0.6 * (next_turn * 0.5).min(1.0);
        let v_des_mag = (2.0 * accel * 0.5 * d).sqrt().min(vmax * slow.max(0.35));
        let mut dir = to.normalize_or_zero();
        dir = super::rotate_y(dir, (ctx.rng.normal() * ctx.skill.aim_noise_deg * 0.4).to_radians());
        let v_des = dir * v_des_mag;
        let err = v_des - xz(me.vel);
        let cmd = (err / (vmax * 0.35)).clamp_length_max(1.0);
        input.move_dir = move_input(cmd, seen.camera.as_ref());
        if jump_edge && me.grounded && caps.as_ref().map(|c| c.jump_height > 0.0).unwrap_or(false) {
            self.hold_jump = 20;
            ctx.jumps += 1;
        }
        if self.hold_jump > 0 {
            self.hold_jump -= 1;
            input.jump = true;
        }
        input
    }
}
