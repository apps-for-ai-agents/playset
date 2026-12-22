use super::{alive_targets, goals, xz, Bot, Ctx, GiveUp, Progress};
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
