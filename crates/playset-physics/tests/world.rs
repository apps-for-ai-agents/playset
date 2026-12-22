mod common;
use common::*;
use glam::{Quat, Vec3};
use playset_physics::*;

#[test]
fn box_lands_with_impulse_event() {
    let mut w = flat();
    let b = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Box { half: Vec3::splat(0.5) }, Vec3::new(0.0, 4.0, 0.0)));
    let mut hit = None;
    for _ in 0..120 {
        for e in w.step(STEP) {
            if let ContactEvent::Started { a, b: bb, impulse, point } = e {
                if a == b || bb == b {
                    hit.get_or_insert((impulse, point));
                }
            }
        }
    }
    let (imp, pt) = hit.expect("no landing event");
    assert!(imp > 1.0, "impulse {imp}");
    assert!(pt.y.abs() < 0.1, "point {pt}");
    let p = w.pose(b).unwrap().0;
    assert!((p.y - 0.5).abs() < 0.02, "rest {p}");
}

#[test]
fn queries_see_new_bodies_immediately() {
    let mut w = PhysicsWorld::default();
    let g = w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: Vec3::new(5.0, 0.5, 5.0) }, Vec3::new(0.0, -0.5, 0.0)));
    let h = w.raycast(Vec3::new(0.0, 10.0, 0.0), -Vec3::Y, 100.0, None).expect("ray missed fresh body");
    assert_eq!(h.body, g);
    assert!((h.point.y).abs() < 1e-3 && (h.distance - 10.0).abs() < 1e-3);
    assert!(h.normal.y > 0.99);
    let s = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Sphere { radius: 0.5 }, Vec3::new(3.0, 0.5, 0.0)));
    assert_eq!(w.overlap_sphere(Vec3::new(3.0, 0.5, 0.0), 0.2), vec![s]);
    let mut all = w.overlap_sphere(Vec3::new(2.0, 0.0, 0.0), 1.5);
    all.sort();
    assert_eq!(all, vec![g, s]);
    let sh = w.sphere_cast(Vec3::new(-5.0, 0.5, 0.0), 0.25, Vec3::X, 20.0, None).unwrap();
    assert_eq!(sh.body, s);
    assert!((sh.distance - 7.25).abs() < 1e-2, "cast {}", sh.distance);
    w.step(STEP);
    assert_eq!(w.raycast(Vec3::new(3.0, 5.0, 0.0), -Vec3::Y, 10.0, None).unwrap().body, s);
    assert_eq!(w.raycast(Vec3::new(3.0, 5.0, 0.0), -Vec3::Y, 10.0, Some(s)).unwrap().body, g);
    w.set_pose(g, Vec3::new(100.0, -0.5, 0.0), Quat::IDENTITY);
    assert!(w.raycast(Vec3::new(0.0, 10.0, 0.0), -Vec3::Y, 100.0, None).is_none());
}

#[test]
fn sensor_events_for_dynamic_and_kinematic() {
    let mut w = flat();
    let zone = w.add(&BodyDesc::new(BodyKind::Sensor, Shape::Box { half: Vec3::splat(1.0) }, Vec3::new(0.0, 1.0, 0.0)));
    let ball = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Sphere { radius: 0.3 }, Vec3::new(0.0, 6.0, 0.0)));
    let enemy = w.add(&BodyDesc::new(BodyKind::Kinematic, Shape::Box { half: Vec3::splat(0.3) }, Vec3::new(5.0, 1.0, 0.0)));
    let mut evs = Vec::new();
    for i in 0..120 {
        w.set_pose(enemy, Vec3::new(5.0 - i as f32 * 0.1, 1.0, 0.0), Quat::IDENTITY);
        evs.extend(w.step(STEP));
    }
    let has = |x: BodyId| evs.iter().any(|e| matches!(e, ContactEvent::Started { a, b, .. } if (*a == zone && *b == x) || (*b == zone && *a == x)));
    assert!(has(ball), "{evs:?}");
    assert!(has(enemy), "{evs:?}");
    let ground_zone = evs.iter().any(|e| matches!(e, ContactEvent::Started { a, b, .. } if (*a == zone && b.0 == 1) || (a.0 == 1 && *b == zone)));
    assert!(!ground_zone);
}

