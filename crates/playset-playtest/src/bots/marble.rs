use super::{alive_targets, goals, in_view, xz, Bot, Ctx, GiveUp, Progress};
use crate::nav::Link;
use crate::sim::Obs;
use crate::skill::Wander;
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;

#[derive(Default)]
pub struct Marble {
    given_up: Vec<u32>,
    visited: Vec<u32>,
    progress: Progress,
    hold_jump: u32,
    seen: Vec<(Vec3, f32)>,
    wobble: Option<Wander>,
}

pub fn straight_end(from: Vec3, pts: &[Vec3], tol: f32) -> usize {
    let a = xz(from);
    let mut best = 0;
    for k in 0..pts.len() {
        let ab = xz(pts[k]) - a;
        let l = ab.length();
        if l < 0.1 {
            best = k;
            continue;
        }
        let n = ab / l;
        let ok = pts[..k].iter().all(|q| {
            let v = xz(*q) - a;
            (v - n * v.dot(n)).length() <= tol && v.dot(n) >= -0.5
        });
        if ok {
            best = k;
        } else {
            break;
        }
    }
    best
}

impl Marble {
    fn knows(&mut self, p: Vec3, seen: &Obs, now: f32, react: f32, all: bool) -> bool {
        if all {
            return true;
        }
        if let Some(s) = self.seen.iter().find(|s| (s.0 - p).length() < 2.0) {
            return now - s.1 >= react;
        }
        if seen.camera.as_ref().is_some_and(|c| in_view(c, p, 0.05)) {
            self.seen.push((p, now));
        }
        false
    }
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
        let caps = world.caps.clone();
        let vmax = caps.as_ref().map(|c| c.top_speed).unwrap_or(8.0).max(1.0);
        let accel = caps.as_ref().map(|c| c.accel).unwrap_or(10.0).max(1.0);
        let grav = caps.as_ref().map(|c| c.gravity).unwrap_or(9.81).max(1.0);
        let feet = Vec3::new(pos.x, me.bottom(), pos.z);
        let mut pts: Vec<Vec3> = Vec::new();
        let mut gap: Option<(usize, f32, bool)> = None;
        let mut jump_edge = false;
        if let (Some(c), Some(s)) = (world.caps.as_ref(), world.nav.surface_at(feet)) {
            let touch = world.nav.touch_set(tpos, thalf, me.half, c);
            if !touch.contains(&s) {
                if let Some(path) = world.nav.path(s, &touch) {
                    let speed = xz(me.vel).length();
                    if let Some(e) = path.iter().take(4).find(|e| e.kind != Link::Walk) {
                        let dir = xz(e.to_pt - e.from_pt).normalize_or_zero();
                        let rel = xz(pos - e.from_pt);
                        let along = rel.dot(dir);
                        let lateral = (rel - dir * along).length();
                        jump_edge = e.kind == Link::Jump && along > -(0.8f32).max(speed * 0.08) && along < 1.0 && lateral < 2.0;
                    }
                    for e in path.iter().take(80) {
                        if e.kind == Link::Walk {
                            pts.push(e.to_pt);
                        } else {
                            if gap.is_none() {
                                let h = (-e.rise).max(0.2);
                                let need = if e.kind == Link::Drop { (e.gap + 1.0) / (2.0 * h / grav).sqrt() } else { vmax };
                                gap = Some((pts.len(), need.min(vmax), e.kind == Link::Jump));
                            }
                            pts.push(e.from_pt);
                            pts.push(e.to_pt);
                        }
                    }
                }
            }
        } else if let Some(path) = world.grid.path(pos, tpos) {
            pts.extend(path.iter().take(40).copied());
        }
        pts.push(tpos);
        let limit = gap.map(|g| g.0).unwrap_or(pts.len() - 1).min(pts.len() - 1);
        let k1 = straight_end(pos, &pts[..=limit], 0.8);
        let mut aim = pts[k1];
        let mut to_end = xz(aim - pos).length();
        let react = ctx.skill.reaction_frames as f32 / 60.0;
        let all = ctx.skill.sees_course;
        let mut end_speed = vmax * 0.5;
        let mut floor_speed = 0.0f32;
        if let Some((gi, need, _)) = gap.filter(|g| g.0 == k1) {
            if to_end < 1.5 && gi + 1 < pts.len() {
                aim = pts[gi + 1];
                to_end = 0.0;
            }
            if self.knows(pts[gi], seen, now, react, all) {
                end_speed = need.max(vmax * 0.6);
                floor_speed = need;
            } else {
                end_speed = vmax;
            }
        } else if k1 + 1 < pts.len() {
            let rest = &pts[k1 + 1..];
            let k2 = straight_end(pts[k1], rest, 0.8);
            let d1 = xz(pts[k1] - pos).normalize_or_zero();
            let d2 = xz(rest[k2] - pts[k1]).normalize_or_zero();
            let ang = d1.dot(d2).clamp(-1.0, 1.0).acos();
            end_speed = if self.knows(pts[k1], seen, now, react, all) { vmax * (1.0 - ang / std::f32::consts::PI * 1.4).clamp(0.25, 1.0) } else { vmax };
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
        let brake = accel * ctx.skill.brake_late;
        let v_des_mag = (end_speed * end_speed + 2.0 * brake * to_end).sqrt().min(vmax).max(floor_speed);
        let wob = self.wobble.get_or_insert_with(|| Wander::new(ctx.skill.steer_sigma_deg.to_radians(), 0.6)).step(&mut ctx.rng, ctx.dt);
        let mut dir = xz(aim - pos).normalize_or_zero();
        dir = super::rotate_y(dir, wob + (ctx.rng.normal() * ctx.skill.aim_noise_deg * 0.2).to_radians());
        let v_des = dir * v_des_mag;
        let err = v_des - xz(me.vel);
        let cmd = (err * ctx.skill.gain / (vmax * 0.35)).clamp_length_max(1.0);
        input.move_dir = seen.to_input(cmd);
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
