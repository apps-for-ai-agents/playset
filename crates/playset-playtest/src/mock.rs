use crate::bots::kart::Route;
use crate::sim::{world_dir, Body, Ent, Event, LoadOpts, Loader, Obs, Sim, SimError, Track, Tunable};
use glam::Vec3;
use playset_physics::ControllerDesc;
use playset_scene::{Camera, Input};

#[derive(Clone, Debug)]
pub struct Level {
    pub name: String,
    pub statics: Vec<(Vec3, Vec3)>,
    pub start: Vec3,
    pub ctrl: ControllerDesc,
    pub pickups: Vec<Vec3>,
    pub goal: Option<Vec3>,
    pub enemies: Vec<(Vec3, f32)>,
    pub track: Option<Track>,
    pub gravity: f32,
    pub kill_y: Option<f32>,
    pub error_at: Option<(f32, u32)>,
    pub leak: bool,
    pub tunables: Vec<Tunable>,
    pub win_on_all_enemies: bool,
}

impl Level {
    pub fn platformer(name: &str) -> Level {
        Level {
            name: name.into(),
            statics: vec![(Vec3::new(0.0, -0.5, 0.0), Vec3::new(6.0, 0.5, 6.0))],
            start: Vec3::new(0.0, 0.9, 0.0),
            ctrl: ControllerDesc::Platformer { speed: 7.0, jump_height: 2.6, air_control: 0.8 },
            pickups: Vec::new(),
            goal: None,
            enemies: Vec::new(),
            track: None,
            gravity: 25.0,
            kill_y: Some(-20.0),
            error_at: None,
            leak: false,
            tunables: Vec::new(),
            win_on_all_enemies: false,
        }
    }
}

pub struct MockLoader(pub Level);

impl Loader for MockLoader {
    fn load(&self, opts: &LoadOpts) -> Result<Box<dyn Sim>, SimError> {
        let mut lvl = self.0.clone();
        if let ControllerDesc::Platformer { speed, jump_height, .. } = &mut lvl.ctrl {
            if let Some(v) = opts.overrides.get("jump_height") {
                *jump_height = *v as f32;
            }
            if let Some(v) = opts.overrides.get("speed") {
                *speed = *v as f32;
            }
        }
        for t in &mut lvl.tunables {
            if let Some(v) = opts.tunables.get(&t.name) {
                t.value = *v;
            }
        }
        if let Some(t) = lvl.tunables.iter().find(|t| t.name == "enemy_speed") {
            for e in &mut lvl.enemies {
                e.1 = t.value as f32;
            }
        }
        Ok(Box::new(MockSim::new(lvl, opts.seed)))
    }
    fn label(&self) -> String {
        format!("{}.js", self.0.name)
    }
    fn supports(&self, key: &str) -> bool {
        key == "jump_height" || key == "speed"
    }
}

struct Thing {
    id: u32,
    pos: Vec3,
    half: Vec3,
    tag: &'static str,
    alive: bool,
    speed: f32,
    hp: i32,
    line: u32,
}

pub struct MockSim {
    lvl: Level,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    speed: f32,
    grounded: bool,
    prev_jump: bool,
    things: Vec<Thing>,
    time: f32,
    frame: u64,
    won: bool,
    lost: bool,
    message: String,
    score: f64,
    health: f32,
    events: Vec<Event>,
    route: Option<Route>,
    seg: Option<usize>,
    lap_start: bool,
    fire_cool: f32,
    hurt_cool: f32,
    leaks: Vec<Vec3>,
    seed: u64,
}

const HALF: Vec3 = Vec3::new(0.4, 0.9, 0.4);

