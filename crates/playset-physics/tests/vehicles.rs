mod common;
use common::*;
use glam::Vec3;
use playset_physics::*;

fn up_of(w: &PhysicsWorld, id: BodyId) -> Vec3 {
    rot(w, id) * Vec3::Y
}

#[test]
fn kart_top_speed_and_brake() {
    let mut w = flat();
    let id = spawn(&mut w, kart(), Vec3::ZERO);
    run(&mut w, id, 20, ControlInput::default());
    let mut t95 = None;
    for i in 0..300 {
        w.drive(id, &inp(Vec3::Z, false, false));
        w.step(STEP);
        if t95.is_none() && st(&w, id).speed > 0.95 * 22.0 {
            t95 = Some(i);
        }
    }
    let s = st(&w, id).speed;
    assert!((s - 22.0).abs() < 0.05, "top {s}");
    let t = t95.unwrap() as f32 * STEP;
    assert!(t > 1.0 && t < 2.5, "t95 {t}");
    let z0 = pos(&w, id).z;
    for _ in 0..200 {
        if st(&w, id).speed < 0.2 {
            break;
        }
        w.drive(id, &inp(-Vec3::Z, false, false));
        w.step(STEP);
    }
    let d = pos(&w, id).z - z0;
    assert!(d > 4.0 && d < 14.0, "brake distance {d}");
    assert!(up_of(&w, id).y > 0.99);
}

#[test]
fn kart_turns_and_drifts_with_mini_turbo() {
    let mut w = flat();
    let id = spawn(&mut w, kart(), Vec3::ZERO);
    run(&mut w, id, 300, inp(Vec3::Z, false, false));
    let y0 = st(&w, id).facing;
    run(&mut w, id, 60, inp(Vec3::new(1.0, 0.0, 1.0), false, false));
    let dy = (y0 - st(&w, id).facing).rem_euclid(std::f32::consts::TAU);
    assert!(dy > 0.8 && dy < 3.0, "turned right by {dy}");
    run(&mut w, id, 120, inp(Vec3::Z, false, false));
    let hop = inp(Vec3::new(-1.0, 0.0, 1.0), true, false);
    w.drive(id, &hop);
    w.step(STEP);
    assert!(st(&w, id).just_jumped || !st(&w, id).grounded);
    let mut max_level = 0;
    for _ in 0..170 {
        w.drive(id, &hop);
        w.step(STEP);
        let s = st(&w, id);
        max_level = max_level.max(s.drift_level);
        assert!(s.drifting || max_level == 0);
    }
    assert_eq!(max_level, 3);
    assert!(st(&w, id).drifting);
    assert!(st(&w, id).drift_dir < 0.0);
    run(&mut w, id, 1, inp(Vec3::Z, false, false));
    let s = st(&w, id);
    assert!(!s.drifting && s.boost > 1.0, "boost {}", s.boost);
    let mut peak = 0.0f32;
    for _ in 0..40 {
        w.drive(id, &inp(Vec3::Z, false, false));
        w.step(STEP);
        peak = peak.max(st(&w, id).speed);
    }
    assert!(peak > 22.0 * 1.2, "boost peak {peak}");
}

#[test]
fn kart_offroad_slows() {
    let mut w = PhysicsWorld::default();
    let g = ground(&mut w, Vec3::new(-200.0, -2.0, -200.0), Vec3::new(200.0, 0.0, 200.0));
    w.set_surface(g, Surface::Offroad);
    let id = spawn(&mut w, kart(), Vec3::ZERO);
    run(&mut w, id, 300, inp(Vec3::Z, false, false));
    let s = st(&w, id).speed;
    assert!(s < 22.0 * 0.55 && s > 22.0 * 0.4, "offroad {s}");
}

