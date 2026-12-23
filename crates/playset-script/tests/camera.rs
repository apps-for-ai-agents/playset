use playset_scene::Input;
use playset_script::{Game, LoadOptions};

const VILLAGE: &str = r#"
g.world({ ground: "grass" })
g.spawn("market_stall", { at: [0, 0, -4] })
g.spawn("barn", { at: [7, 0, -3], rot: 320 })
g.spawn("house", { at: [-7, 0, -2], rot: 100 })
for (const x of [-2, 2]) g.spawn("lamp", { at: [x, 0, -1.5] })
g.spawn("pine", { at: [3, 0, -6] })
const hero = g.spawn("hero", { at: [0, 0, 1], control: "topdown", tag: "player" })
g.camera.follow(hero)
"#;

fn walk(keys: &[([f32; 2], usize)]) -> (u32, f32, f32) {
    let mut game = Game::load_with(VILLAGE, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("village loads");
    let mut inside = 0;
    let mut closest = f32::MAX;
    let mut yaw0 = None;
    let mut turn = 0.0f32;
    for (m, n) in keys {
        for _ in 0..*n {
            game.step(&Input { move_dir: *m, ..Input::default() }).expect("game steps");
            let (d, hits) = game.with_core(|c| c.camera_clearance()).expect("a player and a camera");
            if !hits.is_empty() {
                inside += 1;
            }
            closest = closest.min(d);
            let c = game.frame().camera;
            let yaw = (c.target[0] - c.eye[0]).atan2(c.target[2] - c.eye[2]);
            let y0 = *yaw0.get_or_insert(yaw);
            turn = turn.max((yaw - y0).abs().to_degrees());
        }
    }
    (inside, closest, turn)
}

#[test]
fn follow_camera_stays_out_of_walls_and_off_the_head() {
    let walks: Vec<Vec<([f32; 2], usize)>> = vec![
        vec![([0.0, -1.0], 240), ([-1.0, -1.0], 120)],
        vec![([1.0, 0.0], 150), ([0.0, -1.0], 180), ([-1.0, 0.0], 240)],
        vec![([-1.0, 0.0], 150), ([0.0, -1.0], 200), ([1.0, -1.0], 200)],
        vec![([0.0, 1.0], 60), ([0.0, -1.0], 300), ([1.0, 0.0], 300)],
    ];
    for (i, w) in walks.iter().enumerate() {
        let (inside, closest, turn) = walk(w);
        println!("walk {i}: eye inside geometry {inside} frames, closest to the head {closest:.2} m, yaw turned {turn:.1} degrees");
        assert_eq!(inside, 0, "walk {i}: the eye was inside geometry for {inside} frames");
        assert!(closest >= 1.6, "walk {i}: the eye came {closest:.2} m from the head");
        assert!(turn < 5.0, "walk {i}: a topdown follow camera turned by {turn:.1} degrees");
    }
}

#[test]
fn twinstick_camera_rises_over_the_arena_wall() {
    let src = include_str!("../../playset/starters/twinstick.js");
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("twinstick starter loads");
    let mut inside = 0;
    let mut closest = f32::MAX;
    let walk: [([f32; 2], usize); 5] = [([0.0, -1.0], 400), ([0.0, 1.0], 30), ([0.0, -1.0], 90), ([-1.0, -1.0], 150), ([1.0, -1.0], 150)];
    for (m, n) in walk {
        for _ in 0..n {
            game.step(&Input { move_dir: m, ..Input::default() }).expect("game steps");
            let (d, hits) = game.with_core(|c| c.camera_clearance()).expect("a player and a camera");
            if !hits.is_empty() {
                inside += 1;
            }
            closest = closest.min(d);
        }
    }
    println!("twinstick at the south wall: eye inside geometry {inside} frames, closest to the head {closest:.2} m");
    assert_eq!(inside, 0);
    assert!(closest > 8.0, "the topdown camera crept in to {closest:.2} m instead of rising over the wall");
}

fn settled(src: &str) -> Game {
    let mut game = Game::load_with(src, &LoadOptions { skip_title: true, ..LoadOptions::default() }).expect("game loads");
    for _ in 0..90 {
        game.step(&Input::default()).expect("game steps");
    }
    game
}

fn fades(game: &Game, prefab: &str) -> Vec<f32> {
    game.with_core(|c| c.store.iter().filter(|e| e.prefab == prefab).map(|e| e.cam_fade).collect())
}

#[test]
fn island_decor_fades_and_the_ground_under_the_player_stays() {
    let game = settled(
        r#"
g.world({ ground: false })
g.spawn("floating_island", { at: [0, 0, 0], params: { radius: 4.5, depth: 6.3, seed: 3 } })
const fox = g.spawn("fox", { at: [0, 0, 0], control: "platformer", tag: "player" })
g.camera.follow(fox, { turn: false, yaw: 338 })
"#,
    );
    let (ground, decor) = game.with_core(|c| {
        let island = c.store.iter().find(|e| e.prefab == "floating_island").expect("an island");
        let frame = c.build_frame(Default::default());
        let inst = |name: &str| {
            let part = island.visual.iter().find(|v| v.skel.as_ref().is_some_and(|s| s.prefab.parts[v.idx].name == name)).expect("part");
            let i = frame.instances.iter().find(|i| i.mesh == part.mesh).expect("instance");
            (i.tint[3], i.flags & playset_scene::flags::FADE != 0)
        };
        (inst("main"), inst("decor"))
    });
    assert_eq!(ground, (1.0, false));
    assert!(decor.0 < 0.5 && decor.1, "decor alpha {} dithered {}", decor.0, decor.1);
}

#[test]
fn only_scenery_on_the_sight_line_fades() {
    let game = settled(
        r#"
g.world({ ground: "grass", decor: false })
g.spawn("pine", { at: [0, 0, -3], body: "none" })
for (const x of [-9, -6, 6, 9]) for (const z of [-12, -6, 0, 6]) g.spawn("pine", { at: [x, 0, z] })
g.spawn("gem", { at: [0, 1.6, -2], tag: "pickup" })
g.spawn("slime", { at: [0, 0, -1.6], tag: "enemy" })
const hero = g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player" })
g.camera.follow(hero, { turn: false, yaw: 0, distance: 14, height: 4 })
"#,
    );
    let pines = fades(&game, "pine");
    assert_eq!(pines.iter().filter(|f| **f > 0.9).count(), 1, "{pines:?}");
    assert_eq!(pines.iter().filter(|f| **f == 0.0).count(), pines.len() - 1, "{pines:?}");
    assert_eq!(fades(&game, "gem"), [0.0]);
    assert_eq!(fades(&game, "slime"), [0.0]);
}

#[test]
fn topdown_camera_keeps_its_arm_and_fades_the_house_in_the_way() {
    let mut game = settled(
        r#"
g.world({ ground: "grass", decor: false })
g.spawn("house_tall", { at: [0, 0, -5] })
const hero = g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player" })
"#,
    );
    let mut closest = f32::MAX;
    for _ in 0..180 {
        game.step(&Input { move_dir: [0.0, -1.0], ..Input::default() }).expect("game steps");
        let (d, hits) = game.with_core(|c| c.camera_clearance()).expect("a player and a camera");
        assert!(hits.is_empty(), "{hits:?}");
        closest = closest.min(d);
    }
    assert!(closest > 12.0, "the topdown camera came in to {closest:.2} m");
    assert!(fades(&game, "house_tall")[0] > 0.9);
}
