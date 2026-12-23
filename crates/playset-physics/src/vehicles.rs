use crate::conv::*;
use crate::tuning::{FlyerTuning, KartTuning};
use crate::{yaw_dir, yaw_of, BodyId, ControlInput, ControllerState, PhysicsWorld, Surface};
use glam::{Quat, Vec3};

pub(crate) struct Kart {
    pub t: KartTuning,
    pub input: ControlInput,
    pub heading: f32,
    normal: Vec3,
    grounded: bool,
    air_t: f32,
    last_jump: bool,
    hopping: bool,
    hop_t: f32,
    drifting: bool,
    drift_dir: f32,
    drift_charge: f32,
    drift_level: u8,
    drift_vis: f32,
    boost_t: f32,
    kick: bool,
    surface: Surface,
    pre_v: Vec3,
    speed: f32,
    steer: f32,
    throttle: f32,
    wall_hit: f32,
    wall_normal: Vec3,
    just_jumped: bool,
    just_landed: bool,
    knock_t: f32,
    vy: f32,
    scrape: f32,
}

pub const SCRAPE_AFTER_S: f32 = 0.6;
pub const SCRAPE_SPEED: f32 = 0.6;
pub const SCRAPE_DRAG: f32 = 16.0;
pub const SCRAPE_INTO: f32 = 0.05;
pub const SCRAPE_VIN: f32 = 0.5;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Kart {
    pub fn new(t: KartTuning, yaw: f32) -> Self {
        Kart {
            t,
            input: ControlInput::default(),
            heading: yaw,
            normal: Vec3::Y,
            grounded: false,
            air_t: 0.0,
            last_jump: false,
            hopping: false,
            hop_t: 0.0,
            drifting: false,
            drift_dir: 0.0,
            drift_charge: 0.0,
            drift_level: 0,
            drift_vis: 0.0,
            boost_t: 0.0,
            kick: false,
            surface: Surface::Default,
            pre_v: Vec3::ZERO,
            speed: 0.0,
            steer: 0.0,
            throttle: 0.0,
            wall_hit: 0.0,
            wall_normal: Vec3::ZERO,
            just_jumped: false,
            just_landed: false,
            knock_t: 0.0,
            vy: 0.0,
            scrape: 0.0,
        }
    }

    pub fn teleport(&mut self, yaw: f32) {
        self.heading = yaw;
        self.drifting = false;
        self.drift_level = 0;
        self.drift_charge = 0.0;
        self.boost_t = 0.0;
        self.hopping = false;
        self.pre_v = Vec3::ZERO;
        self.normal = Vec3::Y;
        self.scrape = 0.0;
    }

    pub fn knock(&mut self) {
        self.knock_t = 0.4;
        self.drifting = false;
        self.drift_level = 0;
        self.drift_charge = 0.0;
    }

    pub fn visual_rot(&self) -> Quat {
        let yaw = self.heading - self.drift_vis * self.t.drift_angle_deg.to_radians();
        Quat::from_rotation_arc(Vec3::Y, self.normal) * Quat::from_rotation_y(yaw)
    }

    pub fn state(&self) -> ControllerState {
        ControllerState {
            grounded: self.grounded,
            speed: self.speed,
            vertical_speed: self.vy,
            drifting: self.drifting,
            boost: self.boost_t,
            just_jumped: self.just_jumped,
            just_landed: self.just_landed,
            facing: self.heading,
            steer: self.steer,
            drift_level: self.drift_level,
            drift_dir: self.drift_dir,
            wall_hit: self.wall_hit,
            wall_normal: self.wall_normal,
            surface: self.surface,
            throttle: self.throttle,
            ..Default::default()
        }
    }

    fn start_boost(&mut self, time: f32) {
        if self.boost_t <= 0.0 {
            self.kick = true;
        }
        self.boost_t = self.boost_t.max(time);
    }

    pub fn pre_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        let Some(e) = w.entries.get(&id) else { return };
        let handle = e.handle;
        let mask = e.mask;
        let Some(rb) = w.rw.bodies.get(handle) else { return };
        let t = self.t.clone();
        let r = t.radius;
        let center = gv(rb.translation()) + Vec3::Y * r;
        let v = gv(rb.linvel());
        self.just_jumped = false;
        self.just_landed = false;
        self.knock_t = (self.knock_t - dt).max(0.0);
        let ground = w.ray_internal(center, -Vec3::Y, r + 0.35, Some(handle), mask, false, false).filter(|g| g.2.y > 0.45 && g.3 <= r + 0.15);
        let now = ground.is_some() && !(self.hopping && self.hop_t < 0.05);
        if now && !self.grounded && self.air_t > 0.08 {
            self.just_landed = true;
        }
        self.grounded = now;
        self.air_t = if now { 0.0 } else { self.air_t + dt };
        self.surface = if now { ground.map(|g| w.surface(BodyId(g.0))).unwrap_or_default() } else { Surface::Default };
        let n_phys = if now { ground.map(|g| g.2).unwrap_or(Vec3::Y) } else { Vec3::Y };
        self.normal = self.normal.lerp(n_phys, exp_blend(t.tilt_rate, dt)).normalize();
        let steer = self.input.move_dir.x.clamp(-1.0, 1.0);
        let throttle = self.input.move_dir.z.clamp(-1.0, 1.0);
        self.steer = steer;
        self.throttle = throttle;
        let hop_button = self.input.jump || self.input.alt;
        let pressed = hop_button && !self.last_jump;
        self.last_jump = hop_button;
        let held = hop_button || self.input.jump_held;

        let f0 = yaw_dir(self.heading);
        let fwd = (f0 - n_phys * f0.dot(n_phys)).try_normalize().unwrap_or(f0);
        let lat = n_phys.cross(fwd);
        let mut vf = v.dot(fwd);
        let mut vl = v.dot(lat);
        let mut vn = v.dot(n_phys);

        if now && self.surface == Surface::Boost {
            self.start_boost(t.boost_pad_time);
        }
        let offroad = self.surface == Surface::Offroad && self.boost_t <= 0.0;
        let ice = self.surface == Surface::Ice;
        let scraping = self.scrape > SCRAPE_AFTER_S && self.boost_t <= 0.0;
        let top = t.top_speed * if offroad { t.offroad_speed } else { 1.0 } * if self.boost_t > 0.0 { t.boost_speed } else { 1.0 } * if scraping { SCRAPE_SPEED } else { 1.0 };

        if now {
            let grip = if self.drifting { t.drift_grip } else { t.grip } * if ice { 0.25 } else { 1.0 } * if self.knock_t > 0.0 { 0.3 } else { 1.0 };
            let k = exp_blend(grip, dt);
            let vl_new = vl * (1.0 - k);
            let mag = (vf * vf + vl * vl - vl_new * vl_new).max(0.0).sqrt();
            if vf.abs() > 1e-4 {
                vf = vf.signum() * (vf.abs() + (mag - vf.abs()) * 0.85);
            }
            vl = vl_new;
            if self.kick {
                vf = vf.max(t.top_speed) + 1.5;
                self.kick = false;
            }
            let accel_k = if self.boost_t > 0.0 { t.boost_accel } else { 1.0 };
            let ctl = if self.knock_t > 0.0 { 0.0 } else { 1.0 };
            if throttle * ctl > 0.05 || self.boost_t > 0.0 {
                let thr = if self.boost_t > 0.0 { 1.0 } else { throttle };
                let tgt = top * thr;
                if vf < -0.5 {
                    vf += t.brake * dt;
                } else if vf < tgt {
                    let x = (vf / top).clamp(0.0, 1.0);
                    let a = t.accel * accel_k * (1.0 - 0.65 * x * x);
                    vf = (vf + a * dt).min(tgt);
                } else {
                    let d = if scraping { SCRAPE_DRAG } else if offroad { t.offroad_drag } else { t.coast_drag * 1.5 };
                    vf = (vf - d * dt).max(tgt);
                }
            } else if throttle * ctl < -0.05 {
                if vf > 0.5 {
                    vf = (vf - t.brake * (-throttle) * dt).max(0.0);
                } else {
                    vf = (vf - t.accel * 0.6 * dt).max(-t.top_speed * t.reverse_speed * (-throttle));
                }
            } else {
                let d = t.coast_drag + if offroad { t.offroad_drag * 0.5 } else { 0.0 };
                vf = approach(vf, 0.0, d * dt);
            }
        } else {
            vl *= 1.0 - exp_blend(t.air_grip, dt);
        }

        if pressed && now {
            vn = vn.max(0.0) + t.hop_speed;
            self.hopping = true;
            self.hop_t = 0.0;
            self.just_jumped = true;
            self.grounded = false;
        }
        if self.hopping {
            self.hop_t += dt;
            if (now && self.hop_t > 0.05) || self.hop_t > 0.6 {
                self.hopping = false;
                if t.drift && held && steer.abs() > 0.3 && vf > t.top_speed * t.drift_min_speed && !self.drifting {
                    self.drifting = true;
                    self.drift_dir = steer.signum();
                    self.drift_charge = 0.0;
                    self.drift_level = 0;
                }
            }
        }
        if self.drifting {
            let too_slow = vf < t.top_speed * t.drift_min_speed * 0.7;
            if !held || too_slow || self.air_t > 0.6 {
                if !held && self.drift_level > 0 {
                    let bt = t.boost_times[(self.drift_level - 1).min(2) as usize];
                    self.start_boost(bt);
                }
                self.drifting = false;
                self.drift_level = 0;
                self.drift_charge = 0.0;
            } else if now {
                self.drift_charge += dt * (1.0 + 0.8 * (steer * self.drift_dir).max(0.0));
                self.drift_level = t.drift_levels.iter().filter(|l| self.drift_charge >= **l).count() as u8;
            }
        }
        if !self.drifting {
            self.drift_dir = 0.0;
        }
        if self.boost_t > 0.0 {
            self.boost_t = (self.boost_t - dt).max(0.0);
        }

        let sa = vf.abs();
        let hs = lerp(1.0, t.high_speed_turn, (sa / t.top_speed).min(1.0));
        let mut yaw_rate = if self.drifting {
            let s = steer * self.drift_dir;
            let k = if s >= 0.0 { lerp(t.drift_turn_mid, t.drift_turn_in, s) } else { lerp(t.drift_turn_mid, t.drift_turn_out, -s) };
            -self.drift_dir * t.turn * k * hs
        } else {
            let sf = (sa / t.min_turn_speed).min(1.0) * hs;
            -steer * t.turn * sf * if vf < -0.1 { -1.0 } else { 1.0 }
        };
        if !now {
            yaw_rate *= 0.6;
        }
        self.heading = wrap_angle(self.heading + yaw_rate * dt);
        self.drift_vis = approach(self.drift_vis, if self.drifting { self.drift_dir } else { 0.0 }, dt * 5.0);

        let new_v = fwd * vf + lat * vl + n_phys * vn;
        self.pre_v = new_v;
        self.speed = vf;
        self.vy = new_v.y;
        if let Some(rb) = w.rw.bodies.get_mut(handle) {
            rb.set_linvel(rv(new_v), true);
        }
    }

    pub fn post_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        self.wall_hit = 0.0;
        self.wall_normal = Vec3::ZERO;
        self.scrape = (self.scrape - dt).max(0.0);
        let Some(center) = w.collider_center(id) else { return };
        let mut best: Option<(f32, Vec3)> = None;
        for (p, _) in w.wall_contacts(id) {
            let Some(n) = horizontal(center - p).try_normalize() else { continue };
            if (center - p).normalize_or_zero().y > 0.55 {
                continue;
            }
            let vin = self.pre_v.dot(n);
            if best.is_none_or(|b| vin < b.0) {
                best = Some((vin, n));
            }
        }
        let Some((_, n)) = best else { return };
        self.wall_normal = n;
        let ph = horizontal(self.pre_v);
        let vy = self.pre_v.y;
        let sp = ph.length();
        let f = yaw_dir(self.heading);
        let tg = {
            let t = Vec3::new(-n.z, 0.0, n.x);
            if t.dot(f) >= 0.0 { t } else { -t }
        };
        let into = -f.dot(n);
        let vin = ph.dot(n);
        if into > SCRAPE_INTO || vin < -SCRAPE_VIN {
            self.scrape = (self.scrape + dt * 3.0).min(SCRAPE_AFTER_S * 3.0);
        }
        let t = &self.t;
        let pinned = sp < 3.0 && self.throttle > 0.1 && into > 0.2;
        if vin > -0.8 && into < 0.4 && !pinned {
            self.wall_hit = (-vin).max(0.0);
            return;
        }
        let mut v = ph;
        if vin < 0.0 {
            self.wall_hit = -vin;
            let sin_in = (-vin / sp.max(1e-3)).clamp(0.0, 1.0);
            let along = ph.dot(tg);
            if sin_in < t.wall_glance && along > 0.0 {
                let keep = 1.0 - (1.0 - t.wall_speed_keep) * sin_in * sin_in;
                let steeper = ((sin_in - 0.5) / 0.1).clamp(0.0, 1.0);
                let carried = lerp(sp, along, steeper * steeper * (3.0 - 2.0 * steeper));
                v = tg * carried * keep + n * (-vin * t.wall_bounce * 0.3).min(1.5);
            } else {
                v = ph - n * vin * (1.0 + t.wall_bounce);
                v = v * (1.0 - (1.0 - t.wall_speed_keep) * sin_in);
            }
            if -vin > 4.0 && self.drifting {
                self.drifting = false;
                self.drift_level = 0;
                self.drift_charge = 0.0;
            }
        }
        if into > 0.0 {
            let ang = into.clamp(0.0, 1.0).asin();
            let steep = ang > t.wall_glance.asin();
            let k = if steep { 0.3 } else { 0.75 };
            let ty = yaw_of(tg);
            let d = wrap_angle(ty - self.heading);
            self.heading = wrap_angle(self.heading + d * k);
            if !steep {
                let fwd = yaw_dir(self.heading);
                let s = v.length();
                let along = v.dot(tg).max(0.0);
                if along > 0.5 && s > 0.5 {
                    v = (fwd * along + n * v.dot(n).max(0.0)).normalize_or_zero() * s;
                }
            }
        }
        let v = v + Vec3::Y * vy;
        if let Some(rb) = w.entries.get(&id).and_then(|e| w.rw.bodies.get_mut(e.handle)) {
            rb.set_linvel(rv(v), true);
        }
        self.pre_v = v;
    }
}