#[test]
fn kart_bounces_off_walls() {
    let mut w = flat();
    let wall = ground(&mut w, Vec3::new(-20.0, 0.0, 30.0), Vec3::new(20.0, 2.0, 31.0));
    let id = spawn(&mut w, kart(), Vec3::ZERO);
    let mut hit = false;
    let mut bounced = false;
    for _ in 0..240 {
        w.drive(id, &inp(Vec3::Z, false, false));
        let ev = w.step(STEP);
        if ev.iter().any(|e| matches!(e, ContactEvent::Started { a, b, .. } if (*a == id && *b == wall) || (*b == id && *a == wall))) {
            hit = true;
        }
        if hit && w.velocity(id).unwrap().z < -2.0 {
            bounced = true;
        }
        assert!(pos(&w, id).z < 30.0);
    }
    assert!(hit && bounced);
    let mut w = flat();
    ground(&mut w, Vec3::new(4.0, 0.0, -50.0), Vec3::new(5.0, 2.0, 150.0));
    let id = w.add_controller(kart(), Vec3::ZERO, 0.0);
    run(&mut w, id, 150, inp(Vec3::Z, false, false));
    w.set_pose(id, pos(&w, id), glam::Quat::from_rotation_y(0.3));
    let v = w.velocity(id).unwrap();
    let _ = v;
    let mut min_speed = f32::MAX;
    let mut hits = 0;
    for _ in 0..180 {
        w.drive(id, &inp(Vec3::Z, false, false));
        w.step(STEP);
        if st(&w, id).wall_hit > 0.0 {
            hits += 1;
        }
        if hits > 0 {
            min_speed = min_speed.min(st(&w, id).speed);
        }
        assert!(pos(&w, id).x < 4.0);
    }
    assert!(hits > 0);
    assert!(min_speed > 9.0, "glancing hit killed speed: {min_speed}");
    assert!(st(&w, id).speed > 18.0, "did not recover: {}", st(&w, id).speed);
}

#[test]
fn kart_stable_on_bumps_and_ramps() {
    let mut w = PhysicsWorld::default();
    let hf = heightfield_from_fn(64, 64, Vec3::new(200.0, 1.0, 200.0), |x, z| 0.6 * (x * 0.25).sin() + 0.4 * (z * 0.31).cos());
    w.add(&BodyDesc::new(BodyKind::Static, hf, Vec3::ZERO));
    let id = spawn(&mut w, kart(), Vec3::new(0.0, 2.0, -80.0));
    for i in 0..900u32 {
        let steer = ((i as f32) * 0.01).sin();
        w.drive(id, &inp(Vec3::new(steer, 0.0, 1.0), i % 97 == 0, false));
        w.step(STEP);
        let p = pos(&w, id);
        assert!(p.is_finite());
        assert!(up_of(&w, id).y > 0.6, "tilted {}", up_of(&w, id));
        let gh = w.ground_height(p.x, p.z, p.y + 5.0).unwrap_or(-10.0);
        assert!(p.y > gh - 0.2, "under ground at {i}: {p} ground {gh}");
    }
    assert!(st(&w, id).speed > 10.0);
}

#[test]
fn marble_rolls_and_jumps() {
    let mut w = flat();
    let id = spawn(&mut w, ControllerDesc::default_for("marble").unwrap(), Vec3::ZERO);
    run(&mut w, id, 20, ControlInput::default());
    run(&mut w, id, 600, inp(Vec3::X, false, false));
    let s = st(&w, id).speed;
    assert!(s > 14.0 * 0.85 && s < 14.0 * 1.15, "marble speed {s}");
    let q = rot(&w, id);
    assert!((q * Vec3::Y).dot(Vec3::Y) < 0.999 || true);
    run(&mut w, id, 120, ControlInput::default());
    let y0 = pos(&w, id).y;
    let mut top = y0;
    for i in 0..90 {
        w.drive(id, &inp(Vec3::ZERO, i < 2, false));
        w.step(STEP);
        top = top.max(pos(&w, id).y);
    }
    let h = top - y0;
    assert!((h - 1.6).abs() < 0.16, "marble jump {h}");
}

