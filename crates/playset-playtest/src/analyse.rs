use crate::bots::kart::Route;
use crate::bots::BotKind;
use crate::nav::Why;
use crate::report::{Finding, SkillStat};
use crate::run::{Outcome, RunResult};
use crate::skill::Skill;
use crate::world::{fmt_v, Genre, Thing, World};
use glam::Vec3;
use std::collections::BTreeMap;

pub const FLYER_SKY_S: f32 = 3.0;

pub struct Input<'a> {
    pub world: &'a World,
    pub runs: &'a [RunResult],
    pub main: BotKind,
    pub source: Option<&'a str>,
    pub label: &'a str,
}

fn src_line(source: Option<&str>, line: Option<u32>) -> Option<String> {
    let l = line?;
    let text = source?.lines().nth(l.saturating_sub(1) as usize)?;
    Some(text.trim().chars().take(100).collect())
}

fn at_line(line: Option<u32>) -> String {
    match line {
        Some(l) => format!(" (line {l})"),
        None => String::new(),
    }
}

pub fn skill_stats(runs: &[RunResult], bot: BotKind) -> Vec<SkillStat> {
    let mut out = Vec::new();
    for sk in Skill::ALL {
        let rs: Vec<&RunResult> = runs.iter().filter(|r| r.spec.bot == bot && r.spec.skill == sk).collect();
        if rs.is_empty() {
            continue;
        }
        let mut times: Vec<f32> = rs.iter().filter(|r| r.won()).map(|r| r.time).collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut losses: BTreeMap<String, usize> = BTreeMap::new();
        for r in rs.iter().filter(|r| r.outcome == Outcome::Lost) {
            *losses.entry(if r.message.is_empty() { "lost".into() } else { r.message.clone() }).or_insert(0) += 1;
        }
        let mut losses: Vec<(String, usize)> = losses.into_iter().collect();
        losses.sort_by(|a, b| b.1.cmp(&a.1));
        out.push(SkillStat {
            skill: sk.name().into(),
            runs: rs.len(),
            wins: times.len(),
            median_win_s: times.get(times.len() / 2).copied(),
            mean_progress: rs.iter().map(|r| r.progress.min(1.0)).sum::<f32>() / rs.len() as f32,
            best_progress: rs.iter().map(|r| r.progress.min(1.0)).fold(0.0, f32::max),
            losses,
            timeouts: rs.iter().filter(|r| r.outcome == Outcome::Timeout).count(),
            errors: rs.iter().filter(|r| r.outcome == Outcome::Error).count(),
            mean_score: rs.iter().map(|r| r.score).sum::<f64>() / rs.len() as f64,
        });
    }
    out
}

fn rate(stats: &[SkillStat], sk: Skill) -> Option<(usize, usize)> {
    stats.iter().find(|s| s.skill == sk.name()).map(|s| (s.wins, s.runs))
}

pub fn hint_for_error(msg: &str) -> String {
    let m = msg.to_ascii_lowercase();
    if m.contains("not a function") {
        "a name that is not a function was called: check the spelling against `playset api` (api_search)".into()
    } else if m.contains("is not defined") {
        "a variable or function is used but never declared (typo, or declared later with let/const)".into()
    } else if m.contains("cannot read property") || m.contains("cannot read properties") || m.contains("undefined") {
        "a value is undefined here: an entity that was destroyed, a missing return value, or a misspelt field".into()
    } else if m.contains("syntaxerror") || m.contains("expecting") || m.contains("unexpected") {
        "the file does not parse: look for a missing bracket, comma or quote on or just before this line".into()
    } else if m.contains("stack overflow") || m.contains("too much recursion") {
        "a function calls itself without end".into()
    } else if m.contains("interrupted") || m.contains("timeout") {
        "a loop never ends inside one tick".into()
    } else {
        String::new()
    }
}

fn cluster(points: &[(Vec3, usize)], radius: f32) -> Vec<(Vec3, Vec<usize>)> {
    let mut out: Vec<(Vec3, Vec<usize>)> = Vec::new();
    for (p, run) in points {
        if let Some(c) = out.iter_mut().find(|c| (c.0 - *p).length() < radius) {
            let n = c.1.len() as f32;
            c.0 = (c.0 * n + *p) / (n + 1.0);
            c.1.push(*run);
        } else {
            out.push((*p, vec![*run]));
        }
    }
    out.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    out
}

fn distinct(v: &[usize]) -> usize {
    let mut x = v.to_vec();
    x.sort();
    x.dedup();
    x.len()
}

