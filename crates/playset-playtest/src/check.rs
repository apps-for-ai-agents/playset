use crate::bots::BotKind;
use crate::media::{patch_median, Image};
use crate::report::{Finding, Report};
use crate::run::{run_one, Outcome, RunSpec};
use crate::sim::{Body, LoadOpts, Loader, Obs};
use glam::Vec3;
use playset_scene::Input;
use crate::skill::Skill;
use crate::world::{fmt_v, World, GOAL};
use std::collections::BTreeMap;

pub fn g_api() -> &'static [&'static str] {
    static API: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    API.get_or_init(|| {
        let mut out: Vec<&'static str> = Vec::new();
        let mut inside = false;
        for line in playset_script::PRELUDE.lines() {
            let t = line.trim_start();
            let indent = line.len() - t.len();
            if indent == 2 {
                if inside {
                    break;
                }
                inside = t.starts_with("const g = {");
                continue;
            }
            if !inside || indent != 4 {
                continue;
            }
            let t = t.strip_prefix("get ").or_else(|| t.strip_prefix("set ")).unwrap_or(t);
            let end = t.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).unwrap_or(t.len());
            let name = &t[..end];
            if !name.is_empty() && !out.contains(&name) {
                out.push(name);
            }
        }
        out
    })
}

pub const CONTROLLERS: &[&str] = &["platformer", "kart", "marble", "twinstick", "topdown", "flyer"];
pub const AIS: &[&str] = &["chase", "patrol", "wander", "path", "turret", "racer", "flee", "follow"];
pub fn spawn_opts() -> Vec<&'static str> {
    let mut v = playset_core::spawn::SPAWN_OPTS.to_vec();
    v.extend(["data", "prefab", "type", "model"]);
    v
}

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
            skies: playset_core::SKIES.to_vec(),
            colors: playset_scene::presets::NAMED_COLORS.iter().map(|c| c.0).chain(playset_core::val::TOY_PALETTE.iter().map(|c| c.0)).chain(playset_core::val::CSS_COLORS.iter().map(|c| c.0)).collect(),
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

pub fn user_models(source: &str) -> Vec<String> {
    let mut v = Vec::new();
    for raw in source.lines() {
        let line = strip_comment(raw);
        let mut from = 0;
        while let Some(p) = line[from..].find(".model(") {
            let at = from + p + 7;
            if let Some(name) = string_arg(&line[at..]) {
                if !v.contains(&name) {
                    v.push(name);
                }
            }
            from = at;
        }
    }
    v
}

