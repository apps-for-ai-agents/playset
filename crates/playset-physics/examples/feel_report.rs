use glam::Vec3;
use playset_physics::*;

fn ground(w: &mut PhysicsWorld, min: Vec3, max: Vec3) -> BodyId {
    w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: (max - min) * 0.5 }, (min + max) * 0.5))
}

fn flat() -> PhysicsWorld {
    let mut w = PhysicsWorld::default();
    ground(&mut w, Vec3::new(-400.0, -2.0, -400.0), Vec3::new(400.0, 0.0, 400.0));
    w
}

fn inp(m: Vec3, jump: bool, alt: bool) -> ControlInput {
    ControlInput { move_dir: m, aim: Vec3::ZERO, jump, jump_held: jump, alt }
}

fn st(w: &PhysicsWorld, id: BodyId) -> ControllerState {
    w.controller_state(id).unwrap()
}

fn pos(w: &PhysicsWorld, id: BodyId) -> Vec3 {
    w.pose(id).unwrap().0
}

fn step(w: &mut PhysicsWorld, id: BodyId, i: ControlInput) {
    w.drive(id, &i);
    w.step(STEP);
}

fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

fn bar(v: f32, max: f32, width: usize) -> String {
    let n = ((v / max).clamp(0.0, 1.0) * width as f32).round() as usize;
    "#".repeat(n)
}

fn platformer() {
    let d = ControllerDesc::default_for("platformer").unwrap();
    println!("== PLATFORMER {:?}", d);
    let t = match Tuning::from_desc(&d) {
        Tuning::Platformer(t) => t,
        _ => unreachable!(),
    };
    println!(
        "gravity up {:.1} m/s2, fall x{:.2}, jump cut x{:.1}, jump speed {:.2} m/s, time to apex {:.3} s, coyote {:.2} s, buffer {:.2} s",
        t.rise_gravity(),
        t.fall_gravity,
        t.jump_cut_gravity,
        t.jump_speed_for(t.jump_height),
        t.time_to_apex,
        t.coyote_time,
        t.jump_buffer
    );
    let mut w = flat();
    let id = w.add_controller(d.clone(), Vec3::ZERO, 0.0);
    for _ in 0..10 {
        step(&mut w, id, ControlInput::default());
    }
    println!("-- acceleration (hold forward)");
    for i in 1..=12 {
        step(&mut w, id, inp(Vec3::Z, false, false));
        let s = st(&w, id).speed;
        println!("  t {:.3}s  speed {:5.2}  {}", i as f32 * STEP, s, bar(s, 7.0, 40));
    }
    for _ in 0..60 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    println!("-- release (stop)");
    for i in 1..=8 {
        step(&mut w, id, ControlInput::default());
        let s = st(&w, id).speed;
        println!("  t {:.3}s  speed {:5.2}  {}", i as f32 * STEP, s, bar(s, 7.0, 40));
        if s == 0.0 {
            break;
        }
    }
    for _ in 0..60 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    println!("-- turnaround (full speed, then hold back)");
    let mut i = 0;
    loop {
        i += 1;
        step(&mut w, id, inp(-Vec3::Z, false, false));
        let v = w.velocity(id).unwrap();
        let s = st(&w, id);
        if i % 2 == 1 || v.z < -6.9 {
            println!("  t {:.3}s  vz {:6.2}  skid {}", i as f32 * STEP, v.z, s.skidding);
        }
        if v.z < -6.9 || i > 40 {
            break;
        }
    }
    println!("-- 90 degree turn at full speed (velocity direction, deg)");
    for _ in 0..60 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    for i in 1..=8 {
        step(&mut w, id, inp(Vec3::X, false, false));
        let v = w.velocity(id).unwrap();
        println!("  t {:.3}s  dir {:5.1}  speed {:.2}", i as f32 * STEP, v.x.atan2(v.z).to_degrees(), Vec3::new(v.x, 0.0, v.z).length());
    }

    for (label, tap) in [("held", false), ("tap", true)] {
        let mut w = flat();
        let id = w.add_controller(d.clone(), Vec3::ZERO, 0.0);
        for _ in 0..10 {
            step(&mut w, id, ControlInput::default());
        }
        let y0 = pos(&w, id).y;
        println!("-- standing jump, {label}");
        let mut top = (0.0f32, 0.0f32);
        let mut air = 0;
        for i in 0..120 {
            step(&mut w, id, inp(Vec3::ZERO, if tap { i == 0 } else { true }, false));
            let y = pos(&w, id).y - y0;
            let s = st(&w, id);
            if y > top.0 {
                top = (y, (i + 1) as f32 * STEP);
            }
            if !s.grounded {
                air = i + 1;
            }
            if i % 3 == 0 || s.just_landed {
                println!("  t {:.3}s  y {:5.3}  vy {:6.2}  {}", (i + 1) as f32 * STEP, y, s.vertical_speed, bar(y, 2.4, 40));
            }
            if s.just_landed {
                break;
            }
        }
        println!("  apex {:.4} m at {:.3} s (target {:.2} m, error {:+.2}%), air time {:.3} s", top.0, top.1, t.jump_height, (top.0 - t.jump_height) / t.jump_height * 100.0, air as f32 * STEP);
    }
    let t0 = std::time::Instant::now();
    let r = capabilities(&d);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("-- capabilities() measured by simulation in {ms:.1} ms");
    println!("-- running jump arc (dx, dy) every 4 frames");
    for (i, p) in r.arc.iter().enumerate() {
        if i % 4 == 0 || i + 1 == r.arc.len() {
            println!("  {:5.2} m  {:5.2} m", p[0], p[1]);
        }
    }
    println!("-- reach: {}", r.summary());
    for h in [0.5, 1.0, 1.5, 2.0, 2.2] {
        println!("  ledge {:.1} m reachable up to {:?} m away", h, r.ledge_reach(h).map(|d| (d * 100.0).round() / 100.0));
    }
    let mut dj = Tuning::from_desc(&d);
    dj.set("double_jump", 1.0);
    dj.set("dash", 1.0);
    let r2 = capabilities_with(&dj, 9.81);
    println!("-- with double jump + dash: {}  dash {:.2} m", r2.summary(), r2.dash_distance);
}

