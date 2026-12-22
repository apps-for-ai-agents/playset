use super::{xz, Bot, Ctx};
use crate::sim::Obs;
use crate::skill::Wander;
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;

#[derive(Default)]
pub struct Route {
    pub pts: Vec<Vec3>,
    pub cum: Vec<f32>,
    pub len: f32,
    pub closed: bool,
}

impl Route {
    pub fn new(mut pts: Vec<Vec3>, closed: bool) -> Route {
        pts.dedup_by(|a, b| (*a - *b).length() < 0.05);
        let mut cum = vec![0.0];
        let n = pts.len();
        let segs = if closed { n } else { n.saturating_sub(1) };
        for i in 0..segs {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            cum.push(cum[i] + xz(b - a).length());
        }
        let len = *cum.last().unwrap_or(&0.0);
        Route { pts, cum, len, closed }
    }
    pub fn segs(&self) -> usize {
        self.cum.len().saturating_sub(1)
    }
    pub fn project(&self, p: Vec3, hint: Option<usize>, window: usize) -> (usize, f32, f32) {
        let n = self.segs();
        if n == 0 {
            return (0, 0.0, 0.0);
        }
        let range: Box<dyn Iterator<Item = usize>> = match hint {
            Some(h) if n > 2 * window => Box::new((0..=2 * window).map(move |k| (h + n - window + k) % n)),
            _ => Box::new(0..n),
        };
        let mut best = (0, 0.0, f32::MAX);
        for i in range {
            let a = self.pts[i];
            let b = self.pts[(i + 1) % self.pts.len()];
            let ab = xz(b - a);
            let l2 = ab.length_squared().max(1e-6);
            let t = (xz(p - a).dot(ab) / l2).clamp(0.0, 1.0);
            let q = a + (b - a) * t;
            let d = xz(p - q).length();
            if d < best.2 {
                best = (i, self.cum[i] + t * (self.cum[i + 1] - self.cum[i]), d);
            }
        }
        best
    }
    pub fn at(&self, s: f32) -> Vec3 {
        if self.pts.is_empty() {
            return Vec3::ZERO;
        }
        let s = if self.closed && self.len > 0.0 { s.rem_euclid(self.len) } else { s.clamp(0.0, self.len) };
        let i = match self.cum.binary_search_by(|c| c.partial_cmp(&s).unwrap_or(std::cmp::Ordering::Less)) {
            Ok(i) => i.min(self.segs().saturating_sub(1)),
            Err(i) => i.saturating_sub(1).min(self.segs().saturating_sub(1)),
        };
        let a = self.pts[i];
        let b = self.pts[(i + 1) % self.pts.len()];
        let seg = (self.cum[i + 1] - self.cum[i]).max(1e-6);
        a + (b - a) * ((s - self.cum[i]) / seg).clamp(0.0, 1.0)
    }
    pub fn tangent(&self, s: f32) -> Vec3 {
        xz(self.at(s + 0.5) - self.at(s - 0.5)).normalize_or_zero()
    }
    pub fn radius(&self, s: f32, span: f32) -> f32 {
        let a = self.at(s - span);
        let b = self.at(s);
        let c = self.at(s + span);
        circumradius(xz(a), xz(b), xz(c))
    }
    pub fn min_radius(&self, s0: f32, s1: f32, step: f32) -> (f32, f32) {
        let mut best = (f32::MAX, s0);
        let mut s = s0;
        while s <= s1 {
            let r = self.radius(s, 2.5);
            if r < best.0 {
                best = (r, s);
            }
            s += step;
        }
        best
    }
}

pub fn circumradius(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let ab = (b - a).length();
    let bc = (c - b).length();
    let ca = (a - c).length();
    let cross = (b - a).cross(c - a).length();
    if cross < 1e-5 {
        return f32::MAX;
    }
    ab * bc * ca / (2.0 * cross)
}

pub struct Kart {
    route: Option<Route>,
    seg: Option<usize>,
    wander: Option<Wander>,
    steer: f32,
    stuck: f32,
    reverse: f32,
    pub progress: f32,
}

