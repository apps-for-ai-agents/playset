use crate::tuning::{FlyerTuning, KartTuning, MarbleTuning, MoverTuning, PlatformerTuning, Tuning};
use crate::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub controller: String,
    pub run_speed: f32,
    pub top_speed: f32,
    pub time_to_top_speed: f32,
    pub accel: f32,
    pub stop_time: f32,
    pub jump_height: f32,
    pub min_jump_height: f32,
    pub max_jump_height: f32,
    pub ledge_height: f32,
    pub air_time: f32,
    pub jump_distance: f32,
    pub jump_gap: f32,
    pub max_jump_gap: f32,
    pub step_height: f32,
    pub max_slope_deg: f32,
    pub dash_distance: f32,
    pub min_turn_radius: f32,
    pub drift_turn_radius: f32,
    pub brake_distance: f32,
    pub offroad_speed: f32,
    pub boost_speed: f32,
    pub radius: f32,
    pub arc: Vec<[f32; 2]>,
}

impl Reach {
    pub fn ledge_reach(&self, height: f32) -> Option<f32> {
        if self.arc.is_empty() {
            return None;
        }
        let top = self.arc.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        if height > top.max(self.ledge_height) + 1e-4 {
            return None;
        }
        let mut best: Option<f32> = None;
        let mut peaked = false;
        for p in &self.arc {
            if p[1] >= top - 1e-4 {
                peaked = true;
            }
            if peaked && p[1] >= height {
                best = Some(p[0]);
            }
        }
        if best.is_none() && height <= self.ledge_height {
            best = Some(self.radius);
        }
        best.map(|d| d + self.radius)
    }

    pub fn can_jump(&self, dx: f32, dy: f32) -> bool {
        if dy <= 0.0 {
            return dx <= self.jump_gap.max(self.jump_distance) + (-dy) * self.run_speed * 0.25;
        }
        self.ledge_reach(dy).is_some_and(|r| dx <= r)
    }

    pub fn summary(&self) -> String {
        match self.controller.as_str() {
            "platformer" => format!(
                "run {:.2} m/s (95% in {:.2} s), jump {:.2} m (tap {:.2}, max {:.2}), ledge {:.2} m, gap {:.2} m (max {:.2}), step {:.2} m, slope {:.0} deg, air {:.2} s",
                self.run_speed, self.time_to_top_speed, self.jump_height, self.min_jump_height, self.max_jump_height, self.ledge_height, self.jump_gap, self.max_jump_gap, self.step_height, self.max_slope_deg, self.air_time
            ),
            "kart" => format!(
                "top {:.2} m/s (95% in {:.2} s), turn radius {:.2} m, drift radius {:.2} m, brake {:.2} m, offroad {:.2} m/s, boost {:.2} m/s",
                self.top_speed, self.time_to_top_speed, self.min_turn_radius, self.drift_turn_radius, self.brake_distance, self.offroad_speed, self.boost_speed
            ),
            "marble" => format!("top {:.2} m/s (95% in {:.2} s), jump {:.2} m", self.top_speed, self.time_to_top_speed, self.jump_height),
            "flyer" => format!("cruise {:.2} m/s, boost {:.2} m/s, turn radius {:.2} m", self.top_speed, self.boost_speed, self.min_turn_radius),
            _ => format!("run {:.2} m/s (95% in {:.2} s), stop {:.2} s, dash {:.2} m", self.run_speed, self.time_to_top_speed, self.stop_time, self.dash_distance),
        }
    }
}

pub fn capabilities(desc: &ControllerDesc) -> Reach {
    capabilities_with(&Tuning::from_desc(desc), 9.81)
}

static CACHE: OnceLock<Mutex<HashMap<String, Reach>>> = OnceLock::new();

pub fn capabilities_with(t: &Tuning, gravity: f32) -> Reach {
    let key = format!("{:?}|{}", t, gravity);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(c) = cache.lock() {
        if let Some(r) = c.get(&key) {
            return r.clone();
        }
    }
    let g = if gravity > 0.0 { gravity } else { 9.81 };
    let r = match t {
        Tuning::Platformer(p) => platformer_reach(p),
        Tuning::Kart(k) => kart_reach(k, g),
        Tuning::Marble(m) => marble_reach(m, g),
        Tuning::Mover(m) => mover_reach(m),
        Tuning::Flyer(f) => flyer_reach(f),
    };
    if let Ok(mut c) = cache.lock() {
        if c.len() > 256 {
            c.clear();
        }
        c.insert(key, r.clone());
    }
    r
}

