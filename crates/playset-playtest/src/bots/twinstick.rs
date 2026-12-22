use super::{alive_targets, enemies, goals, xz, Bot, Ctx};
use crate::sim::Obs;
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;

#[derive(Default)]
pub struct TwinStick {
    wander: Vec3,
    wander_t: f32,
}

impl Bot for TwinStick {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        let pos = me.pos;
        let speed = world.caps.as_ref().map(|c| c.run_speed).unwrap_or(6.0);
        let mut push = Vec3::ZERO;
        let mut nearest: Option<(f32, Vec3, Vec3)> = None;
        let mut threat = 0.0f32;
        for e in enemies(seen) {
            let d = xz(e.pos - pos);
            let dist = d.length().max(0.1);
            if dist < 11.0 {
                let w = (1.0 - dist / 11.0).powi(2) * 3.0;
                push -= d / dist * w;
                threat = threat.max(1.0 - dist / 11.0);
            }
            if nearest.is_none_or(|n| dist < n.0) {
                nearest = Some((dist, e.pos, e.vel));
            }
        }
        let (lo, hi) = world.bounds;
        let margin = 3.0;
        let edge = |v: f32, a: f32, b: f32| -> f32 {
            if v < a + margin {
                (a + margin - v) / margin
            } else if v > b - margin {
                -(v - (b - margin)) / margin
            } else {
                0.0
            }
        };
        push += Vec3::new(edge(pos.x, lo.x, hi.x), 0.0, edge(pos.z, lo.z, hi.z)) * 1.5;
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let probe = pos + d * 1.6;
            let (x, z) = world.grid.cell_of(probe);
            if !world.grid.free(x, z) {
                push -= d * 0.8;
            }
        }
        let pickup = alive_targets(seen, &[])
            .min_by(|a, b| (a.pos - pos).length().partial_cmp(&(b.pos - pos).length()).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.pos)
            .or_else(|| if nearest.is_none() { goals(seen).next().map(|g| g.pos) } else { None });
        if let Some(p) = pickup {
            let d = xz(p - pos);
            push += d.normalize_or_zero() * (1.0 - threat).max(0.2) * 1.2;
        } else if nearest.is_none() {
            self.wander_t -= ctx.dt;
            if self.wander_t <= 0.0 {
                let a = ctx.rng.range(0.0, std::f32::consts::TAU);
                self.wander = Vec3::new(a.cos(), 0.0, a.sin());
                self.wander_t = ctx.rng.range(0.6, 2.0);
            }
            push += self.wander;
        }
        if let Some((dist, epos, evel)) = nearest {
            if dist > 14.0 {
                push += xz(epos - pos).normalize_or_zero() * 0.6;
            }
            let bullet = 22.0;
            let lead = epos + evel * (dist / bullet);
            let mut aim = xz(lead - pos).normalize_or_zero();
            let noise = (ctx.rng.normal() * ctx.skill.aim_noise_deg).to_radians();
            aim = super::rotate_y(aim, noise);
            input.aim = seen.to_input(aim);
            input.aim_active = true;
            input.fire = dist < 26.0;
        }
        let mut m = push.clamp_length_max(1.0);
        let blocked = |p: Vec3| {
            let (x, z) = world.grid.cell_of(p);
            !world.grid.free(x, z) || p.x < lo.x + 0.5 || p.x > hi.x - 0.5 || p.z < lo.z + 0.5 || p.z > hi.z - 0.5
        };
        if m.length() > 0.15 {
            let dir = m.normalize();
            if blocked(pos + dir * 1.3) {
                let danger = |c: Vec3| -> f32 {
                    enemies(seen)
                        .map(|e| {
                            let d = xz(e.pos - pos);
                            let l = d.length().max(0.1);
                            if l < 11.0 {
                                (c.dot(d / l)).max(0.0) * (1.0 - l / 11.0)
                            } else {
                                0.0
                            }
                        })
                        .sum()
                };
                let mut best: Option<(f32, Vec3)> = None;
                for k in [1i32, -1, 2, -2, 3, -3, 4] {
                    let c = super::rotate_y(dir, k as f32 * std::f32::consts::FRAC_PI_4);
                    if blocked(pos + c * 1.3) {
                        continue;
                    }
                    let score = c.dot(dir) - 1.5 * danger(c);
                    if best.is_none_or(|b| score > b.0) {
                        best = Some((score, c));
                    }
                }
                if let Some((_, c)) = best {
                    m = c * m.length().max(0.8);
                }
            }
        }
        input.move_dir = seen.to_input(if m.length() > 0.15 { m.normalize() * m.length().max(0.6) } else { m });
        let _ = speed;
        input
    }
}
