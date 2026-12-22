use crate::conv::*;
use crate::tuning::PlatformerTuning;
use crate::world::SKIN;
use crate::{yaw_dir, yaw_of, BodyId, ControlInput, ControllerState, PhysicsWorld, Surface};
use glam::{Quat, Vec3};
use rapier3d::dynamics::RigidBodyHandle;
use rapier3d::geometry::SharedShape;
use rapier3d::math::Pose;

#[derive(Default)]
struct SlideOut {
    walls: Vec<Vec3>,
    ceiling: bool,
    pushes: Vec<(u32, Vec3, Vec3)>,
}

pub(crate) struct Platformer {
    pub t: PlatformerTuning,
    pub input: ControlInput,
    pub pos: Vec3,
    pub yaw: f32,
    vel_h: Vec3,
    vy: f32,
    grounded: bool,
    ground_normal: Vec3,
    ground: Option<u32>,
    ground_pose: Option<Pose>,
    ground_moving: bool,
    platform_vel: Vec3,
    coyote: f32,
    buffer: f32,
    rising: bool,
    air_jumps_left: u32,
    dash_t: f32,
    dash_cd: f32,
    dash_dir: Vec3,
    air_dash_used: bool,
    last_jump: bool,
    last_alt: bool,
    surface: Surface,
    just_jumped: bool,
    just_landed: bool,
    skidding: bool,
    wall_hit: f32,
    knock_t: f32,
}

fn rotate_towards(a: Vec3, b: Vec3, max_angle: f32) -> Vec3 {
    let dot = a.dot(b).clamp(-1.0, 1.0);
    let ang = dot.acos();
    if ang <= max_angle {
        return b;
    }
    let s = if a.cross(b).y >= 0.0 { 1.0 } else { -1.0 };
    Quat::from_rotation_y(s * max_angle) * a
}

impl Platformer {
    pub fn new(t: PlatformerTuning, pos: Vec3, yaw: f32) -> Self {
        Platformer {
            air_jumps_left: t.air_jumps,
            t,
            input: ControlInput::default(),
            pos,
            yaw,
            vel_h: Vec3::ZERO,
            vy: 0.0,
            grounded: false,
            ground_normal: Vec3::Y,
            ground: None,
            ground_pose: None,
            ground_moving: false,
            platform_vel: Vec3::ZERO,
            coyote: 0.0,
            buffer: 0.0,
            rising: false,
            dash_t: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec3::Z,
            air_dash_used: false,
            last_jump: false,
            last_alt: false,
            surface: Surface::Default,
            just_jumped: false,
            just_landed: false,
            skidding: false,
            wall_hit: 0.0,
            knock_t: 0.0,
        }
    }

    pub fn velocity(&self) -> Vec3 {
        self.vel_h + Vec3::Y * self.vy + if self.grounded { self.platform_vel } else { Vec3::ZERO }
    }

    pub fn set_velocity(&mut self, v: Vec3) {
        self.vel_h = horizontal(v);
        self.vy = v.y;
        if v.y > 0.0 {
            self.grounded = false;
            self.ground = None;
            self.rising = false;
        }
    }

    pub fn knock(&mut self, v: Vec3) {
        self.vel_h += horizontal(v);
        if v.y > 0.0 {
            self.vy = self.vy.max(v.y);
            self.grounded = false;
            self.ground = None;
            self.rising = false;
            self.coyote = 0.0;
        }
        self.dash_t = 0.0;
        self.knock_t = 0.3;
    }

    pub fn teleport(&mut self, pos: Vec3, yaw: f32) {
        self.pos = pos;
        self.yaw = yaw;
        self.vel_h = Vec3::ZERO;
        self.vy = 0.0;
        self.grounded = false;
        self.ground = None;
        self.ground_pose = None;
        self.platform_vel = Vec3::ZERO;
        self.dash_t = 0.0;
        self.rising = false;
    }

    pub fn state(&self) -> ControllerState {
        ControllerState {
            grounded: self.grounded,
            speed: self.vel_h.length(),
            vertical_speed: self.vy,
            just_jumped: self.just_jumped,
            just_landed: self.just_landed,
            facing: self.yaw,
            dashing: self.dash_t > 0.0,
            dash_ready: self.t.dash_speed > 0.0 && self.dash_cd <= 0.0,
            air_jumps_left: self.air_jumps_left.min(255) as u8,
            wall_hit: self.wall_hit,
            surface: self.surface,
            on_platform: self.grounded && self.ground_moving,
            skidding: self.skidding,
            ..Default::default()
        }
    }

