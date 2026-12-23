use crate::nav::{Grid, Nav};
use crate::sim::{Body, Ent, LoadOpts, Loader, Obs, Sim, Track, Tunable};
use glam::Vec3;
use playset_physics::ControllerDesc;
use serde::{Deserialize, Serialize};

pub const PICKUP: &[&str] = &["pickup", "coin", "gem", "star", "collectible", "key", "fruit", "orb", "heart", "powerup"];
pub const GOAL: &[&str] = &["goal", "finish", "exit", "flag", "portal"];
pub const ENEMY: &[&str] = &["enemy", "monster", "slime", "zombie"];
pub const HAZARD: &[&str] = &["hazard", "spikes", "lava", "saw"];
pub const CHECKPOINT: &[&str] = &["checkpoint"];
pub const INTERACT: &[&str] = &["interact", "npc", "switch", "lever", "chest", "door", "button", "sign"];
pub const SPOT: &[&str] = &["spot", "build", "slot", "buildspot", "tower_spot", "pad"];
pub const TARGET: &[&str] = &["target", "clickable", "balloon"];

pub const MESH_ONLY: &[&str] = &["track", "curb", "start_line", "track_wall", "track_wall_body", "verge", "terrain"];

pub fn mesh_only(prefab: &str) -> bool {
    MESH_ONLY.contains(&prefab) || prefab.starts_with("track_")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Genre {
    Platformer,
    Kart,
    Marble,
    TwinStick,
    TopDown,
    Flyer,
    Pointer,
    Unknown,
}

impl Genre {
    pub fn name(self) -> &'static str {
        match self {
            Genre::Platformer => "platformer",
            Genre::Kart => "kart",
            Genre::Marble => "marble",
            Genre::TwinStick => "twinstick",
            Genre::TopDown => "topdown",
            Genre::Flyer => "flyer",
            Genre::Pointer => "pointer",
            Genre::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Caps {
    pub run_speed: f32,
    pub jump_height: f32,
    pub jump_gap: f32,
    pub gravity: f32,
    pub top_speed: f32,
    pub accel: f32,
    pub min_turn_radius: f32,
    pub body_height: f32,
    pub measured: bool,
    #[serde(skip)]
    pub reach_curve: Option<playset_physics::Reach>,
}

impl Caps {
    pub fn from_controller(c: &ControllerDesc, gravity: f32, body_height: f32) -> Caps {
        let g = gravity.max(0.1);
        let mut caps = Caps {
            run_speed: 6.0,
            jump_height: 0.0,
            jump_gap: 0.0,
            gravity: g,
            top_speed: 6.0,
            accel: 20.0,
            min_turn_radius: 0.0,
            body_height,
            measured: false,
            reach_curve: None,
        };
        match *c {
            ControllerDesc::Platformer { speed, jump_height, .. } => {
                caps.run_speed = speed;
                caps.top_speed = speed;
                caps.jump_height = jump_height;
            }
            ControllerDesc::Kart { top_speed, accel, turn, .. } => {
                caps.run_speed = top_speed;
                caps.top_speed = top_speed;
                caps.accel = accel;
                caps.min_turn_radius = if turn > 0.0 { top_speed / turn } else { 10.0 };
            }
            ControllerDesc::Marble { max_speed, jump_height, torque } => {
                caps.run_speed = max_speed;
                caps.top_speed = max_speed;
                caps.jump_height = jump_height;
                caps.accel = torque.max(1.0);
            }
            ControllerDesc::TwinStick { speed, .. } | ControllerDesc::TopDown { speed } => {
                caps.run_speed = speed;
                caps.top_speed = speed;
            }
            ControllerDesc::Flyer { speed, turn } => {
                caps.run_speed = speed;
                caps.top_speed = speed;
                caps.min_turn_radius = if turn > 0.0 { speed / turn } else { 10.0 };
            }
        }
        caps.jump_gap = caps.reach(0.0);
        caps
    }

    pub fn takeoff_speed(&self) -> f32 {
        (2.0 * self.gravity * self.jump_height.max(0.0)).sqrt()
    }

    pub fn air_time(&self, dh: f32) -> Option<f32> {
        let v0 = self.takeoff_speed();
        let disc = v0 * v0 - 2.0 * self.gravity * dh;
        if disc < 0.0 {
            return None;
        }
        Some((v0 + disc.sqrt()) / self.gravity)
    }

    pub fn reach(&self, dh: f32) -> f32 {
        if let Some(r) = &self.reach_curve {
            if dh <= 0.0 {
                return r.jump_gap.max(r.jump_distance) + (-dh) * r.run_speed * 0.25;
            }
            return r.ledge_reach(dh).unwrap_or(0.0);
        }
        let base = self.air_time(dh).unwrap_or(0.0) * self.run_speed;
        if self.measured && self.jump_gap > 0.0 {
            let t0 = self.air_time(0.0).unwrap_or(0.0) * self.run_speed;
            if t0 > 0.0 {
                return base * self.jump_gap / t0;
            }
        }
        base
    }

    pub fn touch_height(&self) -> f32 {
        self.jump_height + self.body_height
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub id: u32,
    pub pos: Vec3,
    pub half: Vec3,
    pub name: String,
    pub prefab: String,
    pub line: Option<u32>,
}

impl Thing {
    pub fn from(e: &Ent) -> Thing {
        Thing { id: e.id, pos: e.pos, half: e.half, name: e.label(), prefab: e.prefab.clone(), line: e.line }
    }
    pub fn at(&self) -> String {
        fmt_v(self.pos)
    }
    pub fn spawned(&self) -> String {
        match self.line {
            Some(l) => format!(" (spawned at line {l})"),
            None => String::new(),
        }
    }
}

pub struct World {
    pub genre: Genre,
    pub caps: Option<Caps>,
    pub start: Vec3,
    pub player_half: Vec3,
    pub player_line: Option<u32>,
    pub has_player: bool,
    pub statics: Vec<(Vec3, Vec3, u32)>,
    pub bounds: (Vec3, Vec3),
    pub floor_y: f32,
    pub ground: Option<(Vec3, Vec3)>,
    pub relief: Vec<Tile>,
    pub nav: Nav,
    pub grid: Grid,
    pub track: Option<Track>,
    pub pickups: Vec<Thing>,
    pub goals: Vec<Thing>,
    pub enemies: Vec<Thing>,
    pub hazards: Vec<Thing>,
    pub checkpoints: Vec<Thing>,
    pub interactables: Vec<Thing>,
    pub spots: Vec<Thing>,
    pub targets: Vec<Thing>,
    pub tunables: Vec<Tunable>,
    pub goal_text: Option<String>,
    pub entity_count: usize,
    pub lines: std::collections::HashMap<u32, u32>,
    pub race_laps: Option<u32>,
    pub nonflat: Vec<u32>,
    pub tiles: Vec<Tile>,
    pub movers: Vec<Mover>,
    pub touch_tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub lo: glam::Vec2,
    pub hi: glam::Vec2,
    pub top: f32,
    pub slope: f32,
    pub up: glam::Vec2,
    pub ent: u32,
    pub width: f32,
}

pub const WALKABLE_NY: f32 = 0.57;

const RELIEF_CELLS: usize = 128;
const BODY_MARGIN: f32 = 1.2;

fn relief_of(sim: &dyn Sim, obs: &Obs) -> Vec<Tile> {
    let mut out = Vec::new();
    for e in obs.entities.iter().filter(|e| e.prefab == "terrain") {
        let (lo, hi) = (e.pos - e.half, e.pos + e.half);
        let n = RELIEF_CELLS;
        let Some(samples) = sim.sample_tops(e.id, lo, hi, n, n) else { continue };
        let cell = glam::Vec2::new(hi.x - lo.x, hi.z - lo.z) / n as f32;
        for (k, hit) in samples.iter().enumerate() {
            let Some((point, _)) = hit else { continue };
            let at = glam::Vec2::new(lo.x, lo.z) + glam::Vec2::new((k % n) as f32, (k / n) as f32) * cell;
            out.push(Tile { lo: at, hi: at + cell, top: point.y, slope: 0.0, up: glam::Vec2::ZERO, ent: e.id, width: cell.min_element() });
        }
    }
    out
}

pub fn min_support(genre: Genre, half: Vec3) -> f32 {
    let w = 2.0 * half.x.min(half.z);
    if genre == Genre::Marble {
        w * 0.9
    } else {
        (w * 0.5).max(0.25)
    }
}

pub fn sample_static(sim: &dyn Sim, lo: Vec3, hi: Vec3, id: u32) -> Option<(bool, Vec<Tile>, bool)> {
    let ext = Vec3::new(hi.x - lo.x, 0.0, hi.z - lo.z);
    if ext.x <= 0.0 || ext.z <= 0.0 {
        return None;
    }
    let step = (ext.x.max(ext.z) / 16.0).clamp(0.5, 4.0).min(ext.x.min(ext.z) / 3.0).max(0.08);
    let nx = ((ext.x / step).ceil() as usize).clamp(1, 64);
    let nz = ((ext.z / step).ceil() as usize).clamp(1, 64);
    let samples = sim.sample_tops(id, lo, hi, nx, nz)?;
    let hits: Vec<&(Vec3, Vec3)> = samples.iter().flatten().collect();
    if hits.is_empty() {
        return Some((false, Vec::new(), false));
    }
    let y0 = hits[0].0.y;
    let level = hits.iter().all(|h| (h.0.y - y0).abs() < 0.03 && h.1.y > 0.995);
    let coverage = hits.len() as f32 / samples.len() as f32;
    if level && coverage >= 0.75 && (y0 - hi.y).abs() < 0.05 {
        let corners = [0, nx - 1, (nz - 1) * nx, nz * nx - 1];
        let round = nx >= 4 && nz >= 4 && corners.iter().all(|k| samples[*k].is_none());
        return Some((true, Vec::new(), round));
    }
    let (sx, sz) = (ext.x / nx as f32, ext.z / nz as f32);
    let at = |i: isize, j: isize| -> Option<&(Vec3, Vec3)> {
        if i < 0 || j < 0 || i >= nx as isize || j >= nz as isize {
            return None;
        }
        samples[j as usize * nx + i as usize].as_ref().filter(|h| h.1.y >= WALKABLE_NY)
    };
    let mut tiles = Vec::new();
    for j in 0..nz as isize {
        for i in 0..nx as isize {
            let Some(h) = at(i, j) else { continue };
            let wide = [(-1, -1), (0, -1), (-1, 0), (0, 0)].iter().any(|(a, b)| at(i + a, j + b).is_some() && at(i + a + 1, j + b).is_some() && at(i + a, j + b + 1).is_some() && at(i + a + 1, j + b + 1).is_some());
            if !wide {
                continue;
            }
            let ny = h.1.y.clamp(0.05, 1.0);
            let slope = ((1.0 / (ny * ny)) - 1.0).max(0.0).sqrt();
            let c = glam::Vec2::new(lo.x + (i as f32 + 0.5) * sx, lo.z + (j as f32 + 0.5) * sz);
            let half = glam::Vec2::new(sx * 0.5, sz * 0.5);
            let up = glam::Vec2::new(-h.1.x, -h.1.z).normalize_or_zero();
            let run = |di: isize, dj: isize| -> f32 {
                let mut n = 1;
                for sgn in [-1isize, 1] {
                    let mut k = 1;
                    while at(i + di * k * sgn, j + dj * k * sgn).is_some() {
                        n += 1;
                        k += 1;
                    }
                }
                n as f32
            };
            let width = (run(1, 0) * sx).min(run(0, 1) * sz);
            tiles.push(Tile { lo: c - half, hi: c + half, top: h.0.y, slope, up, ent: id, width });
        }
    }
    Some((false, tiles, false))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub ent: u32,
    pub half: Vec3,
    pub dt: f32,
    pub track: Vec<Vec3>,
    pub period: Option<f32>,
}

pub const SURVEY_SECONDS: f32 = 12.0;
const SURVEY_EVERY: usize = 6;

impl Mover {
    pub fn span(&self) -> f32 {
        self.dt * (self.track.len().max(1) - 1) as f32
    }
    pub fn cycle(&self) -> f32 {
        self.period.unwrap_or_else(|| self.span()).max(self.dt)
    }
    pub fn pos_at(&self, t: f32) -> Vec3 {
        let span = self.span();
        let t = match self.period {
            Some(p) if t > span => span - p + (t - span).rem_euclid(p),
            _ => t.clamp(0.0, span),
        };
        let f = t / self.dt;
        let i = (f.floor() as usize).min(self.track.len() - 1);
        let j = (i + 1).min(self.track.len() - 1);
        self.track[i].lerp(self.track[j], f - i as f32)
    }
}

fn period_of(track: &[Vec3], dt: f32) -> Option<f32> {
    let amp = track.iter().map(|p| (*p - track[0]).length()).fold(0.0f32, f32::max);
    let n = track.len();
    let err = |p: usize| -> f32 { (0..n - p).map(|i| (track[i] - track[i + p]).length()).sum::<f32>() / (n - p) as f32 };
    let tol = 0.03 * amp + 0.02;
    let mut p = 4;
    while p < n / 2 {
        let e = err(p);
        if e < tol && e <= err(p + 1) {
            return Some(p as f32 * dt);
        }
        p += 1;
    }
    None
}

pub fn mover_candidates(obs: &Obs, genre: Genre, player_half: Vec3) -> Vec<u32> {
    let support = min_support(genre, player_half);
    obs.entities
        .iter()
        .filter(|e| e.body == Body::Kinematic && Some(e.id) != obs.player && e.controller.is_none() && !e.has_any(ENEMY) && !e.has_any(HAZARD) && !e.has_any(PICKUP) && !e.has_any(GOAL))
        .filter(|e| 2.0 * e.half.x.min(e.half.z) >= support && e.half.y < 3.0)
        .map(|e| e.id)
        .collect()
}

pub fn survey_movers(loader: &dyn Loader, opts: &LoadOpts, ids: &[u32]) -> Vec<Mover> {
    if ids.is_empty() {
        return Vec::new();
    }
    let Ok(mut sim) = loader.load(opts) else { return Vec::new() };
    let first = sim.observe();
    let mut tracks: Vec<(u32, Vec3, Vec<Vec3>)> = ids.iter().filter_map(|id| first.ent(*id).map(|e| (*id, e.half, vec![e.pos]))).collect();
    let dt = SURVEY_EVERY as f32 / 60.0;
    'run: for _ in 0..(SURVEY_SECONDS / dt) as usize {
        for _ in 0..SURVEY_EVERY {
            if sim.step(&playset_scene::Input::default()).is_err() {
                break 'run;
            }
        }
        let o = sim.observe();
        for t in tracks.iter_mut() {
            let p = o.ent(t.0).map(|e| e.pos).unwrap_or(*t.2.last().unwrap_or(&Vec3::ZERO));
            t.2.push(p);
        }
    }
    tracks
        .into_iter()
        .filter(|t| t.2.len() > 8 && t.2.iter().any(|p| (*p - t.2[0]).length() > 0.3))
        .map(|(ent, half, track)| {
            let period = period_of(&track, dt);
            Mover { ent, half, dt, track, period }
        })
        .collect()
}

impl World {
    pub fn learn(&mut self, loader: &dyn Loader, opts: &LoadOpts, obs: &Obs) {
        if let Some(src) = loader.source() {
            self.touch_tags = touch_tags(src);
        }
        let ids = mover_candidates(obs, self.genre, self.player_half);
        let movers = survey_movers(loader, opts, &ids);
        if movers.is_empty() {
            return;
        }
        self.nav.add_movers(&movers, self.caps.as_ref(), self.player_half);
        self.movers = movers;
    }

    pub fn mover_top_now(&self, obs: &Obs, m: usize) -> Option<Vec3> {
        let mv = self.movers.get(m)?;
        obs.ent(mv.ent).map(|e| e.pos + Vec3::Y * mv.half.y)
    }

    pub fn standing_on(&self, obs: &Obs, feet: Vec3) -> Option<usize> {
        if self.movers.is_empty() {
            return self.nav.surface_at(feet);
        }
        let top = |m: usize| self.mover_top_now(obs, m);
        self.nav.mover_at(feet, 0.45, 0.45, &top).or_else(|| self.nav.surface_at(feet)).or_else(|| self.nav.mover_at(feet, 0.3, 1.5, &top))
    }
}

fn boundary(s: &str, at: usize) -> usize {
    (0..=at.min(s.len())).rev().find(|k| s.is_char_boundary(*k)).unwrap_or(0)
}

fn braced(s: &str) -> &str {
    let mut depth = 0i32;
    for (k, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &s[..k + 1];
                }
            }
            _ => {}
        }
    }
    s
}