fn kart() {
    let d = ControllerDesc::default_for("kart").unwrap();
    println!("\n== KART {:?}", d);
    let mut w = flat();
    let id = w.add_controller(d.clone(), Vec3::ZERO, 0.0);
    for _ in 0..20 {
        step(&mut w, id, ControlInput::default());
    }
    println!("-- speed from standstill, full throttle");
    for i in 1..=150 {
        step(&mut w, id, inp(Vec3::Z, false, false));
        if i % 15 == 0 {
            let s = st(&w, id).speed;
            println!("  t {:.2}s  {:5.2} m/s  {}", i as f32 * STEP, s, bar(s, 22.0, 40));
        }
    }
    for _ in 0..200 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    println!("-- full steer at top speed: yaw rate and slip");
    let mut prev = st(&w, id).facing;
    for i in 1..=60 {
        step(&mut w, id, inp(Vec3::new(1.0, 0.0, 1.0), false, false));
        let s = st(&w, id);
        let v = w.velocity(id).unwrap();
        let slip = (v.x.atan2(v.z) - s.facing).to_degrees();
        let rate = wrap(prev - s.facing) / STEP;
        prev = s.facing;
        if i % 10 == 0 {
            println!("  t {:.2}s  speed {:5.2}  yaw rate {:4.2} rad/s  radius {:5.2} m  slip {:+5.1} deg", i as f32 * STEP, s.speed, rate, s.speed / rate.max(1e-3), slip);
        }
    }
    println!("-- drift (hop + hold, steer into the turn): charge levels");
    let mut w = flat();
    let id = w.add_controller(d.clone(), Vec3::ZERO, 0.0);
    for _ in 0..300 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    for (label, steer) in [("full in", 1.0f32), ("neutral", 0.35), ("counter", 0.3)] {
        let mut w = flat();
        let id = w.add_controller(d.clone(), Vec3::ZERO, 0.0);
        for _ in 0..300 {
            step(&mut w, id, inp(Vec3::Z, false, false));
        }
        step(&mut w, id, inp(Vec3::new(1.0, 0.0, 1.0), true, false));
        let mut level = 0;
        let mut started = None;
        let mut prev = st(&w, id).facing;
        let mut rates = Vec::new();
        for i in 1..=200 {
            let s0 = st(&w, id);
            let sv = if s0.drifting { if label == "counter" { -steer } else { steer } } else { 1.0 };
            step(&mut w, id, inp(Vec3::new(sv, 0.0, 1.0), true, false));
            let s = st(&w, id);
            if s.drifting && started.is_none() {
                started = Some(i);
            }
            if s.drifting {
                rates.push(wrap(prev - s.facing) / STEP);
            }
            prev = s.facing;
            if s.drift_level > level {
                level = s.drift_level;
                println!("  {label:8} level {} at {:.2} s of drifting (speed {:.2})", level, (i - started.unwrap_or(i)) as f32 * STEP, s.speed);
            }
        }
        let avg = rates.iter().sum::<f32>() / rates.len().max(1) as f32;
        let v = st(&w, id).speed;
        println!("  {label:8} drift yaw rate {:.2} rad/s, radius {:.2} m", avg, v / avg.abs().max(1e-3));
        let s = st(&w, id);
        step(&mut w, id, inp(Vec3::Z, false, false));
        let b = st(&w, id).boost;
        let mut peak = 0.0f32;
        for _ in 0..90 {
            step(&mut w, id, inp(Vec3::Z, false, false));
            peak = peak.max(st(&w, id).speed);
        }
        println!("  {label:8} release at level {} -> boost {:.2} s, peak speed {:.2} m/s", s.drift_level, b, peak);
    }
    println!("-- wall hits at top speed");
    for deg in [90.0f32, 45.0, 20.0] {
        let mut w = flat();
        ground(&mut w, Vec3::new(-100.0, 0.0, 60.0), Vec3::new(100.0, 2.0, 61.0));
        let yaw = (90.0 - deg).to_radians();
        let id = w.add_controller(d.clone(), Vec3::new(0.0, 0.0, 40.0), yaw);
        for _ in 0..20 {
            step(&mut w, id, ControlInput::default());
        }
        w.set_velocity(id, yaw_dir(yaw) * 22.0);
        for _ in 0..240 {
            let vb = w.velocity(id).unwrap();
            step(&mut w, id, inp(Vec3::Z, false, false));
            let s = st(&w, id);
            if s.wall_hit > 0.0 {
                let va = w.velocity(id).unwrap();
                let mut after = 0.0;
                for _ in 0..30 {
                    step(&mut w, id, inp(Vec3::Z, false, false));
                }
                after += st(&w, id).speed;
                println!(
                    "  {:>4.0} deg: before {:5.2} m/s, right after {:5.2} m/s (moving away from wall at {:5.2}), impact {:5.2} m/s, speed 0.5 s later {:5.2}",
                    deg,
                    Vec3::new(vb.x, 0.0, vb.z).length(),
                    Vec3::new(va.x, 0.0, va.z).length(),
                    -va.z,
                    s.wall_hit,
                    after
                );
                break;
            }
        }
    }
    let t0 = std::time::Instant::now();
    let r = capabilities(&d);
    println!("-- reach ({:.1} ms): {}", t0.elapsed().as_secs_f64() * 1000.0, r.summary());
}

