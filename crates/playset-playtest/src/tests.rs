use crate::check::{did_you_mean, static_check, Names};
use crate::mock::{oval, Level, MockLoader};
use crate::report::Report;
use crate::sim::{SimError, Track, Tunable};
use crate::{playtest, Config};
use glam::Vec3;
use playset_physics::ControllerDesc;

fn cfg() -> Config {
    Config { runs_per_skill: 4, max_time: 60.0, explorer_runs: 2, threads: 8, ..Config::default() }
}

fn show(r: &Report) -> String {
    let t = r.to_text();
    println!("{t}");
    t
}

fn has(r: &Report, code: &str) -> bool {
    r.findings.iter().any(|f| f.code == code)
}

fn steps_level() -> Level {
    let mut l = Level::platformer("steps");
    l.statics = vec![
        (Vec3::new(0.0, -0.5, 0.0), Vec3::new(4.0, 0.5, 4.0)),
        (Vec3::new(0.0, 0.75, -7.0), Vec3::new(2.0, 0.25, 2.0)),
        (Vec3::new(0.0, 2.25, -13.0), Vec3::new(2.0, 0.25, 2.0)),
        (Vec3::new(0.0, 3.75, -19.0), Vec3::new(2.5, 0.25, 2.5)),
    ];
    l.start = Vec3::new(0.0, 0.9, 2.0);
    l.pickups = vec![Vec3::new(1.0, 1.6, -7.0), Vec3::new(-1.0, 3.1, -13.0)];
    l.goal = Some(Vec3::new(0.0, 5.0, -20.0));
    l
}

#[test]
fn beatable_platformer() {
    let r = playtest(&MockLoader(steps_level()), &cfg());
    let t = show(&r);
    assert!(r.beatable, "{t}");
    let exp = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(exp.wins, exp.runs, "{t}");
    assert!(!has(&r, "unreachable"), "{t}");
}

#[test]
fn unreachable_coin_with_numbers() {
    let mut l = steps_level();
    l.pickups.push(Vec3::new(0.0, 8.5, -13.0));
    let r = playtest(&MockLoader(l), &cfg());
    let t = show(&r);
    let f = r.findings.iter().find(|f| f.code == "unreachable").expect(&t);
    assert!(f.message.contains("(0.0, 8.5, -13.0)"), "{t}");
    assert!(f.message.contains("above the floor"), "{t}");
    assert!(f.why.iter().any(|w| w.contains("re-run with jump_height")), "{t}");
    let need = f.needs.unwrap();
    assert!(need > 3.0 && need < 5.5, "{need} {t}");
}

#[test]
fn unbeatable_gap() {
    let mut l = steps_level();
    l.statics[3] = (Vec3::new(0.0, 3.75, -27.0), Vec3::new(2.5, 0.25, 2.5));
    l.goal = Some(Vec3::new(0.0, 5.0, -28.0));
    let r = playtest(&MockLoader(l), &cfg());
    let t = show(&r);
    assert!(!r.beatable, "{t}");
    let f = r.findings.iter().find(|f| f.code == "unbeatable").expect(&t);
    assert!(f.why.iter().any(|w| w.contains("gap")), "{t}");
}

fn kart(track: Vec<Vec3>, width: f32) -> Level {
    let mut l = Level::platformer("kart");
    l.statics = vec![(Vec3::new(0.0, -0.5, 0.0), Vec3::new(200.0, 0.5, 200.0))];
    l.ctrl = ControllerDesc::Kart { top_speed: 20.0, accel: 10.0, turn: 2.0, drift: true };
    l.start = track[0] + Vec3::Y * 0.9;
    l.track = Some(Track { centre: track, width, closed: true, checkpoints: Vec::new() });
    l.kill_y = None;
    l
}

#[test]
fn kart_oval_is_beatable() {
    let r = playtest(&MockLoader(kart(oval(40.0, 25.0, 64), 10.0)), &cfg());
    let t = show(&r);
    assert!(r.beatable, "{t}");
    assert!(!has(&r, "impossible_corner"), "{t}");
}