pub(crate) fn ground_box(w: &mut PhysicsWorld, min: Vec3, max: Vec3) -> BodyId {
    let c = (min + max) * 0.5;
    let h = (max - min) * 0.5;
    w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: h }, c))
}

pub(crate) fn flat(g: f32) -> PhysicsWorld {
    let mut w = PhysicsWorld::new(Vec3::new(0.0, -g, 0.0));
    ground_box(&mut w, Vec3::new(-400.0, -2.0, -400.0), Vec3::new(400.0, 0.0, 400.0));
    w
}

pub(crate) fn spawn_tuned(w: &mut PhysicsWorld, t: &Tuning, base: Vec3, yaw: f32) -> BodyId {
    let shape = match t {
        Tuning::Platformer(p) => Shape::Capsule { half_height: (p.height * 0.5 - p.radius).max(0.0), radius: p.radius },
        Tuning::Mover(m) => Shape::Capsule { half_height: (m.height * 0.5 - m.radius).max(0.0), radius: m.radius },
        Tuning::Marble(m) => Shape::Sphere { radius: m.radius },
        Tuning::Kart(k) => Shape::Sphere { radius: k.radius },
        Tuning::Flyer(f) => Shape::Sphere { radius: f.radius },
    };
    let lift = match &shape {
        Shape::Capsule { half_height, radius } => half_height + radius,
        Shape::Sphere { radius } => *radius,
        _ => 0.5,
    };
    let mut d = BodyDesc::new(BodyKind::Dynamic, shape, base + Vec3::Y * lift);
    d.rot = Quat::from_rotation_y(yaw);
    let id = w.add(&d);
    w.set_controller_tuned(id, t.clone());
    id
}

fn input(m: Vec3, jump: bool, alt: bool) -> ControlInput {
    ControlInput { move_dir: m, aim: Vec3::ZERO, jump, jump_held: jump, alt }
}

fn run_until<F: FnMut(&mut PhysicsWorld, u32) -> Option<ControlInput>>(w: &mut PhysicsWorld, id: BodyId, max_steps: u32, mut f: F) -> u32 {
    for i in 0..max_steps {
        match f(w, i) {
            Some(inp) => w.drive(id, &inp),
            None => return i,
        }
        w.step(STEP);
    }
    max_steps
}

fn settle(w: &mut PhysicsWorld, id: BodyId, n: u32) {
    run_until(w, id, n, |_, _| Some(ControlInput::default()));
}