pub fn handler_body(after: &str) -> &str {
    let arrow = after.find("=>");
    let func = after.find("function");
    let tail = match (arrow, func) {
        (Some(a), Some(f)) if f < a => &after[f..],
        (Some(a), _) => after[a + 2..].trim_start(),
        (None, Some(f)) => &after[f..],
        (None, None) => return &after[..boundary(after, 400)],
    };
    if tail.starts_with("function") {
        return tail.find('{').map(|o| braced(&tail[o..])).unwrap_or(tail);
    }
    if tail.starts_with('{') {
        braced(tail)
    } else {
        &tail[..tail.find('\n').unwrap_or(tail.len())]
    }
}

pub fn touch_tags(src: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = src;
    while let Some(i) = rest.find("onTouch(") {
        let after = &rest[i + 8..];
        let end = after.find(['=', '{']).unwrap_or(after.len());
        let end = boundary(after, end.min(200));
        let args = &after[..end];
        let lits: Vec<&str> = args.split('"').skip(1).step_by(2).collect();
        let body = handler_body(after);
        let harmful = ["lose(", "damage(", "kill(", "die(", "respawn("].iter().any(|k| body.contains(k));
        if let Some(t) = lits.last() {
            let t = t.to_string();
            let known = ENEMY.contains(&t.as_str()) || HAZARD.contains(&t.as_str()) || GOAL.contains(&t.as_str()) || PICKUP.contains(&t.as_str()) || CHECKPOINT.contains(&t.as_str()) || t == "player";
            if !harmful && !known && !out.contains(&t) {
                out.push(t);
            }
        }
        rest = &after[end..];
    }
    out
}