#[test]
fn bullets_never_tunnel() {
    let mut w = PhysicsWorld::default();
    let wall = w.add(&BodyDesc::new(BodyKind::Static, Shape::Box { half: Vec3::new(2.0, 2.0, 0.025) }, Vec3::new(0.0, 0.0, 10.0)));
    let shooter = w.add(&BodyDesc::new(BodyKind::Kinematic, Shape::Capsule { half_height: 0.5, radius: 0.3 }, Vec3::ZERO));
    let mut ids = Vec::new();
    for i in 0..20 {
        let mut d = ProjectileDesc::new(Vec3::new(i as f32 * 0.05 - 0.5, 0.0, 0.0), Vec3::new(0.0, 0.0, 400.0 + i as f32 * 37.0));
        d.radius = if i % 2 == 0 { 0.0 } else { 0.05 };
        d.owner = Some(shooter);
        ids.push(w.add_projectile(d));
    }
    let mut hits = 0;
    for _ in 0..30 {
        for e in w.step(STEP) {
            if let ContactEvent::Started { a, b, point, .. } = e {
                if ids.contains(&a) && b == wall {
                    hits += 1;
                    assert!(point.z < 10.0 && point.z > 9.9, "{point}");
                }
                assert_ne!(b, shooter);
            }
        }
    }
    assert_eq!(hits, 20);
    for id in ids {
        assert!(w.pose(id).unwrap().0.z < 10.0);
        assert!(!w.projectile_alive(id));
    }
}

#[test]
fn bouncing_grenade_and_groups() {
    let mut w = flat();
    let pickup = w.add(&BodyDesc::new(BodyKind::Sensor, Shape::Sphere { radius: 1.0 }, Vec3::new(0.0, 1.0, 5.0)));
    w.set_group(pickup, Group::Pickup);
    let enemy = w.add(&BodyDesc::new(BodyKind::Kinematic, Shape::Capsule { half_height: 0.5, radius: 0.4 }, Vec3::new(0.0, 0.9, 12.0)));
    w.set_group(enemy, Group::Enemy);
    let mut d = ProjectileDesc::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 30.0));
    let bullet = w.add_projectile(d.clone());
    d.vel = Vec3::new(0.0, 3.0, 6.0);
    d.gravity_scale = 1.0;
    d.bounces = 3;
    d.radius = 0.1;
    let nade = w.add_projectile(d);
    let mut bullet_hits = Vec::new();
    let mut nade_hits = 0;
    for _ in 0..120 {
        for e in w.step(STEP) {
            if let ContactEvent::Started { a, b, .. } = e {
                if a == bullet {
                    bullet_hits.push(b);
                }
                if a == nade {
                    nade_hits += 1;
                }
            }
        }
    }
    assert_eq!(bullet_hits, vec![enemy]);
    assert!(nade_hits >= 2, "grenade bounces {nade_hits}");
}

#[test]
fn joints_hold() {
    let mut w = flat();
    let door = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Box { half: Vec3::new(0.6, 1.0, 0.05) }, Vec3::new(0.6, 1.2, 0.0)));
    let j = w.add_joint(&JointDesc::Hinge { a: door, b: None, anchor: Vec3::new(0.0, 1.2, 0.0), axis: Vec3::Y, limits: None, motor_speed: None });
    assert!(j.is_some());
    w.apply_impulse_at(door, Vec3::new(0.0, 0.0, 2.0), Vec3::new(1.1, 1.2, 0.0));
    for _ in 0..120 {
        w.step(STEP);
    }
    let (p, _) = w.pose(door).unwrap();
    assert!((Vec3::new(p.x, 0.0, p.z).length() - 0.6).abs() < 0.03 && (p.y - 1.2).abs() < 0.05, "door {p}");
    let ball = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Sphere { radius: 0.2 }, Vec3::new(2.0, 5.0, 0.0)));
    w.add_joint(&JointDesc::Rope { a: ball, b: None, anchor_a: Vec3::new(2.0, 5.0, 0.0), anchor_b: Vec3::new(0.0, 5.0, 0.0), length: 2.0 }).unwrap();
    for _ in 0..240 {
        w.step(STEP);
        let p = w.pose(ball).unwrap().0;
        assert!((p - Vec3::new(0.0, 5.0, 0.0)).length() < 2.08, "rope {p}");
    }
}