#[test]
fn kart_impossible_corner() {
    let mut pts: Vec<Vec3> = Vec::new();
    for i in 0..=20 {
        pts.push(Vec3::new(-40.0 + i as f32 * 4.0, 0.0, 0.0));
    }
    for i in 1..8 {
        let a = std::f32::consts::FRAC_PI_2 - i as f32 / 8.0 * std::f32::consts::PI;
        pts.push(Vec3::new(40.0 + a.cos() * 3.0, 0.0, -3.0 + a.sin() * 3.0));
    }
    for i in 0..=20 {
        pts.push(Vec3::new(40.0 - i as f32 * 4.0, 0.0, -6.0));
    }
    for i in 1..8 {
        let a = -std::f32::consts::FRAC_PI_2 - i as f32 / 8.0 * std::f32::consts::PI;
        pts.push(Vec3::new(-40.0 + a.cos() * 3.0, 0.0, -3.0 + a.sin() * 3.0));
    }
    let r = playtest(&MockLoader(kart(pts, 4.0)), &cfg());
    let t = show(&r);
    let f = r.findings.iter().find(|f| f.code == "impossible_corner").expect(&t);
    assert!(f.message.contains("turns no tighter than 10.0 m"), "{t}");
}

fn arena(enemy_speed: f32) -> Level {
    let mut l = Level::platformer("arena");
    l.statics = vec![
        (Vec3::new(0.0, -0.5, 0.0), Vec3::new(15.0, 0.5, 15.0)),
        (Vec3::new(15.5, 1.0, 0.0), Vec3::new(0.5, 1.0, 15.0)),
        (Vec3::new(-15.5, 1.0, 0.0), Vec3::new(0.5, 1.0, 15.0)),
        (Vec3::new(0.0, 1.0, 15.5), Vec3::new(15.0, 1.0, 0.5)),
        (Vec3::new(0.0, 1.0, -15.5), Vec3::new(15.0, 1.0, 0.5)),
    ];
    l.ctrl = ControllerDesc::TwinStick { speed: 6.0, dash: 0.0 };
    l.enemies = vec![(Vec3::new(10.0, 0.5, 10.0), enemy_speed), (Vec3::new(-10.0, 0.5, 10.0), enemy_speed), (Vec3::new(10.0, 0.5, -10.0), enemy_speed)];
    l.win_on_all_enemies = true;
    l.kill_y = None;
    l
}

#[test]
fn enemies_never_reach() {
    let mut l = arena(0.0);
    l.enemies = vec![(Vec3::new(30.0, 0.5, 30.0), 0.0), (Vec3::new(-30.0, 0.5, 30.0), 0.0)];
    l.win_on_all_enemies = false;
    let mut c = cfg();
    c.max_time = 20.0;
    let r = playtest(&MockLoader(l), &c);
    let t = show(&r);
    assert!(has(&r, "enemies_never_reach"), "{t}");
}

#[test]
fn twinstick_arena_beatable_and_sweep() {
    let mut l = arena(3.0);
    l.tunables = vec![Tunable { name: "enemy_speed".into(), value: 0.5, min: 0.5, max: 9.0, line: Some(3) }];
    let r = playtest(&MockLoader(l), &cfg());
    let t = show(&r);
    assert!(r.beatable, "{t}");
}

#[test]
fn script_error_has_line() {
    let mut l = steps_level();
    l.error_at = Some((2.0, 23));
    let r = playtest(&MockLoader(l), &cfg());
    let t = show(&r);
    let f = r.findings.iter().find(|f| f.code == "script_error").expect(&t);
    assert_eq!(f.line, Some(23), "{t}");
    assert!(f.message.contains("line 23:9"), "{t}");
}

#[test]
fn leak_and_fall() {
    let mut l = arena(0.0);
    l.leak = true;
    l.enemies.clear();
    l.win_on_all_enemies = false;
    let mut c = cfg();
    c.max_time = 40.0;
    let r = playtest(&MockLoader(l), &c);
    let t = show(&r);
    assert!(has(&r, "entity_leak"), "{t}");
    let mut p = steps_level();
    p.kill_y = None;
    p.statics.truncate(1);
    p.goal = Some(Vec3::new(0.0, 1.0, -30.0));
    let r = playtest(&MockLoader(p), &cfg());
    let t = show(&r);
    assert!(has(&r, "fell_out") || has(&r, "unbeatable"), "{t}");
}

#[test]
fn error_parsing() {
    let e = SimError::parse("ReferenceError: 'playr' is not defined\n    at <eval> (game.js:12:5)");
    assert_eq!(e.line, Some(12));
    assert_eq!(e.column, Some(5));
    let e = SimError::parse("SyntaxError: expecting ';' at line 7");
    assert_eq!(e.line, Some(7));
}

