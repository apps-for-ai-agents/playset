use playset_playtest::check::playfield_finding;
use playset_playtest::media::Image;
use playset_script::{Game, LoadOptions};

fn ring() -> Vec<(f32, f32)> {
    (0..16).map(|i| (0.2 + i as f32 * 0.04, 0.5)).collect()
}

#[test]
fn a_nearly_black_playfield_is_reported_with_its_brightness() {
    let f = playfield_finding(&Image::filled(64, 64, [12, 12, 12, 255]), &ring(), 1.0).expect("warns");
    assert_eq!(f.code, "playfield_dark");
    assert!(f.message.contains("0.05"), "{}", f.message);
    assert!(playfield_finding(&Image::filled(64, 64, [60, 60, 60, 255]), &ring(), 1.0).is_none());
}

#[test]
fn a_shrunk_dungeon_floor_stays_above_the_flat_ground() {
    let src = r##"
g.world({ sky: "cave", ground: "#1c1916" })
g.spawn("dungeon_floor", { at: [0, -0.15, 0], size: 2 })
g.spawn("knight", { at: [0, 0, 0], control: "topdown", tag: "player" })
"##;
    let game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads");
    let floor = game.observe().entities.into_iter().find(|e| e.prefab == "dungeon_floor").expect("floor");
    assert!(floor.pos[1] + 0.15 * 0.5 >= 0.039, "floor top at {}", floor.pos[1] + 0.075);
}