pub fn fmt_v(v: Vec3) -> String {
    format!("({:.1}, {:.1}, {:.1})", v.x, v.y, v.z)
}

fn genre_of(c: &ControllerDesc) -> Genre {
    match c {
        ControllerDesc::Platformer { .. } => Genre::Platformer,
        ControllerDesc::Kart { .. } => Genre::Kart,
        ControllerDesc::Marble { .. } => Genre::Marble,
        ControllerDesc::TwinStick { .. } => Genre::TwinStick,
        ControllerDesc::TopDown { .. } => Genre::TopDown,
        ControllerDesc::Flyer { .. } => Genre::Flyer,
    }
}

impl World {
    pub fn read(sim: &dyn Sim, obs: &Obs) -> World {
        let player = obs.player_ent().cloned().or_else(|| obs.entities.iter().find(|e| e.has("player")).cloned());
        let gravity = sim.gravity();
        let player_half = player.as_ref().map(|p| p.half).unwrap_or(Vec3::new(0.4, 0.9, 0.4));
        let caps = player.as_ref().and_then(|p| p.controller.as_ref()).map(|c| sim.capabilities(c, player_half.y * 2.0));
        let _ = gravity;
        let things = |tags: &[&str]| -> Vec<Thing> {
            obs.entities
                .iter()
                .filter(|e| Some(e.id) != player.as_ref().map(|p| p.id) && e.has_any(tags))
                .map(Thing::from)
                .collect()
        };
        let pickups = things(PICKUP);
        let tagged = obs.entities.iter().any(|e| Some(e.id) != player.as_ref().map(|p| p.id) && e.tags.iter().any(|t| GOAL.contains(&t.as_str())));
        let goals: Vec<Thing> = if tagged {
            obs.entities.iter().filter(|e| Some(e.id) != player.as_ref().map(|p| p.id) && e.tags.iter().any(|t| GOAL.contains(&t.as_str()))).map(Thing::from).collect()
        } else {
            things(GOAL)
        };
        let enemies = things(ENEMY);
        let hazards = things(HAZARD);
        let checkpoints = things(CHECKPOINT);
        let interactables = things(INTERACT);
        let spots = things(SPOT);
        let targets = things(TARGET);
        let mut genre = player.as_ref().and_then(|p| p.controller.as_ref()).map(genre_of).unwrap_or(Genre::Unknown);
        if genre == Genre::Unknown && (!spots.is_empty() || !targets.is_empty() || sim.pointer_game()) {
            genre = Genre::Pointer;
        }
        if genre == Genre::TopDown && !enemies.is_empty() && interactables.is_empty() && obs.weapon.is_none() {
            genre = Genre::TwinStick;
        }
        let statics: Vec<(Vec3, Vec3, u32)> = obs
            .entities
            .iter()
            .filter(|e| e.body == Body::Static && !e.has_any(PICKUP) && !e.has_any(GOAL) && !e.has_any(CHECKPOINT) && !mesh_only(&e.prefab))
            .map(|e| (e.pos - e.half, e.pos + e.half, e.id))
            .collect();
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for e in &obs.entities {
            if e.half.max_element() > 500.0 {
                continue;
            }
            lo = lo.min(e.pos - e.half);
            hi = hi.max(e.pos + e.half);
        }
        if lo.x > hi.x {
            lo = Vec3::splat(-10.0);
            hi = Vec3::splat(10.0);
        }
        let mut flat: Vec<(Vec3, Vec3, u32)> = Vec::new();
        let mut tiles: Vec<Tile> = Vec::new();
        let mut nonflat: Vec<u32> = Vec::new();
        let sample = statics.len() <= 600;
        let mut round: Vec<u32> = Vec::new();
        for st in &statics {
            match if sample { sample_static(sim, st.0, st.1, st.2) } else { None } {
                Some((true, _, r)) => {
                    flat.push(*st);
                    if r {
                        round.push(st.2);
                    }
                }
                None => flat.push(*st),
                Some((false, t, _)) => {
                    nonflat.push(st.2);
                    tiles.extend(t);
                }
            }
        }
        let ground = obs.entities.iter().find(|e| e.prefab == "ground").map(|e| (e.pos - e.half, e.pos + e.half));
        let relief = if genre == Genre::Flyer { relief_of(sim, obs) } else { Vec::new() };
        let floor_y = flat.iter().map(|s| s.1.y).chain(tiles.iter().map(|t| t.top)).fold(f32::MAX, f32::min);
        let floor_y = if floor_y == f32::MAX { 0.0 } else { floor_y };
        let support = min_support(genre, player_half);
        let walk_flat: Vec<(Vec3, Vec3, u32)> = flat.iter().copied().filter(|s| (s.1.x - s.0.x).min(s.1.z - s.0.z) >= support).collect();
        let walk_tiles: Vec<Tile> = tiles.iter().cloned().filter(|t| t.width >= support).collect();
        let nav = Nav::build(&walk_flat, &walk_tiles, &round, caps.as_ref(), player_half);
        let walker = genre == Genre::TopDown;
        let mut solids = flat.clone();
        let body = player_half.x.min(player_half.z) * BODY_MARGIN;
        let body_half = if walker { Vec3::new(body, player_half.y, body) } else { player_half };
        if !walker {
            solids.extend(tiles.iter().map(|t| (Vec3::new(t.lo.x, t.top - 0.3, t.lo.y), Vec3::new(t.hi.x, t.top, t.hi.y), t.ent)));
        }
        let mut grid = Grid::build(&solids, (lo, hi), body_half, floor_y, walker);
        if walker {
            for s in statics.iter().filter(|s| nonflat.contains(&s.2)) {
                grid.block_solid(s.0, s.1, s.2, body_half, floor_y, &|c, h| sim.static_overlap(c, h));
            }
        }
        World {
            genre,
            caps,
            start: player.as_ref().map(|p| p.pos).unwrap_or(Vec3::ZERO),
            player_half,
            player_line: player.as_ref().and_then(|p| p.line),
            has_player: player.is_some(),
            statics,
            bounds: (lo, hi),
            floor_y,
            ground,
            relief,
            nav,
            grid,
            track: sim.track(),
            pickups,
            goals,
            enemies,
            hazards,
            checkpoints,
            interactables,
            spots,
            targets,
            tunables: sim.tunables(),
            goal_text: sim.goal_text(),
            entity_count: obs.entities.len(),
            lines: obs.entities.iter().filter_map(|e| e.line.map(|l| (e.id, l))).collect(),
            race_laps: obs.race.as_ref().map(|r| r.laps),
            nonflat,
            tiles,
            movers: Vec::new(),
            touch_tags: Vec::new(),
        }
    }

