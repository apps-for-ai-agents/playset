use crate::sim::{Ent, Obs};
use crate::skill::{Rng, SkillParams};
use crate::world::{Genre, World, ENEMY, GOAL, PICKUP};
use glam::Vec3;
use playset_scene::Input;
use serde::{Deserialize, Serialize};

pub mod flyer;
pub mod kart;
pub mod marble;
pub mod monkey;
pub mod platformer;
pub mod pointer;
pub mod topdown;
pub mod twinstick;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BotKind {
    Platformer,
    Kart,
    Marble,
    TwinStick,
    TopDown,
    Pointer,
    Explorer,
    Script,
    Idle,
    Flyer,
}

impl BotKind {
    pub const NAMES: &'static [&'static str] = &["platformer", "kart", "marble", "twinstick", "topdown", "pointer", "flyer", "explorer", "script", "idle"];
    pub fn name(self) -> &'static str {
        match self {
            BotKind::Platformer => "platformer",
            BotKind::Kart => "kart",
            BotKind::Marble => "marble",
            BotKind::TwinStick => "twinstick",
            BotKind::TopDown => "topdown",
            BotKind::Pointer => "pointer",
            BotKind::Flyer => "flyer",
            BotKind::Explorer => "explorer",
            BotKind::Script => "script",
            BotKind::Idle => "idle",
        }
    }
    pub fn parse(s: &str) -> Option<BotKind> {
        Some(match s {
            "platformer" | "platform" => BotKind::Platformer,
            "kart" | "racer" | "car" => BotKind::Kart,
            "marble" | "ball" | "roll" => BotKind::Marble,
            "twinstick" | "twin-stick" | "shooter" | "arena" => BotKind::TwinStick,
            "topdown" | "top-down" | "interact" | "adventure" => BotKind::TopDown,
            "pointer" | "click" | "td" | "tower" => BotKind::Pointer,
            "flyer" | "plane" | "fly" => BotKind::Flyer,
            "explorer" | "monkey" | "random" => BotKind::Explorer,
            "script" | "g.bot" | "game" => BotKind::Script,
            "idle" | "none" => BotKind::Idle,
            _ => return None,
        })
    }
    pub fn for_genre(g: Genre) -> BotKind {
        match g {
            Genre::Platformer => BotKind::Platformer,
            Genre::Kart => BotKind::Kart,
            Genre::Marble => BotKind::Marble,
            Genre::TwinStick => BotKind::TwinStick,
            Genre::TopDown => BotKind::TopDown,
            Genre::Flyer => BotKind::Flyer,
            Genre::Pointer => BotKind::Pointer,
            Genre::Unknown => BotKind::Explorer,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GiveUp {
    pub target: u32,
    pub name: String,
    pub target_pos: Vec3,
    pub at: Vec3,
    pub time: f32,
    pub closest: f32,
}

pub struct Ctx {
    pub rng: Rng,
    pub skill: SkillParams,
    pub dt: f32,
    pub gave_up: Vec<GiveUp>,
    pub jumps: u32,
}

pub trait Bot {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input;
}

pub fn make(kind: BotKind) -> Box<dyn Bot> {
    match kind {
        BotKind::Platformer => Box::new(platformer::Platformer::new(false)),
        BotKind::Marble => Box::new(marble::Marble::default()),
        BotKind::Kart => Box::new(kart::Kart::default()),
        BotKind::TwinStick => Box::new(twinstick::TwinStick::default()),
        BotKind::TopDown => Box::new(topdown::TopDown::default()),
        BotKind::Pointer => Box::new(pointer::Pointer::default()),
        BotKind::Flyer => Box::new(flyer::Flyer::default()),
        BotKind::Explorer => Box::new(monkey::Monkey::default()),
        BotKind::Script | BotKind::Idle => Box::new(Idle),
    }
}

pub struct Idle;
impl Bot for Idle {
    fn act(&mut self, _: &Obs, _: &World, _: &mut Ctx) -> Input {
        Input::default()
    }
}

pub fn xz(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

pub fn alive_targets<'a>(obs: &'a Obs, gave_up: &'a [u32]) -> impl Iterator<Item = &'a Ent> + 'a {
    let pid = obs.player;
    obs.entities.iter().filter(move |e| Some(e.id) != pid && e.has_any(PICKUP) && !gave_up.contains(&e.id))
}

pub fn goals<'a>(obs: &'a Obs) -> impl Iterator<Item = &'a Ent> + 'a {
    let pid = obs.player;
    let tagged = |e: &Ent| e.tags.iter().any(|t| GOAL.contains(&t.as_str()));
    let any_tagged = obs.entities.iter().any(|e| Some(e.id) != pid && tagged(e));
    obs.entities.iter().filter(move |e| Some(e.id) != pid && if any_tagged { tagged(e) } else { e.has_any(GOAL) })
}

pub fn enemies<'a>(obs: &'a Obs) -> impl Iterator<Item = &'a Ent> + 'a {
    let pid = obs.player;
    obs.entities.iter().filter(move |e| Some(e.id) != pid && e.has_any(ENEMY))
}

pub fn in_view(cam: &playset_scene::Camera, p: Vec3, margin: f32) -> bool {
    let eye = Vec3::from(cam.eye);
    let fwd = (Vec3::from(cam.target) - eye).normalize_or(Vec3::Z);
    let right = fwd.cross(Vec3::from(cam.up)).normalize_or(Vec3::X);
    let up = right.cross(fwd);
    let d = p - eye;
    let z = d.dot(fwd);
    if z < 0.5 {
        return false;
    }
    let th = (cam.fov_y * 0.5).tan();
    let tw = th * 16.0 / 9.0;
    (d.dot(right) / z).abs() <= tw * (1.0 - margin) && (d.dot(up) / z).abs() <= th * (1.0 - margin)
}

pub fn rotate_y(v: Vec3, ang: f32) -> Vec3 {
    let (s, c) = ang.sin_cos();
    Vec3::new(v.x * c - v.z * s, v.y, v.x * s + v.z * c)
}

pub struct Progress {
    pub target: Option<u32>,
    pub since: f32,
    pub best: f32,
    pub best_at: f32,
}

impl Progress {
    pub fn new() -> Progress {
        Progress { target: None, since: 0.0, best: f32::MAX, best_at: 0.0 }
    }
    pub fn set(&mut self, id: Option<u32>, now: f32) {
        if self.target != id {
            self.target = id;
            self.since = now;
            self.best = f32::MAX;
            self.best_at = now;
        }
    }
    pub fn update(&mut self, dist: f32, now: f32) -> f32 {
        if dist < self.best - 0.25 {
            self.best = dist;
            self.best_at = now;
        }
        now - self.best_at
    }
}

impl Default for Progress {
    fn default() -> Self {
        Progress::new()
    }
}
