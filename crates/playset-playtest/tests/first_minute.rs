use playset_playtest::check::check;
use playset_playtest::sim::GameLoader;
use playset_playtest::{playtest, Config};

fn loader(name: &str) -> GameLoader {
    GameLoader::from_path(&format!("{}/tests/games/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn codes(r: &playset_playtest::report::Report) -> Vec<String> {
    r.findings.iter().map(|f| f.code.clone()).collect()
}

#[test]
fn flying_past_the_goal_with_nothing_happening_is_reported() {
    let r = check(&loader("flyer_overshoot.js"), 5.0).report;
    let f = r.findings.iter().find(|f| f.code == "goal_overshoot").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.message.contains("beyond it") && f.fix.contains("g.lose"), "{}", r.to_text());
}

#[test]
fn a_game_that_ends_the_run_past_the_goal_is_not_reported() {
    let r = check(&loader("flyer_missed.js"), 5.0).report;
    assert!(!codes(&r).contains(&"goal_overshoot".to_string()), "{}", r.to_text());
}

#[test]
fn losing_while_reading_the_controls_is_reported() {
    let r = check(&loader("wall_ahead.js"), 5.0).report;
    let f = r.findings.iter().find(|f| f.code == "lose_at_start").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(f.message.contains("reads the controls"), "{}", f.message);
}

#[test]
fn the_novice_waits_before_its_first_input() {
    let cfg = Config { runs_per_skill: 3, max_time: 30.0, threads: 4, fixes: false, skills: vec![playset_playtest::skill::Skill::Novice, playset_playtest::skill::Skill::Expert], ..Config::default() };
    let r = playtest(&loader("wall_ahead.js"), &cfg);
    let novice = r.skills.iter().find(|s| s.skill == "novice").unwrap_or_else(|| panic!("{}", r.to_text()));
    let expert = r.skills.iter().find(|s| s.skill == "expert").unwrap_or_else(|| panic!("{}", r.to_text()));
    assert!(novice.wins < expert.wins, "novice {} expert {}: {}", novice.wins, expert.wins, r.to_text());
}

#[test]
fn open_space_is_not_reported_as_a_camera_that_shows_only_sky() {
    let l = loader("flyer_missed.js");
    let r = check(&l, 5.0).report;
    assert!(!codes(&r).contains(&"camera_sky".to_string()), "{}", r.to_text());
    let cfg = Config { runs_per_skill: 2, max_time: 30.0, threads: 4, fixes: false, ..Config::default() };
    let p = playtest(&l, &cfg);
    assert!(!p.findings.iter().any(|f| f.code == "camera_sky"), "{}", p.to_text());
}
