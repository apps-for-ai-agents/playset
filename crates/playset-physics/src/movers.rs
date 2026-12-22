use crate::conv::*;
use crate::tuning::{MarbleTuning, MoverTuning};
use crate::{yaw_dir, yaw_of, BodyId, ControlInput, ControllerState, PhysicsWorld, Surface};
use glam::Vec3;

pub(crate) struct Marble {
    pub t: MarbleTuning,
    pub input: ControlInput,
    grounded: bool,
    ground_normal: Vec3,
    coyote: f32,
    buffer: f32,
    last_jump: bool,
    just_jumped: bool,
    just_landed: bool,
    speed: f32,
    vy: f32,
    surface: Surface,
}

impl Marble {
    pub fn new(t: MarbleTuning) -> Self {
        Marble {
            t,
            input: ControlInput::default(),
            grounded: false,
            ground_normal: Vec3::Y,
            coyote: 0.0,
            buffer: 0.0,
            last_jump: false,
            just_jumped: false,
            just_landed: false,
            speed: 0.0,
            vy: 0.0,
            surface: Surface::Default,
        }
    }

    pub fn state(&self) -> ControllerState {
        ControllerState {
            grounded: self.grounded,
            speed: self.speed,
            vertical_speed: self.vy,
            just_jumped: self.just_jumped,
            just_landed: self.just_landed,
            surface: self.surface,
            ..Default::default()
        }
    }

