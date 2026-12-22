mod common;
use common::*;
use glam::{Quat, Vec3};
use playset_physics::*;

fn apex(desc: ControllerDesc, tap: bool) -> f32 {
    let mut w = flat();
    let id = spawn(&mut w, desc, Vec3::ZERO);
    run(&mut w, id, 10, ControlInput::default());
    let y0 = pos(&w, id).y;
    let mut top = y0;
    for i in 0..200 {
        let j = if tap { i == 0 } else { true };
        w.drive(id, &inp(Vec3::ZERO, j, false));
        w.step(STEP);
        top = top.max(pos(&w, id).y);
    }
    top - y0
}

#[test]
fn settles_on_ground() {
    let mut w = flat();
    let id = spawn(&mut w, platformer(), Vec3::new(0.0, 0.5, 0.0));
    run(&mut w, id, 60, ControlInput::default());
    let p = pos(&w, id);
    assert!(st(&w, id).grounded, "not grounded at {p}");
    assert!(p.y.abs() < 0.03, "feet at {}", p.y);
}

#[test]
fn apex_matches_jump_height() {
    for (speed, h) in [(7.0, 2.2), (5.0, 1.0), (9.0, 4.0), (6.0, 0.6)] {
        let a = apex(ControllerDesc::Platformer { speed, jump_height: h, air_control: 0.6 }, false);
        let err = (a - h).abs() / h;
        assert!(err < 0.02, "jump_height {h}: apex {a} err {:.2}%", err * 100.0);
    }
}

#[test]
fn variable_jump_height() {
    let full = apex(platformer(), false);
    let tap = apex(platformer(), true);
    assert!(tap < full * 0.6, "tap {tap} full {full}");
    assert!(tap > full * 0.2, "tap {tap} full {full}");
}

#[test]
fn run_speed_and_accel() {
    let mut w = flat();
    let id = spawn(&mut w, platformer(), Vec3::ZERO);
    run(&mut w, id, 5, ControlInput::default());
    let mut t95 = None;
    for i in 0..120 {
        w.drive(id, &inp(Vec3::Z, false, false));
        w.step(STEP);
        if t95.is_none() && st(&w, id).speed >= 0.95 * 7.0 {
            t95 = Some(i + 1);
        }
    }
    assert!((st(&w, id).speed - 7.0).abs() < 0.01);
    let t = t95.unwrap() as f32 * STEP;
    assert!(t < 0.2, "t95 {t}");
    let z = pos(&w, id).z;
    assert!(z > 12.5, "moved {z}");
}

#[test]
fn coyote_time() {
    for (late, expect) in [(3u32, true), (12, false)] {
        let mut w = PhysicsWorld::new(Vec3::new(0.0, -9.81, 0.0));
        ground(&mut w, Vec3::new(-5.0, -2.0, -20.0), Vec3::new(5.0, 0.0, 0.0));
        let id = spawn(&mut w, platformer(), Vec3::new(0.0, 0.0, -6.0));
        let mut left_at = None;
        let mut jumped = false;
        for i in 0..200u32 {
            let s = st(&w, id);
            if left_at.is_none() && !s.grounded && i > 5 {
                left_at = Some(i);
            }
            let press = left_at.is_some_and(|l| i == l + late);
            w.drive(id, &inp(Vec3::Z, press, false));
            w.step(STEP);
            if press {
                jumped = st(&w, id).vertical_speed > 1.0;
            }
        }
        assert_eq!(jumped, expect, "late {late}");
    }
}

#[test]
fn jump_buffer() {
    let mut w = flat();
    let id = spawn(&mut w, platformer(), Vec3::new(0.0, 3.0, 0.0));
    let mut landed_at = None;
    let mut jumped_at = None;
    for i in 0..200u32 {
        let y = pos(&w, id).y;
        let press = landed_at.is_none() && y < 0.45 && y > 0.05 && st(&w, id).vertical_speed < 0.0;
        w.drive(id, &ControlInput { move_dir: Vec3::ZERO, aim: Vec3::ZERO, jump: press, jump_held: true, alt: false });
        w.step(STEP);
        let s = st(&w, id);
        if s.just_landed && landed_at.is_none() {
            landed_at = Some(i);
        }
        if s.just_jumped && jumped_at.is_none() {
            jumped_at = Some(i);
        }
    }
    let (l, j) = (landed_at.unwrap(), jumped_at.unwrap());
    assert!(j >= l && j <= l + 2, "landed {l} jumped {j}");
}

fn ramp(w: &mut PhysicsWorld, deg: f32) {
    let a = deg.to_radians();
    let len = 12.0;
    let mut d = BodyDesc::new(BodyKind::Static, Shape::Box { half: Vec3::new(4.0, 0.25, len * 0.5) }, Vec3::ZERO);
    d.rot = Quat::from_rotation_x(-a);
    d.pos = Vec3::new(0.0, (len * 0.5) * a.sin() - 0.25 * a.cos(), 1.0 + (len * 0.5) * a.cos() + 0.25 * a.sin());
    w.add(&d);
}

#[test]
fn slopes() {
    for (deg, ok) in [(20.0, true), (40.0, true), (44.0, true), (50.0, false), (60.0, false)] {
        let mut w = flat();
        ramp(&mut w, deg);
        let id = spawn(&mut w, platformer(), Vec3::new(0.0, 0.0, -1.0));
        let mut y = 0.0f32;
        for _ in 0..200 {
            w.drive(id, &inp(Vec3::Z, false, false));
            w.step(STEP);
            y = y.max(pos(&w, id).y);
        }
        assert_eq!(y > 1.5, ok, "slope {deg}: y {y}");
    }
}