#[test]
fn names_did_you_mean() {
    assert_eq!(did_you_mean("plaformer", crate::check::CONTROLLERS), Some("platformer"));
    assert_eq!(did_you_mean("onupdate", crate::check::g_api()), Some("onUpdate"));
    let names = Names { prefabs: vec!["coin", "flag", "marble", "hero"], sfx: vec!["coin", "jump"], music: vec!["upbeat"], fx: vec!["sparkle"], skies: vec!["day", "sunset"], colors: vec!["crimson", "gold"] };
    let src = "g.world({ sky: \"sunst\" })\nconst b = g.spawn(\"marbel\", { at: [0,1,0], colr: \"crimson\", control: \"marble\" })\ng.sfx(\"coin\")\ng.onUpdat(dt => {})\n";
    let f = static_check(src, &names);
    let text: Vec<String> = f.iter().map(|x| format!("{} {} {}", x.code, x.message, x.fix)).collect();
    println!("{}", text.join("\n"));
    assert!(text.iter().any(|t| t.contains("unknown_sky") && t.contains("sunset")));
    assert!(text.iter().any(|t| t.contains("unknown_prefab") && t.contains("\"marble\"")));
    assert!(text.iter().any(|t| t.contains("unknown_option") && t.contains("color")));
    assert!(text.iter().any(|t| t.contains("unknown_api") && t.contains("onUpdate")));
    let src = "g.model(\"fox\", [{ prefab: \"sphere\" }])\nconst f = g.spawn(\"fox\", { at: [0, 1, 0] })\ng.spawn(\"foxx\", { at: [0, 1, 0] })\n";
    let f = static_check(src, &names);
    assert!(!f.iter().any(|x| x.message.contains("\"fox\"")), "{f:?}");
    assert!(f.iter().any(|x| x.code == "unknown_prefab" && x.message.contains("\"foxx\"") && x.fix.contains("\"fox\"")), "{f:?}");
}

#[test]
#[ignore]
fn trace_novice() {
    let mut l = steps_level();
    l.pickups.push(Vec3::new(0.0, 8.5, -13.0));
    let loader = MockLoader(l);
    let p = crate::probe(&loader, &cfg()).unwrap();
    let spec = crate::run::RunSpec { index: 0, bot: crate::bots::BotKind::Platformer, skill: crate::skill::Skill::Novice, seed: 3, max_time: 30.0, tunables: Default::default(), overrides: Default::default() };
    let r = crate::run::run_one(&loader, &p.world, &spec);
    for (t, pos) in r.path.iter().step_by(2) {
        println!("{t:.2} {pos:?}");
    }
    println!("{:?} {} jumps {} gave_up {:?}", r.outcome, r.time, r.jumps, r.gave_up);
}

#[test]
fn framing_measures_screen_height() {
    use crate::framing::{camera_call, frac, rewrite_call};
    let cam = playset_scene::Camera { eye: [0.0, 0.0, 10.0], target: [0.0, 0.0, 0.0], up: [0.0, 1.0, 0.0], fov_y: 2.0 * (0.5f32).atan(), near: 0.1, far: 100.0, ortho_height: 0.0 };
    let f = frac(&cam, Vec3::ZERO, Vec3::new(0.1, 0.5, 0.1)).unwrap();
    assert!((f - 0.1).abs() < 0.01, "{f}");
    let ortho = playset_scene::Camera { ortho_height: 20.0, ..cam };
    assert!((frac(&ortho, Vec3::ZERO, Vec3::new(0.1, 1.0, 0.1)).unwrap() - 0.1).abs() < 1e-4);
    assert!(frac(&cam, Vec3::new(0.0, 0.0, 20.0), Vec3::splat(0.5)).is_none());
    let src = "g.title(\"x\")\n// g.camera.follow(p)\ng.camera.topdown(player, { height: 22, fov: 50 })\n";
    let c = camera_call(src).unwrap();
    assert_eq!((c.line, c.method.as_str(), c.height, c.distance), (3, "topdown", Some(22.0), None));
    assert_eq!(rewrite_call(&c.text, 13.0, 5.0), "g.camera.topdown(player, { height: 13, distance: 5, fov: 50 })");
    assert_eq!(rewrite_call("g.camera.follow(hero)", 3.5, 8.0), "g.camera.follow(hero, { height: 3.5, distance: 8 })");
}

#[test]
fn every_core_sky_is_known() {
    for sky in playset_core::SKIES {
        let src = format!("g.world({{ sky: \"{sky}\" }})\n");
        assert!(static_check(&src, &Names::engine()).is_empty(), "{sky}");
    }
}

#[test]
fn rails_narrower_than_a_marble_hold_no_route() {
    use crate::world::{min_support, Genre};
    assert!(min_support(Genre::Marble, Vec3::splat(0.5)) > 0.3);
    assert!(min_support(Genre::Platformer, Vec3::new(0.35, 0.9, 0.35)) <= 0.35);
}

