pub mod analyse;
pub mod bots;
pub mod check;
pub mod controls;
pub mod fix;
pub mod framing;
pub mod media;
pub mod nav;
pub mod report;
pub mod run;
pub mod sim;
pub mod skill;
pub mod world;

#[cfg(test)]
pub mod mock;
#[cfg(test)]
mod tests;

use bots::BotKind;
use report::{Finding, Report, Severity};
use run::{run_many, RunResult, RunSpec};
use sim::{LoadOpts, Loader, Obs, Sim, SimError};
use skill::Skill;
use std::collections::BTreeMap;
use std::time::Instant;
use world::{Genre, World};

pub use report::Report as PlaytestReport;
pub use sim::GameLoader;

#[derive(Clone, Debug)]
pub struct Config {
    pub runs_per_skill: usize,
    pub skills: Vec<Skill>,
    pub bot: Option<BotKind>,
    pub max_time: f32,
    pub seed: u64,
    pub explorer_runs: usize,
    pub script_runs: usize,
    pub threads: usize,
    pub fixes: bool,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            runs_per_skill: 8,
            skills: Skill::ALL.to_vec(),
            bot: None,
            max_time: 120.0,
            seed: 1,
            explorer_runs: 4,
            script_runs: 4,
            threads: run::threads(),
            fixes: true,
            tunables: BTreeMap::new(),
            overrides: BTreeMap::new(),
        }
    }
}

pub struct Probe {
    pub world: World,
    pub obs: Obs,
    pub has_script_bot: bool,
}

pub fn probe(loader: &dyn Loader, cfg: &Config) -> Result<Probe, SimError> {
    let opts = LoadOpts { seed: cfg.seed, tunables: cfg.tunables.clone(), overrides: cfg.overrides.clone(), ..LoadOpts::default() };
    let mut sim: Box<dyn Sim> = loader.load(&opts)?;
    let obs = sim.observe();
    let mut world = World::read(sim.as_ref(), &obs);
    world.learn(loader, &opts, &obs);
    let has_script_bot = matches!(sim.bot_input(), Some(Ok(_)));
    Ok(Probe { world, obs, has_script_bot })
}

pub fn world_for(loader: &dyn Loader, seed: u64, tunables: &BTreeMap<String, f64>, overrides: &BTreeMap<String, f64>) -> Option<World> {
    let opts = LoadOpts { seed, tunables: tunables.clone(), overrides: overrides.clone(), ..LoadOpts::default() };
    let sim = loader.load(&opts).ok()?;
    let obs = sim.observe();
    let mut world = World::read(sim.as_ref(), &obs);
    drop(sim);
    world.learn(loader, &opts, &obs);
    Some(world)
}

pub fn main_bot(world: &World, cfg: &Config) -> BotKind {
    cfg.bot.unwrap_or_else(|| if world.race_laps.is_some() { BotKind::Script } else { BotKind::for_genre(world.genre) })
}

pub fn time_limit(world: &World, cfg: &Config) -> f32 {
    match (world.race_laps, world.caps.as_ref()) {
        (Some(laps), Some(c)) if c.top_speed > 0.1 => {
            let est = laps as f32 * world.track_length() / c.top_speed * 2.0 + 10.0;
            cfg.max_time.max(est.min(1800.0))
        }
        _ => cfg.max_time,
    }
}

pub fn plan(world: &World, cfg: &Config, has_script_bot: bool) -> Vec<RunSpec> {
    let main = main_bot(world, cfg);
    let mut v = Vec::new();
    let mut push = |bot: BotKind, skill: Skill, seed: u64| {
        let index = v.len();
        v.push(RunSpec { index, bot, skill, seed, max_time: cfg.max_time, tunables: cfg.tunables.clone(), overrides: cfg.overrides.clone() });
    };
    for &sk in &cfg.skills {
        for i in 0..cfg.runs_per_skill {
            push(main, sk, cfg.seed + i as u64);
        }
    }
    if main != BotKind::Explorer && world.race_laps.is_none() {
        for i in 0..cfg.explorer_runs {
            push(BotKind::Explorer, Skill::Good, cfg.seed + 500 + i as u64);
        }
    }
    if has_script_bot && main != BotKind::Script {
        for i in 0..cfg.script_runs {
            push(BotKind::Script, if i % 2 == 0 { Skill::Good } else { Skill::Novice }, cfg.seed + 700 + i as u64);
        }
    }
    v
}

