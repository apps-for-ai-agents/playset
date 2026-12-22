use crate::drive::{parse_set, Args};
use playset_playtest::bots::BotKind;
use playset_playtest::report::Report;
use playset_playtest::sim::GameLoader;
use playset_playtest::skill::Skill;
use playset_playtest::Config;

pub fn config_from(a: &Args) -> Result<Config, String> {
    let mut c = Config::default();
    if let Some(r) = a.get("runs") {
        c.runs_per_skill = r.parse::<usize>().map_err(|_| format!("--runs wants a whole number, got \"{r}\""))?.clamp(1, 200);
    }
    if let Some(s) = a.get("skill") {
        let mut v = Vec::new();
        for part in s.split(',') {
            v.push(match part.trim() {
                "novice" => Skill::Novice,
                "good" => Skill::Good,
                "expert" => Skill::Expert,
                "all" => {
                    v.extend([Skill::Novice, Skill::Good]);
                    Skill::Expert
                }
                o => return Err(format!("unknown skill \"{o}\"; skills: novice, good, expert, all")),
            });
        }
        c.skills = v;
    }
    if let Some(b) = a.get("bot") {
        c.bot = Some(BotKind::parse(b).ok_or_else(|| format!("unknown bot \"{b}\"; bots: platformer, kart, marble, twinstick, topdown, pointer, explorer, script"))?);
    }
    c.max_time = a.num("seconds", c.max_time)?.clamp(1.0, 3600.0);
    c.seed = a.num("seed", 1.0)? as u64;
    if let Some(t) = a.get("threads") {
        c.threads = t.parse().map_err(|_| format!("--threads wants a number, got \"{t}\""))?;
    }
    if a.has("no-fix") {
        c.fixes = false;
    }
    for s in a.all("set") {
        parse_set(&s, &mut c.tunables, &mut c.overrides)?;
    }
    Ok(c)
}

pub fn run(path: &str, c: &Config) -> Result<Report, String> {
    let loader = GameLoader::from_path(path)?;
    Ok(playset_playtest::playtest(&loader, c))
}

pub fn main(args: &[String]) -> i32 {
    let a = Args::parse(args, &["json", "no-fix"]);
    let Some(path) = a.pos.first() else {
        eprintln!("usage: playset playtest game.js [--runs 8] [--skill novice,good,expert] [--bot NAME] [--seconds 120] [--seed 1] [--set name=value] [--no-fix] [--json]");
        return 2;
    };
    let c = match config_from(&a) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    match run(path, &c) {
        Ok(r) => {
            if a.has("json") {
                println!("{}", r.to_json());
            } else {
                print!("{}", r.to_text());
            }
            if r.errors() > 0 {
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
