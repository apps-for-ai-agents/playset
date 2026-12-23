use playset_playtest::sim::GameLoader;
use playset_playtest::{playtest, Config};

fn run(name: &str) -> playset_playtest::report::Report {
    let path = format!("{}/tests/games/{name}", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let cfg = Config { runs_per_skill: 4, max_time: 60.0, explorer_runs: 2, threads: 8, ..Config::default() };
    let r = playtest(&loader, &cfg);
    println!("{}", r.to_text());
    r
}

fn has(r: &playset_playtest::report::Report, code: &str) -> bool {
    r.findings.iter().any(|f| f.code == code)
}

fn race(name: &str) -> playset_playtest::report::Report {
    let path = format!("{}/tests/games/{name}", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let cfg = Config { runs_per_skill: 2, max_time: 60.0, threads: 8, fixes: false, ..Config::default() };
    let r = playtest(&loader, &cfg);
    println!("{}", r.to_text());
    r
}

#[test]
fn race_fair_is_beatable() {
    let r = race("race_fair.js");
    assert!(r.beatable && r.errors() == 0, "{}", r.to_text());
    assert_eq!(r.bot, "racing line");
}

#[test]
fn race_fast_rivals_is_reported() {
    let r = race("race_fast_rivals.js");
    let f = r.findings.iter().find(|f| f.code == "rivals_too_fast").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.fix.contains("topSpeed: 24"), "{}", r.to_text());
    assert!(r.verdict.starts_with("NOT beatable: rivals_too_fast"), "{}", r.verdict);
}

#[test]
fn race_blocked_is_reported() {
    let r = race("race_blocked.js");
    let f = r.findings.iter().find(|f| f.code == "track_blocked").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.fix.contains("off the track"), "{}", r.to_text());
    assert!(!has(&r, "stuck"), "{}", r.to_text());
}

#[test]
fn camera_in_wall_is_reported() {
    let r = run("camera_wall.js");
    let f = r.findings.iter().find(|f| f.code == "camera_inside").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.message.contains("block"), "{}", r.to_text());
}

#[test]
fn kicker_over_gap_is_beatable() {
    let r = race("kicker_gap.js");
    assert!(r.beatable && r.errors() == 0, "{}", r.to_text());
    let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(e.wins, e.runs, "{}", r.to_text());
}

#[test]
fn ramp_to_ledge_is_beatable() {
    let r = race("ramp_ledge.js");
    assert!(r.beatable && r.errors() == 0, "{}", r.to_text());
    let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(e.wins, e.runs, "{}", r.to_text());
}

#[test]
fn steps_is_beatable() {
    let r = run("steps.js");
    assert!(r.beatable, "{}", r.to_text());
}

#[test]
fn flyer_reaches_goal_past_obstacles() {
    let r = run("flyer_goal.js");
    assert_eq!(r.bot, "flyer", "{}", r.to_text());
    let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(e.wins, e.runs, "{}", r.to_text());
}

#[test]
fn locked_door_is_beatable_without_wall_pushing() {
    let r = run("locked_door.js");
    assert_eq!(r.bot, "topdown", "{}", r.to_text());
    assert!(!has(&r, "stuck"), "{}", r.to_text());
    let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(e.wins, e.runs, "{}", r.to_text());
}

#[test]
fn coin_too_high_is_reported() {
    let r = run("coin_too_high.js");
    assert!(has(&r, "unreachable") || has(&r, "never_taken"), "{}", r.to_text());
}

#[test]
fn kart_hairpin_is_reported() {
    let r = run("kart_hairpin.js");
    assert!(has(&r, "impossible_corner"), "{}", r.to_text());
}

#[test]
fn walled_arena_is_reported() {
    let r = run("arena_walled.js");
    assert!(has(&r, "enemies_never_reach") || has(&r, "unbeatable"), "{}", r.to_text());
}

#[test]
fn script_error_has_line() {
    let r = run("script_error.js");
    let f = r.findings.iter().find(|f| f.code == "script_error").expect("script_error");
    assert_eq!(f.line, Some(7), "{}", r.to_text());
}

