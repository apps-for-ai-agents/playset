use super::{goals, in_view, Bot, Ctx, GiveUp, Progress};
use crate::sim::{Body, Ent, Obs};
use crate::skill::Wander;
use crate::world::{World, HAZARD, PICKUP};
use glam::Vec3;
use playset_physics::ControllerDesc;
use playset_scene::Input;

pub const MAX_PITCH: f32 = 55.0;
pub const PITCH_RATE: f32 = 1.3;
pub const HORIZON_S: f32 = 1.6;
pub const SIM_DT: f32 = 0.1;
pub const PAD: f32 = 0.6;
pub const GIVE_UP_S: f32 = 25.0;
pub const THROUGH_S: f32 = 1.0;
pub const ACCEL: f32 = 10.0;
pub const SLOW: f32 = 0.4;
pub const LEAD: f32 = 0.4;
pub const LEAD_MAX: f32 = 10.0;
pub const RING_MAX: f32 = 40.0;
pub const MOVER_LOOK_S: f32 = 0.5;
pub const ON_THE_WAY_COS: f32 = 0.75;

#[derive(Default)]
pub struct Flyer {
    given_up: Vec<u32>,
    done: Vec<u32>,
    soft: Option<Vec<u32>>,
    solid: Vec<u32>,
    height: Option<Height>,
    progress: Progress,
    seen: Vec<(u32, f32)>,
    wobble: Option<Wander>,
    all_pickups: bool,
    ring: Option<(u32, Vec3, Vec3)>,
    through: Option<(Vec3, Vec3, f32)>,
}

fn wrap(a: f32) -> f32 {
    let mut a = a;
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub fn is_target(e: &Ent, world: &World) -> bool {
    e.has_any(PICKUP) || e.tags.iter().any(|t| world.touch_tags.contains(t))
}

#[derive(Clone, Copy)]
pub struct Plane {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub cruise: f32,
    pub turn: f32,
}

impl Plane {
    fn fwd(&self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(self.yaw.sin() * cp, self.pitch.sin(), self.yaw.cos() * cp)
    }
    fn step(&mut self, turn: f32, climb: f32, dt: f32) {
        self.yaw = wrap(self.yaw - turn.clamp(-1.0, 1.0) * self.turn * dt);
        let target = climb.clamp(-1.0, 1.0) * MAX_PITCH.to_radians();
        let dp = (target - self.pitch).clamp(-PITCH_RATE * dt, PITCH_RATE * dt);
        self.pitch += dp;
        self.speed += (self.cruise - self.speed).clamp(-ACCEL * dt, ACCEL * dt);
        self.pos += self.fwd() * self.speed * dt;
    }
}

pub struct Height {
    origin: glam::Vec2,
    cell: f32,
    w: usize,
    h: usize,
    top: Vec<f32>,
}

impl Height {
    pub fn build(world: &World, skip: &[u32], pad: f32) -> Height {
        let (lo, hi) = world.bounds;
        let size = glam::Vec2::new(hi.x - lo.x, hi.z - lo.z).max(glam::Vec2::ONE);
        let cell = (size.max_element() / 400.0).clamp(0.5, 2.0);
        let origin = glam::Vec2::new(lo.x, lo.z) - glam::Vec2::splat(pad + cell);
        let w = ((size.x + 2.0 * (pad + cell)) / cell).ceil() as usize + 1;
        let h = ((size.y + 2.0 * (pad + cell)) / cell).ceil() as usize + 1;
        let mut top = vec![f32::MIN; w * h];
        let at = |v: f32, o: f32, n: usize| (((v - o) / cell).floor().max(0.0) as usize).min(n - 1);
        for t in world.tiles.iter().filter(|t| !skip.contains(&t.ent)).chain(world.relief.iter()) {
            let (x0, x1) = (at(t.lo.x - pad, origin.x, w), at(t.hi.x + pad, origin.x, w));
            let (z0, z1) = (at(t.lo.y - pad, origin.y, h), at(t.hi.y + pad, origin.y, h));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let c = &mut top[z * w + x];
                    *c = c.max(t.top);
                }
            }
        }
        Height { origin, cell, w, h, top }
    }
    pub fn at(&self, p: Vec3) -> f32 {
        let x = ((p.x - self.origin.x) / self.cell).floor();
        let z = ((p.z - self.origin.y) / self.cell).floor();
        if x < 0.0 || z < 0.0 || x as usize >= self.w || z as usize >= self.h {
            return f32::MIN;
        }
        self.top[z as usize * self.w + x as usize]
    }
}

pub struct Space<'a> {
    boxes: Vec<(Vec3, Vec3, Vec3)>,
    floor: f32,
    height: Option<&'a Height>,
    lift: f32,
}

