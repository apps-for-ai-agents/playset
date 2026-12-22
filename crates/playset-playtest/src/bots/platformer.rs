use super::{alive_targets, goals, xz, Bot, Ctx, GiveUp, Progress};
use crate::nav::{Edge, Link};
use crate::sim::Obs;
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;

pub struct Platformer {
    pub rolling: bool,
    given_up: Vec<u32>,
    visited_goal: Vec<u32>,
    progress: Progress,
    air_edge: Option<Edge>,
    jump_hold: u32,
    jump_offset: f32,
    push_still: f32,
    hesitate: f32,
    last_jump: f32,
    goal_wait: f32,
    last_ground: Vec3,
    no_path: f32,
    learned: f32,
    falling: bool,
    ride_wait: f32,
}

impl Platformer {
    pub fn new(rolling: bool) -> Platformer {
        Platformer {
            rolling,
            given_up: Vec::new(),
            visited_goal: Vec::new(),
            progress: Progress::new(),
            air_edge: None,
            jump_hold: 0,
            jump_offset: 0.0,
            push_still: 0.0,
            hesitate: 0.0,
            last_jump: -10.0,
            goal_wait: 0.0,
            last_ground: Vec3::ZERO,
            no_path: 0.0,
            learned: 0.0,
            falling: false,
            ride_wait: 0.0,
        }
    }

    fn pick(&self, obs: &Obs, world: &World, pos: Vec3, ctx: &Ctx) -> Option<(u32, Vec3, Vec3, String)> {
        let skip_far = match ctx.skill.decide_frames {
            d if d >= 20 => 14.0,
            d if d >= 10 => 30.0,
            _ => f32::MAX,
        };
        let goal = goals(obs).find(|g| !self.given_up.contains(&g.id) && !self.visited_goal.contains(&g.id));
        let mut best: Option<(f32, u32, Vec3, Vec3, String)> = None;
        for e in alive_targets(obs, &self.given_up) {
            let d = (e.pos - pos).length() + (e.pos.y - pos.y).max(0.0) * 2.0;
            if goal.is_some() && d > skip_far {
                continue;
            }
            if best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, e.id, e.pos, e.half, e.label()));
            }
        }
        if let Some(b) = best {
            return Some((b.1, b.2, b.3, b.4));
        }
        if let Some(g) = goal {
            return Some((g.id, g.pos, g.half, g.label()));
        }
        if !self.visited_goal.is_empty() {
            let g = goals(obs).find(|g| !self.given_up.contains(&g.id))?;
            return Some((g.id, g.pos, g.half, g.label()));
        }
        let _ = world;
        None
    }
}

