use crate::bots::BotKind;
use crate::report::{Finding, Report};
use crate::run::{run_one, Outcome, RunSpec};
use crate::sim::{Body, LoadOpts, Loader, Obs};
use crate::skill::Skill;
use crate::world::{fmt_v, World, GOAL};
use std::collections::BTreeMap;

pub const API: &[&str] = &[
    "title", "world", "spawn", "model", "camera", "score", "sfx", "music", "fx", "win", "lose", "restart", "onUpdate", "after", "every", "tween", "shake",
    "hitstop", "slowmo", "flash", "ui", "tune", "metric", "goal", "rand", "time", "dt", "health", "lives", "timer", "wave", "waves", "track", "terrain",
    "water", "on", "onKey", "onPointer", "pointer", "key", "keys", "bot", "find", "findAll", "all", "destroy", "state", "data", "label", "banner", "player",
    "input", "light", "sky", "fog", "sun", "ground", "gravity", "pick", "ray", "raycast", "overlap", "path", "spline", "random", "clamp", "lerp", "vec",
];

pub const CONTROLLERS: &[&str] = &["platformer", "kart", "marble", "twinstick", "topdown", "flyer"];
pub const AIS: &[&str] = &["chase", "patrol", "wander", "path", "turret", "racer", "flee", "follow"];
pub const SPAWN_OPTS: &[&str] = &[
    "at", "pos", "color", "colour", "scale", "size", "rot", "rotation", "yaw", "tag", "tags", "control", "ai", "body", "mass", "data", "speed", "jump",
    "health", "static", "sensor", "params", "target", "path", "range", "emissive", "shadow", "name", "friction", "bounce", "gravity", "label", "parent",
    "radius", "height", "width", "depth", "length", "kind", "variant", "seed", "flip", "spin", "bob", "glow", "light", "text", "solid", "trigger",
];

pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_ascii_lowercase().chars().collect();
    let b: Vec<char> = b.to_ascii_lowercase().chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let c = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + c);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[n][m]
}

pub fn did_you_mean<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    let limit = if name.len() <= 4 { 1 } else if name.len() <= 8 { 2 } else { 3 };
    known
        .iter()
        .map(|k| (edit_distance(name, k), *k))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, k)| (*d, k.len()))
        .map(|(_, k)| k)
        .or_else(|| known.iter().find(|k| k.starts_with(name) || name.starts_with(**k)).copied().filter(|k| k.len().abs_diff(name.len()) <= 3))
}

fn string_arg(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let q = rest.chars().next()?;
    if q != '"' && q != '\'' && q != '`' {
        return None;
    }
    let body = &rest[1..];
    let end = body.find(q)?;
    Some(body[..end].to_string())
}

fn strip_comment(line: &str) -> &str {
    let mut in_str: Option<char> = None;
    let b: Vec<char> = line.chars().collect();
    let mut idx = 0;
    for (i, c) in line.char_indices() {
        let k = idx;
        idx += 1;
        match in_str {
            Some(q) if c == q && (k == 0 || b[k - 1] != '\\') => in_str = None,
            Some(_) => {}
            None if c == '"' || c == '\'' || c == '`' => in_str = Some(c),
            None if c == '/' && b.get(k + 1) == Some(&'/') => return &line[..i],
            None => {}
        }
    }
    line
}

fn ident_after(s: &str) -> String {
    s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$').collect()
}

pub struct Names<'a> {
    pub prefabs: Vec<&'a str>,
    pub sfx: Vec<&'a str>,
    pub music: Vec<&'a str>,
    pub fx: Vec<&'a str>,
    pub skies: Vec<&'a str>,
    pub colors: Vec<&'a str>,
}

impl Names<'static> {
    pub fn engine() -> Names<'static> {
        let prefabs: Vec<&'static str> = playset_core::spawn::prefab_names().into_iter().map(|s| &*Box::leak(s.into_boxed_str())).collect();
        Names {
            prefabs,
            sfx: playset_audio::Mixer::sfx_names().to_vec(),
            music: playset_audio::Mixer::music_styles().to_vec(),
            fx: playset_fx::Fx::preset_names().to_vec(),
            skies: playset_scene::presets::ENVIRONMENTS.to_vec(),
            colors: playset_scene::presets::NAMED_COLORS.iter().map(|c| c.0).collect(),
        }
    }
}