    pub fn track_length(&self) -> f32 {
        let Some(t) = &self.track else { return 0.0 };
        let mut l: f32 = t.centre.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        if t.closed && t.centre.len() > 2 {
            l += (t.centre[0] - t.centre[t.centre.len() - 1]).length();
        }
        l
    }

    pub fn has_floor(&self) -> bool {
        self.ground.is_some() || !self.relief.is_empty()
    }

    pub fn floats(&self, lo: Vec3, hi: Vec3, clearance: f32) -> bool {
        let c = (lo + hi) * 0.5;
        let flat = self.ground.map(|g| g.1.y);
        let terrain = self.relief.iter().find(|t| c.x >= t.lo.x && c.x < t.hi.x && c.z >= t.lo.y && c.z < t.hi.y).map(|t| t.top);
        let support = match (flat, terrain) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        support.is_none_or(|s| lo.y > s + clearance)
    }

    pub fn line_of(&self, id: u32) -> Option<u32> {
        self.lines.get(&id).copied()
    }

    pub fn static_under(&self, p: Vec3) -> Option<(u32, Vec3, Vec3)> {
        self.statics
            .iter()
            .filter(|s| p.x >= s.0.x - 0.05 && p.x <= s.1.x + 0.05 && p.z >= s.0.z - 0.05 && p.z <= s.1.z + 0.05 && (s.1.y - p.y).abs() < 0.1)
            .min_by(|a, b| ((a.1 - a.0).length()).partial_cmp(&(b.1 - b.0).length()).unwrap_or(std::cmp::Ordering::Equal))
            .map(|s| (s.2, (s.0 + s.1) * 0.5, s.1 - s.0))
    }

