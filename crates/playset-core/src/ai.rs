use glam::{Quat, Vec3};
use playset_physics::ControlInput;

use crate::val::{did_you_mean, Opts, Val};
use crate::world::{CtrlKind, EntityId};
use crate::Core;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiKind {
    Chase,
    Patrol,
    Path,
    Wander,
    Turret,
    Racer,
    Flee,
    Follow,
}

impl AiKind {
    pub const NAMES: &'static [&'static str] = &["chase", "patrol", "path", "wander", "turret", "racer", "flee", "follow"];
    pub fn parse(s: &str) -> Option<AiKind> {
        Some(match s.to_lowercase().as_str() {
            "chase" | "hunt" | "attack" | "seek" => AiKind::Chase,
            "patrol" | "guard" => AiKind::Patrol,
            "path" | "route" | "loop" => AiKind::Path,
            "wander" | "roam" | "idle" => AiKind::Wander,
            "turret" | "shoot" | "shooter" | "cannon" => AiKind::Turret,
            "racer" | "race" | "driver" | "kart" => AiKind::Racer,
            "flee" | "run" | "avoid" | "escape" => AiKind::Flee,
            "follow" | "pet" | "companion" => AiKind::Follow,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        AiKind::NAMES[self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Tag(String),
    Entity(EntityId),
    Point(Vec3),
}

#[derive(Clone, Debug)]
pub struct Ai {
    pub kind: AiKind,
    pub target: Target,
    pub speed: f32,
    pub range: f32,
    pub stop: f32,
    pub points: Vec<Vec3>,
    pub idx: usize,
    pub dir: i32,
    pub looped: bool,
    pub wait: f32,
    pub wait_t: f32,
    pub radius: f32,
    pub goal: Option<Vec3>,
    pub every: f32,
    pub cooldown: f32,
    pub shot_speed: f32,
    pub shot_prefab: String,
    pub damage: f32,
    pub turn: f32,
    pub engaged: bool,
    pub ground: bool,
    pub skill: f32,
    pub face: bool,
    pub laps: u32,
    pub progress: f32,
}

impl Ai {
    pub fn parse(v: &Val, home: Vec3) -> Result<Ai, String> {
        let (kind_name, map) = match v {
            Val::Str(s) => (s.as_str(), &Val::Nil),
            Val::Map(_) => (v.get("type").and_then(Val::str).or_else(|| v.get("kind").and_then(Val::str)).ok_or("ai: give a type, e.g. ai: { type: \"chase\", target: \"player\", speed: 3 }.")?, v),
            other => return Err(format!("g.spawn: 'ai' must be one of {} or {{ type, ... }}, got {}.", AiKind::NAMES.join(", "), other.describe())),
        };
        let kind = AiKind::parse(kind_name).ok_or_else(|| format!("ai: unknown type \"{kind_name}\".{} Use one of: {}.", did_you_mean(kind_name, AiKind::NAMES.iter().copied()), AiKind::NAMES.join(", ")))?;
        let mut o = Opts::new(map, "ai")?;
        o.take(&["type", "kind"]);
        let target = match o.take(&["target", "from", "chase", "flee"]) {
            Some(Val::Str(s)) => Target::Tag(s.clone()),
            Some(Val::Num(n)) => Target::Entity(EntityId(*n as u32)),
            Some(other) => match other.vec3() {
                Some(p) => Target::Point(p),
                None => return Err(format!("ai: 'target' must be a tag like \"player\", an entity or [x, y, z], got {}.", other.describe())),
            },
            None => Target::Tag("player".into()),
        };
        let mut points = Vec::new();
        if let Some(Val::List(l)) = o.take(&["points", "path", "route", "waypoints"]) {
            for p in l {
                points.push(p.vec3().ok_or_else(|| format!("ai: every point must be [x, y, z], got {}.", p.describe()))?);
            }
        }
        if let Some(to) = o.vec3(&["to"])? {
            points = vec![home, to];
        }
        let default_speed = match kind {
            AiKind::Chase => 3.5,
            AiKind::Flee => 4.5,
            AiKind::Wander => 1.8,
            AiKind::Racer => 1.0,
            AiKind::Follow => 5.0,
            _ => 3.0,
        };
        let ai = Ai {
            kind,
            target,
            speed: o.num_or(&["speed"], default_speed)?,
            range: o.num_or(&["range", "sight", "radius_sight"], if kind == AiKind::Turret { 18.0 } else { 14.0 })?,
            stop: o.num_or(&["stop", "distance", "keep"], if kind == AiKind::Follow { 2.5 } else { 0.0 })?,
            looped: !o.bool(&["pingpong", "back"]).unwrap_or(kind == AiKind::Patrol && points.len() == 2),
            points,
            idx: 0,
            dir: 1,
            wait: o.num_or(&["wait", "pause"], if kind == AiKind::Patrol { 0.4 } else { 0.0 })?,
            wait_t: 0.0,
            radius: o.num_or(&["radius", "area"], 6.0)?,
            goal: None,
            every: o.num_or(&["every", "rate", "interval", "cooldown"], 1.6)?,
            cooldown: 1.0,
            shot_speed: o.num_or(&["shotSpeed", "bulletSpeed", "projectileSpeed"], 14.0)?,
            shot_prefab: o.str(&["shot", "bullet", "projectile"])?.unwrap_or("sphere").to_string(),
            damage: o.num_or(&["damage"], 1.0)?,
            turn: o.num_or(&["turn", "turnSpeed"], 270.0)?,
            engaged: false,
            ground: o.bool(&["ground", "snap"]).unwrap_or(true),
            skill: o.num_or(&["skill"], 0.85)?,
            face: o.bool(&["face"]).unwrap_or(true),
            laps: 0,
            progress: 0.0,
        };
        o.finish(&["type", "target", "speed", "range", "stop", "points", "to", "pingpong", "wait", "radius", "every", "shotSpeed", "shot", "damage", "turn", "ground", "skill", "face"])?;
        Ok(ai)
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

impl Core {
    pub fn resolve_target(&self, t: &Target, from: Vec3) -> Option<(Vec3, Option<EntityId>)> {
        match t {
            Target::Point(p) => Some((*p, None)),
            Target::Entity(id) => self.store.get(*id).filter(|e| !e.dead).map(|e| (e.pos, Some(*id))),
            Target::Tag(tag) => {
                let tid = *self.tag_ix.get(tag)?;
                let mut best: Option<(f32, Vec3, EntityId)> = None;
                for e in self.store.iter() {
                    if e.tags.contains(&tid) && !e.dead {
                        let d = e.pos.distance_squared(from);
                        if best.map(|b| d < b.0).unwrap_or(true) {
                            best = Some((d, e.pos, e.id));
                        }
                    }
                }
                best.map(|(_, p, id)| (p, Some(id)))
            }
        }
    }

    pub fn step_ai(&mut self, dt: f32) {
        let ids: Vec<EntityId> = self.store.iter().filter(|e| e.ai.is_some() && !e.dead).map(|e| e.id).collect();
        for id in ids {
            let (mut ai, pos, rot, ctrl, home, fwd) = {
                let e = self.store.get(id).unwrap();
                (e.ai.clone().unwrap(), e.pos, e.rot, e.ctrl, e.home, e.forward())
            };
            let mut want = Vec3::ZERO;
            let mut speed = ai.speed;
            let mut face: Option<Vec3> = None;
            let mut fire_at: Option<Vec3> = None;
            let mut kart: Option<(f32, f32)> = None;
            match ai.kind {
                AiKind::Chase | AiKind::Flee | AiKind::Follow => {
                    if let Some((tp, tid)) = self.resolve_target(&ai.target, pos) {
                        let d = flat(tp - pos);
                        let dist = d.length();
                        let u = d.normalize_or_zero();
                        let reach = |e: Option<&crate::world::Entity>| {
                            e.map(|e| {
                                let h = e.half * e.scale.abs();
                                (e.rot * Vec3::X).dot(u).abs() * h.x + (e.rot * Vec3::Z).dot(u).abs() * h.z
                            })
                            .unwrap_or(0.0)
                        };
                        let capsule = |e: Option<&crate::world::Entity>| match e.and_then(|e| e.ctrl) {
                            Some(CtrlKind::Platformer) => 0.35,
                            Some(CtrlKind::TwinStick) | Some(CtrlKind::TopDown) => 0.4,
                            Some(CtrlKind::Marble) | Some(CtrlKind::Kart) => 0.5,
                            Some(CtrlKind::Flyer) => 0.6,
                            _ => 0.0,
                        };
                        let target = tid.and_then(|t| self.store.get(t));
                        let contact = if ai.kind == AiKind::Chase { reach(self.store.get(id)) + reach(target).max(capsule(target)) } else { 0.0 };
                        let engage = if ai.engaged { ai.range * 1.5 } else { ai.range };
                        ai.engaged = dist < engage || ai.kind == AiKind::Follow;
                        if ai.engaged {
                            let dir = d.normalize_or_zero();
                            match ai.kind {
                                AiKind::Flee => want = -dir,
                                _ => {
                                    if dist > ai.stop.max(0.05).max(contact) {
                                        want = dir;
                                        if ai.kind == AiKind::Follow {
                                            speed *= ((dist - ai.stop) / 2.0).clamp(0.2, 1.6);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !ai.engaged && ai.kind == AiKind::Chase {
                        let back = flat(home - pos);
                        if back.length() > 0.5 {
                            want = back.normalize() * 0.5;
                        }
                    }
                }
                AiKind::Patrol | AiKind::Path => {
                    if ai.points.is_empty() {
                        ai.points = vec![home, home + Vec3::new(6.0, 0.0, 0.0)];
                    }
                    if ai.wait_t > 0.0 {
                        ai.wait_t -= dt;
                    } else {
                        let tp = ai.points[ai.idx.min(ai.points.len() - 1)];
                        let d = if ai.ground { flat(tp - pos) } else { tp - pos };
                        if d.length() < (speed * dt * 1.5).max(0.15) {
                            let n = ai.points.len();
                            if ai.looped {
                                ai.idx = (ai.idx + 1) % n;
                            } else {
                                let ni = ai.idx as i32 + ai.dir;
                                if ni < 0 || ni >= n as i32 {
                                    ai.dir = -ai.dir;
                                }
                                ai.idx = (ai.idx as i32 + ai.dir).clamp(0, n as i32 - 1) as usize;
                            }
                            ai.wait_t = ai.wait;
                        } else {
                            want = d.normalize_or_zero();
                        }
                    }
                }
                AiKind::Wander => {
                    if ai.wait_t > 0.0 {
                        ai.wait_t -= dt;
                    } else {
                        let g = match ai.goal {
                            Some(g) => g,
                            None => {
                                let a = self.rng.f32() * std::f32::consts::TAU;
                                let r = ai.radius * self.rng.f32().sqrt();
                                let g = home + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
                                ai.goal = Some(g);
                                g
                            }
                        };
                        let d = flat(g - pos);
                        if d.length() < 0.3 {
                            ai.goal = None;
                            ai.wait_t = self.rng.range(0.6, 2.2);
                        } else {
                            want = d.normalize_or_zero();
                        }
                    }
                }
                AiKind::Turret => {
                    ai.cooldown -= dt;
                    if let Some((tp, _)) = self.resolve_target(&ai.target, pos) {
                        let d = tp - pos;
                        if d.length() < ai.range {
                            face = Some(flat(d));
                            let aim_ok = flat(d).normalize_or_zero().dot(fwd) > 0.92;
                            if ai.cooldown <= 0.0 && aim_ok {
                                ai.cooldown = ai.every;
                                fire_at = Some(tp + Vec3::Y * 0.4);
                            }
                        }
                    }
                }
                AiKind::Racer => {
                    let pts = if ai.points.is_empty() { self.track.as_ref().map(|t| t.center.clone()).unwrap_or_default() } else { ai.points.clone() };
                    if pts.len() >= 2 {
                        let n = pts.len();
                        let mut best = ai.idx % n;
                        let mut bd = f32::MAX;
                        for k in 0..12 {
                            let i = (ai.idx + k) % n;
                            let d = pts[i].distance_squared(pos);
                            if d < bd {
                                bd = d;
                                best = i;
                            }
                        }
                        if best < ai.idx % n && ai.idx % n > n - 6 {
                            ai.laps += 1;
                        }
                        ai.idx = best;
                        let spd = self.store.get(id).map(|e| e.ctrl_state.speed).unwrap_or(0.0);
                        let look = (2.0 + spd * 0.35).clamp(2.0, 9.0) as usize;
                        let tp = pts[(best + look.max(1)) % n];
                        let to = flat(tp - pos).normalize_or_zero();
                        let f = flat(fwd).normalize_or_zero();
                        let side = to.dot(f.cross(Vec3::Y));
                        let ang = side.atan2(to.dot(f));
                        let steer = (ang * 2.2).clamp(-1.0, 1.0);
                        let corner = (1.0 - ang.abs() / 1.2).clamp(0.45, 1.0);
                        let band = match (self.racer_progress(id), self.player_progress()) {
                            (Some(me), Some(pl)) => (1.0 - (me - pl - 0.08).max(0.0)).clamp(0.9, 1.0) + ((pl - me - 0.06).max(0.0) * 0.8).min(0.04),
                            _ => 1.0,
                        };
                        let thr = if self.race_running() { (ai.skill * corner * band).clamp(0.2, 1.0) } else { 0.0 };
                        kart = Some(match self.racer_drive(id, (ai.skill * band).clamp(0.2, 0.97)) {
                            Some(d) => d,
                            None => (if self.race_running() { steer } else { 0.0 }, thr),
                        });
                        want = to;
                        ai.progress = ai.laps as f32 + best as f32 / n as f32;
                    }
                }
            }
            let fire = fire_at;
            if let Some(e) = self.store.get_mut(id) {
                e.ai = Some(ai.clone());
            }
            if let Some(tp) = fire {
                let dir = (tp - (pos + Vec3::Y * 0.6)).normalize_or_zero();
                let shot = self.shoot(pos + Vec3::Y * 0.6 + dir * 0.8, dir * ai.shot_speed, &ai.shot_prefab, ai.damage, Some(id), &["hazard", "bullet"], 4.0);
                self.emit_entity_event(crate::events::EvKind::Shoot, id, shot.map(|s| s.0 as f64).unwrap_or(0.0));
                self.sfx("shoot", 0.5, 1.0, 0.0);
            }
            if let Some(c) = ctrl {
                let body = self.store.get(id).and_then(|e| e.body_id);
                if let Some(b) = body {
                    let input = if c == CtrlKind::Kart {
                        let (steer, thr) = kart.unwrap_or((0.0, 0.0));
                        crate::control::kart_input(steer, thr, false)
                    } else {
                        ControlInput { move_dir: want * (speed / ai.speed.max(0.01)).clamp(0.0, 1.0), aim: fwd, jump: false, jump_held: false, alt: false }
                    };
                    self.physics.drive(b, &input);
                    if let Some(e) = self.store.get_mut(id) {
                        e.driven = true;
                    }
                }
                continue;
            }
            let mut knock = self.store.get(id).map(|e| e.knock).unwrap_or(Vec3::ZERO);
            let knocked = knock.length_squared() > 0.04;
            let step = if knocked {
                let len = knock.length() * dt;
                let body = self.store.get(id).and_then(|e| e.body_id);
                let wall = self.physics.raycast(pos + Vec3::Y * 0.5, knock / knock.length(), len + 0.4, body).is_some_and(|h| self.physics.kind(h.body) == Some(playset_physics::BodyKind::Static));
                let s = if wall { Vec3::ZERO } else { flat(knock) * dt };
                knock = if wall { Vec3::ZERO } else { knock * (-7.0 * dt).exp() };
                want = Vec3::ZERO;
                s
            } else {
                knock = Vec3::ZERO;
                want * speed * dt
            };
            if let Some(e) = self.store.get_mut(id) {
                e.knock = knock;
            }
            let mut np = pos + step;
            if ai.ground && step.length_squared() > 0.0 {
                if let Some(h) = self.physics.raycast(np + Vec3::Y * 1.5, Vec3::NEG_Y, 4.0, self.store.get(id).and_then(|e| e.body_id)) {
                    if self.physics.kind(h.body) == Some(playset_physics::BodyKind::Static) {
                        let e = self.store.get(id).unwrap();
                        let foot = e.half.y * e.scale.y - e.center.y * e.scale.y;
                        let y = h.point.y + foot.max(0.0);
                        np.y = if y > pos.y { pos.y + (y - pos.y).min(0.6) } else { y };
                    }
                }
            }
            let face_dir = face.or(if want.length_squared() > 1e-4 { Some(flat(want)) } else { None });
            let mut nrot = rot;
            if ai.face {
                if let Some(fd) = face_dir {
                    if fd.length_squared() > 1e-6 {
                        let target_yaw = fd.x.atan2(fd.z);
                        let cur = {
                            let f = rot * Vec3::Z;
                            f.x.atan2(f.z)
                        };
                        let mut dy = target_yaw - cur;
                        while dy > std::f32::consts::PI {
                            dy -= std::f32::consts::TAU;
                        }
                        while dy < -std::f32::consts::PI {
                            dy += std::f32::consts::TAU;
                        }
                        let max = ai.turn.to_radians() * dt;
                        nrot = Quat::from_rotation_y(cur + dy.clamp(-max, max));
                    }
                }
            }
            self.move_entity(id, np, Some(nrot));
        }
    }
}