fn ordinal(p: u32) -> String {
    format!("{p}{}", match (p % 10, p % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" })
}

fn race_why(world: &World, runs: &[&RunResult]) -> (Vec<String>, Option<String>, Option<&'static str>) {
    let mut why = Vec::new();
    let mut fix = None;
    let mut code = None;
    let ends: Vec<(&RunResult, &crate::run::RaceEnd)> = runs.iter().filter_map(|r| r.race_end.as_ref().map(|e| (*r, e))).collect();
    if ends.is_empty() {
        return (why, fix, code);
    }
    let laps = ends[0].1.laps;
    let racers = ends[0].1.racers;
    let need = ends[0].1.win_place;
    let finished: Vec<&(&RunResult, &crate::run::RaceEnd)> = ends.iter().filter(|(_, e)| e.player_time.is_some()).collect();
    let player_top = ends.iter().map(|(r, _)| r.player_top).fold(0.0, f32::max);
    let rival = ends.iter().filter_map(|(r, _)| r.rival_top).max_by(|a, b| a.1.total_cmp(&b.1));
    let place_word = ordinal;
    if !finished.is_empty() {
        let mut places: Vec<u32> = finished.iter().map(|(_, e)| e.place).collect();
        places.sort();
        let lost: Vec<&&(&RunResult, &crate::run::RaceEnd)> = finished.iter().filter(|(_, e)| e.place > need).collect();
        if !lost.is_empty() {
            places.retain(|p| *p > need);
            let range = if places[0] == places[places.len() - 1] { place_word(places[0]) } else { format!("{} to {}", place_word(places[0]), place_word(places[places.len() - 1])) };
            why.push(format!("in {} of {} runs the player finished all {laps} laps but placed {range} of {racers}; a win needs {}", lost.len(), ends.len(), if need == 1 { "1st".to_string() } else { format!("{} or better", place_word(need)) }));
            let pt: Vec<f32> = lost.iter().filter_map(|(_, e)| e.player_time).collect();
            let wt: Vec<f32> = lost.iter().filter_map(|(_, e)| e.winner_time).collect();
            if !pt.is_empty() && !wt.is_empty() {
                let p = pt.iter().sum::<f32>() / pt.len() as f32;
                let w = wt.iter().sum::<f32>() / wt.len() as f32;
                if p > w {
                    why.push(format!("the winner takes {w:.0} s on average, the player {p:.0} s ({:.0} % slower)", (p / w.max(0.1) - 1.0) * 100.0));
                }
            }
            code = Some("rivals_unbeatable");
        }
    } else {
        let best = ends.iter().map(|(_, e)| e.laps_done).max().unwrap_or(0);
        let limit = runs[0].spec.max_time;
        why.push(format!("no run finished the race: the best run completed {best} of {laps} laps in the {limit:.0} s limit"));
        code = Some("race_unfinished");
    }
    if let Some((id, v)) = rival {
        let cap = world.caps.as_ref().map(|c| c.top_speed).unwrap_or(player_top);
        if v > cap * 1.15 {
            let line = world.line_of(id).map(|l| format!(" (line {l})")).unwrap_or_default();
            why.push(format!("a rival{line} reaches {v:.0} m/s; the player's top speed is {cap:.0} m/s"));
            fix = Some(format!("give the rivals the player's top speed or less{line}: control: {{ type: \"kart\", topSpeed: {cap:.0} }}"));
            code = Some("rivals_too_fast");
        }
    }
    let mut falls: Vec<(Vec3, usize)> = Vec::new();
    for (i, (r, _)) in ends.iter().enumerate() {
        for (_, p) in &r.falls {
            falls.push((*p, i));
        }
    }
    if let Some(c) = cluster(&falls, 8.0).first() {
        if c.1.len() >= ends.len().max(3) {
            why.push(format!("the player dropped off the track {} times near {} ({} of {} runs) and was put back each time", c.1.len(), fmt_v(c.0), distinct(&c.1), ends.len()));
            if fix.is_none() || code == Some("race_unfinished") {
                fix = Some(format!("the track has a gap or a drop near {}: join the road there, or add walls so karts cannot leave it", fmt_v(c.0)));
            }
            if code.is_none() || code == Some("race_unfinished") {
                code = Some("track_gap");
            }
        }
    }
    if code == Some("race_unfinished") {
        let far: Vec<(Vec3, usize)> = ends.iter().enumerate().map(|(i, (r, _))| (r.progress_at, i)).collect();
        if let Some(c) = cluster(&far, 8.0).first().filter(|c| distinct(&c.1) * 3 >= ends.len()) {
            why.push(format!("{} of {} runs got no further than {}", distinct(&c.1), ends.len(), fmt_v(c.0)));
            let near = world.statics.iter().filter(|s| s.1.y > c.0.y - 0.3).min_by(|a, b| ((a.0 + a.1) * 0.5 - c.0).length().total_cmp(&((b.0 + b.1) * 0.5 - c.0).length()));
            fix = Some(match near {
                Some(s) if ((s.0 + s.1) * 0.5 - c.0).length() < 12.0 => {
                    let ctr = (s.0 + s.1) * 0.5;
                    format!("something blocks the road: move the {:.1} x {:.1} x {:.1} m solid at {} off the track", s.1.x - s.0.x, s.1.y - s.0.y, s.1.z - s.0.z, fmt_v(ctr))
                }
                _ => format!("clear the road near {}: karts cannot get past there", fmt_v(c.0)),
            });
            code = Some("track_blocked");
        }
    }
    if fix.is_none() && code == Some("rivals_unbeatable") {
        fix = Some("slower rivals: g.race({ skill: [0.68, 0.82] }) (default 0.76-0.9 of top speed), or let a podium place win: g.race({ win: 3 })".into());
    }
    (why, fix, code)
}

fn race_falls(world: &World, runs: &[&RunResult]) -> Option<Finding> {
    world.race_laps?;
    let mut falls: Vec<(Vec3, usize)> = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        for (_, p) in &r.falls {
            falls.push((*p, i));
        }
    }
    let c = cluster(&falls, 8.0).into_iter().next()?;
    let k = distinct(&c.1);
    if k * 2 < runs.len().max(2) {
        return None;
    }
    Some(
        Finding::warning("off_track", format!("karts drop off the track near {} in {} of {} runs ({} times in all)", fmt_v(c.0), k, runs.len(), c.1.len()))
            .at(c.0)
            .fix("widen the road or add walls on that stretch, or ease the corner before it"),
    )
}

fn path_turn(paths: &[&[(f32, Vec3)]], at: Vec3) -> Option<(f32, f32)> {
    let mut best: Option<(f32, f32, f32)> = None;
    let mut pieces: Vec<&[(f32, Vec3)]> = Vec::new();
    for path in paths {
        let mut s = 0;
        for k in 1..path.len() {
            if (path[k].1 - path[k - 1].1).length() > 8.0 {
                pieces.push(&path[s..k]);
                s = k;
            }
        }
        pieces.push(&path[s..]);
    }
    for path in &pieces {
        let Some((i, d)) = path.iter().enumerate().map(|(i, p)| (i, xz_len(p.1 - at))).min_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
        if d > 4.0 {
            continue;
        }
        let walk = |dir: isize| -> Option<Vec3> {
            let mut k = i as isize;
            let mut acc = 0.0;
            while k + dir >= 0 && ((k + dir) as usize) < path.len() {
                acc += xz_len(path[(k + dir) as usize].1 - path[k as usize].1);
                k += dir;
                if acc >= 9.0 {
                    return Some(path[k as usize].1);
                }
            }
            None
        };
        let (Some(a), Some(b)) = (walk(-1), walk(1)) else { continue };
        let p = path[i].1;
        let d1 = Vec3::new(p.x - a.x, 0.0, p.z - a.z).normalize_or_zero();
        let d2 = Vec3::new(b.x - p.x, 0.0, b.z - p.z).normalize_or_zero();
        let turn = d1.dot(d2).clamp(-1.0, 1.0).acos().to_degrees();
        let drop = a.y - p.y;
        if best.is_none_or(|x| d < x.0) {
            best = Some((d, turn, drop));
        }
    }
    best.map(|b| (b.1, b.2))
}

fn xz_len(v: Vec3) -> f32 {
    Vec3::new(v.x, 0.0, v.z).length()
}

fn edge_falls(world: &World, runs: &[&RunResult], source: Option<&str>) -> Option<Finding> {
    if world.race_laps.is_some() {
        return None;
    }
    let mut pts: Vec<(Vec3, usize)> = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        for f in r.edge_falls.iter().filter(|f| !f.knocked) {
            pts.push((f.from, i));
        }
    }
    let all_clusters = cluster(&pts, 6.0);
    let others: Vec<String> = all_clusters
        .iter()
        .skip(1)
        .filter(|o| {
            let ids: Vec<usize> = o.1.iter().copied().filter(|i| runs[*i].spec.skill == Skill::Novice).collect();
            distinct(&ids) >= 2
        })
        .take(3)
        .map(|o| {
            let ids: Vec<usize> = o.1.iter().copied().filter(|i| runs[*i].spec.skill == Skill::Novice).collect();
            format!("{} ({} novice runs)", fmt_v(o.0), distinct(&ids))
        })
        .collect();
    let c = all_clusters.into_iter().next()?;
    let count = |sk: Skill| -> (usize, usize) {
        let ids: Vec<usize> = c.1.iter().copied().filter(|i| runs[*i].spec.skill == sk).collect();
        (distinct(&ids), runs.iter().filter(|r| r.spec.skill == sk).count())
    };
    let (nk, nn) = count(Skill::Novice);
    let (gk, gn) = count(Skill::Good);
    let (ek, en) = count(Skill::Expert);
    if nk < 2 || nk * 4 < nn {
        return None;
    }
    let here: Vec<&crate::run::EdgeFall> = runs.iter().flat_map(|r| r.edge_falls.iter()).filter(|f| !f.knocked && (f.from - c.0).length() < 6.0).collect();
    let speed = here.iter().map(|f| f.speed).sum::<f32>() / here.len().max(1) as f32;
    let mut seen: Vec<f32> = here.iter().map(|f| f.seen.unwrap_or(0.0)).collect();
    seen.sort_by(|a, b| a.total_cmp(b));
    let seen_med = seen.get(seen.len() / 2).copied().unwrap_or(0.0);
    let wins: Vec<&[(f32, Vec3)]> = runs.iter().filter(|r| r.outcome == Outcome::Won).map(|r| r.path.as_slice()).collect();
    let all: Vec<&[(f32, Vec3)]> = runs.iter().map(|r| r.path.as_slice()).collect();
    let turn = path_turn(&wins, c.0).or_else(|| path_turn(&all, c.0));
    let bend = turn.is_some_and(|t| t.0 >= 25.0);
    let feet = c.0 - Vec3::Y * 0.6;
    let ent = world.nav.surface_at(feet).map(|i| world.nav.surfaces[i].ent);
    let line = ent.and_then(|e| world.lines.get(&e).copied());
    let fdir = here.iter().fold(Vec3::ZERO, |a, f| a + f.dir).normalize_or_zero();
    let jump = world
        .nav
        .edges
        .iter()
        .flatten()
        .filter(|e| e.kind != crate::nav::Link::Walk && e.gap >= 2.0 && xz_len(e.from_pt - c.0) < 3.0)
        .filter(|e| {
            let d = e.to_pt - e.from_pt;
            Vec3::new(d.x, 0.0, d.z).normalize_or_zero().dot(fdir) > 0.8
        })
        .filter(|e| world.nav.surfaces[e.to].ent != world.nav.surfaces[e.from].ent)
        .filter(|e| world.nav.walk_dist(e.from, e.to, e.gap * 3.0 + 10.0).is_none())
        .map(|e| e.gap)
        .fold(None, |m: Option<f32>, g| Some(m.map_or(g, |m| m.min(g))));
    if let Some(gap) = jump {
        let mut f = Finding::warning(
            "falls_here",
            format!("a first-timer misses the jump near {}: {nk} of {nn} novice runs (good {gk}/{gn}, expert {ek}/{en}) leave the lip at {speed:.0} m/s and drop into the {gap:.1} m gap", fmt_v(c.0)),
        )
        .at(c.0)
        .line(line);
        if let (Some(l), Some(t)) = (line, src_line(source, line)) {
            f = f.why(format!("line {l}: {t}"));
        }
        return Some(f.fix("shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster"));
    }
    let what = if bend { "bend" } else { "edge" };
    let mut f = Finding::warning(
        "falls_here",
        format!("a first-timer falls off at the {what} near {}: {nk} of {nn} novice runs (good {gk}/{gn}, expert {ek}/{en}), leaving the track at {speed:.0} m/s", fmt_v(c.0)),
    )
    .at(c.0);
    if let Some((t, drop)) = turn {
        let mut w = format!("the course turns {t:.0} deg here");
        if drop > 1.5 {
            w.push_str(&format!(" right after a {drop:.1} m drop"));
        }
        f = f.why(w);
    }
    f = f.why(if seen_med < 0.05 {
        "the game camera does not show the edge before the marble leaves it".to_string()
    } else if seen_med < 1.5 {
        format!("the edge is on screen only {seen_med:.1} s before the marble leaves it; a first-time player needs about 0.25 s to react and more to brake")
    } else {
        format!("the edge is on screen {seen_med:.1} s before the marble leaves it, but a first-timer arrives too fast to turn")
    });
    if !others.is_empty() {
        f = f.why(format!("first-timers also fall near {}", others.join(", ")));
    }
    if let (Some(l), Some(t)) = (line, src_line(source, line)) {
        f = f.why(format!("line {l}: {t}"));
    }
    let mut fix = if bend { "widen this bend or add a rail on its outside".to_string() } else { "add a rail or a lip on this edge, or widen the track".to_string() };
    if turn.is_some_and(|t| t.1 > 1.5) {
        fix.push_str(", or flatten the drop before it so players arrive slower");
    }
    if seen_med < 0.8 {
        fix.push_str("; raise the follow camera (g.camera.follow(player, { height })) so the turn shows earlier");
    }
    f = f.line(line).fix(fix);
    Some(f)
}