#[test]
#[ignore]
fn trace_steps() {
    use playset_playtest::bots::BotKind;
    use playset_playtest::run::{run_one, RunSpec};
    use playset_playtest::skill::Skill;
    let path = format!("{}/tests/games/{}", env!("CARGO_MANIFEST_DIR"), std::env::var("GAME").unwrap_or("steps.js".into()));
    let loader = GameLoader::from_path(&path).unwrap();
    let w = playset_playtest::world_for(&loader, 1, &Default::default(), &Default::default()).unwrap();
    println!("caps {:?}", w.caps);
    println!("start {:?} half {:?}", w.start, w.player_half);
    for (lo, hi, id) in &w.statics {
        println!("static {id} lo {lo:?} hi {hi:?}");
    }
    for (i, s) in w.nav.surfaces.iter().enumerate() {
        println!("surface {i} lo {:?} hi {:?} top {} ent {}", s.lo, s.hi, s.top, s.ent);
        for e in &w.nav.edges[i] {
            println!("   -> {} {:?} gap {:.1} rise {:.1}", e.to, e.kind, e.gap, e.rise);
        }
    }
    for p in &w.pickups {
        println!("pickup {:?}", p.pos);
    }
    for p in &w.goals {
        println!("goal {:?} half {:?}", p.pos, p.half);
    }
    let skill = match std::env::var("SKILL").as_deref() { Ok("novice") => Skill::Novice, Ok("good") => Skill::Good, _ => Skill::Expert };
    let spec = RunSpec { index: 0, bot: BotKind::Platformer, skill, seed: 1, max_time: 30.0, tunables: Default::default(), overrides: Default::default() };
    let r = run_one(&loader, &w, &spec);
    println!("outcome {:?} time {:.1} jumps {} score {}", r.outcome, r.time, r.jumps, r.score);
    for (t, p) in r.path.iter().step_by(2).take(60) {
        println!("  {t:5.2} {:6.2} {:5.2} {:6.2}", p.x, p.y, p.z);
    }
    for g in &r.gave_up {
        println!("gave up {} at {:?} t {:.1} closest {:.1}", g.name, g.at, g.time, g.closest);
    }
}

#[test]
#[ignore]
fn trace_inputs() {
    use playset_playtest::bots::{make, BotKind, Ctx};
    use playset_playtest::sim::{GameSim, LoadOpts, Sim};
    use playset_playtest::skill::{Rng, Skill};
    let path = format!("{}/tests/games/{}", env!("CARGO_MANIFEST_DIR"), std::env::var("GAME").unwrap_or("steps.js".into()));
    let loader = GameLoader::from_path(&path).unwrap();
    let game = loader.load_game(&LoadOpts { seed: 1, ..LoadOpts::default() }).unwrap();
    let mut sim = GameSim { game };
    let obs = sim.observe();
    let world = playset_playtest::world::World::read(&sim, &obs);
    let mut bot = make(BotKind::Platformer);
    let mut ctx = Ctx { rng: Rng::new(1), skill: Skill::Expert.params(), dt: 1.0 / 60.0, gave_up: Vec::new(), jumps: 0 };
    for f in 0..600 {
        let o = sim.observe();
        let i = bot.act(&o, &world, &mut ctx);
        if f % 15 == 0 && f > 60 {
            let p = o.player_ent().unwrap();
            println!("{:5.2} c ({:.2},{:.2},{:.2}) v ({:.2},{:.2},{:.2}) g {} move {:?} jump {}", o.time, p.pos.x, p.pos.y, p.pos.z, p.vel.x, p.vel.y, p.vel.z, p.grounded, i.move_dir, i.jump);
        }
        sim.step(&i).unwrap();
    }
}

#[test]
fn starters_load_and_are_beatable() {
    for g in ["platformer", "kart", "marble", "twinstick", "topdown", "pointer"] {
        let path = format!("{}/../playset/starters/{g}.js", env!("CARGO_MANIFEST_DIR"));
        let loader = GameLoader::from_path(&path).unwrap();
        let cfg = Config { runs_per_skill: 2, max_time: 90.0, explorer_runs: 1, threads: 8, fixes: false, ..Config::default() };
        let r = playtest(&loader, &cfg);
        assert!(r.loaded && r.beatable, "{}", r.to_text());
    }
}