pub fn static_check(source: &str, names: &Names) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();
    let models = user_models(source);
    let spawn_known = spawn_opts();
    let mut prefabs = names.prefabs.clone();
    prefabs.extend(models.iter().map(|m| m.as_str()));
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
        for (pat, kind, list) in [("g.spawn(", "prefab", &prefabs), ("g.sfx(", "sfx", &names.sfx), ("g.music(", "music", &names.music), ("g.fx(", "fx", &names.fx)] {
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
                if !name.starts_with('#') && !name.starts_with("rgb") && playset_core::Val::Str(name.clone()).color().is_none() {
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
                if !id.is_empty() && !g_api().contains(&id.as_str()) {
                    if let Some(m) = did_you_mean(&id, g_api()) {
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
                            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !spawn_known.contains(&k.as_str()) {
                                if let Some(m) = did_you_mean(&k, &spawn_known) {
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

pub fn walk_camera(loader: &dyn Loader, secs: f32) -> Vec<Finding> {
    let mut out = Vec::new();
    let h = std::f32::consts::FRAC_1_SQRT_2;
    for (key, name, dir) in [("S", "back toward the camera", [0.0, -1.0]), ("A", "left", [-1.0, 0.0]), ("D", "right", [1.0, 0.0]), ("W", "forward", [0.0, 1.0]), ("S+A", "back and left", [-h, -h]), ("S+D", "back and right", [h, -h])] {
        let Ok(mut sim) = loader.load(&LoadOpts { seed: 1, ..LoadOpts::default() }) else { return out };
        let input = Input { move_dir: dir, ..Input::default() };
        let steps = (secs * 60.0) as u32;
        let mut open: [Option<(f32, f32, Vec3, Vec3, String)>; 3] = [None, None, None];
        let mut found: Option<(usize, f32, f32, Vec3, Vec3, String)> = None;
        let mut launched: Option<(f32, Vec3, f32)> = None;
        for step in 0..steps {
            if sim.step(&input).is_err() {
                break;
            }
            if step % 6 != 0 {
                continue;
            }
            let Some(p) = sim.camera_probe() else { return out };
            let obs = sim.observe();
            let now = obs.time;
            let pp = obs.player_ent().map(|e| e.pos).unwrap_or(Vec3::ZERO);
            if obs.player_ent().is_some_and(|e| e.vel.y > crate::run::LAUNCH_VY) && launched.is_none() {
                launched = Some((now, pp, obs.player_ent().map(|e| e.vel.y).unwrap_or(0.0)));
            }
            for (k, on) in [(0usize, p.inside.is_some()), (1, p.sky && p.inside.is_none()), (2, p.close.is_some() && p.inside.is_none())] {
                let what = if k == 2 { format!("{:.1}", p.close.unwrap_or(0.0)) } else { p.inside.clone().unwrap_or_default() };
                match (on, &mut open[k]) {
                    (true, None) => open[k] = Some((now, now, pp, p.eye, what)),
                    (true, Some(o)) => {
                        o.1 = now;
                        if k == 2 && what < o.4 {
                            o.4 = what;
                            o.2 = pp;
                            o.3 = p.eye;
                        }
                    }
                    (false, Some(_)) => {
                        let o = open[k].take().unwrap();
                        if o.1 - o.0 >= crate::run::CAM_MIN_S && found.is_none() {
                            found = Some((k, o.0, o.1, o.2, o.3, o.4));
                        }
                    }
                    (false, None) => {}
                }
            }
            if obs.won || obs.lost {
                break;
            }
        }
        for k in 0..3 {
            if let Some(o) = open[k].take() {
                if o.1 - o.0 >= crate::run::CAM_MIN_S && found.is_none() {
                    found = Some((k, o.0, o.1, o.2, o.3, o.4));
                }
            }
        }
        if let Some((k, a, b, pp, eye, what)) = found {
            let f = if k == 0 {
                Finding::warning("camera_inside", format!("holding {key} ({name}) from the start puts the camera inside the {what} for {:.1} s from {:.1} s, so the frame is black: player at {}, camera at {}", b - a, a, fmt_v(pp), fmt_v(eye)))
                    .fix(format!("move the camera or the {what} so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player"))
            } else if k == 2 {
                Finding::warning("camera_inside", format!("holding {key} ({name}) from the start brings the camera within {what} m of the player's head for {:.1} s from {:.1} s, so the frame is filled by the player's own model: player at {}, camera at {}", b - a, a, fmt_v(pp), fmt_v(eye)))
                    .fix("keep tall solids at least the camera distance away from where the player walks, or follow with more height and a shorter distance (g.camera.follow(player, { distance, height })) so the camera looks over them")
            } else if let Some((lt, lp, vy)) = launched.filter(|l| l.0 <= a + 0.5) {
                Finding::warning("launched", format!("holding {key} ({name}) from the start, the player shoots up at {vy:.0} m/s at {lt:.1} s near {} and the camera then shows only sky; no jump is that fast, so a body pushed it out", fmt_v(lp)))
                    .fix(format!("watch it with run_steps (inputs \"{key}180\"); this is usually an engine physics problem (an overlap pushed apart too hard), so report the game and the time"))
                    .why(format!("only sky in view for {:.1} s from {:.1} s, player at {}", b - a, a, fmt_v(pp)))
            } else {
                Finding::warning("camera_sky", format!("holding {key} ({name}) from the start leaves only sky in view for {:.1} s from {:.1} s: player at {}, camera at {}", b - a, a, fmt_v(pp), fmt_v(eye)))
                    .fix("lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground")
            };
            if !out.iter().any(|x: &Finding| x.code == f.code) {
                out.push(f.at(pp));
            }
        }
        if out.len() >= 2 {
            break;
        }
    }
    out
}

pub const OVERSHOOT_PAST_M: f32 = 15.0;
pub const OVERSHOOT_RUNS_ON_S: f32 = 6.0;

pub fn overshoot_probe(loader: &dyn Loader, world: &World, secs: f32) -> Option<Finding> {
    if world.genre != crate::world::Genre::Flyer {
        return None;
    }
    let goal = world.goals.first()?;
    let start = world.start;
    let axis = Vec3::new(goal.pos.x - start.x, 0.0, goal.pos.z - start.z).normalize_or_zero();
    if axis == Vec3::ZERO {
        return None;
    }
    let goal_along = (goal.pos - start).dot(axis);
    let side_r = goal.half.x.max(goal.half.z) + 6.0;
    for side in [1.0f32, -1.0] {
        let Ok(mut sim) = loader.load(&LoadOpts { seed: 1, ..LoadOpts::default() }) else { return None };
        let lateral = axis.cross(Vec3::Y) * side;
        let beside = goal.pos + lateral * side_r;
        let mut passed: Option<(f32, Vec3)> = None;
        let steps = (secs * 60.0) as u32;
        let mut input = Input::default();
        for step in 0..steps {
            if sim.step(&input).is_err() {
                break;
            }
            if step % 3 != 0 {
                continue;
            }
            let obs = sim.observe();
            if obs.won || obs.lost {
                break;
            }
            let Some(p) = obs.player_ent() else { break };
            let along = (p.pos - start).dot(axis);
            let target = if along < goal_along { beside } else { beside + axis * 400.0 };
            let to = Vec3::new(target.x - p.pos.x, 0.0, target.z - p.pos.z).normalize_or_zero();
            let fwd = if p.vel.length_squared() > 0.5 { p.vel } else { p.fwd };
            let fwd = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
            let mut diff = to.x.atan2(to.z) - fwd.x.atan2(fwd.z);
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            input = Input { move_dir: [(-diff * 3.0).clamp(-1.0, 1.0), ((target.y - p.pos.y) * 0.25).clamp(-1.0, 1.0)], jump: true, ..Input::default() };
            if along > goal_along + goal.half.z.max(goal.half.x) + OVERSHOOT_PAST_M && passed.is_none() {
                passed = Some((obs.time, p.pos));
            }
            if let Some((t, at)) = passed {
                if obs.time - t >= OVERSHOOT_RUNS_ON_S {
                    let beyond = along - goal_along;
                    return Some(
                        Finding::warning("goal_overshoot", format!("flying on past the {} (boost held, passing {:.0} m to its side), the player is {:.0} m beyond it at {:.1} s and the game is still running: nothing ends the run, turns the player back or shows the way back", goal.name, side_r, beyond, obs.time))
                            .at(at)
                            .line(goal.line)
                            .fix("when the player passes the goal, end the run (g.lose(\"You missed the station\")) or turn them back with a visible guide, or make the goal a gate wider than the route so passing it counts"),
                    );
                }
            }
        }
    }
    None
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

pub const PLAYFIELD_DARK_LUMA: f32 = 0.07;
pub const IDLE_CHECK_S: f32 = 8.0;

pub fn playfield_finding(img: &Image, points: &[(f32, f32)], time: f32) -> Option<Finding> {
    let luma = patch_median(img, points)?;
    if luma >= PLAYFIELD_DARK_LUMA {
        return None;
    }
    Some(
        Finding::warning("playfield_dark", format!("the ground around the player is nearly black at {time:.1} s: median brightness {luma:.2}, below {PLAYFIELD_DARK_LUMA:.2}"))
            .fix("use a lighter floor or ground colour, raise g.world({ ambient }) or add g.light(...) near the player"),
    )
}

pub fn spawn_checks(obs: &Obs, world: &World, ground: &dyn Fn(f32, f32, f32) -> Option<f32>, inside: &dyn Fn(Vec3, Vec3) -> Vec<u32>) -> Vec<Finding> {
    let mut out = Vec::new();
    let terrain = obs.entities.iter().any(|e| crate::world::mesh_only(&e.prefab));
    let solid = |e: &crate::sim::Ent| matches!(e.body, Body::Dynamic | Body::Kinematic);
    let movers: Vec<&crate::sim::Ent> = obs.entities.iter().filter(|e| solid(e)).collect();
    let statics: Vec<&crate::sim::Ent> = obs.entities.iter().filter(|e| e.body == Body::Static && e.half.max_element() < 2000.0 && !crate::world::mesh_only(&e.prefab) && !world.nonflat.contains(&e.id)).collect();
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
        if !world.nonflat.is_empty() && n < 6 {
            let shrink = (a.half - Vec3::splat(0.15)).max(Vec3::splat(0.05));
            if let Some(s) = inside(a.pos, shrink).into_iter().find(|id| world.nonflat.contains(id)).and_then(|id| obs.entities.iter().find(|e| e.id == id)) {
                n += 1;
                out.push(
                    Finding::warning("spawn_overlap", format!("{} at {}{} spawns inside {} at {}{}", a.label(), fmt_v(a.pos), line_of(a), s.label(), fmt_v(s.pos), line_of(s)))
                        .at(a.pos)
                        .line(a.line)
                        .fix("move it so it rests on top of the surface instead of inside it"),
                );
            }
        }
        if terrain && n < 6 {
            if let Some(g) = ground(a.pos.x, a.pos.z, a.pos.y + a.half.y + 200.0) {
                if a.bottom() < g - 0.3 {
                    n += 1;
                    out.push(
                        Finding::error("under_ground", format!("{} at {}{} spawns {:.1} m under the terrain, whose surface there is at y {:.1}", a.label(), fmt_v(a.pos), line_of(a), g - a.bottom(), g))
                            .fix(format!("spawn it at y {:.2} or higher, or leave out y so it lands on the ground", g + 0.05))
                            .at(a.pos)
                            .line(a.line),
                    );
                }
            }
        }
    }
    out
}

pub fn camera_check(obs: &Obs, world: &World) -> Vec<Finding> {
    let mut out = Vec::new();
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
    let t0 = std::time::Instant::now();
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
    let mut sim = sim;
    let obs = sim.observe();
    let mut world = World::read(sim.as_ref(), &obs);
    world.learn(loader, &opts, &obs);
    findings.extend(spawn_checks(&obs, &world, &|x, z, from| sim.ground_height(x, z, from), &|c, h| sim.static_overlap(c, h)));
    let mut later = obs.clone();
    for _ in 0..75 {
        if sim.step(&Input::default()).is_err() {
            break;
        }
        later = sim.observe();
    }
    let mut fp = Vec::new();
    let mut fe = Vec::new();
    let mut cam = None;
    let mut names: (Option<String>, Option<String>) = (None, None);
    for k in 0..180 {
        if sim.step(&Input::default()).is_err() {
            break;
        }
        if k % 15 == 14 {
            let o = sim.observe();
            if let Some(fr) = crate::framing::measure(&o, Some(sim.as_ref())) {
                if let Some(p) = fr.player {
                    fp.push(p);
                    cam = o.camera.clone();
                }
                fe.extend(fr.enemies);
                names.0 = names.0.or(fr.player_name);
                names.1 = names.1.or(fr.enemy_name);
            }
        }
    }
    drop(sim);
    findings.extend(camera_check(&later, &world));
    if world.has_player && world.race_laps.is_none() {
        let m = crate::framing::Measured { player: crate::framing::median(&fp), enemies: crate::framing::median(&fe), cam: cam.as_ref(), player_name: names.0.as_deref(), enemy_name: names.1.as_deref(), px: crate::framing::VIEW_PX };
        findings.extend(crate::framing::findings(loader, world.genre, &m));
    }
    if !world.has_player && world.genre != crate::world::Genre::Pointer {
        findings.push(
            Finding::error("no_player", "no entity is tagged `player` and none has a controller")
                .fix("g.spawn(\"hero\", { at: [0, 1, 0], control: \"platformer\", tag: \"player\" })"),
        );
    }
    let calls_win = world.race_laps.is_some() || loader.source().map(|s| s.contains(".win(") || s.contains(".laps(") || s.contains(".race(")).unwrap_or(true);
    if world.goals.is_empty() && !calls_win {
        findings.push(Finding::warning("no_goal", "no way to win: nothing is tagged `goal` and the script never calls g.win").fix("tag the finish `goal` and call g.win on touch, or call g.win at a score"));
    }
    let main = if world.race_laps.is_some() { BotKind::Script } else { BotKind::for_genre(world.genre) };
    let mut runs = Vec::new();
    for (i, bot) in [BotKind::Idle, main, BotKind::Explorer].iter().enumerate() {
        let max_time = if *bot == BotKind::Idle { seconds.max(IDLE_CHECK_S) } else { seconds };
        let spec = RunSpec { index: i, bot: *bot, skill: Skill::Good, seed: 1 + i as u64, max_time, tunables: BTreeMap::new(), overrides: BTreeMap::new() };
        runs.push(run_one(loader, &world, &spec));
    }
    if world.has_player && world.race_laps.is_none() {
        findings.extend(walk_camera(loader, seconds.min(4.0)));
    }
    if world.has_player {
        findings.extend(crate::controls::probe(loader));
    }
    let idle = &runs[0];
    if let Some((t, from, _)) = idle.fell {
        findings.push(Finding::error("falls_at_start", format!("standing still, the player falls out of the world after {:.1} s from {}: nothing holds it up", t, fmt_v(from))).at(from).fix("put a floor under the spawn point or spawn the player on top of one"));
    } else if idle.outcome == Outcome::Lost && idle.time < seconds.max(IDLE_CHECK_S) {
        findings.push(
            Finding::warning("lose_at_start", format!("standing still, the player loses after {:.1} s: \"{}\"; a first-time player reads the controls for a few seconds before touching anything", idle.time, idle.message))
                .fix("start the player facing open space along the route, and give the first seconds a grace period before damage, fuel or score losses"),
        );
    }
    if world.has_player {
        findings.extend(overshoot_probe(loader, &world, 90.0));
    }
    let inp = crate::analyse::Input { world: &world, runs: &runs, main, source: loader.source(), label: &label };
    let (more, _, _) = crate::analyse::analyse(&inp);
    for f in more {
        let dup = f.code.starts_with("camera_") && findings.iter().any(|x| x.code == f.code);
        if matches!(f.code.as_str(), "script_error" | "nan" | "script_warning" | "fell_out" | "entity_leak" | "slow_step" | "camera_inside" | "camera_sky" | "launched") && !dup {
            findings.push(f);
        }
    }
    let mut r = Report {
        game: label,
        genre: world.genre.name().into(),
        bot: if world.race_laps.is_some() && main == BotKind::Script { "racing line".into() } else { main.name().into() },
        goal: world.goal_text.clone(),
        runs: runs.len(),
        sim_seconds: runs.iter().map(|r| r.time).sum(),
        wall_ms: t0.elapsed().as_secs_f32() * 1000.0,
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