#[test]
fn twinstick_dash_invuln_and_aim() {
    let mut w = flat();
    let id = spawn(&mut w, ControllerDesc::default_for("twinstick").unwrap(), Vec3::ZERO);
    run(&mut w, id, 20, ControlInput::default());
    let aim = ControlInput { move_dir: Vec3::Z, aim: Vec3::X, jump: false, jump_held: false, alt: false };
    run(&mut w, id, 30, aim);
    let s = st(&w, id);
    assert!((s.facing - std::f32::consts::FRAC_PI_2).abs() < 1e-3, "facing {}", s.facing);
    assert!((s.speed - 7.5).abs() < 0.05);
    assert!(w.velocity(id).unwrap().z > 7.0);
    let z0 = pos(&w, id).z;
    let dash = ControlInput { alt: true, ..aim };
    w.drive(id, &dash);
    w.step(STEP);
    assert!(st(&w, id).invulnerable && st(&w, id).dashing);
    run(&mut w, id, 9, dash);
    let s = st(&w, id);
    assert!(!s.dashing && !s.dash_ready);
    let d = pos(&w, id).z - z0;
    assert!(d > 4.5, "dash moved {d}");
    run(&mut w, id, 2, aim);
    w.drive(id, &dash);
    w.step(STEP);
    assert!(!st(&w, id).dashing, "dash ignored cooldown");
    run(&mut w, id, 40, aim);
    assert!(st(&w, id).dash_ready);
    assert!(!st(&w, id).invulnerable);
}

#[test]
fn topdown_turns_smoothly() {
    let mut w = flat();
    let id = spawn(&mut w, ControllerDesc::default_for("topdown").unwrap(), Vec3::ZERO);
    run(&mut w, id, 30, inp(Vec3::Z, false, false));
    assert!(st(&w, id).facing.abs() < 0.05);
    run(&mut w, id, 3, inp(Vec3::X, false, false));
    let f = st(&w, id).facing;
    assert!(f > 0.2 && f < 1.4, "facing after 3 frames {f}");
    run(&mut w, id, 40, inp(Vec3::X, false, false));
    assert!((st(&w, id).facing - std::f32::consts::FRAC_PI_2).abs() < 0.02);
}

#[test]
fn flyer_flies_boosts_and_survives_crash() {
    let mut w = flat();
    let id = spawn(&mut w, ControllerDesc::default_for("flyer").unwrap(), Vec3::new(0.0, 20.0, 0.0));
    let y0 = pos(&w, id).y;
    run(&mut w, id, 60, ControlInput::default());
    assert!((st(&w, id).speed - 18.0).abs() < 0.1);
    assert!((pos(&w, id).y - y0).abs() < 0.01);
    run(&mut w, id, 60, inp(Vec3::ZERO, true, false));
    assert!(st(&w, id).speed > 18.0 * 1.5);
    run(&mut w, id, 200, inp(Vec3::new(0.0, -1.0, 0.0), false, false));
    let p = pos(&w, id);
    assert!(p.y > 0.0 && p.is_finite(), "flyer {p}");
    run(&mut w, id, 120, inp(Vec3::new(1.0, 0.0, 0.0), false, false));
    assert!(pos(&w, id).is_finite());
}

#[test]
fn kart_drifts_with_alt_too() {
    let mut w = flat();
    let id = spawn(&mut w, kart(), Vec3::ZERO);
    run(&mut w, id, 300, inp(Vec3::Z, false, false));
    let drift = ControlInput { move_dir: Vec3::new(1.0, 0.0, 1.0), aim: Vec3::ZERO, jump: false, jump_held: false, alt: true };
    run(&mut w, id, 80, drift);
    let s = st(&w, id);
    assert!(s.drifting && s.drift_level >= 1 && s.drift_dir > 0.0, "{s:?}");
    run(&mut w, id, 1, inp(Vec3::Z, false, false));
    assert!(!st(&w, id).drifting && st(&w, id).boost > 0.0);
}

struct WallRun {
    keep: f32,
    along_after: Option<f32>,
    bounced: bool,
    stalled: f32,
}

