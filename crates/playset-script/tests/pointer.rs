use playset_core::hud::POINTER_HINT;
use playset_scene::Input;
use playset_script::{Game, LoadOptions};

const POP: &str = r#"
g.world({ ground: "grass" })
g.camera.fixed([0, 3.5, 11], [0, 3.4, 0])
g.spawn("sphere", { at: [0, 3.4, 0], scale: 3, tag: "target" })
g.onClick(e => { if (e && e.has("target")) { e.destroy(); g.score += 1 } })
"#;

fn load(src: &str) -> Game {
    Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads")
}

#[test]
fn click_games_show_a_pointer_hint() {
    let game = load(POP);
    let (ctrl, hints) = game.with_core(|c| c.player_controls());
    assert_eq!(ctrl, None);
    assert_eq!(hints, vec![POINTER_HINT]);
    let walker = load("g.spawn(\"hero\", { control: \"platformer\", tag: \"player\" })\ng.onClick(() => {})\n");
    assert!(!walker.with_core(|c| c.player_controls()).1.contains(&POINTER_HINT));
    let idle = load("g.world({ ground: \"grass\" })\n");
    assert!(idle.with_core(|c| c.player_controls()).1.is_empty());
}

#[test]
fn a_click_held_for_one_frame_hits_what_is_under_the_pointer() {
    let mut game = load(POP);
    let up = Input { pointer: Some([0.5, 0.5]), ..Input::default() };
    game.step(&up).expect("game steps");
    game.step(&Input { pointer_down: true, ..up.clone() }).expect("game steps");
    game.step(&up).expect("game steps");
    assert_eq!(game.with_core(|c| c.status.score), 1.0);
}