impl<'a> Space<'a> {
    pub fn new(world: &World, solid: &[u32], at: Vec3, reach: f32, holes: &[Vec3], floor: f32, pad: Vec3, height: Option<&'a Height>) -> Space<'a> {
        let inside = |lo: Vec3, hi: Vec3, p: Vec3, pad: Vec3| p.cmpgt(lo - pad).all() && p.cmplt(hi + pad).all();
        let boxes = world
            .statics
            .iter()
            .filter(|(lo, hi, id)| solid.contains(id) && (hi.x - lo.x) < 400.0 && (hi.z - lo.z) < 400.0)
            .filter(|(lo, hi, _)| !holes.iter().any(|h| inside(*lo, *hi, *h, Vec3::splat(0.5))))
            .filter(|(lo, hi, _)| (at.clamp(*lo, *hi) - at).length() < reach + pad.max_element())
            .map(|(lo, hi, _)| (*lo, *hi, if inside(*lo, *hi, at, pad) { Vec3::ZERO } else { pad }))
            .collect();
        let lift = pad.y;
        let height = height.filter(|h| h.at(at) < at.y - lift);
        Space { boxes, floor, height, lift }
    }
    fn hit(&self, p: Vec3) -> bool {
        p.y < self.floor || self.height.is_some_and(|h| p.y < h.at(p) + self.lift) || self.boxes.iter().any(|(lo, hi, pad)| p.cmpgt(*lo - *pad).all() && p.cmplt(*hi + *pad).all())
    }
    pub fn add(&mut self, extra: &[(Vec3, Vec3)], at: Vec3, reach: f32, pad: Vec3) {
        let inside = |lo: Vec3, hi: Vec3| at.cmpgt(lo - pad).all() && at.cmplt(hi + pad).all();
        self.boxes.extend(extra.iter().filter(|(lo, hi)| (at.clamp(*lo, *hi) - at).length() < reach + pad.max_element()).map(|(lo, hi)| (*lo, *hi, if inside(*lo, *hi) { Vec3::ZERO } else { pad })));
    }
    pub fn fly(&self, start: Plane, mut ctl: impl FnMut(&Plane) -> (f32, f32)) -> (f32, Plane) {
        let mut pl = start;
        let n = (HORIZON_S / SIM_DT) as usize;
        for k in 0..n {
            let (t, c) = ctl(&pl);
            pl.step(t, c, SIM_DT);
            if self.hit(pl.pos) {
                return (k as f32 * SIM_DT, pl);
            }
        }
        (HORIZON_S, pl)
    }
}

fn obstacles(seen: &Obs, soft: &[u32]) -> Vec<(Vec3, Vec3)> {
    let pid = seen.player;
    seen.entities
        .iter()
        .filter(|e| Some(e.id) != pid && !soft.contains(&e.id) && e.half.max_element() < 200.0)
        .filter(|e| e.body == Body::Kinematic || (e.body == Body::Sensor && e.has_any(HAZARD)))
        .map(|e| {
            let ahead = e.pos + e.vel * MOVER_LOOK_S;
            (e.pos.min(ahead) - e.half, e.pos.max(ahead) + e.half)
        })
        .collect()
}

pub fn thin(e: Vec3) -> Option<Vec3> {
    let (m, mx) = (e.min_element(), e.max_element());
    (m < mx * 0.5 && mx < RING_MAX).then(|| if e.x == m { Vec3::X } else if e.y == m { Vec3::Y } else { Vec3::Z })
}

pub fn ring_axis(world: &World, soft: &[u32], at: Vec3) -> Option<Vec3> {
    world.statics.iter().filter(|(lo, hi, id)| !soft.contains(id) && at.cmpge(*lo).all() && at.cmple(*hi).all()).find_map(|(lo, hi, _)| thin(*hi - *lo))
}

pub fn track(pl: &Plane, aim: Vec3, gain: f32) -> (f32, f32) {
    let d = aim - pl.pos;
    let want_yaw = d.x.atan2(d.z);
    let want_pitch = d.normalize_or(Vec3::Z).y.clamp(-1.0, 1.0).asin();
    let turn = (-wrap(want_yaw - pl.yaw) * 2.2 * gain).clamp(-1.0, 1.0);
    let climb = ((want_pitch + (want_pitch - pl.pitch) * 0.6 * gain) / MAX_PITCH.to_radians()).clamp(-1.0, 1.0);
    (turn, climb)
}

impl Flyer {
    fn knows(&mut self, e: &Ent, seen: &Obs, now: f32, react: f32, all: bool) -> bool {
        if all {
            return true;
        }
        if let Some(s) = self.seen.iter().find(|s| s.0 == e.id) {
            return now - s.1 >= react;
        }
        if seen.camera.as_ref().is_some_and(|c| in_view(c, e.pos, 0.02)) {
            self.seen.push((e.id, now));
        }
        false
    }
}

impl Bot for Flyer {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        let now = seen.time;
        let pos = me.pos;
        let (speed0, turn_rate) = match me.controller {
            Some(ControllerDesc::Flyer { speed, turn }) => (speed, turn),
            _ => (18.0, 1.6),
        };
        let vel = if me.vel.length() > 0.5 { me.vel } else { me.fwd * speed0 };
        let speed = vel.length().max(1.0);
        let dir = vel / speed;
        let yaw = dir.x.atan2(dir.z);
        let pitch = dir.y.clamp(-1.0, 1.0).asin();
        let radius = speed / turn_rate.max(0.1);
        let react = ctx.skill.reaction_frames as f32 / 60.0;
        let all = ctx.skill.sees_course;
        let pid = seen.player;
        let soft = self.soft.get_or_insert_with(|| seen.entities.iter().filter(|e| is_target(e, world) || e.has_any(crate::world::GOAL)).map(|e| e.id).collect()).clone();
        let mut cands: Vec<(u32, Vec3, String, Vec3)> = Vec::new();
        let mut given_up = self.given_up.clone();
        given_up.extend(self.done.iter().copied());
        for e in seen.entities.iter().filter(|e| Some(e.id) != pid && !given_up.contains(&e.id) && is_target(e, world)) {
            if self.knows(e, seen, now, react, all) {
                cands.push((e.id, e.pos, e.label(), e.half));
            }
        }
        let goal = goals(seen).filter(|g| !given_up.contains(&g.id)).min_by(|a, b| (a.pos - pos).length().total_cmp(&(b.pos - pos).length()));
        if let Some(g) = goal {
            if (g.pos - pos).length() < g.half.max_element() + me.half.max_element() {
                self.all_pickups = true;
            }
            if !self.all_pickups {
                let to_goal = g.pos - pos;
                let course = to_goal.normalize_or_zero();
                cands.retain(|c| {
                    let ring = thin(c.3 * 2.0).is_some() || ring_axis(world, &soft, c.1).is_some() || seen.ent(c.0).is_some_and(|e| e.tags.iter().any(|t| world.touch_tags.contains(t)));
                    let d = c.1 - pos;
                    ring || (d.length() < to_goal.length() && d.normalize_or_zero().dot(course) > ON_THE_WAY_COS)
                });
            }
        }
        let score = |p: Vec3| -> f32 {
            let d = p - pos;
            let flat = Vec3::new(d.x, 0.0, d.z);
            let ahead = flat.normalize_or_zero().dot(Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero());
            let off = flat.length() * (1.0 - ahead.clamp(-1.0, 1.0)) * 0.5;
            d.length() + if ahead < 0.5 && flat.length() < radius * 2.2 { radius * std::f32::consts::PI } else { 0.0 } + off
        };
        let pick = |skip: Option<u32>| {
            cands.iter().filter(|c| Some(c.0) != skip).min_by(|a, b| score(a.1).total_cmp(&score(b.1))).cloned().or_else(|| {
                goals(seen).filter(|g| !given_up.contains(&g.id) && Some(g.id) != skip).min_by(|a, b| (a.pos - pos).length().total_cmp(&(b.pos - pos).length())).map(|g| (g.id, g.pos, g.label(), g.half))
            })
        };
        let target = pick(None);
        let floor = if world.has_floor() { world.floor_y + 3.0 } else { f32::MIN };
        let pad = Vec3::new(me.half.x.max(me.half.z), me.half.y, me.half.x.max(me.half.z)) + Vec3::splat(PAD);
        if let Some((rid, c, n)) = self.ring {
            if target.as_ref().is_none_or(|t| t.0 != rid) {
                if (pos - c).dot(n) < pad.x {
                    self.through = Some((c, n, now));
                }
                self.ring = None;
            }
        }
        let Some((tid, tpos, tname, thalf)) = target else {
            input.move_dir = [0.0, if pos.y < floor + 2.0 { 0.6 } else { -pitch / MAX_PITCH.to_radians() }];
            return input;
        };
        self.progress.set(Some(tid), now);
        let dist = (tpos - pos).length();
        if dist < thalf.max_element() {
            self.done.push(tid);
        }
        if self.progress.update(dist, now) > GIVE_UP_S {
            ctx.gave_up.push(GiveUp { target: tid, name: tname, target_pos: tpos, at: pos, time: now, closest: self.progress.best });
            self.given_up.push(tid);
            return input;
        }
        let mut holes = vec![tpos];
        let mut aim = tpos;
        if let Some(n) = thin(thalf * 2.0).or_else(|| ring_axis(world, &soft, tpos)) {
            let n = if (pos - tpos).dot(n) < 0.0 { -n } else { n };
            aim = tpos + n * (dist * LEAD).min(LEAD_MAX);
            self.ring = Some((tid, tpos, -n));
        }
        aim.y = aim.y.max(floor);
        if let Some((c, n, t)) = self.through {
            let past = (pos - c).dot(n);
            if past < pad.x && now - t < THROUGH_S {
                aim = c + n * (past + 10.0);
                holes.push(c);
            } else {
                self.through = None;
            }
        }
        let wob = self.wobble.get_or_insert_with(|| Wander::new(ctx.skill.steer_sigma_deg.to_radians(), 0.8)).step(&mut ctx.rng, ctx.dt);
        let noise = wob + (ctx.rng.normal() * ctx.skill.aim_noise_deg * 0.1).to_radians();
        let aim = pos + super::rotate_y(aim - pos, -noise);
        if self.height.is_none() {
            let centres: Vec<Vec3> = seen.entities.iter().filter(|e| soft.contains(&e.id)).map(|e| e.pos).collect();
            let ringy: Vec<u32> = world.statics.iter().filter(|(lo, hi, _)| thin(*hi - *lo).is_some() && centres.iter().any(|c| c.cmpge(*lo).all() && c.cmple(*hi).all())).map(|s| s.2).collect();
            let floating: Vec<u32> = world.statics.iter().filter(|(lo, hi, _)| world.floats(*lo, *hi, 2.0 * pad.y)).map(|s| s.2).collect();
            self.solid = world.statics.iter().map(|s| s.2).filter(|id| !soft.contains(id) && (!world.nonflat.contains(id) || ringy.contains(id) || floating.contains(id))).collect();
            let mut skip = ringy;
            skip.extend(floating.iter().copied());
            skip.extend(soft.iter().copied());
            self.height = Some(Height::build(world, &skip, pad.x));
        }
        let kill = if world.has_floor() { world.floor_y + 1.5 } else { f32::MIN };
        let mut space = Space::new(world, &self.solid, pos, speed * HORIZON_S, &holes, kill, pad, self.height.as_ref());
        space.add(&obstacles(seen, &soft), pos, speed * HORIZON_S, pad);
        let plane = Plane { pos, yaw, pitch, speed, cruise: speed0, turn: turn_rate };
        let gain = ctx.skill.gain;
        let (alive, _) = space.fly(plane, |p| track(p, aim, gain));
        let clear = alive >= HORIZON_S;
        let (mut turn, mut climb) = track(&plane, aim, gain);
        if !clear {
            let mut best: Option<(f32, f32, (f32, f32))> = None;
            for t in [0.0f32, 0.5, -0.5, 1.0, -1.0] {
                for c in [1.0f32, 0.5, 0.0, -0.5] {
                    let (life, end) = space.fly(plane, |_| (t, c));
                    let miss = (aim - end.pos).length();
                    if best.is_none_or(|b| life > b.0 + 1e-3 || (life > b.0 - 1e-3 && miss < b.1)) {
                        best = Some((life, miss, (t, c)));
                    }
                }
            }
            if let Some((life, _, ctl)) = best {
                if life > alive {
                    (turn, climb) = ctl;
                }
            }
        }
        if speed < speed0 * SLOW {
            if let Some(h) = self.height.as_ref() {
                let open = (0..8).map(|k| super::rotate_y(Vec3::Z, k as f32 * std::f32::consts::FRAC_PI_4)).min_by(|a, b| {
                    let cost = |d: &Vec3| h.at(pos + *d * 8.0).max(world.floor_y) - d.dot((aim - pos).normalize_or_zero()) * 2.0;
                    cost(a).total_cmp(&cost(b))
                });
                if let Some(d) = open {
                    (turn, climb) = track(&plane, pos + d * 10.0 + Vec3::Y * 6.0, 1.0);
                }
            }
        }
        if pos.y < floor + 1.5 {
            climb = climb.max(0.35 / MAX_PITCH.to_radians());
        }
        input.move_dir = [turn, climb];
        let yaw_err = wrap((aim - pos).x.atan2((aim - pos).z) - yaw);
        let flat_dist = Vec3::new(tpos.x - pos.x, 0.0, tpos.z - pos.z).length();
        input.alt = clear && yaw_err.abs() > 1.2 && flat_dist < radius * 2.5;
        input.jump = ctx.skill.sees_course && clear && yaw_err.abs() < 0.15 && dist > speed * 4.0;
        input
    }
}