fn unknown(kind: &str, name: &str, line: u32, known: &[&str]) -> Option<Finding> {
    if known.is_empty() || known.contains(&name) {
        return None;
    }
    let mut f = Finding::error(&format!("unknown_{kind}"), format!("line {line}: unknown {kind} \"{name}\"")).line(Some(line));
    match did_you_mean(name, known) {
        Some(m) => f = f.fix(format!("did you mean \"{m}\"?")),
        None => {
            let mut list: Vec<&str> = known.to_vec();
            list.truncate(24);
            f = f.fix(format!("known {kind} names: {}{}", list.join(", "), if known.len() > 24 { ", ..." } else { "" }));
        }
    }
    Some(f)
}

pub fn static_check(source: &str, names: &Names) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();
    for (i, raw) in source.lines().enumerate() {
        let line = strip_comment(raw);
        let ln = i as u32 + 1;
        let mut push = |f: Option<Finding>, key: (String, String)| {
            if let Some(f) = f {
                if !seen.contains(&key) {
                    seen.push(key);
                    out.push(f);
                }
            }
        };
        for (pat, kind, list) in [("g.spawn(", "prefab", &names.prefabs), ("g.sfx(", "sfx", &names.sfx), ("g.music(", "music", &names.music), ("g.fx(", "fx", &names.fx)] {
            let mut from = 0;
            while let Some(p) = line[from..].find(pat) {
                let at = from + p + pat.len();
                if let Some(name) = string_arg(&line[at..]) {
                    push(unknown(kind, &name, ln, list), (kind.into(), name));
                }
                from = at;
            }
        }
        for (key, kind, list) in [("sky:", "sky", names.skies.clone()), ("control:", "controller", CONTROLLERS.to_vec()), ("ai:", "ai", AIS.to_vec())] {
            let mut from = 0;
            while let Some(p) = line[from..].find(key) {
                let at = from + p + key.len();
                let before = line[..from + p].chars().last().unwrap_or(' ');
                if !before.is_ascii_alphanumeric() && before != '_' {
                    if let Some(name) = string_arg(&line[at..]) {
                        push(unknown(kind, &name, ln, &list), (kind.into(), name));
                    }
                }
                from = at;
            }
        }
        let mut from = 0;
        while let Some(p) = line[from..].find("color:") {
            let at = from + p + 6;
            if let Some(name) = string_arg(&line[at..]) {
                if !name.starts_with('#') && !name.starts_with("rgb") {
                    push(unknown("color", &name, ln, &names.colors), ("color".into(), name));
                }
            }
            from = at;
        }
        let mut from = 0;
        while let Some(p) = line[from..].find("g.") {
            let at = from + p + 2;
            let before = line[..from + p].chars().last().unwrap_or(' ');
            if !before.is_ascii_alphanumeric() && before != '_' && before != '.' {
                let id = ident_after(&line[at..]);
                if !id.is_empty() && !API.contains(&id.as_str()) {
                    if let Some(m) = did_you_mean(&id, API) {
                        push(
                            Some(Finding::warning("unknown_api", format!("line {ln}: g.{id} is not part of the API")).line(Some(ln)).fix(format!("did you mean g.{m}?"))),
                            ("api".into(), id),
                        );
                    }
                }
            }
            from = at;
        }
        if let Some(p) = line.find("g.spawn(") {
            if let Some(ob) = line[p..].find('{') {
                let obj = &line[p + ob + 1..];
                let mut depth = 0i32;
                let mut key = String::new();
                let mut in_key = true;
                let mut in_str: Option<char> = None;
                for c in obj.chars() {
                    if let Some(q) = in_str {
                        if c == q {
                            in_str = None;
                        }
                        continue;
                    }
                    match c {
                        '"' | '\'' | '`' => in_str = Some(c),
                        '{' | '[' | '(' => depth += 1,
                        '}' | ']' | ')' if depth == 0 => break,
                        '}' | ']' | ')' => depth -= 1,
                        ':' if depth == 0 && in_key => {
                            let k = key.trim().to_string();
                            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !SPAWN_OPTS.contains(&k.as_str()) {
                                if let Some(m) = did_you_mean(&k, SPAWN_OPTS) {
                                    push(
                                        Some(Finding::warning("unknown_option", format!("line {ln}: g.spawn option \"{k}\" is not known")).line(Some(ln)).fix(format!("did you mean \"{m}\"?"))),
                                        ("opt".into(), k.clone()),
                                    );
                                }
                            }
                            in_key = false;
                            key.clear();
                        }
                        ',' if depth == 0 => {
                            in_key = true;
                            key.clear();
                        }
                        _ if in_key && depth == 0 => key.push(c),
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

fn overlap(a: &crate::sim::Ent, b: &crate::sim::Ent) -> f32 {
    let d = (a.pos - b.pos).abs();
    let o = (a.half + b.half) - d;
    o.min_element()
}

pub fn touch_static(source: &str, obs: &Obs) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let mut rest = line;
        while let Some(k) = rest.find("onTouch(") {
            let call = &rest[k + 8..];
            let end = call.find("=>").or_else(|| call.find("function")).unwrap_or(call.len());
            let args = &call[..end];
            let tags: Vec<&str> = args.split(['"', '\'']).skip(1).step_by(2).collect();
            for t in tags {
                if t == "player" || seen.iter().any(|x| x == t) {
                    continue;
                }
                let ents: Vec<&crate::sim::Ent> = obs.entities.iter().filter(|e| e.has(t) || e.prefab == t).collect();
                if !ents.is_empty() && ents.iter().all(|e| e.body == Body::Static) {
                    seen.push(t.to_string());
                    out.push(
                        Finding::warning("touch_static", format!("onTouch with \"{t}\" on line {} never fires: all {} entities tagged {t} are static, and touches only fire for moving bodies and sensors", i + 1, ents.len()))
                            .line(Some(i as u32 + 1))
                            .fix(format!("spawn them with body: \"sensor\" (the player then passes through), or add a sensor zone around each {t}")),
                    );
                }
            }
            rest = &call[end.min(call.len())..];
        }
    }
    out
}

pub fn check_verdict(r: &Report) -> String {
    let n = |k: usize, w: &str| format!("{k} {w}{}", if k == 1 { "" } else { "s" });
    if !r.loaded {
        format!("does not load ({})", n(r.errors(), "error"))
    } else if r.errors() == 0 {
        format!("ok ({}); next: playtest for win rates and difficulty", n(r.warnings(), "warning"))
    } else {
        format!("NOT ok: {}, {}; fix the errors first", n(r.errors(), "error"), n(r.warnings(), "warning"))
    }
}

pub fn spawn_checks(obs: &Obs, world: &World) -> Vec<Finding> {
    let mut out = Vec::new();
    let solid = |e: &crate::sim::Ent| matches!(e.body, Body::Dynamic | Body::Kinematic);
    let movers: Vec<&crate::sim::Ent> = obs.entities.iter().filter(|e| solid(e)).collect();
    let statics: Vec<&crate::sim::Ent> = obs.entities.iter().filter(|e| e.body == Body::Static && e.half.max_element() < 2000.0 && !crate::world::MESH_ONLY.contains(&e.prefab.as_str())).collect();
    let mut n = 0;
    for (i, a) in movers.iter().enumerate() {
        for b in movers.iter().skip(i + 1) {
            if overlap(a, b) > 0.15 && n < 6 {
                n += 1;
                out.push(
                    Finding::warning("spawn_overlap", format!("{} at {}{} spawns inside {} at {}{}", a.label(), fmt_v(a.pos), line_of(a), b.label(), fmt_v(b.pos), line_of(b)))
                        .at(a.pos)
                        .line(a.line)
                        .fix(format!("move one of them apart by at least {:.1} m", overlap(a, b) + 0.1)),
                );
            }
        }
        for s in &statics {
            let o = overlap(a, s);
            if o > 0.15 && n < 6 {
                n += 1;
                let top = s.pos.y + s.half.y;
                let under = a.pos.y < top && a.bottom() < top - 0.1;
                let lift = top + a.half.y + 0.05;
                let f = if under && a.pos.y < top {
                    Finding::error("under_ground", format!("{} at {}{} spawns inside {} whose top is y {:.1}", a.label(), fmt_v(a.pos), line_of(a), s.label(), top))
                        .fix(format!("spawn it at y {:.2} or higher", lift))
                } else {
                    Finding::warning("spawn_overlap", format!("{} at {}{} spawns inside {} at {}{}", a.label(), fmt_v(a.pos), line_of(a), s.label(), fmt_v(s.pos), line_of(s)))
                        .fix(format!("move it out by at least {:.1} m", o + 0.1))
                };
                out.push(f.at(a.pos).line(a.line));
            }
        }
    }
    if obs.camera_follow.is_none() && world.has_player {
        if let (Some(c), Some(p)) = (obs.camera.as_ref(), obs.player_ent()) {
            let target = glam::Vec3::from(c.target);
            if (target - p.pos).length() > 8.0 {
                out.push(
                    Finding::warning("camera_unfollowed", format!("the camera follows nothing and looks at {} while the player is at {}", fmt_v(target), fmt_v(p.pos)))
                        .fix("g.camera.follow(player, { distance: 9, height: 4 })"),
                );
            }
        }
    }
    let _ = GOAL;
    out
}

fn line_of(e: &crate::sim::Ent) -> String {
    e.line.map(|l| format!(" (line {l})")).unwrap_or_default()
}

pub struct CheckRun {
    pub report: Report,
    pub obs: Option<Obs>,
}

pub fn check(loader: &dyn Loader, seconds: f32) -> CheckRun {
    let label = loader.label();
    let names = Names::engine();
    let mut findings = loader.source().map(|s| static_check(s, &names)).unwrap_or_default();
    let opts = LoadOpts { seed: 1, ..LoadOpts::default() };
    let sim = match loader.load(&opts) {
        Ok(s) => s,
        Err(e) => {
            let mut r = crate::load_failure(&label, loader.source(), &e);
            findings.retain(|f| f.line.is_none() || f.line != e.line);
            findings.extend(r.findings.drain(..));
            r.findings = findings;
            r.sort();
            return CheckRun { report: r, obs: None };
        }
    };
    let obs = sim.observe();
    let world = World::read(sim.as_ref(), &obs);
    drop(sim);
    findings.extend(spawn_checks(&obs, &world));
    if let Some(src) = loader.source() {
        findings.extend(touch_static(src, &obs));
    }
    if !world.has_player {
        findings.push(
            Finding::error("no_player", "no entity is tagged `player` and none has a controller")
                .fix("g.spawn(\"hero\", { at: [0, 1, 0], control: \"platformer\", tag: \"player\" })"),
        );
    }
    let calls_win = loader.source().map(|s| s.contains(".win(") || s.contains(".laps(")).unwrap_or(true);
    if world.goals.is_empty() && !calls_win {
        findings.push(Finding::warning("no_goal", "no way to win: nothing is tagged `goal` and the script never calls g.win").fix("tag the finish `goal` and call g.win on touch, or call g.win at a score"));
    }
    let main = BotKind::for_genre(world.genre);
    let mut runs = Vec::new();
    for (i, bot) in [BotKind::Idle, main, BotKind::Explorer].iter().enumerate() {
        let spec = RunSpec { index: i, bot: *bot, skill: Skill::Good, seed: 1 + i as u64, max_time: seconds, tunables: BTreeMap::new(), overrides: BTreeMap::new() };
        runs.push(run_one(loader, &world, &spec));
    }
    let idle = &runs[0];
    if let Some((t, from, _)) = idle.fell {
        findings.push(Finding::error("falls_at_start", format!("standing still, the player falls out of the world after {:.1} s from {}: nothing holds it up", t, fmt_v(from))).at(from).fix("put a floor under the spawn point or spawn the player on top of one"));
    } else if idle.outcome == Outcome::Lost && idle.time < seconds {
        findings.push(Finding::warning("lose_at_start", format!("standing still, the player loses after {:.1} s: \"{}\"", idle.time, idle.message)));
    }
    let inp = crate::analyse::Input { world: &world, runs: &runs, main, source: loader.source(), label: &label };
    let (more, _, _) = crate::analyse::analyse(&inp);
    for f in more {
        if matches!(f.code.as_str(), "script_error" | "nan" | "script_warning" | "fell_out" | "entity_leak" | "slow_step") {
            findings.push(f);
        }
    }
    let mut r = Report {
        game: label,
        genre: world.genre.name().into(),
        bot: main.name().into(),
        goal: world.goal_text.clone(),
        runs: runs.len(),
        sim_seconds: runs.iter().map(|r| r.time).sum(),
        caps: world.caps.clone(),
        findings,
        tunables: world.tunables.clone(),
        loaded: true,
        beatable: runs.iter().any(|r| r.won()),
        ..Report::default()
    };
    r.sort();
    r.verdict = check_verdict(&r);
    CheckRun { report: r, obs: Some(obs) }
}