pub fn playtest(loader: &dyn Loader, cfg: &Config) -> Report {
    let t0 = Instant::now();
    let label = loader.label();
    let p = match probe(loader, cfg) {
        Ok(p) => p,
        Err(e) => return load_failure(&label, loader.source(), &e),
    };
    let world = &p.world;
    let main = main_bot(world, cfg);
    let cfg = &Config { max_time: time_limit(world, cfg), ..cfg.clone() };
    let specs = plan(world, cfg, p.has_script_bot);
    let runs = run_many(loader, world, &specs, cfg.threads);
    let inp = analyse::Input { world, runs: &runs, main, source: loader.source(), label: &label };
    let (mut findings, skills, beatable) = analyse::analyse(&inp);
    let mut sweeps = Vec::new();
    if cfg.fixes && world.has_player {
        apply_fixes(loader, world, cfg, main, &runs, &mut findings, &mut sweeps, &skills);
    }
    if world.has_player && world.race_laps.is_none() {
        let mine: Vec<&run::RunResult> = runs.iter().filter(|r| r.spec.bot == main).collect();
        let fp: Vec<f32> = mine.iter().flat_map(|r| r.frame_player.iter().copied()).collect();
        let fe: Vec<f32> = mine.iter().flat_map(|r| r.frame_enemy.iter().copied()).collect();
        let cam = mine.iter().find_map(|r| r.frame_cam.clone());
        let pn = mine.iter().find_map(|r| r.frame_names.0.clone());
        let en = mine.iter().find_map(|r| r.frame_names.1.clone());
        let m = framing::Measured { player: framing::median(&fp), enemies: framing::median(&fe), cam: cam.as_ref(), player_name: pn.as_deref(), enemy_name: en.as_deref(), px: framing::VIEW_PX };
        findings.extend(framing::findings(loader, world.genre, &m));
    }
    let sim_seconds: f32 = runs.iter().map(|r| r.time).sum::<f32>();
    let wall_ms = t0.elapsed().as_secs_f32() * 1000.0;
    let steps: u64 = runs.iter().map(|r| r.steps).sum();
    let step_us = if steps > 0 { runs.iter().map(|r| r.step_us_mean as f64 * r.steps as f64).sum::<f64>() / steps as f64 } else { 0.0 } as f32;
    let mut report = Report {
        game: label,
        genre: world.genre.name().into(),
        bot: if main == BotKind::Script && world.race_laps.is_some() { "racing line".into() } else { main.name().into() },
        goal: world.goal_text.clone(),
        runs: runs.len(),
        sim_seconds,
        wall_ms,
        speedup: if wall_ms > 0.0 { sim_seconds / (wall_ms / 1000.0) } else { 0.0 },
        step_us,
        caps: world.caps.clone(),
        skills,
        findings,
        sweeps,
        tunables: world.tunables.clone(),
        beatable,
        loaded: true,
        verdict: String::new(),
        run_list: Vec::new(),
    };
    report.run_list = runs
        .iter()
        .map(|r| report::RunLine {
            bot: r.spec.bot.name().into(),
            skill: r.spec.skill.name().into(),
            seed: r.spec.seed,
            outcome: format!("{:?}", r.outcome).to_lowercase(),
            time: (r.time * 10.0).round() / 10.0,
            progress: (r.progress.min(1.0) * 100.0).round() / 100.0,
            message: r.message.clone(),
            score: r.score,
            place: r.race_end.as_ref().map(|e| e.place),
            laps: r.race_end.as_ref().map(|e| e.laps_done),
            falls: if r.race_end.is_some() { Some(r.falls.len()) } else { (!r.edge_falls.is_empty()).then_some(r.edge_falls.len()) },
            fell_at: r.edge_falls.iter().take(4).map(|f| [(f.from.x * 10.0).round() / 10.0, (f.from.y * 10.0).round() / 10.0, (f.from.z * 10.0).round() / 10.0]).collect(),
        })
        .collect();
    report.sort();
    report.verdict = verdict(&report, &runs);
    report
}

fn verdict(r: &Report, runs: &[RunResult]) -> String {
    let n = |k: usize, w: &str| format!("{k} {w}{}", if k == 1 { "" } else { "s" });
    let counts = format!("{}, {}", n(r.errors(), "error"), n(r.warnings(), "warning"));
    if !r.beatable {
        if runs.is_empty() {
            return format!("not played ({counts})");
        }
        let first = r.findings.iter().find(|f| f.severity == crate::report::Severity::Error && f.code != "unbeatable").or_else(|| r.findings.iter().find(|f| f.severity == crate::report::Severity::Error));
        return match first {
            Some(f) => {
                let mut m = f.message.clone();
                if m.chars().count() > 110 {
                    m = m.chars().take(107).collect::<String>() + "...";
                }
                format!("NOT beatable: {}: {m} ({counts})", f.code)
            }
            None => format!("NOT beatable ({counts})"),
        };
    }
    let parts: Vec<String> = r.skills.iter().map(|s| format!("{} {}/{}", s.skill, s.wins, s.runs)).collect();
    let fastest = runs.iter().filter(|x| x.won()).map(|x| x.time).fold(f32::MAX, f32::min);
    format!("beatable: {}; fastest win {:.1} s ({counts})", parts.join(", "), fastest)
}