impl Bot for Platformer {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        let now = seen.time;
        let pos = me.pos;
        let feet = Vec3::new(pos.x, me.bottom(), pos.z);
        let caps = world.caps.clone();
        if me.grounded {
            self.last_ground = pos;
            self.falling = false;
        } else if !self.falling && pos.y < self.last_ground.y - 5.0 {
            self.falling = true;
            self.learned = (self.learned + 0.3).min(0.9);
        }
        if self.hesitate > 0.0 {
            self.hesitate -= ctx.dt;
            return input;
        }
        if me.grounded && ctx.skill.hesitate_per_s > 0.0 && ctx.rng.chance(ctx.skill.hesitate_per_s * ctx.dt) {
            self.hesitate = ctx.rng.range(0.15, 0.5);
        }
        let sticky = self.progress.target.and_then(|id| seen.ent(id)).filter(|e| !self.given_up.contains(&e.id) && !self.visited_goal.contains(&e.id)).map(|e| (e.id, e.pos, e.half, e.label()));
        let Some((tid, tpos, thalf, tname)) = sticky.or_else(|| self.pick(seen, world, pos, ctx)) else {
            return input;
        };
        self.progress.set(Some(tid), now);
        let is_goal = goals(seen).any(|g| g.id == tid);
        if is_goal && (tpos - pos).length() < (thalf.length() + me.half.length() + 0.3) {
            self.goal_wait += ctx.dt;
            if self.goal_wait > 1.0 {
                self.visited_goal.push(tid);
                self.goal_wait = 0.0;
            }
        } else {
            self.goal_wait = 0.0;
        }
        let mut aim_point = tpos;
        let mut want_jump = false;
        let cur = world.standing_on(seen, feet);
        let mut hold = false;
        let mut dist_metric = (tpos - pos).length();
        if let (Some(c), Some(s)) = (caps.as_ref(), cur) {
            if me.grounded {
                self.air_edge = None;
                let touch = world.nav.touch_set(tpos, thalf, me.half, c);
                if touch.contains(&s) {
                    aim_point = tpos;
                    let above = tpos.y - thalf.y - feet.y;
                    if above > me.half.y * 1.6 && xz(tpos - pos).length() < 0.7 + self.jump_offset {
                        want_jump = true;
                    }
                } else if let Some(path) = world.nav.path(s, &touch) {
                    dist_metric = path.iter().map(|e| e.cost).sum::<f32>() + (path.last().map(|e| e.to_pt).unwrap_or(pos) - tpos).length();
                    if let Some(e) = path.first() {
                        match e.kind {
                            Link::Walk => {
                                let pts: Vec<Vec3> = path.iter().take_while(|e| e.kind == Link::Walk).take(60).map(|e| e.to_pt).collect();
                                let k = super::marble::straight_end(pos, &pts, 0.5);
                                aim_point = pts[k];
                                if k + 1 < pts.len() || path.len() > pts.len() {
                                    aim_point = pos + (aim_point - pos).normalize_or_zero() * (aim_point - pos).length().max(2.0);
                                }
                            }
                            Link::Ride => {
                                let aligned = |a: Vec3, b: Vec3| (a.y - b.y).abs() < 0.35 && xz(a - b).length() < 0.6;
                                if let Some(m) = world.nav.surfaces[s].mover {
                                    let top = world.mover_top_now(seen, m).unwrap_or(e.station);
                                    if aligned(top, e.station) {
                                        aim_point = e.to_pt;
                                        if e.hop {
                                            want_jump = true;
                                            self.air_edge = Some(e.clone());
                                        }
                                    } else {
                                        aim_point = top;
                                        hold = true;
                                    }
                                } else if let Some(m) = world.nav.surfaces[e.to].mover {
                                    let top = world.mover_top_now(seen, m).unwrap_or(e.station);
                                    if xz(e.from_pt - pos).length() > 0.6 {
                                        aim_point = e.from_pt;
                                    } else if aligned(top, e.station) {
                                        aim_point = top + (e.to_pt - e.station);
                                        if e.hop {
                                            want_jump = true;
                                            self.air_edge = Some(Edge { to_pt: aim_point, ..e.clone() });
                                        }
                                    } else {
                                        aim_point = e.from_pt;
                                        hold = true;
                                    }
                                }
                            }
                            Link::Jump | Link::Drop => {
                                let dir = xz(e.to_pt - e.from_pt).normalize_or_zero();
                                let to_take = xz(e.from_pt - pos);
                                let along = to_take.dot(dir);
                                let lateral = (to_take - dir * along).length();
                                let lag = ctx.skill.motor_frames as f32 * ctx.dt * if ctx.skill.sees_course { 1.0 } else { 0.5 };
                                let trigger = 0.35 + self.learned + self.jump_offset.clamp(-0.3, 0.9) + xz(me.vel).dot(dir).max(0.0) * lag;
                                if lateral > 0.5 || along > 2.5 {
                                    let runup = if e.kind == Link::Jump && e.gap > 1.0 { e.from_pt - dir * 1.5 } else { e.from_pt };
                                    aim_point = if xz(runup - pos).length() < 0.5 || along < 1.6 { e.from_pt } else { runup };
                                } else {
                                    aim_point = e.to_pt;
                                    if along <= trigger && (e.kind == Link::Jump || e.gap > 0.6) {
                                        want_jump = true;
                                        self.air_edge = Some(e.clone());
                                    }
                                }
                            }
                        }
                    }
                } else {
                    aim_point = tpos;
                    self.no_path += ctx.dt;
                }
            } else if let Some(e) = &self.air_edge {
                aim_point = e.to_pt;
            }
        }
        if hold {
            self.ride_wait += ctx.dt;
            let cycle = world.movers.iter().map(|m| m.cycle()).fold(0.0f32, f32::max);
            if self.ride_wait < cycle * 3.0 + 4.0 {
                self.progress.best_at = now;
            }
        } else {
            self.ride_wait = 0.0;
        }
        let stalled = self.progress.update(dist_metric, now);
        if stalled > 8.0 || self.no_path > 5.0 {
            self.no_path = 0.0;
            ctx.gave_up.push(GiveUp { target: tid, name: tname, target_pos: tpos, at: self.last_ground, time: now, closest: self.progress.best.min(dist_metric) });
            self.given_up.push(tid);
            self.progress.set(None, now);
            return input;
        }
        let to = xz(aim_point - pos);
        let dist = to.length();
        let mut dir = if dist > 1e-3 { to / dist } else { Vec3::ZERO };
        if ctx.skill.aim_noise_deg > 0.0 {
            dir = super::rotate_y(dir, (ctx.rng.normal() * ctx.skill.aim_noise_deg * 0.3).to_radians());
        }
        let speed = caps.as_ref().map(|c| c.run_speed).unwrap_or(6.0).max(0.1);
        let vel = xz(me.vel);
        let mag = if me.grounded { (dist / (speed * 0.25)).clamp(0.25, 1.0) } else { 1.0 };
        let mut want = if hold && dist < 0.35 { Vec3::ZERO } else { dir * mag };
        if !me.grounded {
            let corr = (dir * speed * mag - vel) / speed;
            want = (dir * mag + corr * 0.5).clamp_length_max(1.0);
        }
        if me.grounded && want.length() > 0.5 && vel.length() < speed * 0.08 {
            self.push_still += ctx.dt;
        } else {
            self.push_still = 0.0;
        }
        if self.push_still > 0.5 && !self.rolling {
            want_jump = true;
            self.push_still = 0.0;
        }
        let can_jump = caps.as_ref().map(|c| c.jump_height > 0.0).unwrap_or(true);
        if want_jump && can_jump && me.grounded && now - self.last_jump > 0.25 {
            self.jump_hold = 120;
            self.last_jump = now;
            ctx.jumps += 1;
            self.jump_offset = ctx.rng.normal() * ctx.skill.jump_error;
        }
        if self.jump_hold > 0 {
            input.jump = true;
            self.jump_hold -= 1;
            if !me.grounded && me.vel.y < 0.0 {
                self.jump_hold = 0;
            }
        }
        input.move_dir = seen.to_input(want);
        input
    }
}