    pub fn pre_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        let Some(e) = w.entries.get(&id) else { return };
        let handle = e.handle;
        let mask = e.mask;
        let Some(rb) = w.rw.bodies.get(handle) else { return };
        let center = gv(rb.translation());
        let v = gv(rb.linvel());
        let m = rb.mass().max(1e-4);
        let r = self.t.radius;
        let was = self.grounded;
        self.just_jumped = false;
        self.just_landed = false;
        let ground = w.ray_internal(center, -Vec3::Y, r + 0.12, Some(handle), mask, false, false);
        self.grounded = ground.is_some_and(|g| g.2.y > 0.5);
        if let Some(g) = ground {
            self.ground_normal = g.2;
            self.surface = w.surface(BodyId(g.0));
        } else {
            self.ground_normal = Vec3::Y;
            self.surface = Surface::Default;
        }
        if self.grounded && !was {
            self.just_landed = true;
        }
        let pressed = self.input.jump && !self.last_jump;
        self.last_jump = self.input.jump;
        if pressed {
            self.buffer = self.t.jump_buffer;
        } else {
            self.buffer = (self.buffer - dt).max(0.0);
        }
        if self.grounded {
            self.coyote = self.t.coyote_time;
        } else {
            self.coyote = (self.coyote - dt).max(0.0);
        }
        let d = {
            let d = horizontal(self.input.move_dir);
            if d.length() > 1.0 {
                d.normalize()
            } else {
                d
            }
        };
        let vh = horizontal(v);
        let wall_n = if d.length() > 0.01 {
            let dn = d.normalize();
            w.wall_contacts(id).iter().map(|(p, _)| (center - *p).normalize_or_zero()).filter(|n| n.y < 0.6 && n.dot(dn) < -0.05).map(|n| horizontal(n).normalize_or_zero()).find(|n| n.length() > 0.5)
        } else {
            None
        };
        let Some(rb) = w.rw.bodies.get_mut(handle) else { return };
        if d.length() > 0.01 {
            let spin = gv(rb.angvel()).cross(self.ground_normal * r).dot(d.normalize());
            let along = vh.dot(d.normalize()).max(if self.grounded { spin } else { f32::MIN });
            let room = ((self.t.max_speed - along) / (0.15 * self.t.max_speed)).clamp(0.0, 1.0);
            if self.grounded {
                let n = self.ground_normal;
                let dir = (d - n * d.dot(n)).normalize_or_zero() * d.length();
                let i_eff = 1.4 * m * r * r;
                let into_wall = wall_n.map(|wn| (-wn.dot(d.normalize())).max(0.0)).unwrap_or(0.0);
                let tau = n.cross(dir) * (self.t.roll_accel * room * (1.0 - 0.85 * into_wall) * i_eff / r);
                rb.apply_torque_impulse(rv(tau * dt), true);
                let dn = d.normalize();
                let fwd = vh.dot(dn);
                if let Some(wn) = wall_n {
                    let along_wall = dn - wn * dn.dot(wn);
                    if along_wall.length() > 0.05 {
                        rb.apply_impulse(rv(along_wall.normalize() * self.t.grip * 0.5 * d.length() * dt * m), true);
                    }
                } else {
                    let side = vh - dn * fwd;
                    if side.length() > 0.05 && fwd > -0.5 {
                        rb.apply_impulse(rv(-side.normalize() * side.length().min(self.t.grip * d.length() * dt) * m), true);
                    }
                    if fwd < -0.2 && vh.length() > 2.0 {
                        rb.apply_impulse(rv(dn * (-fwd).min(self.t.counter_brake * d.length() * dt) * m), true);
                    }
                }
            } else {
                rb.apply_impulse(rv(d * self.t.air_accel * room * m * dt), true);
                let dn = d.normalize();
                let sp = vh.length();
                if sp > 0.3 && vh.dot(dn) > 0.2 * sp {
                    let vn = vh / sp;
                    let perp = dn - vn * dn.dot(vn);
                    if perp.length() > 0.01 {
                        rb.apply_impulse(rv(perp.normalize() * (perp.length() * sp).min(self.t.air_grip * d.length() * dt) * m), true);
                    }
                }
            }
        } else if self.t.brake > 0.0 && self.grounded {
            let s = vh.length();
            if s > 0.01 {
                rb.apply_impulse(rv(-vh / s * (self.t.brake * dt).min(s) * m), true);
            }
        }
        if self.grounded && self.t.overspeed_drag > 0.0 {
            let s = v.length();
            if s > self.t.max_speed {
                let excess = s - self.t.max_speed;
                rb.apply_impulse(rv(-v / s * (excess * self.t.overspeed_drag * dt).min(excess) * m), true);
            }
        }
        if self.buffer > 0.0 && (self.grounded || self.coyote > 0.0) && self.t.jump_height > 0.0 {
            let g = w.gravity.length() * rb.gravity_scale();
            let vj = (2.0 * g * self.t.jump_height).sqrt();
            let cur = gv(rb.linvel());
            let n = if self.grounded { self.ground_normal } else { Vec3::Y };
            let up = n.dot(cur);
            if up < vj {
                rb.apply_impulse(rv(n * (vj - up) * m), true);
            }
            self.buffer = 0.0;
            self.coyote = 0.0;
            self.grounded = false;
            self.just_jumped = true;
        }
    }

    pub fn post_step(&mut self, w: &mut PhysicsWorld, id: u32, _dt: f32) {
        if let Some(rb) = w.entries.get(&id).and_then(|e| w.rw.bodies.get(e.handle)) {
            let v = gv(rb.linvel());
            self.speed = horizontal(v).length();
            self.vy = v.y;
        }
    }
}

pub(crate) struct Mover {
    pub t: MoverTuning,
    pub input: ControlInput,
    pub yaw: f32,
    aim_yaw: f32,
    grounded: bool,
    dash_t: f32,
    dash_cd: f32,
    invuln: f32,
    dash_dir: Vec3,
    last_alt: bool,
    knock_t: f32,
    speed: f32,
    vy: f32,
}

impl Mover {
    pub fn new(t: MoverTuning, yaw: f32) -> Self {
        Mover {
            t,
            input: ControlInput::default(),
            yaw,
            aim_yaw: yaw,
            grounded: false,
            dash_t: 0.0,
            dash_cd: 0.0,
            invuln: 0.0,
            dash_dir: yaw_dir(yaw),
            last_alt: false,
            knock_t: 0.0,
            speed: 0.0,
            vy: 0.0,
        }
    }