pub fn load_failure(label: &str, source: Option<&str>, e: &SimError) -> Report {
    let mut f = Finding::error("script_error", format!("{} at {}", e.message, e.at())).line(e.line);
    if let (Some(src), Some(l)) = (source, e.line) {
        if let Some(t) = src.lines().nth(l.saturating_sub(1) as usize) {
            f = f.why(format!("line {l}: {}", t.trim()));
        }
    }
    let h = if e.hint.is_empty() { analyse::hint_for_error(&e.message) } else { e.hint.clone() };
    if !h.is_empty() {
        f = f.fix(h);
    }
    let mut r = Report { game: label.to_string(), findings: vec![f], loaded: false, ..Report::default() };
    r.verdict = format!("does not load: {} (line {})", e.message, e.line.map(|l| l.to_string()).unwrap_or_else(|| "?".into()));
    r
}

#[allow(clippy::too_many_arguments)]
fn apply_fixes(loader: &dyn Loader, world: &World, cfg: &Config, main: BotKind, runs: &[RunResult], findings: &mut [Finding], sweeps: &mut Vec<report::Sweep>, skills: &[report::SkillStat]) {
    let budget = fix::Budget { seeds: 4, max_time: cfg.max_time, threads: cfg.threads, base_seed: cfg.seed, tunables: cfg.tunables.clone(), overrides: cfg.overrides.clone() };
    if findings.iter().any(|f| f.code == "hidden") {
        return;
    }
    let difficulty = findings.iter().any(|f| matches!(f.code.as_str(), "unbeatable" | "too_hard" | "too_easy"));
    if difficulty && !world.tunables.is_empty() && runs.iter().any(|r| r.spec.bot == main) {
        for t in world.tunables.iter().take(3) {
            let sw = fix::sweep_tunable(loader, world, main, t, &budget);
            if let Some(v) = sw.recommended {
                for f in findings.iter_mut().filter(|f| matches!(f.code.as_str(), "unbeatable" | "too_hard" | "too_easy")) {
                    let line = t.line.map(|l| format!(" (line {l})")).unwrap_or_default();
                    let add = format!("g.tune(\"{}\", {}){}: {}", t.name, report::num(v), line, sw.note);
                    if f.fix.contains(&add) {
                        continue;
                    }
                    f.fix = if f.fix.is_empty() { add } else { format!("{}; or {}", f.fix, add) };
                }
            }
            sweeps.push(sw);
        }
    }
    let _ = skills;
    if world.race_laps.is_some() && loader.source().is_some() {
        let harder = findings.iter().any(|f| f.code == "too_easy");
        let easier = findings.iter().any(|f| matches!(f.code.as_str(), "too_hard" | "rivals_unbeatable"));
        if harder || easier {
            let rb = fix::Budget { seeds: 4, ..budget.clone() };
            let sw = fix::sweep_race(loader, world, main, harder && !easier, &rb);
            let line = loader.source().and_then(|s| s.lines().position(|l| l.contains("g.race(")).map(|i| i + 1));
            let at = line.map(|l| format!(" on line {l}")).unwrap_or_default();
            for f in findings.iter_mut().filter(|f| matches!(f.code.as_str(), "too_hard" | "rivals_unbeatable" | "too_easy")) {
                if !sw.note.is_empty() {
                    f.fix = sw.note.replace('@', &at);
                }
                if let Some(l) = line {
                    f.line = f.line.or(Some(l as u32));
                }
            }
            let mut sw = sw;
            sw.note = sw.note.replace('@', &at);
            sweeps.push(sw);
        }
    }
    let Some(caps) = world.caps.as_ref() else { return };
    if !matches!(world.genre, Genre::Platformer | Genre::Marble) || caps.jump_height <= 0.0 {
        return;
    }
    let jh = caps.jump_height as f64;
    let mut done = 0;
    for f in findings.iter_mut() {
        if done >= 3 {
            break;
        }
        let want = match f.code.as_str() {
            "unbeatable" => Some(fix::Want::Win),
            "unreachable" | "never_taken" => f.at.and_then(|at| world.pickups.iter().find(|p| (p.pos - at).length() < 0.01)).map(|p| fix::Want::Take(p.id)),
            _ => None,
        };
        let Some(want) = want else { continue };
        done += 1;
        if let Some((v, hits, n)) = fix::physics_needed(loader, world, main, "jump_height", jh, want, &budget) {
            let add = format!("re-run with jump_height {:.1} (now {:.1}): the expert bot succeeds in {hits} of {n} runs", v, jh);
            f.why.push(add);
            if let Some(i) = f.fix.find("jump_height to ") {
                let start = i + "jump_height to ".len();
                let end = f.fix[start..].find(|c: char| !(c.is_ascii_digit() || c == '.')).map(|e| start + e).unwrap_or(f.fix.len());
                f.fix.replace_range(start..end, &format!("{:.1}", v));
            }
            f.needs = Some(v as f32);
            f.max = Some(jh as f32);
        } else if loader.supports("jump_height") {
            f.why.push(format!("re-run with up to 3x jump_height ({:.1}) still fails: height alone is not the problem", jh * 3.0));
        }
    }
    let _ = Severity::Info;
}