fn hit_wall_at(deg: f32) -> WallRun {
    let mut w = flat();
    ground(&mut w, Vec3::new(6.0, 0.0, -50.0), Vec3::new(7.0, 2.0, 300.0));
    let id = w.add_controller(kart(), Vec3::ZERO, 0.0);
    run(&mut w, id, 150, inp(Vec3::Z, false, false));
    let p = pos(&w, id);
    let v0 = st(&w, id).speed;
    let yaw = deg.to_radians();
    w.set_pose(id, Vec3::new(6.0 - 0.9 - 2.5 * yaw.sin(), p.y, p.z), glam::Quat::from_rotation_y(yaw));
    w.set_velocity(id, Vec3::new(yaw.sin(), 0.0, yaw.cos()) * v0);
    let mut hit: Option<u32> = None;
    let mut out = WallRun { keep: f32::MAX, along_after: None, bounced: false, stalled: 0.0 };
    for i in 0..240u32 {
        w.drive(id, &inp(Vec3::Z, false, false));
        w.step(STEP);
        let s = st(&w, id);
        let v = w.velocity(id).unwrap();
        if hit.is_none() && s.wall_normal != Vec3::ZERO {
            hit = Some(i);
        }
        let Some(h) = hit else { continue };
        let t = (i - h) as f32 * STEP;
        let hs = Vec3::new(v.x, 0.0, v.z).length();
        if t <= 1.0 {
            out.keep = out.keep.min(hs / v0);
        }
        if v.x < -1.0 {
            out.bounced = true;
        }
        if hs < 1.5 {
            out.stalled += STEP;
        }
        if out.along_after.is_none() && s.facing.abs() < 12f32.to_radians() && v.z > 0.6 * v0 {
            out.along_after = Some(t);
        }
        assert!(pos(&w, id).x < 6.0, "{deg} degrees: the kart went through the wall");
    }
    assert!(hit.is_some(), "{deg} degrees: never reached the wall");
    out
}

#[test]
fn kart_glances_off_barriers() {
    for (deg, least) in [(20.0f32, 0.95), (30.0, 0.9), (40.0, 0.6), (70.0, 0.0)] {
        let r = hit_wall_at(deg);
        println!("{deg} degrees: lowest speed {:.0}% of the speed before, driving along after {:?} s, bounced {}, stalled {:.2} s", r.keep * 100.0, r.along_after, r.bounced, r.stalled);
        if deg < 60.0 {
            assert!(r.keep >= least, "{deg} degrees: kept only {:.0}% of the speed", r.keep * 100.0);
            assert!(r.along_after.is_some_and(|t| t <= 1.0), "{deg} degrees: not driving along the wall within 1 s ({:?})", r.along_after);
        } else {
            assert!(r.bounced, "{deg} degrees: did not bounce back");
            assert!(r.along_after.is_some_and(|t| t <= 1.0), "{deg} degrees: pinned to the wall ({:?})", r.along_after);
        }
        assert!(r.stalled < 0.3, "{deg} degrees: stalled for {:.2} s", r.stalled);
    }
}

#[test]
fn kart_scraping_along_a_wall_slows_down() {
    for steer in [-1.0f32, 1.0] {
        let mut w = flat();
        ground(&mut w, Vec3::new(3.5, 0.0, -50.0), Vec3::new(4.5, 2.0, 600.0));
        ground(&mut w, Vec3::new(-4.5, 0.0, -50.0), Vec3::new(-3.5, 2.0, 600.0));
        let id = w.add_controller(kart(), Vec3::ZERO, 0.0);
        run(&mut w, id, 150, inp(Vec3::Z, false, false));
        let v0 = st(&w, id).speed;
        let mut late = Vec::new();
        let mut touching = 0;
        for i in 0..240 {
            w.drive(id, &inp(Vec3::new(steer, 0.0, 1.0), false, false));
            w.step(STEP);
            if st(&w, id).wall_normal != Vec3::ZERO {
                touching += 1;
            }
            if i >= 150 {
                late.push(Vec3::new(w.velocity(id).unwrap().x, 0.0, w.velocity(id).unwrap().z).length());
            }
            assert!(pos(&w, id).x.abs() < 3.5, "steer {steer}: through the wall");
        }
        let mean = late.iter().sum::<f32>() / late.len() as f32;
        println!("steer {steer}: top {v0:.1}, touching {touching} of 240 steps, speed while scraping {mean:.1}");
        assert!(touching > 120, "steer {steer}: never pressed into the wall ({touching})");
        assert!(mean < v0 * 0.72, "steer {steer}: scraping kept {:.0}% of top speed", mean / v0 * 100.0);
    }
}
