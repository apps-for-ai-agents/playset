use crate::nav::{Grid, Nav};
use crate::sim::{Body, Ent, Obs, Sim, Track, Tunable};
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
        let goals = things(GOAL);
        let enemies = things(ENEMY);
        let hazards = things(HAZARD);
        let checkpoints = things(CHECKPOINT);
        let interactables = things(INTERACT);
        let spots = things(SPOT);
        let targets = things(TARGET);
        let mut genre = player.as_ref().and_then(|p| p.controller.as_ref()).map(genre_of).unwrap_or(Genre::Unknown);
        if genre == Genre::Unknown && (!spots.is_empty() || !targets.is_empty()) {
            genre = Genre::Pointer;
        }
        if genre == Genre::TopDown && !enemies.is_empty() && interactables.is_empty() {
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
        let floor_y = statics.iter().map(|s| s.1.y).fold(f32::MAX, f32::min);
        let floor_y = if floor_y == f32::MAX { 0.0 } else { floor_y };
        let nav = Nav::build(&statics, caps.as_ref(), player_half);
        let grid = Grid::build(&statics, (lo, hi), player_half, floor_y);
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