impl MockSim {
    fn new(lvl: Level, seed: u64) -> MockSim {
        let mut things = Vec::new();
        let mut id = 100;
        for (i, p) in lvl.pickups.iter().enumerate() {
            things.push(Thing { id, pos: *p, half: Vec3::splat(0.3), tag: "coin", alive: true, speed: 0.0, hp: 1, line: 20 + i as u32 });
            id += 1;
        }
        if let Some(g) = lvl.goal {
            things.push(Thing { id, pos: g, half: Vec3::new(0.5, 1.0, 0.5), tag: "goal", alive: true, speed: 0.0, hp: 1, line: 14 });
            id += 1;
        }
        for (i, (p, s)) in lvl.enemies.iter().enumerate() {
            things.push(Thing { id, pos: *p, half: Vec3::new(0.5, 0.5, 0.5), tag: "enemy", alive: true, speed: *s, hp: 3, line: 30 + i as u32 });
            id += 1;
        }
        let route = lvl.track.as_ref().map(|t| Route::new(t.centre.clone(), t.closed));
        let yaw = match &route {
            Some(r) if r.pts.len() > 1 => {
                let d = r.pts[1] - r.pts[0];
                d.x.atan2(-d.z)
            }
            _ => 0.0,
        };
        MockSim {
            pos: lvl.start,
            vel: Vec3::ZERO,
            yaw,
            speed: 0.0,
            grounded: false,
            prev_jump: false,
            things,
            time: 0.0,
            frame: 0,
            won: false,
            lost: false,
            message: String::new(),
            score: 0.0,
            health: 100.0,
            events: Vec::new(),
            route,
            seg: None,
            lap_start: false,
            fire_cool: 0.0,
            hurt_cool: 0.0,
            leaks: Vec::new(),
            seed,
            lvl,
        }
    }

    fn camera(&self) -> Camera {
        Camera { eye: (self.pos + Vec3::new(0.0, 8.0, 12.0)).into(), target: self.pos.into(), ..Camera::default() }
    }

    fn collide(&mut self, axis: usize, delta: f32) {
        let mut p = self.pos;
        p[axis] += delta;
        for (c, h) in &self.lvl.statics {
            let d = p - *c;
            let ov = (HALF + *h) - d.abs();
            if ov.x > 0.0 && ov.y > 0.0 && ov.z > 0.0 {
                if axis == 1 {
                    if delta <= 0.0 {
                        p.y = c.y + h.y + HALF.y;
                        self.grounded = true;
                    } else {
                        p.y = c.y - h.y - HALF.y;
                    }
                    self.vel.y = 0.0;
                } else {
                    p[axis] = if d[axis] > 0.0 { c[axis] + h[axis] + HALF[axis] } else { c[axis] - h[axis] - HALF[axis] };
                    self.vel[axis] = 0.0;
                }
            }
        }
        self.pos = p;
    }

    fn step_platformer(&mut self, input: &Input, dt: f32) {
        let (speed, jh) = match self.lvl.ctrl {
            ControllerDesc::Platformer { speed, jump_height, .. } => (speed, jump_height),
            ControllerDesc::Marble { max_speed, jump_height, .. } => (max_speed, jump_height),
            ControllerDesc::TwinStick { speed, .. } | ControllerDesc::TopDown { speed } => (speed, 0.0),
            _ => (6.0, 0.0),
        };
        let cam = self.camera();
        let dir = world_dir(input.move_dir, Some(&cam));
        let want = dir.clamp_length_max(1.0) * speed;
        let k = if self.grounded { 1.0 } else { 0.25 };
        self.vel.x += (want.x - self.vel.x) * k;
        self.vel.z += (want.z - self.vel.z) * k;
        if input.jump && !self.prev_jump && self.grounded && jh > 0.0 {
            self.vel.y = (2.0 * self.lvl.gravity * jh).sqrt();
        }
        if !input.jump && self.vel.y > 0.0 {
            self.vel.y *= 0.8;
        }
        self.prev_jump = input.jump;
        let flat = matches!(self.lvl.ctrl, ControllerDesc::TwinStick { .. } | ControllerDesc::TopDown { .. });
        if !flat {
            self.vel.y -= self.lvl.gravity * dt;
        }
        self.grounded = false;
        self.collide(0, self.vel.x * dt);
        self.collide(2, self.vel.z * dt);
        if !flat {
            self.collide(1, self.vel.y * dt);
        } else {
            self.grounded = true;
        }
        if dir.length() > 0.1 {
            self.yaw = dir.x.atan2(-dir.z);
        }
    }