pub(crate) struct Flyer {
    pub t: FlyerTuning,
    pub input: ControlInput,
    pub yaw: f32,
    pitch: f32,
    roll: f32,
    speed: f32,
    fuel: f32,
    boosting: bool,
    pre_v: Vec3,
    wall_hit: f32,
}

impl Flyer {
    pub fn new(t: FlyerTuning, yaw: f32) -> Self {
        Flyer { speed: t.speed, fuel: t.boost_time, t, input: ControlInput::default(), yaw, pitch: 0.0, roll: 0.0, boosting: false, pre_v: Vec3::ZERO, wall_hit: 0.0 }
    }

    pub fn teleport(&mut self, yaw: f32) {
        self.yaw = yaw;
        self.pitch = 0.0;
        self.roll = 0.0;
        self.speed = self.t.speed;
    }

    pub fn visual_rot(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch) * Quat::from_rotation_z(self.roll)
    }

    pub fn state(&self) -> ControllerState {
        ControllerState {
            speed: self.speed,
            vertical_speed: self.pre_v.y,
            boost: if self.boosting { self.fuel.max(0.01) } else { 0.0 },
            facing: self.yaw,
            steer: self.input.move_dir.x.clamp(-1.0, 1.0),
            throttle: self.fuel / self.t.boost_time.max(1e-3),
            wall_hit: self.wall_hit,
            ..Default::default()
        }
    }

    pub fn pre_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        let Some(e) = w.entries.get(&id) else { return };
        let handle = e.handle;
        let t = self.t.clone();
        let turn = self.input.move_dir.x.clamp(-1.0, 1.0);
        let climb = self.input.move_dir.y.clamp(-1.0, 1.0);
        self.yaw = wrap_angle(self.yaw - turn * t.turn * dt);
        let target_pitch = climb * t.max_pitch_deg.to_radians();
        self.pitch = approach(self.pitch, target_pitch, t.pitch_rate * dt);
        self.roll += (turn * t.max_bank_deg.to_radians() - self.roll) * exp_blend(6.0, dt);
        let want = self.input.jump || self.input.jump_held;
        if want && self.fuel > 0.0 {
            self.boosting = true;
            self.fuel = (self.fuel - dt).max(0.0);
        } else {
            self.boosting = false;
            if !want {
                self.fuel = (self.fuel + t.boost_recharge * dt).min(t.boost_time);
            }
        }
        let target = t.speed * if self.boosting { t.boost_speed } else { 1.0 } * if self.input.alt { t.min_speed } else { 1.0 };
        self.speed = approach(self.speed, target, t.accel * if self.boosting { 2.0 } else { 1.0 } * dt);
        let cp = self.pitch.cos();
        let fwd = Vec3::new(self.yaw.sin() * cp, self.pitch.sin(), self.yaw.cos() * cp);
        let v = fwd * self.speed;
        self.pre_v = v;
        if let Some(rb) = w.rw.bodies.get_mut(handle) {
            rb.set_linvel(rv(v), true);
        }
    }

    pub fn post_step(&mut self, w: &mut PhysicsWorld, id: u32, _dt: f32) {
        self.wall_hit = 0.0;
        let Some(center) = w.collider_center(id) else { return };
        let mut best: Option<(f32, Vec3)> = None;
        for (p, _) in w.wall_contacts(id) {
            let Some(n) = (center - p).try_normalize() else { continue };
            let vin = self.pre_v.dot(n);
            if best.is_none_or(|b| vin < b.0) {
                best = Some((vin, n));
            }
        }
        let Some((vin, n)) = best else { return };
        if vin > -0.3 {
            return;
        }
        let v = (self.pre_v - n * vin * (1.0 + self.t.bounce)) * 0.7;
        self.wall_hit = -vin;
        self.speed *= 0.7;
        if let Some(d) = v.try_normalize() {
            if horizontal(d).length() > 0.1 {
                let ty = yaw_of(d);
                self.yaw = wrap_angle(self.yaw + wrap_angle(ty - self.yaw) * 0.6);
            }
            self.pitch = d.y.clamp(-1.0, 1.0).asin().clamp(-self.t.max_pitch_deg.to_radians(), self.t.max_pitch_deg.to_radians());
        }
        if let Some(rb) = w.entries.get(&id).and_then(|e| w.rw.bodies.get_mut(e.handle)) {
            rb.set_linvel(rv(v), true);
        }
        self.pre_v = v;
    }
}