#[test]
fn trimesh_and_heightfield_ground() {
    let mut w = PhysicsWorld::default();
    let n = 20;
    let mut vs = Vec::new();
    let mut is = Vec::new();
    for z in 0..=n {
        for x in 0..=n {
            vs.push(Vec3::new(x as f32 - 10.0, 0.2 * ((x as f32) * 0.7).sin(), z as f32 - 10.0));
        }
    }
    for z in 0..n {
        for x in 0..n {
            let i = (z * (n + 1) + x) as u32;
            let r = (n + 1) as u32;
            is.push([i, i + r, i + 1]);
            is.push([i + 1, i + r, i + r + 1]);
        }
    }
    w.add(&BodyDesc::new(BodyKind::Static, Shape::TriMesh { vertices: vs, indices: is }, Vec3::ZERO));
    let hf = heightfield_from_fn(32, 32, Vec3::new(30.0, 1.0, 30.0), |x, z| 0.3 * (x * 0.3).sin() * (z * 0.3).cos());
    w.add(&BodyDesc::new(BodyKind::Static, hf, Vec3::new(40.0, 0.0, 0.0)));
    let a = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Sphere { radius: 0.3 }, Vec3::new(0.3, 3.0, 0.2)));
    let b = w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Box { half: Vec3::splat(0.3) }, Vec3::new(40.0, 3.0, 0.0)));
    for _ in 0..240 {
        w.step(STEP);
    }
    assert!(w.pose(a).unwrap().0.y > -0.3, "ball fell through trimesh");
    assert!(w.pose(b).unwrap().0.y > -0.1, "box fell through heightfield");
    let gh = w.ground_height(40.0 + 3.0, 2.0, 10.0).unwrap();
    assert!((gh - 0.3 * (0.9f32).sin() * (0.6f32).cos()).abs() < 0.05, "hf height {gh}");
}

fn scene(seed: u32) -> Vec<(Vec3, Quat)> {
    let mut w = flat();
    let p = spawn(&mut w, platformer(), Vec3::ZERO);
    let k = spawn(&mut w, kart(), Vec3::new(10.0, 0.0, 0.0));
    let m = spawn(&mut w, ControllerDesc::default_for("marble").unwrap(), Vec3::new(-10.0, 0.0, 0.0));
    let mut boxes = Vec::new();
    for i in 0..30 {
        let x = (i % 6) as f32 * 1.1 - 3.0;
        let y = 1.0 + (i / 6) as f32 * 1.1;
        boxes.push(w.add(&BodyDesc::new(BodyKind::Dynamic, Shape::Box { half: Vec3::splat(0.5) }, Vec3::new(x, y, 6.0))));
    }
    for i in 0..600u32 {
        let t = (i + seed) as f32 * 0.05;
        w.drive(p, &inp(Vec3::new(t.sin() * 0.5, 0.0, 1.0), i % 70 < 20, i % 200 == 5));
        w.drive(k, &inp(Vec3::new(t.cos(), 0.0, 1.0), i % 150 > 100, false));
        w.drive(m, &inp(Vec3::new(t.sin(), 0.0, t.cos()), i % 120 == 3, false));
        w.step(STEP);
    }
    let mut out = vec![w.pose(p).unwrap(), w.pose(k).unwrap(), w.pose(m).unwrap()];
    out.extend(boxes.iter().map(|b| w.pose(*b).unwrap()));
    out
}

#[test]
fn deterministic() {
    let a = scene(0);
    let b = scene(0);
    let bits = |v: &Vec<(Vec3, Quat)>| v.iter().flat_map(|(p, q)| [p.x, p.y, p.z, q.x, q.y, q.z, q.w]).map(f32::to_bits).collect::<Vec<u32>>();
    assert_eq!(bits(&a), bits(&b));
    let c = scene(7);
    assert_ne!(bits(&a), bits(&c));
}