    pub fn route(&self) -> Vec<Vec3> {
        if let Some(t) = &self.track {
            return t.centre.clone();
        }
        let mut pts: Vec<Vec3> = Vec::new();
        if !self.checkpoints.is_empty() {
            pts.extend(self.checkpoints.iter().map(|c| c.pos));
        }
        pts.extend(self.goals.iter().map(|g| g.pos));
        pts
    }
}

pub fn measured_caps(c: &ControllerDesc, gravity: f32, body_height: f32) -> Caps {
    let mut caps = Caps::from_controller(c, gravity, body_height);
    let r = playset_physics::capabilities_with(&playset_physics::Tuning::from_desc(c), gravity);
    if r.run_speed > 0.0 || r.top_speed > 0.0 {
        caps.run_speed = if r.run_speed > 0.0 { r.run_speed } else { r.top_speed };
        caps.top_speed = if r.top_speed > 0.0 { r.top_speed } else { caps.run_speed };
        if r.ledge_height > 0.0 {
            caps.jump_height = r.ledge_height;
        }
        if r.jump_gap > 0.0 {
            caps.jump_gap = r.jump_gap;
        }
        if r.accel > 0.0 {
            caps.accel = r.accel;
        }
        let turn = if r.drift_turn_radius > 0.0 { r.min_turn_radius.min(r.drift_turn_radius) } else { r.min_turn_radius };
        if turn > 0.0 {
            caps.min_turn_radius = turn;
        }
        caps.measured = true;
        caps.reach_curve = Some(r);
    }
    caps
}