    pub fn pre_step(&mut self, w: &PhysicsWorld, _id: u32) {
        self.ground_pose = self.ground.and_then(|g| w.body_handle(g)).and_then(|h| w.rw.bodies.get(h)).filter(|rb| !rb.is_fixed()).map(|rb| *rb.position());
    }

    fn jump(&mut self, h: f32, from_ground: bool) {
        let v = self.t.jump_speed_for(h);
        if from_ground {
            self.vy = v + self.platform_vel.y.max(0.0);
            self.vel_h += horizontal(self.platform_vel);
        } else {
            self.vy = v;
        }
        self.grounded = false;
        self.ground = None;
        self.coyote = 0.0;
        self.buffer = 0.0;
        self.rising = true;
        self.just_jumped = true;
        self.dash_t = 0.0;
    }

    pub fn post_step(&mut self, w: &mut PhysicsWorld, id: u32, dt: f32) {
        let Some(e) = w.entries.get(&id) else { return };
        let handle = e.handle;
        let mask = e.mask;
        let t = self.t.clone();
        self.just_jumped = false;
        self.just_landed = false;
        self.skidding = false;
        self.wall_hit = 0.0;
        let inp = self.input;
        let pressed = inp.jump && !self.last_jump;
        self.last_jump = inp.jump;
        let held = inp.jump || inp.jump_held;
        let alt_pressed = inp.alt && !self.last_alt;
        self.last_alt = inp.alt;
        let half = t.height * 0.5;
        let shape = SharedShape::capsule_y((half - t.radius).max(0.0), t.radius);

        let mut carry = Vec3::ZERO;
        if let (Some(gid), Some(old)) = (self.ground, self.ground_pose) {
            if let Some(rb) = w.body_handle(gid).and_then(|h| w.rw.bodies.get(h)) {
                let new = *rb.position();
                let local = old.inverse_transform_point(rv(self.pos));
                carry = gv(new.transform_point(local)) - self.pos;
                let dq = gq(new.rotation) * gq(old.rotation).inverse();
                let f = dq * Vec3::Z;
                if horizontal(f).length() > 0.5 {
                    self.yaw = wrap_angle(self.yaw + yaw_of(f));
                }
            }
        }
        self.ground_moving = carry.length_squared() > 1e-10;
        if self.grounded {
            self.platform_vel = carry / dt;
        }

        if pressed {
            self.buffer = t.jump_buffer;
        } else {
            self.buffer = (self.buffer - dt).max(0.0);
        }
        if self.grounded {
            self.coyote = t.coyote_time;
            self.air_jumps_left = t.air_jumps;
            self.air_dash_used = false;
        } else {
            self.coyote = (self.coyote - dt).max(0.0);
        }
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.knock_t = (self.knock_t - dt).max(0.0);
        let ice = self.grounded && self.surface == Surface::Ice;
        let accel_k = if ice { 0.12 } else { 1.0 };

        if alt_pressed && t.dash_speed > 0.0 && self.dash_cd <= 0.0 && self.dash_t <= 0.0 && (self.grounded || !self.air_dash_used) {
            let d = horizontal(inp.move_dir);
            self.dash_dir = if d.length() > 0.2 { d.normalize() } else { yaw_dir(self.yaw) };
            self.dash_t = t.dash_time;
            self.dash_cd = t.dash_cooldown + t.dash_time;
            if !self.grounded {
                self.air_dash_used = true;
            }
            self.vy = 0.0;
            self.rising = false;
            self.yaw = yaw_of(self.dash_dir);
        }

        let wish = {
            let d = horizontal(inp.move_dir);
            if d.length() > 1.0 {
                d.normalize()
            } else {
                d
            }
        };
        if self.dash_t > 0.0 {
            self.dash_t -= dt;
            self.vel_h = self.dash_dir * t.dash_speed;
            if self.dash_t <= 0.0 {
                self.dash_t = 0.0;
                self.vel_h = self.dash_dir * t.speed;
            }
        } else {
            let knock_k = if self.knock_t > 0.0 { 0.25 } else { 1.0 };
            let target = wish * t.speed;
            let tl = target.length();
            if self.grounded {
                let accel = t.speed / t.accel_time * accel_k * knock_k;
                let decel = t.speed / t.decel_time * accel_k * knock_k;
                let cur = self.vel_h.length();
                if tl > 0.01 {
                    let tdir = target / tl;
                    if cur < 0.05 {
                        self.vel_h = approach_vec(self.vel_h, target, accel * dt);
                    } else {
                        let cdir = self.vel_h / cur;
                        if !ice && cdir.dot(tdir) < -0.5 {
                            self.skidding = true;
                            let s = (cur - t.speed / t.skid_time * dt).max(0.0);
                            self.vel_h = if s > 0.0 { cdir * s } else { tdir * (accel * dt).min(tl) };
                        } else {
                            let rate = t.turn_rate * if ice { 0.25 } else { 1.0 };
                            let ndir = rotate_towards(cdir, tdir, rate * dt);
                            let ns = if cur < tl { (cur + accel * dt).min(tl) } else { (cur - decel * dt).max(tl) };
                            self.vel_h = ndir * ns;
                        }
                    }
                } else {
                    self.vel_h = approach_vec(self.vel_h, Vec3::ZERO, decel * dt);
                }
            } else {
                let accel = t.speed / t.accel_time * t.air_control * knock_k;
                let cur = self.vel_h.length();
                if tl > 0.01 {
                    if cur > t.speed && self.vel_h.dot(target) > 0.0 {
                        let along = self.vel_h.normalize();
                        let side = target - along * target.dot(along);
                        self.vel_h += side.clamp_length_max(accel * dt);
                    } else {
                        self.vel_h = approach_vec(self.vel_h, target, accel * dt);
                    }
                } else {
                    let drag = t.speed / t.decel_time * t.air_control * 0.3 * knock_k;
                    self.vel_h = approach_vec(self.vel_h, Vec3::ZERO, drag * dt);
                }
            }
        }

        if self.buffer > 0.0 && (self.grounded || self.coyote > 0.0) {
            self.jump(t.jump_height, true);
        } else if pressed && !self.grounded && self.coyote <= 0.0 && self.air_jumps_left > 0 {
            self.air_jumps_left -= 1;
            self.jump(t.air_jump_height, false);
        }

        let g_up = t.rise_gravity();
        let mut dy = 0.0;
        if self.dash_t > 0.0 {
            self.vy = 0.0;
        } else if self.grounded {
            self.vy = 0.0;
        } else {
            let g_rise = if self.rising && !held { g_up * t.jump_cut_gravity } else { g_up };
            let g_fall = g_up * t.fall_gravity;
            if self.vy > 0.0 {
                let t1 = self.vy / g_rise;
                if t1 >= dt {
                    dy = self.vy * dt - 0.5 * g_rise * dt * dt;
                    self.vy -= g_rise * dt;
                } else {
                    let t2 = dt - t1;
                    dy = self.vy * t1 - 0.5 * g_rise * t1 * t1 - 0.5 * g_fall * t2 * t2;
                    self.vy = -g_fall * t2;
                }
            } else {
                dy = self.vy * dt - 0.5 * g_fall * dt * dt;
                self.vy -= g_fall * dt;
                if self.vy < -t.max_fall_speed {
                    self.vy = -t.max_fall_speed;
                    dy = dy.max(-t.max_fall_speed * dt);
                }
            }
            if self.vy <= 0.0 {
                self.rising = false;
            }
        }

        let was_grounded = self.grounded;
        let center0 = self.pos + Vec3::Y * half;
        let delta = self.vel_h * dt + Vec3::Y * dy + carry;
        let can_step = was_grounded && !self.just_jumped;
        let (c1, out) = self.slide(w, &shape, center0, delta, handle, mask, can_step);
        let mut center = self.depenetrate(w, &shape, c1, handle, mask);

        let snap = if was_grounded && !self.just_jumped && self.vy <= 0.0 { t.snap_distance } else { SKIN * 3.0 + 0.01 };
        let prev_ground = self.ground;
        self.grounded = false;
        self.ground = None;
        if self.vy <= 0.0 {
            if let Some((dist, n, body, walkable)) = self.probe(w, &shape, center, snap, handle, mask, !was_grounded) {
                if walkable {
                    center.y -= dist;
                    self.grounded = true;
                    self.ground_normal = n;
                    self.ground = Some(body);
                }
            }
        }
        if self.grounded {
            if !was_grounded {
                self.just_landed = true;
            }
            self.vy = 0.0;
            self.rising = false;
            self.surface = self.ground.map(|g| w.surface(BodyId(g))).unwrap_or_default();
            if self.surface == Surface::Bouncy && self.just_landed {
                self.jump(t.bounce_height, false);
                self.just_landed = true;
            }
        } else if was_grounded && !self.just_jumped && prev_ground.is_some() {
            self.vel_h += horizontal(self.platform_vel);
            self.vy = self.platform_vel.y;
            self.platform_vel = Vec3::ZERO;
        }
        if !self.grounded {
            self.surface = Surface::Default;
        }

        for (body, n, point) in &out.pushes {
            let Some(dir) = (-horizontal(*n)).try_normalize() else { continue };
            let v_into = self.vel_h.dot(dir);
            if v_into <= 0.0 {
                continue;
            }
            if let Some(h) = w.body_handle(*body) {
                if let Some(rb) = w.rw.bodies.get_mut(h) {
                    if rb.is_dynamic() {
                        let m = rb.mass();
                        let vb = gv(rb.linvel()).dot(dir);
                        let dv = (v_into * 1.05 - vb).max(0.0);
                        let imp = dir * dv * m.min(t.push_mass);
                        rb.apply_impulse_at_point(rv(imp), rv(*point), true);
                    }
                }
            }
        }

        for n in &out.walls {
            if let Some(nh) = horizontal(*n).try_normalize() {
                let d = self.vel_h.dot(nh);
                if d < 0.0 {
                    self.vel_h -= nh * d;
                    if -d > 2.0 {
                        self.wall_hit = self.wall_hit.max(-d);
                    }
                }
            }
        }
        if out.ceiling && self.vy > 0.0 {
            self.vy = 0.0;
            self.rising = false;
        }

        let fdir = if self.dash_t > 0.0 {
            Some(self.dash_dir)
        } else if wish.length() > 0.1 && self.knock_t <= 0.0 {
            Some(wish)
        } else if self.vel_h.length() > 0.5 && !self.grounded {
            Some(self.vel_h)
        } else {
            None
        };
        if let Some(d) = fdir {
            let ty = yaw_of(d);
            self.yaw = wrap_angle(self.yaw + wrap_angle(ty - self.yaw) * exp_blend(t.face_rate, dt));
        }

        self.pos = center - Vec3::Y * half;
        if let Some(rb) = w.rw.bodies.get_mut(handle) {
            rb.set_position(rpose(self.pos, Quat::from_rotation_y(self.yaw)), true);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn slide(&self, w: &PhysicsWorld, shape: &SharedShape, mut c: Vec3, delta: Vec3, handle: RigidBodyHandle, mask: u32, can_step: bool) -> (Vec3, SlideOut) {
        let cos_max = self.t.max_slope_deg.to_radians().cos();
        let half = self.t.height * 0.5;
        let mut out = SlideOut::default();
        let mut rem = delta;
        let mut stepped = false;
        for _ in 0..6 {
            let len = rem.length();
            if len < 1e-5 {
                break;
            }
            let dir = rem / len;
            match w.cast_internal(shape.as_ref(), c, Quat::IDENTITY, dir, len, SKIN, Some(handle), mask, false) {
                None => {
                    c += rem;
                    break;
                }
                Some((body, point, n, toi, dynamic)) => {
                    let toi = toi.max(0.0);
                    c += dir * toi;
                    rem -= dir * toi;
                    if dynamic {
                        out.pushes.push((body, n, point));
                    }
                    if n.y >= cos_max {
                        let d = rem.dot(n);
                        if d < 0.0 {
                            rem -= n * d;
                        }
                    } else if n.y > -0.3 {
                        let feet = c.y - half;
                        if can_step && !stepped && !dynamic && point.y - feet <= self.t.step_height + 0.01 {
                            if let Some((c2, r2)) = self.try_step(w, shape, c, rem, handle, mask) {
                                c = c2;
                                rem = r2;
                                stepped = true;
                                continue;
                            }
                        }
                        let nh = horizontal(n).try_normalize().unwrap_or(-horizontal(dir).normalize_or_zero());
                        let mut rh = horizontal(rem);
                        let d = rh.dot(nh);
                        if d < 0.0 {
                            rh -= nh * d;
                        }
                        let mut vert = Vec3::Y * rem.y;
                        if rem.y < 0.0 && n.y > 0.0 {
                            vert -= n * vert.dot(n);
                        }
                        rem = rh + vert;
                        out.walls.push(n);
                    } else {
                        let d = rem.dot(n);
                        if d < 0.0 {
                            rem -= n * d;
                        }
                        out.ceiling = true;
                    }
                    c += n * 1e-4;
                }
            }
        }
        (c, out)
    }

    fn try_step(&self, w: &PhysicsWorld, shape: &SharedShape, c: Vec3, rem: Vec3, handle: RigidBodyHandle, mask: u32) -> Option<(Vec3, Vec3)> {
        let cos_max = self.t.max_slope_deg.to_radians().cos();
        let rh = horizontal(rem);
        let l = rh.length();
        if l < 1e-4 {
            return None;
        }
        let up = self.t.step_height + SKIN;
        let lift = match w.cast_internal(shape.as_ref(), c, Quat::IDENTITY, Vec3::Y, up, SKIN, Some(handle), mask, false) {
            Some(h) => h.3.max(0.0),
            None => up,
        };
        if lift < 0.02 {
            return None;
        }
        let c1 = c + Vec3::Y * lift;
        let fdir = rh / l;
        let c2 = match w.cast_internal(shape.as_ref(), c1, Quat::IDENTITY, fdir, l, SKIN, Some(handle), mask, false) {
            Some(h) => c1 + fdir * h.3.max(0.0),
            None => c1 + rh,
        };
        if horizontal(c2 - c1).length() < 1e-4 {
            return None;
        }
        let h = w.cast_internal(shape.as_ref(), c2, Quat::IDENTITY, -Vec3::Y, lift + SKIN, SKIN, Some(handle), mask, false)?;
        let feet = c.y - self.t.height * 0.5;
        if h.1.y > feet + self.t.step_height + 0.01 {
            return None;
        }
        let c3 = c2 - Vec3::Y * h.3.max(0.0);
        let n = self.refine(w, h.1, c2, h.2, handle, mask);
        if n.y < cos_max {
            return None;
        }
        Some((c3, Vec3::Y * rem.y.min(0.0)))
    }

    fn refine(&self, w: &PhysicsWorld, point: Vec3, center: Vec3, raw: Vec3, handle: RigidBodyHandle, mask: u32) -> Vec3 {
        if raw.y > 0.99 {
            return raw;
        }
        let out = horizontal(point - center).try_normalize().unwrap_or(Vec3::ZERO);
        let origin = point + out * 0.02 + Vec3::Y * 0.06;
        match w.ray_internal(origin, -Vec3::Y, 0.14, Some(handle), mask, false, false) {
            Some((_, _, n, toi)) if toi > 1e-4 => n,
            _ => raw,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn probe(&self, w: &PhysicsWorld, shape: &SharedShape, c: Vec3, dist: f32, handle: RigidBodyHandle, mask: u32, strict: bool) -> Option<(f32, Vec3, u32, bool)> {
        let cos_max = self.t.max_slope_deg.to_radians().cos();
        let h = w.cast_internal(shape.as_ref(), c, Quat::IDENTITY, -Vec3::Y, dist, SKIN, Some(handle), mask, false)?;
        let n = self.refine(w, h.1, c, h.2, handle, mask);
        let mut ok = n.y >= cos_max;
        if ok && strict && h.2.y < cos_max {
            ok = horizontal(h.1 - c).length() <= self.t.radius * 0.6;
        }
        Some((h.3.max(0.0), n, h.0, ok))
    }

    fn depenetrate(&self, w: &PhysicsWorld, shape: &SharedShape, mut c: Vec3, handle: RigidBodyHandle, mask: u32) -> Vec3 {
        for _ in 0..3 {
            let hits = w.overlap_internal(shape.as_ref(), c, Quat::IDENTITY, Some(handle), mask, false);
            if hits.is_empty() {
                break;
            }
            let mut moved = false;
            for (_, ch) in hits {
                let Some(co) = w.rw.colliders.get(ch) else { continue };
                if co.parent().and_then(|p| w.rw.bodies.get(p)).is_some_and(|rb| rb.is_dynamic()) {
                    continue;
                }
                let cp = rpose(c, Quat::IDENTITY);
                if let Ok(Some(ct)) = rapier3d::parry::query::contact(co.position(), co.shape(), &cp, shape.as_ref(), 0.0) {
                    if ct.dist < -1e-4 {
                        let n = gv(ct.normal1);
                        let push = (-ct.dist + SKIN * 0.5).min(0.5);
                        c += n * push;
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }
        c
    }
}
