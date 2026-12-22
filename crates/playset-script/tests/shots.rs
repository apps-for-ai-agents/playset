use playset_scene::Input;
use playset_script::{Game, LoadOptions};

fn enemies_left(size: f32, x: f32) -> usize {
    let src = format!(
        r#"
g.world({{ ground: "grass" }})
const player = g.spawn("robot", {{ at: [0, 0, 0], control: "twinstick", tag: "player", health: 5 }})
g.spawn("slime", {{ at: [{x}, 0, 6], size: {size}, tag: "enemy", health: 1 }})
let cooldown = 0
g.onUpdate(dt => {{
  cooldown -= dt
  if (g.input.fire && cooldown <= 0) {{ player.shoot(); cooldown = 0.18 }}
}})
"#
    );
    let mut game = Game::load_with(&src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads");
    let fire = Input { fire: true, ..Input::default() };
    let idle = Input::default();
    for f in 0..120 {
        game.step(if f < 60 { &fire } else { &idle }).expect("game steps");
    }
    game.observe().entities.iter().filter(|e| e.tags.iter().any(|t| t == "enemy")).count()
}

#[test]
fn shots_hit_enemies_of_any_size_in_the_line_of_fire() {
    for size in [0.6, 1.0, 1.5] {
        assert_eq!(enemies_left(size, 0.0), 0, "a size {size} slime straight ahead survived the shot");
    }
}

#[test]
fn shots_pass_enemies_beside_the_line_of_fire() {
    for size in [0.6, 1.0, 1.5] {
        assert_eq!(enemies_left(size, 2.2), 1, "a size {size} slime 2.2 m to the side was hit");
    }
}
