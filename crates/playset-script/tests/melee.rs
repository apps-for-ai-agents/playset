use playset_scene::Input;
use playset_script::{Game, LoadOptions};

const ARENA: &str = r#"
g.world({ ground: "grass" })
const knight = g.spawn("knight", { at: [0, 0, 0], control: "topdown", tag: "player", weapon: "sword" })
g.spawn("skeleton", { at: [0, 0, 1.5], tag: ["enemy", "front"], health: 2, ai: { type: "chase", range: 0.5 } })
g.spawn("skeleton", { at: [0, 0, -1.6], tag: ["enemy", "back"], health: 2 })
g.spawn("skeleton", { at: [0.3, 0, 4.5], tag: ["enemy", "far"], health: 2 })
"#;

fn load(src: &str) -> Game {
    Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads")
}

fn run(game: &mut Game, frames: usize, input: &Input) {
    for _ in 0..frames {
        game.step(input).expect("game steps");
    }
}

fn enemy(game: &Game, tag: &str) -> Option<(f32, [f32; 3])> {
    game.observe().entities.iter().find(|e| e.tags.iter().any(|t| t == tag)).map(|e| (e.health.unwrap_or(0.0), e.pos))
}

#[test]
fn space_swings_the_sword_at_what_is_in_front() {
    let mut game = load(ARENA);
    let idle = Input::default();
    let space = Input { jump: true, ..Input::default() };
    run(&mut game, 10, &idle);
    run(&mut game, 1, &space);
    run(&mut game, 40, &idle);
    let (front_hp, front_pos) = enemy(&game, "front").expect("front skeleton alive after one hit");
    assert_eq!(front_hp, 1.0, "the skeleton in front takes one hit");
    assert!(front_pos[2] > 2.3, "the hit knocks it back, it is at z {:.2}", front_pos[2]);
    assert_eq!(enemy(&game, "back").map(|e| e.0), Some(2.0), "the skeleton behind is not hit");
    assert_eq!(enemy(&game, "far").map(|e| e.0), Some(2.0), "the skeleton 4.5 m away is not hit");
    let forward = Input { move_dir: [0.0, 1.0], ..Input::default() };
    run(&mut game, 12, &forward);
    run(&mut game, 1, &Input { move_dir: [0.0, 1.0], jump: true, ..Input::default() });
    run(&mut game, 40, &idle);
    assert!(enemy(&game, "front").is_none(), "a second swing kills the 2 hp skeleton");
}

#[test]
fn chasing_enemies_still_hurt_the_player_on_touch() {
    let mut game = load(
        r#"
g.world({ ground: "grass" })
g.spawn("knight", { at: [0, 0, 0], control: "topdown", tag: "player", weapon: "sword" })
g.spawn("skeleton", { at: [0, 0, 4], tag: "enemy", health: 2, ai: { type: "chase", speed: 3 } })
"#,
    );
    run(&mut game, 1, &Input::default());
    let before = game.status().health.unwrap_or(0.0);
    run(&mut game, 150, &Input::default());
    let after = game.status().health.unwrap_or(0.0);
    assert!(after < before, "health {before} -> {after}");
}