fn who(r: &RunResult) -> String {
    format!("{} {}, seed {}", r.spec.skill.name(), r.spec.bot.name(), r.spec.seed)
}

pub fn why_text(w: &Why, thing: &str, pos: Vec3, world: &World) -> (String, Option<(f32, f32)>) {
    let caps = world.caps.as_ref();
    let jh = caps.map(|c| c.jump_height).unwrap_or(0.0);
    let body = caps.map(|c| c.body_height).unwrap_or(1.8);
    match w {
        Why::TooHigh { floor, above, need_jump } => (
            format!(
                "{thing} at {} is {:.1} m above the floor at {}; the player reaches {:.1} m (jump {:.1} m + body {:.1} m)",
                fmt_v(pos),
                above,
                fmt_v(*floor),
                jh + body,
                jh,
                body
            ),
            Some((*need_jump, jh)),
        ),
        Why::TooFar { from, to, gap, rise, need_jump } => {
            let reach = caps.map(|c| c.reach(*rise) * 0.9).unwrap_or(0.0);
            let txt = if *rise > jh {
                format!(
                    "{thing} at {} sits on a ledge {:.1} m above the nearest reachable floor at {}; max jump is {:.1} m",
                    fmt_v(pos),
                    rise,
                    fmt_v(*from),
                    jh
                )
            } else {
                format!(
                    "{thing} at {}: the jump from {} to {} is a {:.1} m gap{}; the player clears {:.1} m at that height (jump {:.1} m)",
                    fmt_v(pos),
                    fmt_v(*from),
                    fmt_v(*to),
                    gap,
                    if rise.abs() > 0.3 { format!(" and {:+.1} m up", rise) } else { String::new() },
                    reach,
                    jh
                )
            };
            (txt, Some((*need_jump, jh)))
        }
        Why::NoFloor { nearest, dist, above } => (
            format!(
                "{thing} at {} floats {:.1} m from the nearest reachable floor at {} ({:+.1} m height); nothing to stand on near it",
                fmt_v(pos),
                dist,
                fmt_v(*nearest),
                above
            ),
            None,
        ),
    }
}