fn bisect(lo: f32, hi: f32, iters: u32, mut ok: impl FnMut(f32) -> bool) -> f32 {
    let (mut lo, mut hi) = (lo, hi);
    for _ in 0..iters {
        let mid = 0.5 * (lo + hi);
        if ok(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn time_to(samples: &[f32], frac: f32) -> (f32, f32) {
    let top = samples.last().copied().unwrap_or(0.0);
    let i = samples.iter().position(|s| *s >= frac * top).unwrap_or(samples.len());
    (top, (i + 1) as f32 * STEP)
}

fn platformer_reach(p: &PlatformerTuning) -> Reach {
    let t = Tuning::Platformer(p.clone());
    let mut r = Reach { controller: "platformer".into(), radius: p.radius, ..Default::default() };

    let mut w = flat(9.81);
    let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
    settle(&mut w, id, 10);
    let mut speeds = Vec::new();
    run_until(&mut w, id, 150, |w, _| {
        speeds.push(w.controller_state(id).map(|s| s.speed).unwrap_or(0.0));
        Some(input(Vec3::Z, false, false))
    });
    speeds.remove(0);
    let (top, t95) = time_to(&speeds, 0.95);
    r.run_speed = top;
    r.top_speed = top;
    r.time_to_top_speed = t95;
    r.accel = top * 0.95 / t95.max(STEP);
    let mut stop = 0;
    run_until(&mut w, id, 120, |w, i| {
        let s = w.controller_state(id).map(|s| s.speed).unwrap_or(0.0);
        if i > 0 && s < 0.05 {
            stop = i;
            return None;
        }
        Some(ControlInput::default())
    });
    r.stop_time = stop as f32 * STEP;

    let jump_probe = |tap: bool, air: bool| -> (f32, f32) {
        let mut w = flat(9.81);
        let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
        settle(&mut w, id, 10);
        let y0 = w.pose(id).map(|p| p.0.y).unwrap_or(0.0);
        let mut top = y0;
        let mut air_steps = 0;
        let mut left = false;
        let mut phase = 0;
        run_until(&mut w, id, 400, |w, i| {
            let st = w.controller_state(id).unwrap_or_default();
            let y = w.pose(id).map(|p| p.0.y).unwrap_or(0.0);
            top = top.max(y);
            if !st.grounded {
                left = true;
                air_steps += 1;
            } else if left && i > 2 {
                return None;
            }
            let mut jump = if tap { i == 0 } else { true };
            if air {
                if phase == 0 && i > 2 && st.vertical_speed <= 0.0 {
                    phase = 1;
                    jump = false;
                } else if phase == 1 {
                    phase = 2;
                    jump = true;
                } else if phase >= 2 {
                    jump = true;
                }
            }
            Some(input(Vec3::ZERO, jump, false))
        });
        (top - y0, air_steps as f32 * STEP)
    };
    let (h, air) = jump_probe(false, false);
    r.jump_height = h;
    r.air_time = air;
    r.min_jump_height = jump_probe(true, false).0;
    r.max_jump_height = if p.air_jumps > 0 { jump_probe(false, true).0 } else { h };

    let mut w = flat(9.81);
    let id = spawn_tuned(&mut w, &t, Vec3::new(0.0, 0.0, -100.0), 0.0);
    settle(&mut w, id, 5);
    run_until(&mut w, id, 90, |_, _| Some(input(Vec3::Z, false, false)));
    let start = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
    let mut arc = Vec::new();
    let mut left = false;
    run_until(&mut w, id, 400, |w, i| {
        let st = w.controller_state(id).unwrap_or_default();
        let p = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
        arc.push([p.z - start.z, p.y - start.y]);
        if !st.grounded {
            left = true;
        } else if left && i > 2 {
            return None;
        }
        Some(input(Vec3::Z, true, false))
    });
    r.jump_distance = arc.last().map(|a| a[0]).unwrap_or(0.0);
    r.arc = arc;

    let gap_trial = |gap: f32, extra: bool| -> bool {
        let mut w = PhysicsWorld::new(Vec3::new(0.0, -9.81, 0.0));
        ground_box(&mut w, Vec3::new(-5.0, -2.0, -30.0), Vec3::new(5.0, 0.0, 0.0));
        ground_box(&mut w, Vec3::new(-5.0, -2.0, gap), Vec3::new(5.0, 0.0, gap + 30.0));
        let id = spawn_tuned(&mut w, &t, Vec3::new(0.0, 0.0, -2.0), 0.0);
        settle(&mut w, id, 3);
        w.set_velocity(id, Vec3::Z * r.run_speed);
        let mut jumped = false;
        let mut phase = 0;
        let mut was_air = false;
        let mut prev_vy = 0.0;
        run_until(&mut w, id, 420, |w, _| {
            let st = w.controller_state(id).unwrap_or_default();
            let p = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
            if p.y < -1.5 {
                return None;
            }
            if jumped && st.grounded && was_air {
                return None;
            }
            if !st.grounded {
                was_air = true;
            }
            let mut jump = false;
            let mut alt = false;
            if !st.grounded && !jumped {
                jumped = true;
                jump = true;
            } else if jumped {
                jump = true;
                if extra {
                    if phase == 0 && st.vertical_speed <= 0.0 && prev_vy > 0.0 && p.y > -0.5 {
                        phase = 1;
                        jump = false;
                    } else if phase == 1 {
                        phase = 2;
                        jump = true;
                    } else if phase == 2 && st.vertical_speed <= 0.0 {
                        phase = 3;
                        alt = true;
                    }
                }
            }
            prev_vy = st.vertical_speed;
            Some(input(Vec3::Z, jump, alt))
        });
        let p = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
        p.y > -0.1 && p.z > gap
    };
    let hi = r.jump_distance + 2.0 * p.radius + p.coyote_time * r.run_speed + 2.0;
    r.jump_gap = bisect(0.0, hi, 12, |g| gap_trial(g, false));
    r.max_jump_gap = if p.air_jumps > 0 || p.dash_speed > 0.0 { bisect(0.0, hi * 2.5 + p.dash_speed * p.dash_time, 12, |g| gap_trial(g, true)) } else { r.jump_gap };

    r.ledge_height = bisect(0.0, r.max_jump_height.max(r.jump_height) + 0.5, 12, |h| {
        let mut w = flat(9.81);
        ground_box(&mut w, Vec3::new(-5.0, -1.0, 0.6), Vec3::new(5.0, h, 10.0));
        let id = spawn_tuned(&mut w, &t, Vec3::new(0.0, 0.0, 0.6 - p.radius - 0.1), 0.0);
        settle(&mut w, id, 3);
        let mut phase = 0;
        let mut ok = false;
        run_until(&mut w, id, 240, |w, i| {
            let st = w.controller_state(id).unwrap_or_default();
            let pos = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
            if i > 3 && st.grounded && pos.y > h - 0.05 && pos.z > 0.6 {
                ok = true;
                return None;
            }
            if i > 3 && st.grounded && pos.y < 0.05 {
                return None;
            }
            let jump = if p.air_jumps > 0 {
                if phase == 0 && i > 3 && st.vertical_speed <= 0.0 && !st.grounded {
                    phase = 1;
                    false
                } else {
                    if phase == 1 {
                        phase = 2;
                    }
                    i < 2 || phase >= 1
                }
            } else {
                true
            };
            Some(input(Vec3::Z, jump, false))
        });
        ok
    });

    r.step_height = bisect(0.0, 1.2, 12, |s| {
        let mut w = flat(9.81);
        ground_box(&mut w, Vec3::new(-5.0, -1.0, 1.5), Vec3::new(5.0, s, 10.0));
        let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
        settle(&mut w, id, 3);
        let mut ok = false;
        run_until(&mut w, id, 120, |w, _| {
            let pos = w.pose(id).map(|p| p.0).unwrap_or(Vec3::ZERO);
            if pos.y > s - 0.03 && pos.z > 2.2 {
                ok = true;
                return None;
            }
            Some(input(Vec3::Z, false, false))
        });
        ok
    });

    r.max_slope_deg = bisect(0.0, 85.0, 11, |deg| {
        let mut w = flat(9.81);
        let a = deg.to_radians();
        let len = 12.0;
        let mut d = BodyDesc::new(BodyKind::Static, Shape::Box { half: Vec3::new(4.0, 0.25, len * 0.5) }, Vec3::ZERO);
        d.rot = Quat::from_rotation_x(-a);
        let c = Vec3::new(0.0, (len * 0.5) * a.sin() - 0.25 * a.cos(), 1.0 + (len * 0.5) * a.cos() + 0.25 * a.sin());
        d.pos = c;
        w.add(&d);
        let id = spawn_tuned(&mut w, &t, Vec3::new(0.0, 0.0, -1.0), 0.0);
        settle(&mut w, id, 3);
        let goal = 1.5_f32.min(len * a.sin() * 0.5);
        let mut ok = false;
        run_until(&mut w, id, 200, |w, _| {
            if w.pose(id).map(|p| p.0.y).unwrap_or(0.0) > goal {
                ok = true;
                return None;
            }
            Some(input(Vec3::Z, false, false))
        });
        ok
    });

    if p.dash_speed > 0.0 {
        let mut w = flat(9.81);
        let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
        settle(&mut w, id, 5);
        let z0 = w.pose(id).map(|p| p.0.z).unwrap_or(0.0);
        let n = (p.dash_time / STEP).ceil() as u32 + 1;
        run_until(&mut w, id, n, |_, i| Some(input(if i == 0 { Vec3::Z } else { Vec3::ZERO }, false, i == 0)));
        r.dash_distance = w.pose(id).map(|p| p.0.z).unwrap_or(0.0) - z0;
    }
    r
}

fn kart_reach(k: &KartTuning, g: f32) -> Reach {
    let t = Tuning::Kart(k.clone());
    let mut r = Reach { controller: "kart".into(), radius: k.radius, ..Default::default() };
    let drive = |w: &mut PhysicsWorld, id: BodyId, steps: u32, inp: ControlInput| {
        run_until(w, id, steps, |_, _| Some(inp));
    };
    let mut w = flat(g);
    let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
    settle(&mut w, id, 20);
    let mut speeds = Vec::new();
    run_until(&mut w, id, 480, |w, _| {
        speeds.push(w.controller_state(id).map(|s| s.speed).unwrap_or(0.0));
        Some(input(Vec3::Z, false, false))
    });
    speeds.remove(0);
    let (top, t95) = time_to(&speeds, 0.95);
    r.top_speed = top;
    r.run_speed = top;
    r.time_to_top_speed = t95;
    r.accel = top * 0.95 / t95.max(STEP);

    let turn = |w: &mut PhysicsWorld, id: BodyId, inp: ControlInput, warm: u32, measure: u32| -> f32 {
        drive(w, id, warm, inp);
        let y0 = w.controller_state(id).map(|s| s.facing).unwrap_or(0.0);
        let mut acc = 0.0;
        let mut prev = y0;
        let mut vs = 0.0;
        run_until(w, id, measure, |w, _| {
            let st = w.controller_state(id).unwrap_or_default();
            acc += conv_wrap(st.facing - prev);
            prev = st.facing;
            vs += w.velocity(id).map(|v| Vec3::new(v.x, 0.0, v.z).length()).unwrap_or(0.0);
            Some(inp)
        });
        let omega = acc.abs() / (measure as f32 * STEP);
        let v = vs / measure as f32;
        if omega > 1e-4 {
            v / omega
        } else {
            f32::INFINITY
        }
    };
    let mut w2 = flat(g);
    let id2 = spawn_tuned(&mut w2, &t, Vec3::ZERO, 0.0);
    settle(&mut w2, id2, 20);
    drive(&mut w2, id2, 420, input(Vec3::Z, false, false));
    r.min_turn_radius = turn(&mut w2, id2, input(Vec3::new(1.0, 0.0, 1.0), false, false), 60, 120);

    if k.drift {
        let mut w3 = flat(g);
        let id3 = spawn_tuned(&mut w3, &t, Vec3::ZERO, 0.0);
        settle(&mut w3, id3, 20);
        drive(&mut w3, id3, 420, input(Vec3::Z, false, false));
        let hop = input(Vec3::new(1.0, 0.0, 1.0), true, false);
        drive(&mut w3, id3, 1, hop);
        r.drift_turn_radius = turn(&mut w3, id3, hop, 60, 90);
    }

    let mut w4 = flat(g);
    let id4 = spawn_tuned(&mut w4, &t, Vec3::ZERO, 0.0);
    settle(&mut w4, id4, 20);
    drive(&mut w4, id4, 480, input(Vec3::Z, false, false));
    let z0 = w4.pose(id4).map(|p| p.0.z).unwrap_or(0.0);
    run_until(&mut w4, id4, 600, |w, i| {
        let s = w.controller_state(id4).map(|s| s.speed).unwrap_or(0.0);
        if i > 0 && s < 0.2 {
            return None;
        }
        Some(input(-Vec3::Z, false, false))
    });
    r.brake_distance = w4.pose(id4).map(|p| p.0.z).unwrap_or(0.0) - z0;

    let mut w5 = PhysicsWorld::new(Vec3::new(0.0, -g, 0.0));
    let gid = ground_box(&mut w5, Vec3::new(-400.0, -2.0, -400.0), Vec3::new(400.0, 0.0, 400.0));
    w5.set_surface(gid, Surface::Offroad);
    let id5 = spawn_tuned(&mut w5, &t, Vec3::ZERO, 0.0);
    settle(&mut w5, id5, 20);
    drive(&mut w5, id5, 360, input(Vec3::Z, false, false));
    r.offroad_speed = w5.controller_state(id5).map(|s| s.speed).unwrap_or(0.0);

    let mut w6 = PhysicsWorld::new(Vec3::new(0.0, -g, 0.0));
    let gid = ground_box(&mut w6, Vec3::new(-400.0, -2.0, -400.0), Vec3::new(400.0, 0.0, 400.0));
    w6.set_surface(gid, Surface::Boost);
    let id6 = spawn_tuned(&mut w6, &t, Vec3::ZERO, 0.0);
    settle(&mut w6, id6, 20);
    drive(&mut w6, id6, 360, input(Vec3::Z, false, false));
    r.boost_speed = w6.controller_state(id6).map(|s| s.speed).unwrap_or(0.0);
    r
}

fn conv_wrap(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

fn marble_reach(m: &MarbleTuning, g: f32) -> Reach {
    let t = Tuning::Marble(m.clone());
    let mut r = Reach { controller: "marble".into(), radius: m.radius, ..Default::default() };
    let mut w = flat(g);
    let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
    settle(&mut w, id, 20);
    let mut speeds = Vec::new();
    run_until(&mut w, id, 600, |w, _| {
        speeds.push(w.controller_state(id).map(|s| s.speed).unwrap_or(0.0));
        Some(input(Vec3::Z, false, false))
    });
    speeds.remove(0);
    let (top, t95) = time_to(&speeds, 0.95);
    r.top_speed = top;
    r.run_speed = top;
    r.time_to_top_speed = t95;
    r.accel = top * 0.95 / t95.max(STEP);
    let mut w = flat(g);
    let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
    settle(&mut w, id, 30);
    let y0 = w.pose(id).map(|p| p.0.y).unwrap_or(0.0);
    let mut top = y0;
    let mut air = 0;
    run_until(&mut w, id, 240, |w, i| {
        let y = w.pose(id).map(|p| p.0.y).unwrap_or(0.0);
        top = top.max(y);
        let st = w.controller_state(id).unwrap_or_default();
        if !st.grounded {
            air += 1;
        } else if i > 10 {
            return None;
        }
        Some(input(Vec3::ZERO, i < 3, false))
    });
    r.jump_height = top - y0;
    r.max_jump_height = r.jump_height;
    r.air_time = air as f32 * STEP;
    r
}

fn mover_reach(m: &MoverTuning) -> Reach {
    let t = Tuning::Mover(m.clone());
    let mut r = Reach { controller: if m.aim { "twinstick".into() } else { "topdown".into() }, radius: m.radius, ..Default::default() };
    let mut w = flat(9.81);
    let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
    settle(&mut w, id, 20);
    let mut speeds = Vec::new();
    run_until(&mut w, id, 90, |w, _| {
        speeds.push(w.controller_state(id).map(|s| s.speed).unwrap_or(0.0));
        Some(input(Vec3::Z, false, false))
    });
    speeds.remove(0);
    let (top, t95) = time_to(&speeds, 0.95);
    r.run_speed = top;
    r.top_speed = top;
    r.time_to_top_speed = t95;
    r.accel = top * 0.95 / t95.max(STEP);
    let mut stop = 0;
    run_until(&mut w, id, 120, |w, i| {
        let s = w.controller_state(id).map(|s| s.speed).unwrap_or(0.0);
        if i > 0 && s < 0.05 {
            stop = i;
            return None;
        }
        Some(ControlInput::default())
    });
    r.stop_time = stop as f32 * STEP;
    if m.dash_distance > 0.0 {
        let mut w = flat(9.81);
        let id = spawn_tuned(&mut w, &t, Vec3::ZERO, 0.0);
        settle(&mut w, id, 20);
        let z0 = w.pose(id).map(|p| p.0.z).unwrap_or(0.0);
        let n = (m.dash_time / STEP).ceil() as u32;
        run_until(&mut w, id, n, |_, i| Some(input(Vec3::Z, false, i == 0)));
        r.dash_distance = w.pose(id).map(|p| p.0.z).unwrap_or(0.0) - z0;
    }
    r
}

fn flyer_reach(f: &FlyerTuning) -> Reach {
    let t = Tuning::Flyer(f.clone());
    let mut r = Reach { controller: "flyer".into(), radius: f.radius, ..Default::default() };
    let mut w = PhysicsWorld::new(Vec3::new(0.0, -9.81, 0.0));
    let id = spawn_tuned(&mut w, &t, Vec3::new(0.0, 50.0, 0.0), 0.0);
    run_until(&mut w, id, 120, |_, _| Some(ControlInput::default()));
    r.top_speed = w.controller_state(id).map(|s| s.speed).unwrap_or(0.0);
    r.run_speed = r.top_speed;
    run_until(&mut w, id, 60, |_, _| Some(input(Vec3::ZERO, true, false)));
    r.boost_speed = w.controller_state(id).map(|s| s.speed).unwrap_or(0.0);
    r.min_turn_radius = f.speed / f.turn.max(1e-3);
    r.time_to_top_speed = (f.speed * (f.boost_speed - 1.0)) / (f.accel * 2.0);
    r
}