    fn step_kart(&mut self, input: &Input, dt: f32) {
        let ControllerDesc::Kart { top_speed, accel, turn, .. } = self.lvl.ctrl else { return };
        let steer = input.move_dir[0].clamp(-1.0, 1.0);
        let thr = input.move_dir[1].clamp(-1.0, 1.0);
        if thr > 0.0 {
            self.speed += accel * thr * dt;
        } else if thr < 0.0 {
            self.speed += if self.speed > 0.0 { 1.5 * accel * thr } else { accel * 0.5 * thr } * dt;
        } else {
            self.speed *= 1.0 - 0.3 * dt;
        }
        self.speed = self.speed.clamp(-5.0, top_speed);
        let r_min = top_speed / turn.max(0.01);
        self.yaw += self.speed / r_min * steer * dt;
        let fwd = Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos());
        self.pos += fwd * self.speed * dt;
        self.vel = fwd * self.speed;
        self.grounded = true;
        if let (Some(r), Some(t)) = (&self.route, &self.lvl.track) {
            let (seg, s, d) = r.project(self.pos, self.seg, 10);
            let half = t.width * 0.5;
            if d > half {
                let c = r.at(s);
                let out = Vec3::new(self.pos.x - c.x, 0.0, self.pos.z - c.z).normalize_or_zero();
                self.pos = Vec3::new(c.x, self.pos.y, c.z) + out * half;
                self.speed *= 0.3;
            }
            if let Some(prev) = self.seg {
                if r.closed && prev + 3 > r.segs() && seg < 3 {
                    if self.lap_start {
                        self.won = true;
                        self.message = "lap done".into();
                    }
                    self.lap_start = true;
                }
                if r.closed && seg > 3 && seg < r.segs() / 2 {
                    self.lap_start = true;
                }
            }
            if !r.closed && s > r.len - 2.0 {
                self.won = true;
                self.message = "finished".into();
            }
            self.seg = Some(seg);
        }
    }

    fn step_shooter(&mut self, input: &Input, dt: f32) {
        let cam = self.camera();
        self.fire_cool -= dt;
        self.hurt_cool -= dt;
        if input.fire && input.aim_active && self.fire_cool <= 0.0 {
            self.fire_cool = 0.15;
            let aim = world_dir(input.aim, Some(&cam)).normalize_or_zero();
            let mut best: Option<(usize, f32)> = None;
            for (i, t) in self.things.iter().enumerate() {
                if !t.alive || t.tag != "enemy" {
                    continue;
                }
                let d = Vec3::new(t.pos.x - self.pos.x, 0.0, t.pos.z - self.pos.z);
                let dist = d.length();
                if dist < 25.0 && d.normalize_or_zero().dot(aim) > 4f32.to_radians().cos() && best.is_none_or(|b| dist < b.1) {
                    best = Some((i, dist));
                }
            }
            if let Some((i, _)) = best {
                let t = &mut self.things[i];
                t.hp -= 1;
                self.events.push(Event::Hit { target: t.id, amount: 1.0 });
                if t.hp <= 0 {
                    t.alive = false;
                    self.score += 10.0;
                    let id = t.id;
                    self.events.push(Event::Destroyed { id });
                    self.events.push(Event::Score { delta: 10.0, total: self.score });
                }
            }
        }
        if self.lvl.leak && self.frame % 15 == 0 {
            self.leaks.push(self.pos);
        }
    }

    fn update_things(&mut self, dt: f32) {
        let me = self.pos;
        let mut hits = Vec::new();
        for t in self.things.iter_mut().filter(|t| t.alive) {
            if t.tag == "enemy" && t.speed > 0.0 {
                let d = Vec3::new(me.x - t.pos.x, 0.0, me.z - t.pos.z);
                if d.length() > 0.05 {
                    t.pos += d.normalize() * t.speed.min(d.length() / dt) * dt;
                }
            }
            let d = (t.pos - me).abs();
            let ov = (t.half + HALF) - d;
            if ov.x > 0.0 && ov.y > 0.0 && ov.z > 0.0 {
                hits.push((t.id, t.tag));
            }
        }
        for (id, tag) in hits {
            match tag {
                "coin" => {
                    if let Some(t) = self.things.iter_mut().find(|t| t.id == id) {
                        t.alive = false;
                    }
                    self.score += 1.0;
                    self.events.push(Event::Destroyed { id });
                    self.events.push(Event::Score { delta: 1.0, total: self.score });
                }
                "goal" => {
                    self.won = true;
                    self.message = format!("Finished in {:.1} s", self.time);
                }
                "enemy" => {
                    if self.hurt_cool <= 0.0 {
                        self.hurt_cool = 0.5;
                        self.health -= 20.0;
                        self.events.push(Event::Hit { target: 1, amount: 20.0 });
                        if self.health <= 0.0 {
                            self.lost = true;
                            self.message = "caught".into();
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl Sim for MockSim {
    fn step(&mut self, input: &Input) -> Result<(), SimError> {
        if self.won || self.lost {
            return Ok(());
        }
        let dt = 1.0 / 60.0;
        self.events.clear();
        if let Some((t, line)) = self.lvl.error_at {
            if self.time >= t {
                return Err(SimError::parse(&format!("TypeError: cannot read property 'pos' of undefined\n    at <anonymous> ({}.js:{}:9)", self.lvl.name, line)));
            }
        }
        match self.lvl.ctrl {
            ControllerDesc::Kart { .. } => self.step_kart(input, dt),
            ControllerDesc::TwinStick { .. } => {
                self.step_platformer(input, dt);
                self.step_shooter(input, dt);
            }
            _ => self.step_platformer(input, dt),
        }
        self.update_things(dt);
        if self.lvl.win_on_all_enemies && !self.things.iter().any(|t| t.alive && t.tag == "enemy") {
            self.won = true;
            self.message = "arena cleared".into();
        }
        if let Some(k) = self.lvl.kill_y {
            if self.pos.y < k {
                self.lost = true;
                self.message = "fell".into();
            }
        }
        self.time += dt;
        self.frame += 1;
        let _ = self.seed;
        Ok(())
    }

    fn observe(&self) -> Obs {
        let mut ents = Vec::new();
        let mut p = Ent::new(1, "hero", self.pos, HALF, Body::Dynamic).tag("player");
        p.vel = self.vel;
        p.fwd = Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos());
        p.controller = Some(self.lvl.ctrl.clone());
        p.grounded = self.grounded;
        p.line = Some(5);
        ents.push(p);
        for (i, (c, h)) in self.lvl.statics.iter().enumerate() {
            let mut e = Ent::new(10 + i as u32, "block", *c, *h, Body::Static).tag("ground");
            e.line = Some(8 + i as u32);
            ents.push(e);
        }
        for t in self.things.iter().filter(|t| t.alive) {
            let mut e = Ent::new(t.id, t.tag, t.pos, t.half, if t.tag == "enemy" { Body::Kinematic } else { Body::Sensor }).tag(t.tag);
            e.line = Some(t.line);
            if t.tag == "enemy" {
                e.ai = Some(if t.speed > 0.0 { "chase".into() } else { "none".into() });
            }
            ents.push(e);
        }
        for (i, l) in self.leaks.iter().enumerate() {
            ents.push(Ent::new(5000 + i as u32, "bullet", *l, Vec3::splat(0.1), Body::Dynamic).tag("bullet"));
        }
        Obs {
            frame: self.frame,
            time: self.time,
            won: self.won,
            lost: self.lost,
            message: self.message.clone(),
            score: self.score,
            health: Some(self.health),
            lives: None,
            wave: None,
            player: Some(1),
            camera_follow: Some(1),
            camera: Some(self.camera()),
            input_map: None,
            entities: ents,
            events: self.events.clone(),
            frozen: false,
            race: None,
            weapon: None,
        }
    }

    fn tunables(&self) -> Vec<Tunable> {
        self.lvl.tunables.clone()
    }
    fn track(&self) -> Option<Track> {
        self.lvl.track.clone()
    }
    fn gravity(&self) -> f32 {
        self.lvl.gravity
    }
    fn capabilities(&self, ctrl: &ControllerDesc, body_height: f32) -> crate::world::Caps {
        crate::world::Caps::from_controller(ctrl, self.lvl.gravity, body_height)
    }
}

pub fn oval(w: f32, h: f32, n: usize) -> Vec<Vec3> {
    (0..n).map(|i| {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        Vec3::new(a.cos() * w, 0.0, a.sin() * h)
    }).collect()
}
