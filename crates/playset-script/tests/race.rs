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