#[test]
fn steps() {
    for (h, ok) in [(0.1, true), (0.25, true), (0.34, true), (0.45, false), (0.7, false)] {
        let mut w = flat();
        ground(&mut w, Vec3::new(-5.0, -1.0, 1.5), Vec3::new(5.0, h, 10.0));
        let id = spawn(&mut w, platformer(), Vec3::ZERO);
        run(&mut w, id, 45, inp(Vec3::Z, false, false));
        let p = pos(&w, id);
        assert_eq!(p.y > h - 0.03 && p.z > 2.0, ok, "step {h}: {p}");
    }
}

#[test]
fn rides_moving_platform() {
    let mut w = flat();
    let plat = w.add(&BodyDesc::new(BodyKind::Kinematic, Shape::Box { half: Vec3::new(2.0, 0.25, 2.0) }, Vec3::new(0.0, 3.0, 0.0)));
    let id = spawn(&mut w, platformer(), Vec3::new(0.5, 3.3, 0.0));
    run(&mut w, id, 30, ControlInput::default());
    assert!(st(&w, id).grounded);
    let rel0 = pos(&w, id) - w.pose(plat).unwrap().0;
    w.set_velocity(plat, Vec3::new(2.0, 0.5, 0.0));
    run(&mut w, id, 120, ControlInput::default());
    let rel1 = pos(&w, id) - w.pose(plat).unwrap().0;
    assert!((rel1 - rel0).length() < 0.03, "drift {}", (rel1 - rel0).length());
    assert!(st(&w, id).on_platform);
    w.set_velocity(plat, Vec3::ZERO);
    w.set_angular_velocity(plat, Vec3::new(0.0, 1.0, 0.0));
    let yaw0 = st(&w, id).facing;
    run(&mut w, id, 60, ControlInput::default());
    let p = pos(&w, id) - w.pose(plat).unwrap().0;
    assert!((Vec3::new(p.x, 0.0, p.z).length() - 0.5).abs() < 0.05, "radius {}", p.length());
    let dyaw = (st(&w, id).facing - yaw0).rem_euclid(std::f32::consts::TAU);
    assert!((dyaw - 1.0).abs() < 0.05, "yaw turned {dyaw}");
}

#[test]
fn double_jump_and_dash() {
    let mut w = flat();
    let id = spawn(&mut w, platformer(), Vec3::ZERO);
    assert!(w.tune(id, "double_jump", 1.0));
    assert!(w.tune(id, "dash", 1.0));
    run(&mut w, id, 10, ControlInput::default());
    let mut top = 0.0f32;
    let mut phase = 0;
    for i in 0..200 {
        let s = st(&w, id);
        let mut j = true;
        if phase == 0 && i > 3 && s.vertical_speed <= 0.0 {
            phase = 1;
            j = false;
        } else if phase == 1 {
            phase = 2;
        }
        w.drive(id, &inp(Vec3::ZERO, j, false));
        w.step(STEP);
        top = top.max(pos(&w, id).y);
    }
    assert!(top > 2.2 * 1.75, "double jump top {top}");
    run(&mut w, id, 30, ControlInput::default());
    let z0 = pos(&w, id).z;
    w.drive(id, &inp(Vec3::Z, false, true));
    w.step(STEP);
    run(&mut w, id, 12, inp(Vec3::ZERO, false, false));
    let d = pos(&w, id).z - z0;
    assert!(d > 2.8 && d < 4.5, "dash {d}");
}

#[test]
fn pushes_boxes_and_bonks_ceiling() {
    let mut w = flat();
    let b = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Box { half: Vec3::splat(0.5) }, Vec3::new(0.0, 0.5, 2.0)));
    let id = spawn(&mut w, platformer(), Vec3::ZERO);
    run(&mut w, id, 120, inp(Vec3::Z, false, false));
    let bz = w.pose(b).unwrap().0.z;
    assert!(bz > 4.0, "box at {bz}");
    let mut w = flat();
    ground(&mut w, Vec3::new(-5.0, 2.5, -5.0), Vec3::new(5.0, 3.0, 5.0));
    let id = spawn(&mut w, platformer(), Vec3::ZERO);
    run(&mut w, id, 5, ControlInput::default());
    let mut top = 0.0f32;
    for _ in 0..90 {
        w.drive(id, &inp(Vec3::ZERO, true, false));
        w.step(STEP);
        top = top.max(pos(&w, id).y);
    }
    assert!(top < 2.5 - 1.7 + 0.05, "head went through ceiling: {top}");
    assert!(st(&w, id).grounded);
}

#[test]
fn never_falls_through() {
    let mut w = flat();
    let id = spawn(&mut w, platformer(), Vec3::new(0.0, 80.0, 0.0));
    run(&mut w, id, 400, inp(Vec3::new(0.3, 0.0, 0.2), false, false));
    let p = pos(&w, id);
    assert!(p.y > -0.05 && st(&w, id).grounded, "{p}");
}

#[test]
fn touches_pickup_sensor() {
    let mut w = flat();
    let coin = w.add(&BodyDesc::new(BodyKind::Sensor, Shape::Sphere { radius: 0.4 }, Vec3::new(0.0, 1.0, 3.0)));
    w.set_group(coin, Group::Pickup);
    let id = spawn(&mut w, platformer(), Vec3::ZERO);
    let ev = run(&mut w, id, 60, inp(Vec3::Z, false, false));
    let started = ev.iter().filter(|e| matches!(e, ContactEvent::Started { a, b, .. } if *a == id && *b == coin)).count();
    let stopped = ev.iter().filter(|e| matches!(e, ContactEvent::Stopped { a, b } if *a == id && *b == coin)).count();
    assert_eq!(started, 1, "{ev:?}");
    assert_eq!(stopped, 1);
}
