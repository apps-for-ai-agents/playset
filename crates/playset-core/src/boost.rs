use glam::{Quat, Vec3};
use playset_physics::{BodyDesc, BodyKind, Shape, Surface};
use playset_scene::flags;

use crate::meshgen::Builder;
use crate::val::Val;
use crate::world::{BodyMode, EntityId};
use crate::Core;

const PAD_LEN: f32 = 6.0;
const CHEVRONS: usize = 3;

impl Core {
    pub fn place_boosts(&mut self, spec: &Val, what: &str) -> Result<(), String> {
        let Some(track) = self.track.as_ref() else { return Err(format!("{what}: 'boosts' needs a track; call g.track first.")) };
        let c = track.center.clone();
        let width = track.width;
        let closed = track.closed;
        let n = c.len();
        if n < 8 {
            return Ok(());
        }
        let fracs: Vec<f32> = match spec {
            Val::Nil | Val::Bool(false) => return Ok(()),
            Val::Bool(true) => even(6),
            Val::Num(k) => even((*k as i64).clamp(0, 16) as usize),
            Val::List(l) => {
                let mut v = Vec::new();
                for x in l {
                    let f = x.num().ok_or_else(|| format!("{what}: 'boosts' is a count like 6 or a list of lap fractions like [0.2, 0.55], got {}.", x.describe()))?;
                    v.push((f as f32).rem_euclid(1.0));
                }
                v
            }
            other => return Err(format!("{what}: 'boosts' is a count like 6 or a list of lap fractions like [0.2, 0.55], got {}.", other.describe())),
        };
        let at = |i: i64| -> Vec3 { if closed { c[i.rem_euclid(n as i64) as usize] } else { c[i.clamp(0, n as i64 - 1) as usize] } };
        let bend = |i: usize| -> f32 {
            let i = i as i64;
            let a = (at(i) - at(i - 3)).normalize_or(Vec3::Z);
            let b = (at(i + 3) - at(i)).normalize_or(Vec3::Z);
            1.0 - a.dot(b)
        };
        let win = (n / (fracs.len().max(1) * 3)).clamp(1, 10) as i64;
        for f in fracs {
            let base = (f * n as f32) as i64;
            let mut best = base;
            let mut bb = f32::MAX;
            for d in -win..=win {
                let i = (base + d).rem_euclid(n as i64);
                let b = bend(i as usize) + d.abs() as f32 * 0.0005;
                if b < bb {
                    bb = b;
                    best = i;
                }
            }
            let p = at(best);
            let t3 = (at(best + 1) - at(best - 1)).normalize_or(Vec3::Z);
            self.spawn_boost_pad(p, t3, width);
        }
        Ok(())
    }

    fn spawn_boost_pad(&mut self, p: Vec3, t3: Vec3, width: f32) {
        let yaw = t3.x.atan2(t3.z);
        let pitch = t3.y.clamp(-0.9, 0.9).asin();
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
        let fwd = rot * Vec3::Z;
        let side = rot * Vec3::X;
        let up = rot * Vec3::Y;
        let w = (width * 0.46).clamp(2.4, 4.4);
        let half_w = w * 0.5;
        let lift = 0.05;
        let q = |a: f32, s: f32, h: f32| p + fwd * a + side * s + up * (lift + h);
        let mut plate = Builder::new(playset_scene::parse_color("#1e3a8a").unwrap());
        plate.mat = [0.5, 0.0, 0.0, 1.0];
        let hl = PAD_LEN * 0.5;
        plate.quad_flat(q(-hl, half_w, 0.0), q(hl, half_w, 0.0), q(hl, -half_w, 0.0), q(-hl, -half_w, 0.0));
        plate.color = [0.35, 0.85, 1.0, 1.0];
        let rim = 0.14;
        plate.quad_flat(q(-hl, half_w, 0.004), q(hl, half_w, 0.004), q(hl, half_w - rim, 0.004), q(-hl, half_w - rim, 0.004));
        plate.quad_flat(q(-hl, -half_w + rim, 0.004), q(hl, -half_w + rim, 0.004), q(hl, -half_w, 0.004), q(-hl, -half_w, 0.004));
        let pid = self.spawn_mesh_entity("boost_pad", plate.finish(), BodyMode::None, &["boost"], flags::RECEIVE_SHADOW);
        if let Some(e) = self.store.get_mut(pid) {
            e.emissive = 0.25;
        }
        let gold = playset_scene::parse_color("#ffc21a").unwrap();
        let span = half_w - rim - 0.25;
        let step = (PAD_LEN - 1.6) / CHEVRONS as f32;
        for k in 0..CHEVRONS {
            let a = -hl + 1.75 + k as f32 * step;
            let mut b = Builder::new(gold);
            b.mat = [0.4, 0.0, 0.0, 1.0];
            let th = 0.55;
            let tip = 0.4;
            for s in [1.0f32, -1.0] {
                let o_tip = q(a + tip, 0.0, 0.008);
                let i_tip = q(a + tip - th, 0.0, 0.008);
                let o_end = q(a - 1.0, span * s, 0.008);
                let i_end = q(a - 1.0 - th, span * s, 0.008);
                if s > 0.0 {
                    b.quad_flat(o_tip, o_end, i_end, i_tip);
                } else {
                    b.quad_flat(o_tip, i_tip, i_end, o_end);
                }
            }
            let cid = self.spawn_mesh_entity("boost_chevron", b.finish(), BodyMode::None, &[], 0);
            if let Some(e) = self.store.get_mut(cid) {
                e.emissive = 1.0;
            }
            self.boost_chevrons.push((cid, k as f32 / CHEVRONS as f32));
        }
        let mut d = BodyDesc::new(BodyKind::Static, Shape::Box { half: Vec3::new(half_w, 0.1, hl) }, p + up * (lift - 0.1 + 0.01));
        d.rot = rot;
        d.friction = 0.9;
        let body = self.physics.add(&d);
        self.physics.set_surface(body, Surface::Boost);
        self.boost_bodies.push(body);
        let _ = pid;
    }

    pub fn step_boost_pads(&mut self) {
        if self.boost_chevrons.is_empty() {
            return;
        }
        let t = self.time * 2.2;
        let list: Vec<(EntityId, f32)> = self.boost_chevrons.clone();
        for (id, ph) in list {
            let x = (t - ph).rem_euclid(1.0);
            let pulse = (1.0 - x).powf(3.0);
            if let Some(e) = self.store.get_mut(id) {
                e.emissive = 0.7 + 2.0 * pulse;
            }
        }
    }
}

fn even(k: usize) -> Vec<f32> {
    (0..k).map(|i| 0.1 + 0.86 * (i as f32 + 0.5) / k as f32).collect()
}
