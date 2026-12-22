use glam::Vec3;
use playset_physics::ControllerDesc;
use playset_scene::{Camera, Input};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Body {
    None,
    Static,
    Dynamic,
    Kinematic,
    Sensor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ent {
    pub id: u32,
    pub prefab: String,
    pub tags: Vec<String>,
    pub pos: Vec3,
    pub vel: Vec3,
    pub fwd: Vec3,
    pub half: Vec3,
    pub body: Body,
    pub controller: Option<ControllerDesc>,
    pub ai: Option<String>,
    pub grounded: bool,
    pub health: Option<f32>,
    pub line: Option<u32>,
}

impl Ent {
    pub fn new(id: u32, prefab: &str, pos: Vec3, half: Vec3, body: Body) -> Ent {
        Ent {
            id,
            prefab: prefab.to_string(),
            tags: Vec::new(),
            pos,
            vel: Vec3::ZERO,
            fwd: Vec3::NEG_Z,
            half,
            body,
            controller: None,
            ai: None,
            grounded: false,
            health: None,
            line: None,
        }
    }
    pub fn tag(mut self, t: &str) -> Ent {
        self.tags.push(t.to_string());
        self
    }
    pub fn has(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }
    pub fn has_any(&self, ts: &[&str]) -> bool {
        ts.iter().any(|t| self.has(t)) || ts.contains(&self.prefab.as_str())
    }
    pub fn bottom(&self) -> f32 {
        self.pos.y - self.half.y
    }
    pub fn top(&self) -> f32 {
        self.pos.y + self.half.y
    }
    pub fn label(&self) -> String {
        let name = self.tags.first().cloned().unwrap_or_else(|| self.prefab.clone());
        if name.is_empty() {
            format!("entity {}", self.id)
        } else {
            name
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    Touch { a: u32, b: u32 },
    Spawned { id: u32 },
    Destroyed { id: u32 },
    Score { delta: f64, total: f64 },
    Hit { target: u32, amount: f32 },
    Died { id: u32 },
    Checkpoint { index: u32 },
    Wave { n: u32 },
    Metric { name: String, value: f64 },
    Interact { id: u32 },
    Win { message: String },
    Lose { message: String },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Obs {
    pub frame: u64,
    pub time: f32,
    pub won: bool,
    pub lost: bool,
    pub message: String,
    pub score: f64,
    pub health: Option<f32>,
    pub lives: Option<f32>,
    pub wave: Option<u32>,
    pub player: Option<u32>,
    pub camera_follow: Option<u32>,
    pub camera: Option<Camera>,
    pub entities: Vec<Ent>,
    pub events: Vec<Event>,
}

impl Obs {
    pub fn ent(&self, id: u32) -> Option<&Ent> {
        self.entities.iter().find(|e| e.id == id)
    }
    pub fn player_ent(&self) -> Option<&Ent> {
        self.player.and_then(|id| self.ent(id))
    }
    pub fn tagged<'a>(&'a self, tags: &'a [&'a str]) -> impl Iterator<Item = &'a Ent> + 'a {
        self.entities.iter().filter(move |e| e.has_any(tags))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimError {
    pub message: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub stack: String,
}

impl SimError {
    pub fn parse(text: &str) -> SimError {
        let mut line = None;
        let mut column = None;
        for word in text.split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',') {
            let parts: Vec<&str> = word.rsplitn(3, ':').collect();
            if parts.len() >= 2 && (word.contains(".js:") || word.starts_with("<input>:") || word.starts_with("game:")) {
                let nums: Vec<Option<u32>> = parts.iter().map(|p| p.parse().ok()).collect();
                if parts.len() == 3 && nums[0].is_some() && nums[1].is_some() {
                    line = nums[1];
                    column = nums[0];
                    break;
                }
                if nums[0].is_some() {
                    line = nums[0];
                    break;
                }
            }
        }
        if line.is_none() {
            if let Some(i) = text.find("line ") {
                let digits: String = text[i + 5..].chars().take_while(|c| c.is_ascii_digit()).collect();
                line = digits.parse().ok();
            }
        }
        let message = text.lines().next().unwrap_or("").trim().to_string();
        SimError { message, line, column, stack: text.to_string() }
    }
    pub fn at(&self) -> String {
        match (self.line, self.column) {
            (Some(l), Some(c)) => format!("line {l}:{c}"),
            (Some(l), None) => format!("line {l}"),
            _ => "unknown line".into(),
        }
    }
}

impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.message, self.at())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoadOpts {
    pub seed: u64,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tunable {
    pub name: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub line: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub centre: Vec<Vec3>,
    pub width: f32,
    pub closed: bool,
    pub checkpoints: Vec<Vec3>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Warning {
    pub line: Option<u32>,
    pub message: String,
}

pub trait Sim {
    fn step(&mut self, input: &Input) -> Result<(), SimError>;
    fn observe(&self) -> Obs;
    fn bot_input(&mut self) -> Option<Result<Input, SimError>> {
        None
    }
    fn tunables(&self) -> Vec<Tunable> {
        Vec::new()
    }
    fn track(&self) -> Option<Track> {
        None
    }
    fn goal_text(&self) -> Option<String> {
        None
    }
    fn warnings(&self) -> Vec<Warning> {
        Vec::new()
    }
    fn gravity(&self) -> f32 {
        9.81
    }
    fn dt(&self) -> f32 {
        1.0 / 60.0
    }
}

pub trait Loader: Sync {
    fn load(&self, opts: &LoadOpts) -> Result<Box<dyn Sim>, SimError>;
    fn label(&self) -> String;
    fn source(&self) -> Option<&str> {
        None
    }
    fn supports(&self, _key: &str) -> bool {
        false
    }
}

pub struct GameSim {
    pub game: playset_script::Game,
}

impl Sim for GameSim {
    fn step(&mut self, input: &Input) -> Result<(), SimError> {
        self.game.step(input).map_err(|e| SimError::parse(&e))
    }
    fn observe(&self) -> Obs {
        let s = self.game.status();
        let f = self.game.frame();
        Obs {
            frame: s.frame,
            time: s.time,
            won: s.won,
            lost: s.lost,
            message: s.message.clone(),
            score: s.score,
            camera: Some(f.camera),
            ..Obs::default()
        }
    }
}

pub struct GameLoader {
    pub path: String,
    pub source: String,
}

impl GameLoader {
    pub fn from_path(path: &str) -> Result<GameLoader, String> {
        let source = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Ok(GameLoader { path: path.to_string(), source })
    }
}

impl Loader for GameLoader {
    fn load(&self, opts: &LoadOpts) -> Result<Box<dyn Sim>, SimError> {
        let game = playset_script::Game::load(&self.source, opts.seed).map_err(|e| SimError::parse(&e))?;
        Ok(Box::new(GameSim { game }))
    }
    fn label(&self) -> String {
        self.path.clone()
    }
    fn source(&self) -> Option<&str> {
        Some(&self.source)
    }
}

pub fn move_input(dir: Vec3, cam: Option<&Camera>) -> [f32; 2] {
    let fwd = cam
        .map(|c| Vec3::new(c.target[0] - c.eye[0], 0.0, c.target[2] - c.eye[2]))
        .filter(|v| v.length_squared() > 1e-6)
        .map(|v| v.normalize())
        .unwrap_or(Vec3::NEG_Z);
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    let d = Vec3::new(dir.x, 0.0, dir.z);
    let l = d.length();
    if l < 1e-5 {
        return [0.0, 0.0];
    }
    let d = if l > 1.0 { d / l } else { d };
    [d.dot(right), d.dot(fwd)]
}

pub fn world_dir(m: [f32; 2], cam: Option<&Camera>) -> Vec3 {
    let fwd = cam
        .map(|c| Vec3::new(c.target[0] - c.eye[0], 0.0, c.target[2] - c.eye[2]))
        .filter(|v| v.length_squared() > 1e-6)
        .map(|v| v.normalize())
        .unwrap_or(Vec3::NEG_Z);
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    right * m[0] + fwd * m[1]
}