fn explain(world: &World, t: &Thing) -> Option<Why> {
    let caps = world.caps.as_ref()?;
    let feet = Vec3::new(world.start.x, world.start.y - world.player_half.y, world.start.z);
    let s = world.nav.surface_at(feet).or_else(|| world.nav.nearest_surface(feet))?;
    let touch = world.nav.touch_set(t.pos, t.half, world.player_half, caps);
    let reach = world.nav.reachable(s);
    if touch.iter().any(|&x| reach[x]) {
        return None;
    }
    world.nav.explain(s, t.pos, t.half, world.player_half, caps)
}

pub fn geometric_unreachable(world: &World, t: &Thing) -> Option<Why> {
    if !matches!(world.genre, Genre::Platformer | Genre::Marble) {
        return None;
    }
    explain(world, t)
}

pub fn analyse(inp: &Input) -> (Vec<Finding>, Vec<SkillStat>, bool) {
    let world = inp.world;
    let runs = inp.runs;
    let mut out: Vec<Finding> = Vec::new();
    let main_runs: Vec<&RunResult> = runs.iter().filter(|r| r.spec.bot == inp.main).collect();
    let stats = skill_stats(runs, inp.main);

    let mut errors: BTreeMap<(String, Option<u32>), Vec<&RunResult>> = BTreeMap::new();
    for r in runs.iter().filter(|r| r.outcome == Outcome::Error) {
        if let Some(e) = &r.error {
            errors.entry((e.message.clone(), e.line)).or_default().push(r);
        }
    }
    for ((msg, line), rs) in &errors {
        let e = rs[0].error.as_ref().unwrap();
        let mut f = Finding::error("script_error", format!("{msg} at {} in {} of {} runs, first after {:.1} s ({})", e.at(), rs.len(), runs.len(), rs[0].time, who(rs[0]))).line(*line);
        if let Some(t) = src_line(inp.source, *line) {
            f = f.why(format!("line {}: {}", line.unwrap_or(0), t));
        }
        let h = if e.hint.is_empty() { hint_for_error(msg) } else { e.hint.clone() };
        if !h.is_empty() {
            f = f.fix(h);
        }
        out.push(f);
    }
    if let Some(r) = runs.iter().find(|r| r.nan.is_some()) {
        let (t, what) = r.nan.clone().unwrap();
        out.push(Finding::error("nan", format!("{what} became NaN after {t:.1} s ({})", who(r))).fix("look for a division by zero or a normalised zero vector in onUpdate; set positions only to finite numbers"));
    }
    let mut seen_warn = Vec::new();
    for r in runs {
        for w in &r.warnings {
            if !seen_warn.contains(w) {
                seen_warn.push(w.clone());
                out.push(Finding::warning("script_warning", format!("{}{}", w.message, at_line(w.line))).line(w.line));
            }
        }
    }

    let error_runs = runs.iter().filter(|r| r.outcome == Outcome::Error).count();
    if error_runs * 2 > runs.len() {
        out.push(Finding::info("hidden", format!("{} of {} runs stopped on a script error, so win rates, pickups and boredom are not judged until it is fixed", error_runs, runs.len())));
        out.sort_by_key(|f| f.severity);
        let stats = skill_stats(runs, inp.main);
        return (out, stats, runs.iter().any(|r| r.won()));
    }
    if !world.has_player && world.genre != Genre::Pointer {
        out.push(
            Finding::error("no_player", "no entity is tagged `player` and none has a controller, so no bot can play")
                .fix("spawn the player with a controller and the tag, e.g. g.spawn(\"hero\", { at: [0, 1, 0], control: \"platformer\", tag: \"player\" })"),
        );
    }
    let calls_win = world.race_laps.is_some() || inp.source.map(|s| s.contains("g.win(") || s.contains(".win(") || s.contains(".laps(") || s.contains(".race(")).unwrap_or(true);
    let won_any = runs.iter().any(|r| r.won());
    if world.goals.is_empty() && !calls_win && !won_any {
        out.push(Finding::warning("no_goal", "no way to win: nothing is tagged `goal` and the script never calls g.win").fix("tag the finish `goal` and call g.win when the player touches it, or call g.win when a score or wave is reached"));
    }

    let main_wins = main_runs.iter().filter(|r| r.won()).count();
    let can_win = !world.goals.is_empty() || calls_win;
    let beatable = main_wins > 0 || runs.iter().any(|r| r.won());
    if !beatable && can_win && !main_runs.is_empty() && world.has_player {
        let best = main_runs.iter().max_by(|a, b| a.progress.partial_cmp(&b.progress).unwrap()).unwrap();
        let race = world.race_laps.is_some();
        let finish = main_runs.iter().filter_map(|r| r.race_end.as_ref().filter(|e| e.player_time.is_some()).map(|e| (e.place, e.racers, *r))).min_by_key(|x| x.0);
        let head = match finish {
            Some((p, n, r)) if race => format!("no bot won the race in {} runs; best finish {} of {n} ({})", main_runs.len(), ordinal(p), who(r)),
            _ if race => format!("no bot finished the race in {} runs; best progress {:.0} % ({}) at {}", main_runs.len(), best.progress.min(1.0) * 100.0, who(best), fmt_v(best.progress_at)),
            _ => format!("no bot won in {} runs; best progress {:.0} % ({}) at {}", main_runs.len(), best.progress.min(1.0) * 100.0, who(best), fmt_v(best.progress_at)),
        };
        let mut f = Finding::error("unbeatable", head).at(best.progress_at);
        if race {
            let (why, fix, code) = race_why(world, &main_runs);
            if let Some(c) = code {
                f.code = c.into();
            }
            for w in why {
                f = f.why(w);
            }
            if let Some(x) = fix {
                f = f.fix(x);
            }
        }
        for g in &world.goals {
            if let Some(w) = geometric_unreachable(world, g) {
                let (txt, need) = why_text(&w, &g.name, g.pos, world);
                f = f.why(txt);
                if let Some((n, m)) = need {
                    f = f.needs(n, m);
                }
                f = f.fix(fix_text(&w, g, world));
            }
        }
        let mut gave: Vec<(Vec3, usize)> = Vec::new();
        for (i, r) in main_runs.iter().enumerate() {
            for g in &r.gave_up {
                if world.goals.iter().any(|x| x.id == g.target) {
                    gave.push((g.at, i));
                }
            }
        }
        if let Some(c) = cluster(&gave, 3.0).first() {
            f = f.why(format!("{} of {} runs gave up on the goal near {}", distinct(&c.1), main_runs.len(), fmt_v(c.0)));
        }
        let losses: Vec<&&RunResult> = main_runs.iter().filter(|r| r.outcome == Outcome::Lost).collect();
        if losses.len() * 2 > main_runs.len() && !race {
            let mut by: BTreeMap<&str, usize> = BTreeMap::new();
            for r in &losses {
                *by.entry(r.message.as_str()).or_insert(0) += 1;
            }
            let top = by.iter().max_by_key(|x| x.1).unwrap();
            f = f.why(format!("{} of {} runs lost: \"{}\" ({}x)", losses.len(), main_runs.len(), top.0, top.1));
        }
        let timeouts = main_runs.iter().filter(|r| r.outcome == Outcome::Timeout).count();
        if timeouts * 2 > main_runs.len() && !race {
            f = f.why(format!("{} of {} runs ran out the {:.0} s limit without winning or losing", timeouts, main_runs.len(), main_runs[0].spec.max_time));
        }
        out.push(f);
    }

    if beatable {
        let nov = rate(&stats, Skill::Novice);
        let exp = rate(&stats, Skill::Expert);
        let good = rate(&stats, Skill::Good);
        if let (Some((nw, nr)), Some((ew, er))) = (nov, exp) {
            let nrate = nw as f32 / nr.max(1) as f32;
            let erate = ew as f32 / er.max(1) as f32;
            let race_fix = world.race_laps.is_some().then(|| race_why(world, &main_runs)).and_then(|w| w.1);
            if erate < 0.5 {
                let mut f = Finding::warning("too_hard", format!("even the expert bot wins only {ew}/{er}; novice {nw}/{nr}")).fix(race_fix.clone().unwrap_or_else(|| "make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value".into()));
                if world.race_laps.is_some() {
                    for w in race_why(world, &main_runs).0 {
                        f = f.why(w);
                    }
                }
                out.push(f);
            } else if nrate < 0.2 {
                let fix = if world.race_laps.is_some() {
                    "slower rivals for everyone: g.race({ skill: [0.68, 0.82] }) (default 0.76-0.9 of top speed), or let a podium place win: g.race({ win: 3 })".to_string()
                } else if world.genre == Genre::Pointer {
                    "aim for novice 40-80 %: targets that stay up longer, fewer at once, bigger click areas or more time; see the sweep lines if the game declares g.tune values".to_string()
                } else {
                    "aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values".to_string()
                };
                out.push(Finding::warning("too_hard", format!("novice wins {nw}/{nr} while expert wins {ew}/{er}: a first-time player will not finish")).fix(fix));
            }
            let damage_any = main_runs.iter().any(|r| !r.damage.is_empty() || !r.edge_falls.is_empty() || r.outcome == Outcome::Lost);
            let gw = good.map(|g| g.0 == g.1).unwrap_or(true);
            if nw == nr && ew == er && gw && !damage_any {
                let med = stats.iter().find(|s| s.skill == "novice").and_then(|s| s.median_win_s).unwrap_or(0.0);
                let fix = match world.genre {
                    Genre::Kart if world.race_laps.is_some() => "faster rivals: g.race({ skill: [0.92, 1.0] }), or a tighter track with more corners",
                    Genre::Kart => "add a lap time limit (g.countdown(secs, () => g.lose(\"Too slow\"))), make rivals able to win (g.lose when a rival finishes first), or tighten the track; sweep a g.tune value to find where novice drops to ~70 %",
                    Genre::TwinStick | Genre::TopDown => "make enemies faster, more numerous or able to shoot, or add a timer; sweep a g.tune value to find where novice drops to ~70 %",
                    Genre::Pointer => "shorten the time limit or make targets smaller or faster; sweep a g.tune value to find where novice drops to ~70 %",
                    _ => "add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %",
                };
                out.push(Finding::warning("too_easy", format!("every run won, novice included ({nw}/{nr}, median {med:.0} s), and no run took damage or lost: nothing threatens the player")).fix(fix));
            }
        }
    }

    let mut taken: BTreeMap<u32, Vec<Skill>> = BTreeMap::new();
    for r in runs {
        for id in &r.pickups_taken {
            taken.entry(*id).or_default().push(r.spec.skill);
        }
    }
    let mut unreachable_n = 0;
    for p in &world.pickups {
        if taken.contains_key(&p.id) {
            if let Some(v) = taken.get(&p.id) {
                if v.iter().all(|s| *s == Skill::Expert) && runs.iter().any(|r| r.spec.skill == Skill::Novice) {
                    out.push(Finding::info("expert_only", format!("{} at {} was only taken by the expert bot{}", p.name, p.at(), p.spawned())).at(p.pos).line(p.line));
                }
            }
            continue;
        }
        if let Some(w) = geometric_unreachable(world, p) {
            unreachable_n += 1;
            if unreachable_n > 6 {
                continue;
            }
            let (txt, need) = why_text(&w, &p.name, p.pos, world);
            let mut f = Finding::warning("unreachable", txt).at(p.pos).line(p.line);
            if let Some((n, m)) = need {
                f = f.needs(n, m);
            }
            f = f.fix(fix_text(&w, p, world));
            out.push(f);
        } else if !runs.is_empty() && world.genre != Genre::Pointer {
            let mut closest = f32::MAX;
            let mut where_at = Vec3::ZERO;
            let mut n = 0;
            for r in runs {
                for g in &r.gave_up {
                    if g.target == p.id {
                        n += 1;
                        if g.closest < closest {
                            closest = g.closest;
                            where_at = g.at;
                        }
                    }
                }
            }
            let mut f = Finding::warning("never_taken", format!("{} at {} was never taken in {} runs{}", p.name, p.at(), runs.len(), p.spawned())).at(p.pos).line(p.line);
            if n > 0 {
                f = f.why(format!("bots tried {n} times and gave up after 8 s without getting closer; closest {:.1} m, last seen at {}", closest, fmt_v(where_at)));
            }
            out.push(f.fix("check that touching it is handled (onTouch with its tag) and that the path to it is clear"));
        }
    }
    if unreachable_n > 6 {
        out.push(Finding::warning("unreachable", format!("{} more pickups are out of reach (same reasons)", unreachable_n - 6)));
    }

    let mut stuck: Vec<(Vec3, usize)> = Vec::new();
    let played = runs.iter().filter(|r| r.spec.bot != BotKind::Explorer).count();
    for (i, r) in runs.iter().enumerate() {
        if r.spec.bot == BotKind::Explorer {
            continue;
        }
        for s in &r.stuck {
            stuck.push((s.at, i));
        }
    }
    for c in cluster(&stuck, 2.5).iter().take(3) {
        let n = distinct(&c.1);
        if n < 2 && runs.len() > 3 {
            continue;
        }
        let mean: f32 = c.1.iter().flat_map(|&i| runs[i].stuck.iter().filter(|s| (s.at - c.0).length() < 2.5).map(|s| s.len)).sum::<f32>() / c.1.len() as f32;
        let near = world.statics.iter().filter(|s| s.1.y > c.0.y - 0.5).min_by(|a, b| {
            let da = ((a.0 + a.1) * 0.5 - c.0).length();
            let db = ((b.0 + b.1) * 0.5 - c.0).length();
            da.partial_cmp(&db).unwrap()
        });
        let mut f = Finding::warning("stuck", format!("players get stuck at {}: {} of {} runs pushed for {:.1} s on average without moving 1 m", fmt_v(c.0), n, played, mean)).at(c.0);
        if let Some(s) = near {
            let centre = (s.0 + s.1) * 0.5;
            f = f.why(format!("nearest solid: a {:.1} x {:.1} x {:.1} m block at {}", s.1.x - s.0.x, s.1.y - s.0.y, s.1.z - s.0.z, fmt_v(centre)));
        }
        out.push(f.fix("widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)"));
    }

    if beatable {
        if let Some(f) = race_falls(world, &main_runs) {
            out.push(f);
        }
    }
    if let Some(f) = edge_falls(world, &main_runs, inp.source) {
        out.push(f);
    }
    let fell: Vec<&RunResult> = runs.iter().filter(|r| r.fell.is_some()).collect();
    if !fell.is_empty() {
        let (t, from, at) = fell[0].fell.unwrap();
        out.push(
            Finding::warning("fell_out", format!("the player fell out of the world without losing in {} of {} runs: off the edge near {} at {:.1} s, still falling at y {:.0}", fell.len(), runs.len(), fmt_v(from), t, at.y))
                .at(from)
                .fix("lose or respawn below the level: g.onUpdate(() => { if (player.pos[1] < -10) g.lose(\"fell\") }), or put walls or a floor there"),
        );
    }

    let mut loss_pts: BTreeMap<String, Vec<(Vec3, usize)>> = BTreeMap::new();
    let mut total_losses = 0;
    for (i, r) in runs.iter().enumerate() {
        if r.outcome == Outcome::Lost && r.race_end.is_none() {
            total_losses += 1;
            loss_pts.entry(r.message.clone()).or_default().push((r.loss_at.unwrap_or(r.progress_at), i));
        }
    }
    for (msg, pts) in &loss_pts {
        for c in cluster(pts, 3.0).iter().take(2) {
            if c.1.len() < 2 || c.1.len() * 4 < total_losses {
                continue;
            }
            let times: Vec<f32> = c.1.iter().map(|&i| runs[i].time).collect();
            let mean_t = times.iter().sum::<f32>() / times.len() as f32;
            out.push(
                Finding::info("loss_cluster", format!("{} of {} losses \"{}\" within 3 m of {}, after {:.0} s on average", c.1.len(), total_losses, if msg.is_empty() { "lost" } else { msg }, fmt_v(c.0), mean_t))
                    .at(c.0),
            );
        }
    }

    if !main_runs.is_empty() {
        let mut q: Vec<&RunResult> = main_runs.iter().copied().filter(|r| r.fell.is_none()).collect();
        if q.is_empty() {
            q = main_runs.clone();
        }
        q.sort_by(|a, b| b.quiet.len.partial_cmp(&a.quiet.len).unwrap());
        let worst = q[0];
        let mut lens: Vec<f32> = q.iter().map(|r| r.quiet.len).collect();
        lens.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = lens[lens.len() / 2];
        let race = world.race_laps.is_some();
        if median >= 20.0 || (worst.quiet.len >= 35.0 && !race) {
            out.push(
                Finding::warning("boring", if world.race_laps.is_some() {
                    format!("{:.0} s racing alone: no overtake, lap, boost or rival within {:.0} m along the track ({}, from {:.0} s near {}); median longest lonely stretch {:.0} s", worst.quiet.len, crate::run::CLOSE_GAP_M, who(worst), worst.quiet.start, fmt_v(worst.quiet.at), median)
                } else {
                    format!("{:.0} s without a score, pickup, hit or checkpoint ({}, from {:.0} s near {}); median longest quiet stretch {:.0} s", worst.quiet.len, who(worst), worst.quiet.start, fmt_v(worst.quiet.at), median)
                })
                    .at(worst.quiet.at)
                    .fix(if world.race_laps.is_some() {
                        "keep the pack closer: narrow the rivals' skill range toward the player's pace with g.race({ skill: [lo, hi] }) (default 0.76-0.9 of top speed), or race fewer laps"
                    } else {
                        "put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch"
                    }),
            );
        }
        let idle: f32 = main_runs.iter().map(|r| r.idle_time / r.time.max(0.1)).sum::<f32>() / main_runs.len() as f32;
        let mean_t: f32 = main_runs.iter().map(|r| r.time).sum::<f32>() / main_runs.len() as f32;
        if idle > 0.5 && mean_t > 15.0 && !matches!(world.genre, Genre::Pointer | Genre::TwinStick) {
            out.push(Finding::info("idle", format!("the player stands still {:.0} % of the time on average (waiting for something?)", idle * 100.0)));
        }
    }

    let mut wave_reach: BTreeMap<u32, (usize, usize)> = BTreeMap::new();
    for r in &main_runs {
        let reached = r.waves.iter().map(|w| w.0).max();
        for w in &r.waves {
            wave_reach.entry(w.0).or_insert((0, 0)).0 += 1;
        }
        if r.outcome == Outcome::Lost {
            if let Some(w) = reached {
                wave_reach.entry(w).or_insert((0, 0)).1 += 1;
            }
        }
    }
    if wave_reach.len() >= 2 {
        let parts: Vec<String> = wave_reach.iter().map(|(w, (n, l))| format!("wave {w}: {l}/{n} lost")).collect();
        out.push(Finding::info("difficulty", parts.join(", ")));
        let mut prev = 0.0;
        for (w, (n, l)) in &wave_reach {
            let r = *l as f32 / (*n).max(1) as f32;
            if *n >= 3 && r - prev > 0.5 {
                out.push(Finding::warning("difficulty_spike", format!("wave {w} ends {l} of the {n} runs that reach it; the wave before ends {:.0} %", prev * 100.0)).fix(format!("ease wave {w} (fewer or slower enemies) or ramp the waves before it")));
            }
            prev = r;
        }
    }

    if !world.enemies.is_empty() && !main_runs.is_empty() && world.genre != Genre::Pointer {
        let min = main_runs.iter().filter_map(|r| r.enemy_min_dist).fold(f32::MAX, f32::min);
        let damaged = main_runs.iter().any(|r| !r.damage.is_empty() || r.outcome == Outcome::Lost);
        if min > 1.5 && min < f32::MAX && !damaged {
            let first = &world.enemies[0];
            out.push(
                Finding::warning("enemies_never_reach", format!("enemies never reach the player: the closest any of {} enemies came was {:.1} m over {} runs, and no run took damage", world.enemies.len(), min, main_runs.len()))
                    .why(format!("first enemy: {} at {}{}", first.name, first.at(), first.spawned()))
                    .fix("give enemies a chase AI with a speed near the player's, or check walls between them and the player"),
            );
        }
    }

    if world.genre == Genre::Kart {
        if let (Some(c), true) = (world.caps.as_ref(), world.route().len() >= 3) {
            let closed = world.track.as_ref().map(|t| t.closed).unwrap_or(false);
            let route = Route::new(world.route(), closed);
            let half_w = world.track.as_ref().map(|t| t.width * 0.5).unwrap_or(3.0);
            let mut s = 0.0;
            let mut corners: Vec<(f32, f32)> = Vec::new();
            while s < route.len {
                let r = route.radius(s, 2.5);
                if r + half_w < c.min_turn_radius {
                    if let Some(l) = corners.iter_mut().find(|x| (route.at(s) - route.at(x.1)).length() < c.min_turn_radius * 1.5) {
                        if r < route.radius(l.1, 2.5) {
                            l.1 = s;
                        }
                    } else {
                        corners.push((s, s));
                    }
                }
                s += 1.0;
            }
            for (_, cs) in corners.iter().take(3) {
                let r = route.radius(*cs, 2.5);
                let p = route.at(*cs);
                let crashes = runs.iter().filter(|x| x.stuck.iter().any(|st| (st.at - p).length() < 8.0) || x.gave_up.iter().any(|g| (g.at - p).length() < 8.0)).count();
                let main_wins = main_runs.iter().filter(|x| x.won()).count();
                let sev = if main_wins * 2 >= main_runs.len().max(1) { crate::report::Severity::Warning } else { crate::report::Severity::Error };
                let mut f = Finding::new(
                    sev,
                    "impossible_corner",
                    format!(
                        "the corner at {} has a {:.1} m radius on the centre line ({:.1} m using the full width); the kart turns no tighter than {:.1} m",
                        fmt_v(p),
                        r,
                        r + half_w,
                        c.min_turn_radius
                    ),
                )
                .at(p)
                .needs(c.min_turn_radius, r + half_w);
                if crashes > 0 {
                    f = f.why(format!("{crashes} of {} runs got stuck within 8 m of it", runs.len()));
                }
                if sev == crate::report::Severity::Warning {
                    f = f.why(format!("bots still finish ({main_wins} of {} runs) by scraping the wall, which a player feels as a crash", main_runs.len()));
                }
                let turn_needed = c.top_speed / (r + half_w).max(0.5);
                out.push(f.fix(format!("open the corner to a radius of at least {:.1} m, widen the track there, or raise the kart's turn to {:.1}", c.min_turn_radius - half_w + 0.5, turn_needed)));
            }
            let mut tight: Vec<(Vec3, f32)> = Vec::new();
            let omega = c.top_speed / c.min_turn_radius.max(0.5);
            let mut s = 0.0;
            while s < route.len {
                let r = route.radius(s, 2.5);
                let v = omega * r;
                if v < c.top_speed * 0.5 && r + half_w >= c.min_turn_radius && tight.last().is_none_or(|t| (t.0 - route.at(s)).length() > 10.0) {
                    tight.push((route.at(s), v));
                }
                s += 2.0;
            }
            if !tight.is_empty() {
                let parts: Vec<String> = tight.iter().take(4).map(|t| format!("{} at {:.0} m/s", fmt_v(t.0), t.1)).collect();
                out.push(Finding::info("corners", format!("{} corners need braking below half of top speed ({:.0} m/s): {}", tight.len(), c.top_speed, parts.join(", "))));
            }
        }
    }

    let longest = runs.iter().max_by_key(|r| r.total_counts.len());
    if let Some(r) = longest {
        if r.total_counts.len() >= 20 {
            for (name, series) in &r.counts {
                let n = series.len();
                let start = series[n / 4] as f32;
                let end = *series.last().unwrap() as f32;
                let rising = series.windows(2).filter(|w| w[1] >= w[0]).count() as f32 / (n - 1) as f32;
                let secs = n as f32 - 1.0;
                if end > 60.0 && end > start * 3.0 + 10.0 && rising > 0.85 {
                    out.push(
                        Finding::warning("entity_leak", format!("\"{}\" entities keep piling up: {:.0} at {:.0} s, {:.0} at {:.0} s ({:.1} per second, {})", name, start, n as f32 / 4.0, end, secs, (end - start) / (secs * 0.75), who(r)))
                            .fix(format!("destroy \"{name}\" entities when they are done (out of the arena, after a few seconds, or on hit)")),
                    );
                }
            }
        }
    }

    let steps: u64 = runs.iter().map(|r| r.steps).sum();
    if steps > 0 {
        let mean = runs.iter().map(|r| r.step_us_mean as f64 * r.steps as f64).sum::<f64>() / steps as f64;
        let max = runs.iter().map(|r| r.step_us_max).fold(0.0, f32::max);
        if mean > 4000.0 {
            out.push(Finding::warning("slow_step", format!("a simulation step costs {:.1} ms on average (worst {:.0} ms); a browser frame has 16.7 ms for physics, script and drawing together", mean / 1000.0, max / 1000.0)).fix("fewer dynamic bodies or less work per onUpdate; avoid spawning in every tick"));
        }
    }
    let launched: Vec<&RunResult> = runs.iter().filter(|r| r.launch.is_some()).collect();
    if let Some(r) = launched.iter().max_by(|a, b| a.launch.unwrap().2.total_cmp(&b.launch.unwrap().2)) {
        let (t, p, vy, hit) = r.launch.unwrap();
        let mut f = Finding::warning("launched", format!("the player shoots up at {vy:.0} m/s in {} of {} runs: at {t:.1} s ({}) near {}; no jump is that fast, so a body pushed it out", launched.len(), runs.len(), who(r), fmt_v(p))).at(p);
        if let Some(h) = hit.filter(|h| t - h < 2.0) {
            f = f.why(format!("it was hit {:.1} s before", t - h));
        }
        out.push(f.fix("watch it with run_steps on that seed; this is usually an engine physics problem (an overlap pushed apart too hard), so report the game, seed and time"));
    }
    for (kind, code) in [("inside", "camera_inside"), ("close", "camera_inside"), ("sky", "camera_sky")] {
        let flyer = world.genre == Genre::Flyer && kind == "sky";
        let hit: Vec<(&RunResult, &crate::run::CamIssue)> = runs.iter().filter(|r| !flyer || r.spec.bot != BotKind::Explorer).filter_map(|r| r.camera.iter().filter(|c| c.kind == kind && (!flyer || c.len >= FLYER_SKY_S)).max_by(|a, b| a.len.total_cmp(&b.len)).map(|c| (r, c))).collect();
        let Some((r, c)) = hit.iter().max_by(|a, b| a.1.len.total_cmp(&b.1.len)).copied() else { continue };
        let keys = if c.keys.is_empty() { String::new() } else { format!(", {}", c.keys) };
        let f = if kind == "inside" {
            Finding::warning(code, format!("the camera goes inside the {} in {} of {} runs, so the frame is black or one colour: {:.1} s from {:.1} s ({}{keys}), player at {}, camera at {}", c.what, hit.len(), runs.len(), c.len, c.start, who(r), fmt_v(c.player), fmt_v(c.eye)))
                .fix(format!("move the camera or the {} so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player", c.what))
        } else if kind == "close" {
            Finding::warning(code, format!("the camera comes within {:.1} m of the player's head in {} of {} runs, so the frame is filled by the player's own model: {:.1} s from {:.1} s ({}{keys}), player at {}, camera at {}", c.dist, hit.len(), runs.len(), c.len, c.start, who(r), fmt_v(c.player), fmt_v(c.eye)))
                .why(if c.what == "pulled" { "a solid between the player and the camera pulled the camera in toward the player's head" } else { "the camera's own distance and height put it at the player's head" })
                .fix(if c.what == "pulled" { "keep tall solids at least the camera distance away from where the player walks, or follow with more height and a shorter distance (g.camera.follow(player, { distance, height })) so the camera looks over them" } else { "follow from further away, e.g. g.camera.follow(player, { distance: 7, height: 3 })" })
        } else {
            let falling = r.fell.is_some_and(|(t, _, _)| (t - c.start).abs() < 3.0) || c.player.y < world.floor_y - 2.0;
            let launched = r.launch.is_some_and(|l| l.0 <= c.start + 0.5);
            let mut f = Finding::warning(code, format!("the camera shows only sky in {} of {} runs: {:.1} s from {:.1} s ({}), player at {}, camera at {}", hit.len(), runs.len(), c.len, c.start, who(r), fmt_v(c.player), fmt_v(c.eye)));
            if launched {
                f = f.why(format!("the player had been launched upward at {:.0} m/s (see launched)", r.launch.unwrap().2)).fix("fix the launch first (see the launched finding)");
            } else if falling {
                f = f.why("the player was falling out of the level while the camera followed").fix("lose or respawn as soon as the player drops below the level, e.g. g.onUpdate(() => { if (player.pos[1] < -10) g.lose(\"Fell\") })");
            } else {
                f = f.fix("aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view");
            }
            f
        };
        out.push(f.at(c.player));
    }
    let blocked: Vec<Vec3> = out.iter().filter(|f| f.code == "track_blocked").filter_map(|f| f.at).collect();
    if world.race_laps.is_some() && !blocked.is_empty() {
        out.retain(|f| f.code != "stuck" || !f.at.is_some_and(|a| blocked.iter().any(|b| (*b - a).length() < 10.0)));
    }
    out.sort_by_key(|f| f.severity);
    (out, stats, beatable)
}