#[test]
fn touch_tags_read_only_the_handler_body() {
    let src = "g.onTouch(\"player\", \"ring\", (p, ring) => {\n  g.score += 1\n})\ng.countdown(50, () => g.lose(\"Out of time\"))\nhero.onTouch(\"lava\", () => g.lose(\"burnt\"))\nhero.onTouch(\"token\", function (h) { if (h.alive) { g.score++ } })\n";
    assert_eq!(crate::world::touch_tags(src), vec!["ring".to_string(), "token".to_string()]);
}


#[test]
fn control_hints_parse_into_key_claims() {
    use crate::controls::{claims, Key, Verb};
    let c = claims("W/S climb and dive   A/D steer   Space boost   Shift slow", "on screen");
    let got: Vec<(Key, Verb)> = c.iter().map(|x| (x.key, x.verb)).collect();
    assert_eq!(got, vec![(Key::W, Verb::Climb), (Key::S, Verb::Dive), (Key::A, Verb::Steer), (Key::D, Verb::Steer), (Key::Space, Verb::Boost), (Key::Shift, Verb::Slow)]);
    let c = claims("A/D steer · W/S climb & dive", "on screen");
    assert_eq!(c.iter().map(|x| (x.key, x.verb)).collect::<Vec<_>>(), vec![(Key::A, Verb::Steer), (Key::D, Verb::Steer), (Key::W, Verb::Climb), (Key::S, Verb::Dive)]);
    assert!(claims("A storm is coming, jump!", "line 1").is_empty());
    assert!(claims("Press E to open the gate", "line 1").is_empty());
    assert_eq!(claims("Press Q to dash", "line 1").iter().map(|x| (x.key, x.verb)).collect::<Vec<_>>(), vec![(Key::Letter('Q'), Verb::Boost)]);
}

#[test]
fn masked_brightness_looks_only_at_what_differs_from_the_sky() {
    use crate::media::{masked_mean_luma, Image};
    let px = |c: [u8; 4], n: usize| c.iter().copied().cycle().take(n * 4).collect::<Vec<u8>>();
    let sky = Image { w: 4, h: 1, rgba: px([5, 5, 20, 255], 4) };
    let mut scene = sky.clone();
    scene.rgba[0..4].copy_from_slice(&[200, 200, 200, 255]);
    let dim = masked_mean_luma(&scene, &scene, &sky, 12).unwrap();
    assert!(dim > 0.7, "{dim}");
    let mut dark = sky.clone();
    dark.rgba[0..4].copy_from_slice(&[30, 30, 40, 255]);
    assert!(masked_mean_luma(&dark, &dark, &sky, 12).unwrap() < 0.14);
    assert_eq!(masked_mean_luma(&sky, &sky, &sky, 12), None);
}

#[test]
fn stuck_needs_a_steady_push_not_a_dodge_on_the_spot() {
    use crate::run::{stuck_window, StuckSample};
    let at = glam::Vec3::new(0.4, 0.8, 0.0);
    let wall: Vec<StuckSample> = (0..13).map(|i| StuckSample { t: i as f32 * 0.25, pos: at + glam::Vec3::X * 0.02 * (i % 2) as f32, push: [0.9, 0.3] }).collect();
    assert!(stuck_window(&wall, at));
    let dodge: Vec<StuckSample> = (0..13).map(|i| {
        let a = i as f32 * 2.3;
        StuckSample { t: i as f32 * 0.25, pos: at + glam::Vec3::new(a.cos(), 0.0, a.sin()) * 0.3, push: [a.cos(), a.sin()] }
    }).collect();
    assert!(!stuck_window(&dodge, at));
    let short: Vec<StuckSample> = wall.iter().take(8).copied().collect();
    assert!(!stuck_window(&short, at));
}

#[test]
fn novices_read_the_controls_for_different_times() {
    use crate::run::{novice_first_look, NOVICE_FIRST_LOOK_S, NOVICE_FIRST_LOOK_SPREAD_S};
    let looks: Vec<f32> = (1..=8).map(novice_first_look).collect();
    assert!(looks.iter().all(|l| (l - NOVICE_FIRST_LOOK_S).abs() <= NOVICE_FIRST_LOOK_SPREAD_S), "{looks:?}");
    let lo = looks.iter().cloned().fold(f32::MAX, f32::min);
    let hi = looks.iter().cloned().fold(f32::MIN, f32::max);
    assert!(hi - lo > NOVICE_FIRST_LOOK_SPREAD_S, "eight novices all wait about the same: {looks:?}");
    assert_eq!(novice_first_look(3), novice_first_look(3));
}
