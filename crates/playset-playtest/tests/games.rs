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

#[test]
fn steps_is_beatable() {
    let r = run("steps.js");
    assert!(r.beatable, "{}", r.to_text());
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
