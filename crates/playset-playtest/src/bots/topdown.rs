use super::{alive_targets, enemies, goals, xz, Bot, Ctx, GiveUp, Progress};
use crate::sim::Obs;
use crate::world::{World, INTERACT};
use glam::Vec3;
use playset_scene::Input;

#[derive(Default)]
pub struct TopDown {
    done: Vec<u32>,
    presses: Vec<(u32, u32)>,
    given_up: Vec<u32>,
    progress: Progress,
    path: Vec<Vec3>,
    path_for: Option<(u32, Vec3)>,
    action_cool: u32,
    pressed: bool,
    in_reach_at: Option<f32>,
}

pub const THREAT: f32 = 5.0;
pub const ARC_MARGIN_DEG: f32 = 15.0;
pub const REACH_MARGIN: f32 = 0.15;

impl TopDown {
    #[allow(clippy::too_many_arguments)]
    fn fight(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx, w: &crate::sim::WeaponObs, id: u32, at: Vec3, name: String, gap: f32, fwd: Vec3, pos: Vec3) -> Input {
        let mut input = Input::default();
        let now = seen.time;
        self.progress.set(Some(id), now);
        if self.progress.update(gap, now) > 10.0 {
            ctx.gave_up.push(GiveUp { target: id, name, target_pos: at, at: pos, time: now, closest: self.progress.best });
            self.given_up.push(id);
            self.progress = Progress::default();
            return input;
        }
        let noise = (ctx.rng.normal() * ctx.skill.aim_noise_deg).to_radians();
        let dir = super::rotate_y(xz(at - pos).normalize_or(fwd), noise);
        let reach = gap <= w.reach - REACH_MARGIN;
        if !reach {
            self.in_reach_at = None;
            self.pressed = false;
            let replan = match self.path_for {
                Some((pid, p)) => pid != id || (p - at).length() > 1.0 || self.path.is_empty(),
                None => true,
            };
            if replan {
                self.path = world.grid.path(pos, at).unwrap_or_else(|| vec![at]);
                self.path_for = Some((id, at));
            }
            while self.path.len() > 1 && xz(self.path[0] - pos).length() < world.grid.cell.max(0.5) {
                self.path.remove(0);
            }
            let way = if gap < 2.5 { at } else { self.path.first().copied().unwrap_or(at) };
            input.move_dir = seen.to_input(xz(way - pos).normalize_or(dir));
            return input;
        }
        let since = *self.in_reach_at.get_or_insert(now);
        input.move_dir = seen.to_input(dir * 0.3);
        let facing = xz(fwd).normalize_or_zero().dot(xz(at - pos).normalize_or_zero()) >= ((w.arc * 0.5 - ARC_MARGIN_DEG).max(10.0)).to_radians().cos();
        let decided = now - since >= ctx.skill.decide_frames as f32 / 60.0;
        if facing && decided && w.ready && !self.pressed {
            input.jump = true;
            self.pressed = true;
            self.progress.best_at = now;
        } else {
            self.pressed = false;
        }
        input
    }
}

impl Bot for TopDown {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        let pos = me.pos;
        let now = seen.time;
        let skip: Vec<u32> = self.done.iter().chain(self.given_up.iter()).copied().collect();
        let near = |e: &&crate::sim::Ent| (e.pos - pos).length();
        let pid = seen.player;
        let target = seen
            .entities
            .iter()
            .filter(|e| Some(e.id) != pid && e.has_any(INTERACT) && !skip.contains(&e.id))
            .min_by(|a, b| near(a).partial_cmp(&near(b)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| (e.id, e.pos, e.half, e.label(), true))
            .or_else(|| alive_targets(seen, &skip).min_by(|a, b| near(a).partial_cmp(&near(b)).unwrap_or(std::cmp::Ordering::Equal)).map(|e| (e.id, e.pos, e.half, e.label(), false)))
            .or_else(|| goals(seen).find(|g| !self.given_up.contains(&g.id)).map(|g| (g.id, g.pos, g.half, g.label(), false)));
        if let Some(w) = seen.weapon.clone() {
            let foe = enemies(seen)
                .filter(|e| e.health.is_some_and(|h| h > 0.0))
                .map(|e| (e, (xz(e.pos - pos).length() - e.half.x.max(e.half.z)).max(0.0)))
                .filter(|(e, gap)| *gap < THREAT || target.is_none() && !self.given_up.contains(&e.id))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((e, gap)) = foe {
                return self.fight(seen, world, ctx, &w, e.id, e.pos, e.label(), gap, me.fwd, pos);
            }
        }
        self.pressed = false;
        self.in_reach_at = None;
        let Some((tid, tpos, thalf, tname, interact)) = target else { return input };
        self.progress.set(Some(tid), now);
        let gap = (xz(tpos - pos).length() - thalf.x.max(thalf.z) - me.half.x.max(me.half.z)).max(0.0);
        if self.progress.update(gap, now) > 10.0 {
            ctx.gave_up.push(GiveUp { target: tid, name: tname, target_pos: tpos, at: pos, time: now, closest: self.progress.best });
            self.given_up.push(tid);
            return input;
        }
        let close = interact && gap < 1.2;
        if close {
            if self.action_cool == 0 {
                input.action = true;
                self.action_cool = 12;
                let entry = self.presses.iter_mut().find(|p| p.0 == tid);
                match entry {
                    Some(p) => {
                        p.1 += 1;
                        if p.1 >= 3 && gap < 0.2 {
                            self.done.push(tid);
                        }
                    }
                    None => self.presses.push((tid, 1)),
                }
                if seen.events.iter().any(|e| matches!(e, crate::sim::Event::Interact { id } if *id == tid)) {
                    self.done.push(tid);
                }
            } else {
                self.action_cool -= 1;
            }
            if gap < 0.05 {
                return input;
            }
            let dir = xz(tpos - pos).normalize_or_zero();
            input.move_dir = seen.to_input(dir * 0.6);
            return input;
        } else if self.action_cool > 0 {
            self.action_cool -= 1;
        }
        let replan = match self.path_for {
            Some((id, p)) => id != tid || (p - tpos).length() > 1.0 || self.path.is_empty() || ctx.rng.chance(0.02),
            None => true,
        };
        if replan {
            self.path = world.grid.path(pos, tpos).unwrap_or_else(|| vec![tpos]);
            self.path_for = Some((tid, tpos));
        }
        while self.path.len() > 1 && xz(self.path[0] - pos).length() < world.grid.cell.max(0.5) {
            self.path.remove(0);
        }
        let way = self.path.first().copied().unwrap_or(tpos);
        let mut dir = xz(way - pos).normalize_or_zero();
        dir = super::rotate_y(dir, (ctx.rng.normal() * ctx.skill.aim_noise_deg * 0.3).to_radians());
        input.move_dir = seen.to_input(dir);
        input
    }
}