    pub fn knock(&mut self) {
        self.knock_t = 0.25;
        self.dash_t = 0.0;
    }

    pub fn state(&self) -> ControllerState {
        ControllerState {
            grounded: self.grounded,
            speed: self.speed,
            vertical_speed: self.vy,
            facing: self.yaw,
            aim: self.aim_yaw,
            dashing: self.dash_t > 0.0,
            dash_ready: self.t.dash_distance > 0.0 && self.dash_cd <= 0.0,
            invulnerable: self.invuln > 0.0,
            ..Default::default()
        }
    }

    pub fn pre_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        let Some(e) = w.entries.get(&id) else { return };
        let handle = e.handle;
        let mask = e.mask;
        let Some(rb) = w.rw.bodies.get(handle) else { return };
        let base = gv(rb.translation());
        let v = gv(rb.linvel());
        self.grounded = w.ray_internal(base + Vec3::Y * 0.3, -Vec3::Y, 0.45, Some(handle), mask, false, false).is_some();
        let alt_pressed = self.input.alt && !self.last_alt;
        self.last_alt = self.input.alt;
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.invuln = (self.invuln - dt).max(0.0);
        self.knock_t = (self.knock_t - dt).max(0.0);
        let wish = {
            let d = horizontal(self.input.move_dir);
            if d.length() > 1.0 {
                d.normalize()
            } else {
                d
            }
        };
        if alt_pressed && self.t.dash_distance > 0.0 && self.dash_cd <= 0.0 && self.dash_t <= 0.0 {
            self.dash_dir = if wish.length() > 0.2 { wish.normalize() } else { yaw_dir(self.yaw) };
            self.dash_t = self.t.dash_time;
            self.dash_cd = self.t.dash_cooldown + self.t.dash_time;
            self.invuln = self.t.dash_time + self.t.invuln_extra;
        }
        let vh = horizontal(v);
        let new_vh = if self.dash_t > 0.0 {
            self.dash_t -= dt;
            if self.dash_t <= 0.0 {
                self.dash_t = 0.0;
                self.dash_dir * self.t.speed * wish.length().max(0.0)
            } else {
                self.dash_dir * (self.t.dash_distance / self.t.dash_time)
            }
        } else {
            let target = wish * self.t.speed;
            let speeding_up = target.length() > vh.length() * 0.98 && target.dot(vh) >= 0.0;
            let rate = if speeding_up { self.t.speed / self.t.accel_time } else { self.t.speed / self.t.decel_time };
            let k = if self.knock_t > 0.0 { 0.15 } else { 1.0 };
            approach_vec(vh, target, rate * k * dt)
        };
        self.speed = new_vh.length();
        self.vy = v.y;
        if let Some(rb) = w.rw.bodies.get_mut(handle) {
            rb.set_linvel(rv(new_vh + Vec3::Y * v.y), true);
        }
        let aim = horizontal(self.input.aim);
        if self.t.aim && aim.length() > 0.2 {
            self.aim_yaw = yaw_of(aim);
            self.yaw = self.aim_yaw;
        } else {
            let d = if self.dash_t > 0.0 {
                Some(self.dash_dir)
            } else if wish.length() > 0.1 {
                Some(wish)
            } else {
                None
            };
            if let Some(d) = d {
                let ty = yaw_of(d);
                self.yaw = wrap_angle(self.yaw + wrap_angle(ty - self.yaw) * exp_blend(self.t.face_rate, dt));
            }
            self.aim_yaw = self.yaw;
        }
    }

    pub fn post_step(&mut self, w: &mut PhysicsWorld, id: u32, _dt: f32) {
        if let Some(rb) = w.entries.get(&id).and_then(|e| w.rw.bodies.get(e.handle)) {
            let v = gv(rb.linvel());
            self.speed = horizontal(v).length();
            self.vy = v.y;
        }
    }
}