impl Default for Kart {
    fn default() -> Self {
        Kart { route: None, seg: None, wander: None, steer: 0.0, stuck: 0.0, reverse: 0.0, progress: 0.0 }
    }
}

impl Bot for Kart {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let Some(me) = seen.player_ent() else { return input };
        if self.route.is_none() {
            let closed = world.track.as_ref().map(|t| t.closed).unwrap_or(false);
            self.route = Some(Route::new(world.route(), closed));
        }
        let route = self.route.as_ref().unwrap();
        if route.pts.len() < 2 {
            input.move_dir = [0.0, 1.0];
            return input;
        }
        let wander = self.wander.get_or_insert_with(|| Wander::new(ctx.skill.line_noise, 2.5));
        let offset = wander.step(&mut ctx.rng, ctx.dt);
        let (seg, s, _) = route.project(me.pos, self.seg, 12);
        self.seg = Some(seg);
        if route.len > 0.0 {
            self.progress = self.progress.max(s / route.len);
        }
        let speed = xz(me.vel).length();
        let caps = world.caps.clone().unwrap_or_else(|| crate::world::Caps::from_controller(&playset_physics::ControllerDesc::Kart { top_speed: 20.0, accel: 12.0, turn: 2.0, drift: true }, 9.81, 1.0));
        let look = 3.0 + 0.45 * speed;
        let tan = route.tangent(s + look);
        let normal = Vec3::new(-tan.z, 0.0, tan.x);
        let half_w = world.track.as_ref().map(|t| t.width * 0.5).unwrap_or(4.0);
        let target = route.at(s + look) + normal * offset.clamp(-half_w * 0.6, half_w * 0.6);
        let fwd = xz(me.fwd).normalize_or_zero();
        let fwd = if fwd.length_squared() < 0.5 { xz(me.vel).normalize_or(Vec3::NEG_Z) } else { fwd };
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let to = xz(target - me.pos).normalize_or_zero();
        let ang = to.dot(right).atan2(to.dot(fwd));
        let gain = 1.0 / 0.45;
        let raw = (ang * gain).clamp(-1.0, 1.0);
        let lag = (ctx.dt / (ctx.skill.reaction_frames as f32 * ctx.dt * 0.6 + 0.02)).min(1.0);
        self.steer += (raw - self.steer) * lag;
        let omega = caps.top_speed / caps.min_turn_radius.max(0.5);
        let brake_decel = caps.accel.max(4.0) * 1.2;
        let horizon = speed * speed / (2.0 * brake_decel) * if ctx.skill.decide_frames >= 20 { 0.7 } else { 1.0 } + 6.0;
        let mut target_speed = caps.top_speed;
        let mut tight = false;
        let mut s2 = s + 1.0;
        while s2 <= s + horizon {
            let r = route.radius(s2, 2.5);
            let v_allow = (omega * r).min(caps.top_speed);
            let dist = s2 - s;
            let v_here = (v_allow * v_allow + 2.0 * brake_decel * dist).sqrt();
            target_speed = target_speed.min(v_here);
            if dist < 12.0 && r < caps.min_turn_radius * 1.5 {
                tight = true;
            }
            s2 += 1.0;
        }
        let mut throttle = if speed < target_speed * 0.97 {
            1.0
        } else if speed > target_speed * 1.08 {
            -1.0
        } else {
            0.3
        };
        if self.reverse > 0.0 {
            self.reverse -= ctx.dt;
            input.move_dir = [-self.steer.signum(), -1.0];
            return input;
        }
        if throttle > 0.5 && speed < 0.8 && seen.time > 1.5 {
            self.stuck += ctx.dt;
            if self.stuck > 1.2 {
                self.stuck = 0.0;
                self.reverse = 0.9;
            }
        } else {
            self.stuck = 0.0;
        }
        if speed < 2.0 {
            throttle = 1.0;
        }
        input.move_dir = [self.steer, throttle];
        input.alt = tight && speed > caps.top_speed * 0.55 && self.steer.abs() > 0.5;
        input
    }
}
