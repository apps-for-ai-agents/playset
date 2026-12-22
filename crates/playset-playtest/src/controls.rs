use crate::report::Finding;
use crate::sim::{Event, LoadOpts, Loader, Obs, Sim};
use glam::Vec3;
use playset_scene::Input;
use std::collections::BTreeMap;

const HOLD_S: f32 = 0.7;
const REST_S: f32 = 0.4;
const SETTLE_MAX_S: f32 = 6.0;
const CLIMB_M: f32 = 0.5;
const JUMP_M: f32 = 0.3;
const HOP_M: f32 = 0.05;
const MOVE_M: f32 = 0.4;
const TURN_DEG: f32 = 8.0;
const SPEED_K: f32 = 0.06;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    W,
    A,
    S,
    D,
    Space,
    Shift,
    E,
    Click,
    Letter(char),
}

impl Key {
    pub fn name(&self) -> String {
        match self {
            Key::W => "W".into(),
            Key::A => "A".into(),
            Key::S => "S".into(),
            Key::D => "D".into(),
            Key::Space => "Space".into(),
            Key::Shift => "Shift".into(),
            Key::E => "E".into(),
            Key::Click => "Click".into(),
            Key::Letter(c) => c.to_ascii_uppercase().to_string(),
        }
    }

    fn press(&self, i: &mut Input) {
        match self {
            Key::W => i.move_dir[1] = 1.0,
            Key::S => i.move_dir[1] = -1.0,
            Key::A => i.move_dir[0] = -1.0,
            Key::D => i.move_dir[0] = 1.0,
            Key::Space => i.jump = true,
            Key::Shift => i.alt = true,
            Key::E => i.action = true,
            Key::Click => i.fire = true,
            Key::Letter(c) => i.keys.push(c.to_ascii_lowercase().to_string()),
        }
    }

