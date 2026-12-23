use playset_scene::Input;
use playset_script::{Game, LoadOptions};

fn paces_after(option: &str, seconds: usize) -> Vec<f32> {
    let src = format!("g.world({{ terrain: \"island\" }})\ng.track({{ size: 45 }})\ng.race({{ laps: 2, rivals: 3{option} }})");
    let mut game = Game::load_with(&src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("race loads");
    for _ in 0..seconds * 60 {
        game.step(&Input::default()).expect("race steps");
    }
    game.with_core(|c| {
        let race = c.race.as_ref().expect("a race");
        race.racers.iter().filter(|r| !r.player).map(|r| c.rival_pace(r.id)).collect()
    })
}

#[test]
fn rivals_ease_off_in_proportion_to_their_lead_up_to_the_cap() {
    let grid = paces_after(", boosts: 4", 1);
    assert!(grid.iter().all(|p| *p <= 1.0 && *p > 0.88) && grid.iter().any(|p| *p < 1.0), "{grid:?}");
    let gone = paces_after(", boosts: 4", 15);
    assert!(gone.iter().all(|p| (p - 0.88).abs() < 1e-4), "{gone:?}");
}

#[test]
fn rubber_band_can_be_turned_off() {
    let off = paces_after(", boosts: 4, rubberBand: false, skill: [0.8, 0.9]", 10);
    assert_eq!(off, vec![1.0; 3]);
}

#[test]
fn leading_rivals_keep_their_pace_on_a_track_without_boost_pads() {
    assert_eq!(paces_after("", 15), vec![1.0; 3]);
}

#[test]
fn rubber_band_true_eases_rivals_without_boost_pads() {
    let gone = paces_after(", rubberBand: true", 15);
    assert!(gone.iter().all(|p| (p - 0.88).abs() < 1e-4), "{gone:?}");
}

fn hold_gas(src: &str, seconds: usize) -> (f32, String, f32) {
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("race loads");
    let mut scraped = 0;
    let mut steps = 0;
    for _ in 0..seconds * 60 {
        game.step(&Input { move_dir: [0.0, 1.0], ..Input::default() }).expect("race steps");
        steps += 1;
        if game.with_core(|c| c.player_id_any().and_then(|p| c.physics.controller_state(c.store.get(p)?.body_id?)).is_some_and(|s| s.wall_normal.length_squared() > 0.0)) {
            scraped += 1;
        }
        if game.status().state != playset_core::GameState::Playing {
            break;
        }
    }
    let s = game.status();
    (steps as f32 / 60.0, format!("{:?} {}", s.state, s.message), scraped as f32 / steps as f32)
}

#[test]
fn holding_only_the_gas_along_the_barrier_does_not_place() {
    let src = include_str!("../../../gallery/island-kart/game.js");
    let (t, end, wall) = hold_gas(src, 160);
    println!("held W for {t:.1} s, touching the barrier {:.0} % of the time: {end}", wall * 100.0);
    assert!(wall > 0.2, "the kart never rode the barrier ({:.0} %)", wall * 100.0);
    assert!(end.starts_with("Playing") || end.contains("6th of 6"), "riding the barrier still places: {end} after {t:.1} s");
}

#[test]
fn race_end_card_shows_one_time() {
    let src = "g.world({ terrain: \"island\" })\ng.track({ size: 30 })\ng.race({ laps: 1, rivals: 1, skill: [0.2, 0.2] })";
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("race loads");
    for _ in 0..10 {
        game.step(&Input::default()).expect("steps");
    }
    game.with_core_mut(|c| {
        let race = c.race.as_mut().expect("a race");
        let p = race.racers.iter_mut().find(|r| r.player).expect("a player racer");
        p.laps = 1;
        c.win("1st of 2  ·  0:41.2  ·  best lap 0:41.2");
    });
    for _ in 0..120 {
        game.step(&Input::default()).expect("steps");
    }
    let texts: Vec<String> = game.frame().hud.iter().filter_map(|h| match h { playset_scene::HudItem::Text { text, .. } => Some(text.clone()), _ => None }).collect();
    assert!(texts.iter().any(|t| t.contains("0:41.2")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.starts_with("Time ")), "a second time on the end card: {texts:?}");
}
