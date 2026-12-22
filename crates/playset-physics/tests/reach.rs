use playset_physics::*;
use std::time::Instant;

#[test]
fn platformer_reach_is_consistent() {
    let d = ControllerDesc::default_for("platformer").unwrap();
    let t0 = Instant::now();
    let r = capabilities(&d);
    let ms = t0.elapsed().as_secs_f32() * 1000.0;
    println!("{} ({ms:.0} ms)", r.summary());
    assert!((r.jump_height - 2.2).abs() / 2.2 < 0.02, "{}", r.jump_height);
    assert!((r.run_speed - 7.0).abs() < 0.01);
    assert!(r.ledge_height > 1.9 && r.ledge_height < 2.4, "ledge {}", r.ledge_height);
    assert!((r.step_height - 0.35).abs() < 0.04, "step {}", r.step_height);
    assert!(r.max_slope_deg > 42.0 && r.max_slope_deg < 50.0, "slope {}", r.max_slope_deg);
    assert!(r.jump_gap > r.jump_distance, "gap {} dist {}", r.jump_gap, r.jump_distance);
    assert!(r.ledge_reach(1.0).unwrap() > 3.0);
    assert!(r.ledge_reach(3.0).is_none());
    assert!(r.can_jump(3.0, 1.0));
    assert!(!r.can_jump(12.0, 0.5));
    let r2 = capabilities(&d);
    assert_eq!(r, r2);
}

#[test]
fn kart_reach() {
    let r = capabilities(&ControllerDesc::default_for("kart").unwrap());
    println!("{}", r.summary());
    assert!((r.top_speed - 22.0).abs() < 0.1);
    assert!(r.min_turn_radius > 5.0 && r.min_turn_radius < 20.0, "{}", r.min_turn_radius);
    assert!(r.drift_turn_radius < r.min_turn_radius, "drift {} vs {}", r.drift_turn_radius, r.min_turn_radius);
    assert!(r.brake_distance > 3.0 && r.brake_distance < 15.0);
    assert!(r.offroad_speed < r.top_speed * 0.6);
    assert!(r.boost_speed > r.top_speed * 1.25);
}

#[test]
fn other_reach() {
    for n in ["marble", "twinstick", "topdown", "flyer"] {
        let r = capabilities(&ControllerDesc::default_for(n).unwrap());
        println!("{n}: {}", r.summary());
        assert!(r.top_speed > 1.0);
    }
}