    fn dir(&self) -> Option<[f32; 2]> {
        match self {
            Key::W => Some([0.0, 1.0]),
            Key::S => Some([0.0, -1.0]),
            Key::A => Some([-1.0, 0.0]),
            Key::D => Some([1.0, 0.0]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verb {
    Move,
    Steer,
    Climb,
    Dive,
    Jump,
    Hop,
    Boost,
    Slow,
    Gas,
    Brake,
    Fire,
    Swing,
}

impl Verb {
    fn of(word: &str) -> Option<Verb> {
        let w = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        Some(match w.as_str() {
            "move" | "moves" | "run" | "runs" | "walk" | "walks" | "roll" | "rolls" => Verb::Move,
            "steer" | "steers" | "turn" | "turns" => Verb::Steer,
            "climb" | "climbs" | "rise" | "ascend" => Verb::Climb,
            "dive" | "dives" | "descend" => Verb::Dive,
            "jump" | "jumps" => Verb::Jump,
            "hop" | "hops" => Verb::Hop,
            "boost" | "boosts" | "dash" | "dashes" | "sprint" | "turbo" => Verb::Boost,
            "slow" | "slows" => Verb::Slow,
            "gas" | "accelerate" | "throttle" => Verb::Gas,
            "brake" | "brakes" | "reverse" => Verb::Brake,
            "fire" | "fires" | "shoot" | "shoots" => Verb::Fire,
            "swing" | "swings" | "attack" | "attacks" | "slash" | "strike" => Verb::Swing,
            _ => return None,
        })
    }

    fn third(&self) -> &'static str {
        match self {
            Verb::Move => "moves",
            Verb::Steer => "steers",
            Verb::Climb => "climbs",
            Verb::Dive => "dives",
            Verb::Jump => "jumps",
            Verb::Hop => "hops",
            Verb::Boost => "boosts",
            Verb::Slow => "slows down",
            Verb::Gas => "accelerates",
            Verb::Brake => "brakes",
            Verb::Fire => "fires",
            Verb::Swing => "swings",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub key: Key,
    pub verb: Verb,
    pub text: String,
    pub from: String,
}

fn keys_of(tok: &str, lone_ok: bool) -> Option<Vec<Key>> {
    let t = tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '/');
    let lower = t.to_lowercase();
    match lower.as_str() {
        "wasd" => return Some(vec![Key::W, Key::A, Key::S, Key::D]),
        "space" | "spacebar" => return Some(vec![Key::Space]),
        "shift" => return Some(vec![Key::Shift]),
        "click" | "lmb" | "left-click" => return Some(vec![Key::Click]),
        _ => {}
    }
    if t.contains('/') {
        let parts: Vec<Option<Vec<Key>>> = t.split('/').map(|p| keys_of(p, true)).collect();
        if parts.len() >= 2 && parts.iter().all(|p| p.as_ref().is_some_and(|k| k.len() == 1)) {
            return Some(parts.into_iter().flatten().flatten().collect());
        }
        return None;
    }
    if t.chars().count() == 1 && lone_ok {
        let c = t.chars().next()?;
        if c.is_ascii_uppercase() {
            return Some(vec![match c {
                'W' => Key::W,
                'A' => Key::A,
                'S' => Key::S,
                'D' => Key::D,
                'E' => Key::E,
                c => Key::Letter(c),
            }]);
        }
    }
    None
}

pub fn claims(text: &str, from: &str) -> Vec<Claim> {
    let mut out = Vec::new();
    let mut segs: Vec<String> = Vec::new();
    for line in text.split(['\n', '·', '•', '|', ';', ',']) {
        for part in line.split("  ").flat_map(|p| p.split(" - ")).flat_map(|p| p.split(" — ")) {
            let p = part.trim();
            if !p.is_empty() {
                segs.push(p.to_string());
            }
        }
    }
    for seg in segs {
        let toks: Vec<&str> = seg.split_whitespace().collect();
        let verbs: Vec<Verb> = toks.iter().filter_map(|w| Verb::of(w)).collect();
        if verbs.is_empty() {
            continue;
        }
        let mut keys: Vec<Key> = Vec::new();
        for (i, t) in toks.iter().enumerate() {
            let prev = if i > 0 { toks[i - 1].to_lowercase() } else { String::new() };
            let lone = i == 0 || matches!(prev.as_str(), "press" | "hold" | "tap" | "with" | "use" | "key");
            if let Some(k) = keys_of(t, lone) {
                keys.extend(k);
            }
        }
        if keys.is_empty() {
            continue;
        }
        if keys.len() == verbs.len() && keys.len() > 1 {
            for (k, v) in keys.iter().zip(&verbs) {
                out.push(Claim { key: *k, verb: *v, text: seg.clone(), from: from.to_string() });
            }
        } else {
            for k in &keys {
                out.push(Claim { key: *k, verb: verbs[0], text: seg.clone(), from: from.to_string() });
            }
        }
    }
    out
}

pub fn literals(src: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let b: Vec<char> = src.chars().collect();
    let mut line = 1u32;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '\n' {
            line += 1;
        }
        if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            let start_line = line;
            let mut s = String::new();
            i += 1;
            while i < b.len() && b[i] != c {
                if b[i] == '\\' {
                    i += 1;
                }
                if i < b.len() {
                    if b[i] == '\n' {
                        line += 1;
                    }
                    s.push(b[i]);
                }
                i += 1;
            }
            if s.len() > 2 {
                out.push((start_line, s));
            }
        }
        i += 1;
    }
    out
}

#[derive(Clone, Debug, Default)]
struct Seg {
    dy: f32,
    rise: f32,
    along: f32,
    lateral: f32,
    turn: f32,
    speed0: f32,
    speed1: f32,
    mean_speed: f32,
    gain: f32,
    v0: Vec3,
    v1: Vec3,
    spawned: usize,
    swung: bool,
}

fn z(x: f32) -> f32 {
    if x.abs() < 0.05 {
        0.0
    } else {
        x
    }
}

fn heading(o: &Obs) -> Vec3 {
    let Some(p) = o.player_ent() else { return Vec3::Z };
    let f = Vec3::new(p.fwd.x, 0.0, p.fwd.z);
    if f.length() > 0.1 {
        return f.normalize();
    }
    Vec3::new(p.vel.x, 0.0, p.vel.z).normalize_or(Vec3::Z)
}

fn world_dir(o: &Obs, want: [f32; 2]) -> Vec3 {
    let mut best = (f32::MIN, Vec3::Z);
    for k in 0..32 {
        let a = k as f32 * std::f32::consts::TAU / 32.0;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let i = o.to_input(d);
        let s = i[0] * want[0] + i[1] * want[1];
        if s > best.0 {
            best = (s, d);
        }
    }
    best.1
}

struct Probe {
    sim: Box<dyn Sim>,
    texts: Vec<String>,
    hints: Vec<String>,
    home: Vec3,
    walker: bool,
}

impl Probe {
    fn start(loader: &dyn Loader) -> Option<Probe> {
        let mut sim = loader.load(&LoadOpts { seed: 1, title: true, ..LoadOpts::default() }).ok()?;
        let mut texts = Vec::new();
        let idle = Input::default();
        for _ in 0..20 {
            sim.step(&idle).ok()?;
        }
        texts.extend(sim.hud_texts());
        sim.step(&Input { jump: true, ..Input::default() }).ok()?;
        let mut t = 0.0;
        while t < SETTLE_MAX_S {
            sim.step(&idle).ok()?;
            t += 1.0 / 60.0;
            let o = sim.observe();
            let ready = !o.frozen && o.player_ent().is_some_and(|p| p.grounded || p.controller.as_ref().is_some_and(|c| matches!(c, playset_physics::ControllerDesc::Flyer { .. })));
            if t > 0.5 && ready {
                break;
            }
        }
        texts.extend(sim.hud_texts());
        let hints = sim.control_hints();
        let o = sim.observe();
        let p = o.player_ent()?;
        let walker = !matches!(p.controller, Some(playset_physics::ControllerDesc::Flyer { .. }) | Some(playset_physics::ControllerDesc::Kart { .. }) | None);
        let home = p.pos;
        Some(Probe { sim, texts, hints, home, walker })
    }

    fn go_home(&mut self) {
        if !self.walker {
            return;
        }
        for _ in 0..120 {
            let o = self.sim.observe();
            let Some(p) = o.player_ent() else { return };
            let d = Vec3::new(self.home.x - p.pos.x, 0.0, self.home.z - p.pos.z);
            if d.length() < 1.0 || o.won || o.lost {
                break;
            }
            let i = Input { move_dir: o.to_input(d.normalize()), ..Input::default() };
            if self.sim.step(&i).is_err() {
                return;
            }
        }
        for _ in 0..24 {
            if self.sim.step(&Input::default()).is_err() {
                return;
            }
        }
    }

    fn hold(&mut self, keys: &[Key]) -> Option<Seg> {
        let o0 = self.sim.observe();
        if o0.won || o0.lost {
            return None;
        }
        let p0 = o0.player_ent()?.clone();
        let fwd = heading(&o0);
        let side = Vec3::new(fwd.z, 0.0, -fwd.x);
        let mut input = Input::default();
        for k in keys {
            k.press(&mut input);
        }
        let n = (HOLD_S * 60.0) as usize;
        let rest = (REST_S * 60.0) as usize;
        let mut seg = Seg { speed0: Vec3::new(p0.vel.x, 0.0, p0.vel.z).length(), ..Seg::default() };
        let mut top = p0.pos.y;
        let mut speeds = 0.0;
        let mut end = p0.clone();
        let mut end_obs = o0.clone();
        for f in 0..n + rest {
            let i = if f < n { input.clone() } else { Input::default() };
            self.sim.step(&i).ok()?;
            let o = self.sim.observe();
            for e in &o.events {
                match e {
                    Event::Spawned { .. } if f < n + 6 => seg.spawned += 1,
                    Event::Hit { target, .. } | Event::Died { id: target } if *target == p0.id => return None,
                    _ => {}
                }
            }
            if o.weapon.as_ref().is_some_and(|w| !w.ready) && f < n {
                seg.swung = true;
            }
            let Some(p) = o.player_ent() else { return None };
            top = top.max(p.pos.y);
            if f < n {
                speeds += Vec3::new(p.vel.x, 0.0, p.vel.z).length();
                end = p.clone();
                end_obs = o.clone();
            }
            if o.won || o.lost {
                return None;
            }
        }
        let d = end.pos - p0.pos;
        seg.dy = d.y;
        seg.rise = top - p0.pos.y;
        seg.along = Vec3::new(d.x, 0.0, d.z).dot(fwd);
        seg.lateral = Vec3::new(d.x, 0.0, d.z).dot(side);
        let h1 = heading(&end_obs);
        seg.turn = fwd.cross(h1).y.atan2(fwd.dot(h1)).to_degrees();
        seg.speed1 = Vec3::new(end.vel.x, 0.0, end.vel.z).length();
        seg.mean_speed = speeds / n as f32;
        seg.gain = seg.mean_speed - seg.speed0;
        seg.v0 = Vec3::new(p0.vel.x, 0.0, p0.vel.z);
        seg.v1 = Vec3::new(end.vel.x, 0.0, end.vel.z);
        Some(seg)
    }
}

fn moved_dir(o: &Obs, key: Key, sim_before: Vec3, after: Vec3, s: &Seg) -> (f32, f32) {
    let Some(w) = key.dir() else { return (0.0, 0.0) };
    let d = world_dir(o, w);
    (Vec3::new(after.x - sim_before.x, 0.0, after.z - sim_before.z).dot(d), (s.v1 - s.v0).dot(d))
}

pub fn probe(loader: &dyn Loader) -> Vec<Finding> {
    let mut found: Vec<Claim> = Vec::new();
    let Some(mut pr) = Probe::start(loader) else { return Vec::new() };
    if pr.sim.observe().player_ent().is_none() {
        return Vec::new();
    }
    let mut reloads = 0;
    for t in &pr.hints {
        found.extend(claims(t, "the controls hint, on screen and in the browser bar"));
    }
    for t in &pr.texts {
        found.extend(claims(t, "on screen"));
    }
    if let Some(src) = loader.source() {
        for (line, s) in literals(src) {
            found.extend(claims(&s, &format!("line {line}")));
        }
    }
    let mut uniq: Vec<Claim> = Vec::new();
    for c in found {
        if !uniq.iter().any(|u| u.key == c.key && u.verb == c.verb) {
            uniq.push(c);
        }
    }
    if uniq.is_empty() {
        return Vec::new();
    }
    let mut plan: Vec<Vec<Key>> = vec![vec![], vec![Key::Space], vec![Key::Click], vec![Key::E], vec![Key::Shift], vec![Key::W], vec![Key::S], vec![Key::A], vec![Key::D], vec![Key::W], vec![Key::W, Key::Shift], vec![Key::W], vec![Key::W, Key::Space], vec![Key::W, Key::A], vec![Key::W, Key::D]];
    for c in &uniq {
        if let Key::Letter(_) = c.key {
            for p in [vec![c.key], vec![Key::W, c.key]] {
                if !plan.contains(&p) {
                    plan.push(p);
                }
            }
        }
    }
    let mut segs: BTreeMap<Vec<Key>, (Seg, f32)> = BTreeMap::new();
    let mut w_runs: Vec<Seg> = Vec::new();
    for keys in &plan {
        pr.go_home();
        let before = pr.sim.observe();
        let p0 = before.player_ent().map(|p| p.pos).unwrap_or(Vec3::ZERO);
        let mut s = pr.hold(keys);
        if s.is_none() && reloads < 3 {
            reloads += 1;
            match Probe::start(loader) {
                Some(p) => pr = p,
                None => break,
            }
            s = pr.hold(keys);
        }
        let Some(s) = s else { continue };
        let after = pr.sim.observe();
        let (mv, dv) = if keys.len() == 1 { moved_dir(&before, keys[0], p0, after.player_ent().map(|p| p.pos).unwrap_or(p0), &s) } else { (0.0, 0.0) };
        if keys == &vec![Key::W] {
            w_runs.push(s.clone());
            if w_runs.len() > 1 {
                continue;
            }
        }
        segs.insert(keys.clone(), (s, mv.max(dv * 0.4)));
    }
    let base = segs.get(&vec![]).map(|s| s.0.clone()).unwrap_or_default();
    let w = segs.get(&vec![Key::W]).map(|s| s.0.clone());
    let one = |k: Key| segs.get(&vec![k]).cloned();
    let simple = [Key::W, Key::S, Key::A, Key::D, Key::Space, Key::Shift, Key::E, Key::Click];
    let mut out = Vec::new();
    for c in &uniq {
        let Some((s, mv)) = one(c.key) else { continue };
        let k = c.key.name();
        let said = format!("the hint \"{}\" ({}) says {} {}", c.text, c.from, k, c.verb.third());
        let best = |score: &dyn Fn(&Seg, f32) -> f32| -> Option<(Key, f32)> { simple.iter().filter(|x| **x != c.key).filter_map(|x| one(*x).map(|(s, m)| (*x, score(&s, m)))).max_by(|a, b| a.1.total_cmp(&b.1)) };
        let msg: Option<String> = match c.verb {
            Verb::Climb => {
                let rel = z(s.dy - base.dy);
                (rel < CLIMB_M).then(|| {
                    let alt = best(&|s, _| s.dy - base.dy).filter(|b| b.1 >= CLIMB_M).map(|(b, v)| format!(" while {} raised it by {v:.1} m", b.name())).unwrap_or_default();
                    format!("{said}, but {k} changed the altitude by {rel:.1} m{alt}")
                })
            }
            Verb::Dive => {
                let rel = z(s.dy - base.dy);
                (rel > -CLIMB_M).then(|| {
                    let alt = best(&|s, _| base.dy - s.dy).filter(|b| b.1 >= CLIMB_M).map(|(b, v)| format!(" while {} lowered it by {v:.1} m", b.name())).unwrap_or_default();
                    format!("{said}, but {k} changed the altitude by {rel:.1} m{alt}")
                })
            }
            Verb::Jump | Verb::Hop => {
                let need = if c.verb == Verb::Hop { HOP_M } else { JUMP_M };
                let rel = s.rise - base.rise;
                (rel < need).then(|| {
                    let alt = best(&|s, _| s.rise - base.rise).filter(|b| b.1 >= need).map(|(b, v)| format!(" while {} lifted the player {v:.2} m", b.name())).unwrap_or_default();
                    format!("{said}, but {k} lifted the player {:.2} m{alt}", z(rel))
                })
            }
            Verb::Move => {
                let moves = |x: Key| one(x).is_some_and(|(s, m)| m >= MOVE_M || (s.turn - base.turn).abs() >= TURN_DEG || (s.lateral - base.lateral).abs() >= MOVE_M);
                let working = [Key::W, Key::A, Key::S, Key::D].into_iter().filter(|x| moves(*x)).count();
                (c.key.dir().is_some() && !moves(c.key) && working < 2).then(|| format!("{said}, but holding {k} for {HOLD_S} s moved the player {:.1} m that way, and only {working} of W, A, S and D moved it at all", z(mv)))
            }
            Verb::Steer => {
                let (s, base) = match (segs.get(&vec![Key::W, c.key]), &w) {
                    (Some(ws), Some(w0)) if s.mean_speed < 1.0 => (ws.0.clone(), w0.clone()),
                    _ => (s, base.clone()),
                };
                let turn = (s.turn - base.turn).abs();
                let lat = (s.lateral - base.lateral).abs();
                (turn < TURN_DEG && lat < MOVE_M).then(|| {
                    let alt = best(&|s, _| (s.turn - base.turn).abs()).filter(|b| b.1 >= TURN_DEG).map(|(b, v)| format!(" while {} turned it {v:.0} degrees", b.name())).unwrap_or_default();
                    format!("{said}, but holding {k} for {HOLD_S} s turned the player {turn:.0} degrees and moved it {lat:.1} m sideways{alt}")
                })
            }
            Verb::Gas => {
                let gain = s.speed1 - s.speed0;
                (gain < 1.0 && s.along < MOVE_M).then(|| format!("{said}, but holding {k} for {HOLD_S} s changed the speed by {gain:.1} m/s"))
            }
            Verb::Brake => {
                let drop = s.speed0 - s.speed1;
                (drop < 1.0 && s.along > -0.3).then(|| format!("{said}, but holding {k} for {HOLD_S} s at {:.1} m/s lowered the speed by {drop:.1} m/s", s.speed0))
            }
            Verb::Boost | Verb::Slow => {
                let Some((wk, _)) = segs.get(&vec![Key::W, c.key]).cloned() else { continue };
                let wgain = w_runs.iter().map(|r| r.gain).sum::<f32>() / w_runs.len().max(1) as f32;
                let wmean = w_runs.iter().map(|r| r.mean_speed).sum::<f32>() / w_runs.len().max(1) as f32;
                let need = (wmean * SPEED_K).max(0.5);
                let ok = if c.verb == Verb::Boost { wk.gain - wgain >= need } else { wgain - wk.gain >= need };
                (!ok).then(|| {
                    let other = [Key::Space, Key::Shift].into_iter().filter(|x| *x != c.key).filter_map(|x| segs.get(&vec![Key::W, x]).map(|s| (x, s.0.gain - wgain))).find(|(_, d)| if c.verb == Verb::Boost { *d >= need } else { -*d >= need });
                    let alt = other.map(|(x, d)| format!(" while W+{} changed it by {d:+.1} m/s", x.name())).unwrap_or_default();
                    format!("{said}, but W+{k} changed the speed by {:+.1} m/s more than W alone{alt}", wk.gain - wgain)
                })
            }
            Verb::Fire => (s.spawned <= base.spawned).then(|| {
                let alt = best(&|s, _| s.spawned as f32 - base.spawned as f32).filter(|b| b.1 >= 1.0).map(|(b, v)| format!(" while {} spawned {v:.0}", b.name())).unwrap_or_default();
                format!("{said}, but holding {k} for {HOLD_S} s spawned nothing{alt}")
            }),
            Verb::Swing => (!s.swung && pr.sim.observe().weapon.is_some()).then(|| {
                let alt = simple.iter().filter(|x| **x != c.key).find(|x| one(**x).is_some_and(|s| s.0.swung)).map(|b| format!(" while {} did", b.name())).unwrap_or_default();
                format!("{said}, but {k} started no swing{alt}")
            }),
        };
        if let Some(m) = msg {
            out.push(Finding::warning("controls_hint", m).fix(format!("make the hint name the key that does it, or handle {k} in the script (g.onKey or g.key)")));
        }
    }
    out
}