pub fn fix_text(w: &Why, t: &Thing, world: &World) -> String {
    let caps = world.caps.as_ref();
    let jh = caps.map(|c| c.jump_height).unwrap_or(0.0);
    let line = |id: u32| world.line_of(id).map(|l| format!(" (line {l})")).unwrap_or_default();
    match w {
        Why::TooHigh { above, need_jump, .. } => {
            let reach = caps.map(|c| c.touch_height()).unwrap_or(0.0);
            let lower_by = above - reach + 0.2;
            format!("lower the {}{} by {:.1} m to y {:.1}, or raise jump_height to {:.1}", t.name, at_line(t.line), lower_by, t.pos.y - lower_by, need_jump + 0.1)
        }
        Why::TooFar { from, to, gap, rise, need_jump } => {
            let plat = world.static_under(*to).map(|(id, c, _)| format!("the platform at {}{}", fmt_v(c), line(id))).unwrap_or_else(|| format!("the floor at {}", fmt_v(*to)));
            if *rise > jh {
                format!("lower {} by {:.1} m, or add a step between {} and {}; or raise jump_height to {:.1}", plat, rise - jh * 0.9, fmt_v(*from), fmt_v(*to), need_jump + 0.1)
            } else {
                let reach = caps.map(|c| c.reach(*rise) * 0.9).unwrap_or(0.0);
                format!("move {} {:.1} m closer to {} (gap {:.1} m, clear {:.1} m), or add a platform in the middle; or raise jump_height to {:.1}", plat, gap - reach + 0.3, fmt_v(*from), gap, reach, need_jump + 0.1)
            }
        }
        Why::NoFloor { nearest, .. } => format!("put a platform under the {}{} or move it next to the floor at {}", t.name, at_line(t.line), fmt_v(*nearest)),
    }
}
