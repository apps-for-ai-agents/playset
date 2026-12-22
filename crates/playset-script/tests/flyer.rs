use playset_scene::Input;
use playset_script::{Game, LoadOptions};

fn wrap(a: f32) -> f32 {
    let mut a = a;
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

fn fly(boost: bool) -> (bool, f64, f32) {
    let src = include_str!("../../playset/starters/flyer.js");
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("starter loads");
    let obs = game.observe();
    let mut gates: Vec<([f32; 3], bool)> = obs.entities.iter().filter(|e| e.tags.iter().any(|t| t == "ring" || t == "goal")).map(|e| (e.center, e.tags.iter().any(|t| t == "goal"))).collect();
    gates.sort_by(|a, b| a.0[2].total_cmp(&b.0[2]));
    for _ in 0..60 * 60 {
        let obs = game.observe();
        if obs.status.won || obs.status.lost {
            break;
        }
        let Some(p) = obs.player.and_then(|id| obs.entities.iter().find(|e| e.id == id)) else { break };
        let next = gates.iter().find(|g| g.0[2] > p.center[2] + 1.0).map(|g| g.0).unwrap_or(gates[gates.len() - 1].0);
        let d = [next[0] - p.center[0], next[1] - p.center[1], next[2] - p.center[2]];
        let yaw_err = wrap(d[0].atan2(d[2]) - p.vel[0].atan2(p.vel[2]));
        let mut input = Input::default();
        input.move_dir = [(-yaw_err * 3.0).clamp(-1.0, 1.0), (d[1] * 0.35).clamp(-1.0, 1.0)];
        input.jump = boost;
        game.step(&input).expect("game steps");
    }
    let st = game.status();
    (st.won, st.score, st.time)
}

#[test]
fn flyer_starter_is_won_by_steering_through_the_rings() {
    for boost in [false, true] {
        let (won, score, time) = fly(boost);
        println!("boost {boost}: won {won}, {score} rings, {time:.1} s");
        assert!(won, "boost {boost}: not won, {score} rings by {time:.1} s");
        assert_eq!(score, 9.0, "boost {boost}: won with {score} of 9 rings");
    }
}