fn others() {
    for n in ["marble", "twinstick", "topdown", "flyer"] {
        let d = ControllerDesc::default_for(n).unwrap();
        let t0 = std::time::Instant::now();
        let r = capabilities(&d);
        println!("\n== {} {:?}\n  {} ({:.1} ms)", n.to_uppercase(), d, r.summary(), t0.elapsed().as_secs_f64() * 1000.0);
    }
    let d = ControllerDesc::default_for("twinstick").unwrap();
    let mut w = flat();
    let id = w.add_controller(d, Vec3::ZERO, 0.0);
    for _ in 0..20 {
        step(&mut w, id, ControlInput::default());
    }
    let z0 = pos(&w, id).z;
    let mut inv = 0;
    let mut dash = 0;
    let mut ready = None;
    for i in 0..60 {
        step(&mut w, id, inp(Vec3::Z, false, i == 0));
        let s = st(&w, id);
        if s.invulnerable {
            inv += 1;
        }
        if s.dashing {
            dash += 1;
        }
        if ready.is_none() && i > 0 && s.dash_ready {
            ready = Some(i + 1);
        }
    }
    println!("  twinstick dash: {} frames dashing, {} frames invulnerable, ready again after {:.2} s, moved {:.2} m in 1 s", dash, inv, ready.unwrap_or(0) as f32 * STEP, pos(&w, id).z - z0);
    let d = ControllerDesc::default_for("topdown").unwrap();
    let mut w = flat();
    let id = w.add_controller(d, Vec3::ZERO, 0.0);
    for _ in 0..30 {
        step(&mut w, id, inp(Vec3::Z, false, false));
    }
    let mut n = 0;
    while (st(&w, id).facing - std::f32::consts::FRAC_PI_2).abs() > 0.05 && n < 120 {
        step(&mut w, id, inp(Vec3::X, false, false));
        n += 1;
    }
    println!("  topdown: 90 degree facing turn within 3 degrees in {:.2} s", n as f32 * STEP);
    let d = ControllerDesc::default_for("marble").unwrap();
    let mut w = flat();
    let id = w.add_controller(d, Vec3::ZERO, 0.0);
    print!("  marble speed every 0.5 s:");
    for i in 1..=240 {
        step(&mut w, id, inp(Vec3::Z, false, false));
        if i % 30 == 0 {
            print!(" {:.1}", st(&w, id).speed);
        }
    }
    println!();
}

fn main() {
    platformer();
    kart();
    others();
}