fn check(name: &str) -> playset_playtest::report::Report {
    let path = format!("{}/tests/games/{name}", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let r = playset_playtest::check::check(&loader, 6.0).report;
    println!("{}", r.to_text());
    r
}

#[test]
fn click_game_with_no_player_body_passes_check() {
    let path = format!("{}/tests/games/bunny_patch.js", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let r = playset_playtest::check::check(&loader, 6.0).report;
    println!("{}", r.to_text());
    assert!(!has(&r, "no_player"), "{}", r.to_text());
    assert_eq!(r.errors(), 0, "{}", r.to_text());
    assert!(r.verdict.starts_with("ok"), "{}", r.verdict);
}

#[test]
fn far_camera_is_reported_with_a_measured_fix() {
    for r in [check("camera_far.js"), race("camera_far.js")] {
        let f = r.findings.iter().find(|f| f.code == "camera_far").unwrap_or_else(|| panic!("{}", r.to_text()));
        assert_eq!(f.line, Some(4), "{}", r.to_text());
        assert!(f.message.contains("the robot is") && f.message.contains("px tall"), "{}", f.message);
        assert!(f.fix.starts_with("line 4: g.camera.topdown(hero, { height: "), "{}", f.fix);
        assert!(f.fix.contains("now height 26") && f.fix.contains("measured with that camera"), "{}", f.fix);
    }
}

#[test]
fn close_camera_is_reported() {
    let r = check("camera_close.js");
    let f = r.findings.iter().find(|f| f.code == "camera_close").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.fix.starts_with("line 4: g.camera.follow(hero, { height: "), "{}", f.fix);
    assert!(!has(&check("arena_walled.js"), "camera_far"));
}

#[test]
fn marble_does_not_route_along_rails() {
    let r = race("marble_rails.js");
    assert!(r.beatable && r.errors() == 0, "{}", r.to_text());
    assert!(!has(&r, "stuck"), "{}", r.to_text());
    let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
    assert_eq!(e.wins, e.runs, "{}", r.to_text());
}

#[test]
fn lift_and_ferry_are_ridden() {
    for game in ["lift.js", "ferry.js"] {
        let r = race(game);
        assert!(r.beatable && r.errors() == 0, "{}", r.to_text());
        let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
        assert_eq!(e.wins, e.runs, "{}", r.to_text());
    }
}

#[test]
fn flyer_threads_rings_around_walls() {
    let r = race("flyer_rings.js");
    assert_eq!(r.bot, "flyer", "{}", r.to_text());
    let path = format!("{}/tests/games/flyer_rings.js", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let cfg = Config { runs_per_skill: 4, max_time: 60.0, threads: 8, fixes: false, explorer_runs: 0, ..Config::default() };
    let r = playtest(&loader, &cfg);
    let expert: Vec<_> = r.run_list.iter().filter(|l| l.bot == "flyer" && l.skill == "expert").collect();
    assert!(!expert.is_empty(), "{}", r.to_text());
    assert!(expert.iter().all(|l| l.message == "5/5 rings"), "{:?}", expert.iter().map(|l| (&l.outcome, &l.message)).collect::<Vec<_>>());
}

#[test]
fn sword_bot_swings_at_enemies() {
    for name in ["melee_room.js", "melee_guard.js"] {
        let r = race(name);
        assert_eq!(r.bot, "topdown", "{}", r.to_text());
        let e = r.skills.iter().find(|s| s.skill == "expert").unwrap();
        assert_eq!(e.wins, e.runs, "{}", r.to_text());
    }
}

#[test]
fn camera_at_the_head_is_reported() {
    let r = race("camera_tight.js");
    assert!(r.findings.iter().any(|f| f.code == "camera_inside" && f.message.contains("player's head")), "{}", r.to_text());
    let r = race("camera_head.js");
    assert!(!r.findings.iter().any(|f| f.code == "camera_inside" && f.message.contains("player's head")), "{}", r.to_text());
}

#[test]
fn floating_islands_are_hopped() {
    let r = race("island_hop.js");
    for s in &r.skills {
        assert_eq!(s.wins, s.runs, "{}", r.to_text());
    }
}

#[test]
fn wrong_control_hints_are_measured() {
    let path = format!("{}/tests/games/flyer_wrong_hint.js", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let f = playset_playtest::controls::probe(&loader);
    let text: Vec<&str> = f.iter().map(|x| x.message.as_str()).collect();
    assert!(text.iter().any(|m| m.contains("says Space climbs") && m.contains("while W raised it")), "{text:#?}");
    assert!(text.iter().any(|m| m.contains("says Shift boosts")), "{text:#?}");
    assert!(!text.iter().any(|m| m.contains("A steers") || m.contains("D steers")), "{text:#?}");
}

#[test]
fn starter_control_hints_hold() {
    for name in ["platformer", "kart", "marble", "twinstick", "topdown", "flyer"] {
        let path = format!("{}/../playset/starters/{name}.js", env!("CARGO_MANIFEST_DIR"));
        let loader = GameLoader::from_path(&path).unwrap();
        let f = playset_playtest::controls::probe(&loader);
        assert!(f.is_empty(), "{name}: {:#?}", f.iter().map(|x| &x.message).collect::<Vec<_>>());
    }
    let path = format!("{}/tests/games/melee_room.js", env!("CARGO_MANIFEST_DIR"));
    let f = playset_playtest::controls::probe(&GameLoader::from_path(&path).unwrap());
    assert!(f.is_empty(), "armed topdown: {:#?}", f.iter().map(|x| &x.message).collect::<Vec<_>>());
}

#[test]
fn top_down_defaults_meet_the_far_view_goals() {
    use playset_playtest::sim::{LoadOpts, Loader};
    use playset_scene::Input;
    let goal = playset_playtest::framing::goals(playset_playtest::world::Genre::TwinStick);
    for hero in ["robot", "hero", "knight"] {
        for control in ["twinstick", "topdown"] {
            let source = format!("g.world({{ ground: \"grass\" }})\ng.spawn(\"{hero}\", {{ at: [0, 0, 0], control: \"{control}\", tag: \"player\" }})\ng.spawn(\"flag\", {{ at: [14, 0, 0], tag: \"goal\" }})\n");
            let loader = GameLoader { path: "framing.js".into(), source };
            let mut sim = loader.load(&LoadOpts::default()).unwrap();
            for _ in 0..90 {
                sim.step(&Input::default()).unwrap();
            }
            let seen = playset_playtest::framing::measure(&sim.observe(), Some(sim.as_ref())).unwrap();
            let player = seen.player.unwrap();
            assert!(player >= goal.player, "{hero} {control}: {player}");
        }
    }
}

#[test]
fn starters_meet_their_own_framing_rules() {
    for g in ["platformer", "kart", "marble", "twinstick", "topdown", "pointer", "flyer"] {
        let path = format!("{}/../playset/starters/{g}.js", env!("CARGO_MANIFEST_DIR"));
        let loader = GameLoader::from_path(&path).unwrap();
        let r = playset_playtest::check::check(&loader, 6.0).report;
        assert_eq!(r.errors(), 0, "{g}: {}", r.to_text());
        assert!(!has(&r, "camera_close") && !has(&r, "camera_far"), "{g}: {}", r.to_text());
    }
}

#[test]
fn a_bot_dodging_in_the_middle_of_an_arena_is_not_stuck() {
    let path = format!("{}/tests/games/courtyard_waves.js", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let cfg = Config { runs_per_skill: 4, max_time: 90.0, threads: 8, fixes: false, ..Config::default() };
    let r = playtest(&loader, &cfg);
    assert!(!has(&r, "stuck"), "{}", r.to_text());
}

#[test]
fn a_click_game_too_hard_for_novices_gets_a_click_game_fix() {
    let path = format!("{}/tests/games/bunny_patch.js", env!("CARGO_MANIFEST_DIR"));
    let loader = GameLoader::from_path(&path).unwrap();
    let cfg = Config { runs_per_skill: 4, max_time: 90.0, threads: 8, fixes: false, ..Config::default() };
    let r = playtest(&loader, &cfg);
    let f = r.findings.iter().find(|f| f.code == "too_hard").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.fix.contains("stay up longer") && !f.fix.contains("platforms"), "{}", f.fix);
}
