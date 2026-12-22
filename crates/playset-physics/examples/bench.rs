use glam::Vec3;
use playset_physics::*;
use std::time::Instant;

fn ground(w: &mut PhysicsWorld, min: Vec3, max: Vec3) -> BodyId {
    w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: (max - min) * 0.5 }, (min + max) * 0.5))
}

fn cpu_secs() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    let ns: f64 = s.split_whitespace().next()?.parse().ok()?;
    Some(ns * 1e-9)
}

struct Clock(Instant, Option<f64>);

impl Clock {
    fn start() -> Self {
        Clock(Instant::now(), cpu_secs())
    }
    fn secs(&self) -> f64 {
        match (self.1, cpu_secs()) {
            (Some(a), Some(b)) => b - a,
            _ => self.0.elapsed().as_secs_f64(),
        }
    }
}

fn report(name: &str, steps: u32, secs: f64, bodies: usize) {
    println!("{:<44} {:>9.0} steps/s  {:>8.1} us/step  ({} bodies, {}x realtime)", name, steps as f64 / secs, secs * 1e6 / steps as f64, bodies, ((steps as f64 / secs) / 60.0) as u32);
}

fn player_and_boxes(steps: u32) {
    let mut w = PhysicsWorld::default();
    ground(&mut w, Vec3::new(-60.0, -2.0, -60.0), Vec3::new(60.0, 0.0, 60.0));
    for i in 0..8 {
        let a = i as f32 * 0.8;
        ground(&mut w, Vec3::new(a.cos() * 20.0 - 2.0, 0.0, a.sin() * 20.0 - 2.0), Vec3::new(a.cos() * 20.0 + 2.0, 1.0 + i as f32 * 0.3, a.sin() * 20.0 + 2.0));
    }
    for i in 0..50 {
        let x = (i % 10) as f32 * 2.2 - 10.0;
        let z = (i / 10) as f32 * 2.2 + 4.0;
        let shape = if i % 3 == 0 { Shape::Sphere { radius: 0.5 } } else { Shape::Box { half: Vec3::splat(0.5) } };
        w.add(&BodyDesc::new(BodyKind::Dynamic, shape, Vec3::new(x, 0.5 + (i % 4) as f32 * 1.2, z)));
    }
    let p = w.add_controller(ControllerDesc::default_for("platformer").unwrap(), Vec3::ZERO, 0.0);
    let t0 = Clock::start();
    for i in 0..steps {
        let a = i as f32 * 0.01;
        w.drive(p, &ControlInput { move_dir: Vec3::new(a.cos(), 0.0, a.sin()), aim: Vec3::ZERO, jump: i % 50 < 15, jump_held: i % 50 < 15, alt: false });
        w.step(STEP);
    }
    report("platformer + 50 dynamic bodies", steps, t0.secs(), w.body_count());
}

fn track(w: &mut PhysicsWorld) -> Vec<Vec3> {
    let n = 96;
    let (rx, rz, width, wall) = (60.0f32, 35.0f32, 13.0f32, 1.2f32);
    let mut centre = Vec::new();
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let wob = 1.0 + 0.15 * (3.0 * a).sin();
        centre.push(Vec3::new(a.cos() * rx * wob, 0.6 * (2.0 * a).sin(), a.sin() * rz * wob));
    }
    let mut vs = Vec::new();
    let mut is = Vec::new();
    for i in 0..n {
        let c = centre[i];
        let nx = centre[(i + 1) % n] - centre[(i + n - 1) % n];
        let side = Vec3::new(-nx.z, 0.0, nx.x).normalize();
        let a = c - side * width * 0.5;
        let b = c + side * width * 0.5;
        vs.extend([a, b, a + Vec3::Y * wall, b + Vec3::Y * wall]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (a0, b0, a1, b1, ta, tb) = (4 * i as u32, 4 * i as u32 + 1, 4 * j as u32, 4 * j as u32 + 1, 0u32, 0u32);
        let _ = (ta, tb);
        is.push([a0, a1, b0]);
        is.push([b0, a1, b1]);
        is.push([a0, a0 + 2, a1]);
        is.push([a1, a0 + 2, a1 + 2]);
        is.push([b0, b1, b0 + 2]);
        is.push([b1, b1 + 2, b0 + 2]);
    }
    w.add(&BodyDesc::new(BodyKind::Static, Shape::TriMesh { vertices: vs, indices: is }, Vec3::ZERO));
    let g = ground(w, Vec3::new(-150.0, -3.0, -150.0), Vec3::new(150.0, -0.6, 150.0));
    w.set_surface(g, Surface::Offroad);
    centre
}

