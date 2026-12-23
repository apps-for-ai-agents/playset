use playset_scene::{Anchor, HudItem, Input};
use playset_script::{Game, LoadOptions};

fn texts(src: &str, frames: usize) -> Vec<(String, Anchor, [f32; 2], f32)> {
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads");
    for _ in 0..frames {
        game.step(&Input::default()).expect("game steps");
    }
    game.frame().hud.iter().filter_map(|h| match h { HudItem::Text { text, anchor, offset, size, .. } => Some((text.clone(), *anchor, *offset, *size)), _ => None }).collect()
}

fn find<'a>(t: &'a [(String, Anchor, [f32; 2], f32)], s: &str) -> &'a (String, Anchor, [f32; 2], f32) {
    t.iter().find(|x| x.0 == s).unwrap_or_else(|| panic!("no \"{s}\" in {t:?}"))
}

#[test]
fn game_text_placed_over_the_built_in_score_moves_below_it() {
    let src = r#"g.world({ ground: "grass" })
g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player" })
g.spawn("coin", { at: [4, 0, 4], tag: "pickup" })
g.hud({ scoreLabel: "Bopped" })
g.onUpdate(() => {
  g.ui.text("Carrots 7 / 15", { at: "top-left", y: 50, size: 30 })
  g.ui.text("Wave 2", { at: "top-left", y: 90, size: 24 })
})
"#;
    let t = texts(src, 10);
    let score = find(&t, "0");
    let carrots = find(&t, "Carrots 7 / 15");
    let wave = find(&t, "Wave 2");
    assert!(carrots.2[1] >= score.2[1] + score.3, "carrots at {:?} overlap the score at {:?} size {}", carrots.2, score.2, score.3);
    let k = carrots.2[0] / 28.0;
    assert!((wave.2[1] - carrots.2[1] - 40.0 * k).abs() < 0.01, "the game's own spacing changed: {:?} then {:?}", carrots.2, wave.2);
}

#[test]
fn game_text_stays_where_it_was_put_when_nothing_built_in_is_there() {
    let src = r#"g.world({ ground: "grass" })
g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player" })
g.onUpdate(() => g.ui.text("Carrots 7 / 15", { at: "top-left", y: 50, size: 30 }))
"#;
    let t = texts(src, 10);
    let at = find(&t, "Carrots 7 / 15").2;
    let k = at[0] / 28.0;
    assert!((at[1] - 74.0 * k).abs() < 0.01, "moved to {at:?}");
}

#[test]
fn the_built_in_health_bar_has_a_label() {
    let src = r#"g.world({ ground: "grass" })
g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player", health: 3 })
g.spawn("spikes", { at: [6, 0, 6], tag: "hazard" })
"#;
    let t = texts(src, 10);
    find(&t, "HEALTH");
}
