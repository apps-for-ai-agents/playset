use glam::Vec3;

use crate::world::{CtrlKind, EntityId};
use crate::Core;

const SWING_TIME: f32 = 0.3;
const STRIKE_AT: f32 = 0.55;
const TRAIL: (f32, f32) = (0.3, 0.7);

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

impl Core {
    pub fn start_swing(&mut self, id: EntityId) -> bool {
        let Some(e) = self.store.get_mut(id) else { return false };
        if e.dead {
            return false;
        }
        let Some(w) = e.weapon.as_mut() else { return false };
        if w.swing.is_some() || w.cool > 0.0 {
            return false;
        }
        w.swing = Some(0.0);
        w.struck = false;
        w.cool = w.cooldown;
        let p = 1.0 + self.rng.range(-0.08, 0.08);
        self.sfx("swing", 0.7, p, 0.0);
        self.push_game_event("swing", Some(id), None, 0.0, "");
        true
    }

    pub fn step_weapons(&mut self, dt: f32) {
        let frozen = !self.race_running();
        let pressed = !frozen && ((self.input.jump && !self.prev_input.jump) || (self.input.fire && !self.prev_input.fire));
        let ids: Vec<(EntityId, bool)> = self.store.iter().filter(|e| e.weapon.is_some() && !e.dead).map(|e| (e.id, e.ctrl == Some(CtrlKind::TopDown) && e.ai.is_none())).collect();
        for (id, driven) in ids {
            if driven && pressed && self.state == crate::GameState::Playing {
                self.start_swing(id);
            }
            let mut strike = None;
            let mut trail = None;
            if let Some(e) = self.store.get_mut(id) {
                let Some(w) = e.weapon.as_mut() else { continue };
                w.cool = (w.cool - dt).max(0.0);
                if let Some(t) = w.swing {
                    let dur = SWING_TIME.min(w.cooldown);
                    let t0 = t;
                    let t = t + dt / dur;
                    if t > TRAIL.0 && t0 < TRAIL.1 {
                        trail = Some((t0.max(TRAIL.0), t.min(TRAIL.1), w.reach, w.arc));
                    }
                    if t >= STRIKE_AT && !w.struck {
                        w.struck = true;
                        strike = Some(w.clone());
                    }
                    if t >= 1.0 {
                        w.swing = None;
                        e.action = 0.0;
                    } else {
                        w.swing = Some(t);
                        e.action = t;
                    }
                }
            }
            if let Some((a, b, reach, arc)) = trail {
                self.slash_trail(id, a, b, reach, arc);
            }
            if let Some(w) = strike {
                self.strike(id, &w);
            }
        }
    }

    fn slash_trail(&mut self, id: EntityId, a: f32, b: f32, reach: f32, arc: f32) {
        let Some(e) = self.store.get(id) else { return };
        let pos = e.pos;
        let fwd = flat(e.forward()).normalize_or(Vec3::Z);
        let right = fwd.cross(Vec3::Y);
        let y = e.world_center().y + e.world_half().y * 0.15;
        let half = (arc * 0.5).clamp(30.0, 85.0);
        let n = (((b - a) / (TRAIL.1 - TRAIL.0)) * 24.0).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = a + (b - a) * (i as f32 + 0.5) / n as f32;
            let u = (t - TRAIL.0) / (TRAIL.1 - TRAIL.0);
            let ang = (half - u * 2.0 * half).to_radians();
            let r = reach * (0.55 + 0.2 * (u * std::f32::consts::PI).sin());
            let p = Vec3::new(pos.x, y, pos.z) + (fwd * ang.cos() + right * ang.sin()) * r + Vec3::Y * (0.25 - 0.4 * u);
            self.fx_at("trail", p, Some([1.0, 0.96, 0.85]), 0.75);
        }
    }

    fn strike(&mut self, id: EntityId, w: &crate::world::Weapon) {
        let Some(a) = self.store.get(id) else { return };
        let pos = a.pos;
        let fwd = flat(a.forward()).normalize_or(Vec3::Z);
        let attacker_player = self.has_tag_name(a, "player");
        let cos_arc = (w.arc.to_radians() * 0.5).cos();
        let mut hits: Vec<(EntityId, Vec3, Vec3)> = Vec::new();
        for e in self.store.iter() {
            if e.id == id || e.dead || e.taken || e.parent.is_some() {
                continue;
            }
            let target_player = self.has_tag_name(e, "player");
            if e.health.is_none() && !target_player {
                continue;
            }
            if target_player == attacker_player {
                continue;
            }
            let c = e.world_center();
            let h = e.world_half();
            if c.y + h.y < pos.y - 0.5 || c.y - h.y > pos.y + 2.2 {
                continue;
            }
            let d = flat(c - pos);
            let r = h.x.max(h.z);
            if d.length() - r > w.reach {
                continue;
            }
            let dir = d.normalize_or(fwd);
            if d.length() > r + 0.3 && dir.dot(fwd) < cos_arc {
                continue;
            }
            let point = c - dir * r.min(d.length());
            hits.push((e.id, dir, point));
        }
        let any = !hits.is_empty();
        for (t, dir, point) in hits {
            let (body, has_ai, has_ctrl, is_player) = match self.store.get(t) {
                Some(e) => (e.body_id, e.ai.is_some(), e.ctrl.is_some(), self.has_tag_name(e, "player")),
                None => continue,
            };
            self.fx_at("hit", point + Vec3::Y * 0.3, None, 1.0);
            self.damage(t, w.damage, Some(id));
            if is_player {
                continue;
            }
            if has_ai && !has_ctrl {
                if let Some(e) = self.store.get_mut(t) {
                    e.knock = dir * w.knock;
                }
            } else if let Some(b) = body {
                self.physics.knockback(b, dir * w.knock + Vec3::Y * 2.0);
            }
        }
        if any {
            self.hitstop(0.06);
        }
    }
}