fn kart_race(steps: u32) {
    let mut w = PhysicsWorld::default();
    let centre = track(&mut w);
    let n = centre.len();
    let mut karts = Vec::new();
    for k in 0..8 {
        let c = centre[k % 3 + 1] + Vec3::new(0.0, 0.3, 0.0);
        let dir = centre[k % 3 + 2] - centre[k % 3 + 1];
        let side = Vec3::new(-dir.z, 0.0, dir.x).normalize();
        let base = c + side * ((k as f32 % 4.0) - 1.5) * 2.4 - dir.normalize() * (k / 4) as f32 * 3.0;
        karts.push((w.add_controller(ControllerDesc::default_for("kart").unwrap(), base, yaw_of(dir)), k % 3 + 2));
    }
    let t0 = Clock::start();
    let mut laps_dist = 0.0f32;
    for i in 0..steps {
        for (id, target) in karts.iter_mut() {
            let (p, _) = w.pose(*id).unwrap();
            while (centre[*target % n] - p).length() < 10.0 {
                *target += 1;
            }
            let to = centre[*target % n] - p;
            let s = w.controller_state(*id).unwrap();
            let d = conv(yaw_of(to) - s.facing);
            let steer = (-d * 2.5).clamp(-1.0, 1.0);
            let drift = s.speed > 14.0 && d.abs() > 0.35;
            w.drive(*id, &ControlInput { move_dir: Vec3::new(steer, 0.0, 1.0), aim: Vec3::ZERO, jump: drift && i % 40 == 0 || s.drifting && d.abs() > 0.1, jump_held: drift || s.drifting && d.abs() > 0.1, alt: false });
        }
        w.step(STEP);
    }
    let secs = t0.secs();
    for (id, target) in &karts {
        laps_dist += *target as f32 / n as f32;
        if std::env::var("BENCH_VERBOSE").is_ok() {
            let s = w.controller_state(*id).unwrap();
            println!("  kart {:?} at {:?} target {} speed {:.1} grounded {} surface {:?} wall {:.1}", id, w.pose(*id).unwrap().0, target, s.speed, s.grounded, s.surface, s.wall_hit);
        }
    }
    report("kart race, 8 karts on a trimesh track", steps, secs, w.body_count());
    println!("{:<44} average progress {:.2} laps in {:.0} s of game time", "", laps_dist / karts.len() as f32, steps as f32 * STEP);
}

fn conv(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

fn arena(steps: u32) {
    let mut w = PhysicsWorld::default();
    ground(&mut w, Vec3::new(-40.0, -2.0, -40.0), Vec3::new(40.0, 0.0, 40.0));
    for (a, b) in [((-41.0, -41.0), (41.0, -40.0)), ((-41.0, 40.0), (41.0, 41.0)), ((-41.0, -40.0), (-40.0, 40.0)), ((40.0, -40.0), (41.0, 40.0))] {
        ground(&mut w, Vec3::new(a.0, 0.0, a.1), Vec3::new(b.0, 3.0, b.1));
    }
    for i in 0..12 {
        let a = i as f32 * 0.52;
        ground(&mut w, Vec3::new(a.cos() * 18.0 - 1.0, 0.0, a.sin() * 18.0 - 1.0), Vec3::new(a.cos() * 18.0 + 1.0, 3.0, a.sin() * 18.0 + 1.0));
    }
    let player = w.add_controller(ControllerDesc::default_for("twinstick").unwrap(), Vec3::ZERO, 0.0);
    let mut enemies = Vec::new();
    for i in 0..200 {
        let a = i as f32 * 0.31;
        let r = 25.0 + (i % 7) as f32 * 2.0;
        let id = w.add_controller(ControllerDesc::TwinStick { speed: 3.5, dash: 0.0 }, Vec3::new(a.cos() * r, 0.0, a.sin() * r), 0.0);
        w.set_group(id, Group::Enemy);
        enemies.push(id);
    }
    let t0 = Clock::start();
    let mut hits = 0;
    for i in 0..steps {
        let pp = w.pose(player).unwrap().0;
        let a = i as f32 * 0.013;
        let aim = Vec3::new((a * 3.0).cos(), 0.0, (a * 3.0).sin());
        w.drive(player, &ControlInput { move_dir: Vec3::new(a.cos(), 0.0, a.sin()) * 0.8, aim, jump: false, jump_held: false, alt: i % 90 == 0 });
        for e in &enemies {
            let p = w.pose(*e).unwrap().0;
            let d = Vec3::new(pp.x - p.x, 0.0, pp.z - p.z).normalize_or_zero();
            w.drive(*e, &ControlInput { move_dir: d, aim: Vec3::ZERO, jump: false, jump_held: false, alt: false });
        }
        if i % 6 == 0 {
            let mut d = ProjectileDesc::new(pp + Vec3::Y * 1.0 + aim * 0.6, aim * 60.0);
            d.owner = Some(player);
            d.lifetime = 1.5;
            w.add_projectile(d);
        }
        for ev in w.step(STEP) {
            if let ContactEvent::Started { a, b, .. } = ev {
                if !w.contains(a) || enemies.contains(&b) {
                    hits += 1;
                }
            }
        }
        for x in w.expired().to_vec() {
            w.remove(x);
        }
    }
    report("twin-stick arena, 200 enemies + bullets", steps, t0.secs(), w.body_count());
    println!("{:<44} {} contact events", "", hits);
}

fn main() {
    let steps: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3600);
    println!("timing: {}", if cpu_secs().is_some() { "thread CPU time" } else { "wall clock" });
    player_and_boxes(steps);
    kart_race(steps);
    arena(steps);
}
