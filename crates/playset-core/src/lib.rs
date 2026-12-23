pub mod ai;
mod boost;
pub mod camera;
pub mod control;
pub mod events;
pub mod frame;
pub mod hud;
pub mod juice;
pub mod meshgen;
pub mod ops;
pub mod race;
pub mod rng;
pub mod scatter;
pub mod spawn;
pub mod terrain;
pub mod track;
pub mod tween;
pub mod val;
mod melee;
pub mod world;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use glam::{Quat, Vec3};
use playset_physics::{BodyId, ControllerDesc, PhysicsWorld};
use playset_scene::{AudioCmd, Camera, Environment, Frame, HudItem, Input, MeshData, MeshId};
use serde::{Deserialize, Serialize};

pub use playset_physics::ControllerState;
pub use val::Val;
pub use world::{BodyMode, CtrlKind, EntityId};

use camera::CamRig;
use events::{EvKind, Sub};
use hud::{HudToggles, Popup};
use juice::Juice;
use rng::Rng;
use spawn::{MeshRegistry, ModelPart};
use tween::{Timer, Tween};
use world::Store;

pub const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GameState {
    Title,
    #[default]
    Playing,
    Won,
    Lost,
}

impl GameState {
    pub fn name(self) -> &'static str {
        match self {
            GameState::Title => "title",
            GameState::Playing => "playing",
            GameState::Won => "won",
            GameState::Lost => "lost",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub frame: u64,
    pub time: f32,
    pub state: GameState,
    pub won: bool,
    pub lost: bool,
    pub message: String,
    pub score: f64,
    pub health: Option<f32>,
    pub max_health: Option<f32>,
    pub lives: i32,
    pub checkpoints: u32,
    pub restarts: u32,
    pub place: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameEvent {
    pub frame: u64,
    pub time: f32,
    pub kind: String,
    pub a: Option<u32>,
    pub b: Option<u32>,
    pub value: f64,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntityObs {
    pub id: u32,
    pub prefab: String,
    pub tags: Vec<String>,
    pub pos: [f32; 3],
    pub center: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub half_extents: [f32; 3],
    pub body: String,
    pub controller: Option<ControllerDesc>,
    pub ai: Option<String>,
    pub grounded: bool,
    pub health: Option<f32>,
    pub line: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub status: Status,
    pub player: Option<u32>,
    pub camera_follow: Option<u32>,
    pub camera_yaw: f32,
    pub camera_mode: String,
    pub entities: Vec<EntityObs>,
    pub events: Vec<GameEvent>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tunable {
    pub name: String,
    pub value: f64,
    pub default: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub line: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Warning {
    pub line: Option<u32>,
    pub message: String,
}

pub const SKIES: &[&str] = &["day", "golden", "sunset", "night", "overcast", "desert", "snow", "space", "dawn", "cave"];

fn hex_lin(hex: u32) -> [f32; 3] {
    let f = |c: u32| {
        let s = c as f32 / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    [f((hex >> 16) & 255), f((hex >> 8) & 255), f(hex & 255)]
}

pub fn env_preset(name: &str) -> Option<Environment> {
    match name {
        "golden" | "golden_hour" | "goldenhour" | "afternoon" => {
            let base = playset_scene::presets::environment("day")?;
            let d = Vec3::new(-0.551, -0.276, -0.787).normalize();
            Some(Environment {
                sky_zenith: hex_lin(0x4a7fc8),
                sky_horizon: hex_lin(0xf4d3a6),
                ground: hex_lin(0x6b8448),
                sun_dir: [d.x, d.y, d.z],
                sun_color: hex_lin(0xffc58a),
                sun_intensity: 3.7,
                ambient: 0.48,
                fog_color: hex_lin(0xeed7b8),
                fog_density: 0.0045,
                bloom: 0.32,
                saturation: 1.0,
                contrast: 1.08,
                shadow_distance: 110.0,
                ..base
            })
        }
        "day" | "noon" | "morning" => {
            let base = playset_scene::presets::environment("day")?;
            let d = Vec3::new(-0.467, -0.358, -0.809).normalize();
            Some(Environment {
                sky_zenith: hex_lin(0x3a78d0),
                sky_horizon: hex_lin(0xf3e1bd),
                ground: hex_lin(0x6b8a45),
                sun_dir: [d.x, d.y, d.z],
                sun_color: hex_lin(0xffdcae),
                sun_intensity: 3.7,
                ambient: 0.5,
                fog_color: hex_lin(0xe8dcc8),
                saturation: 1.02,
                contrast: 1.08,
                shadow_distance: 90.0,
                ..base
            })
        }
        "overcast" | "cloudy" => {
            let base = playset_scene::presets::environment("day")?;
            let d = Vec3::new(-0.415, -0.559, -0.718).normalize();
            Some(Environment {
                sky_zenith: hex_lin(0x6f94c4),
                sky_horizon: hex_lin(0xe2e1da),
                ground: hex_lin(0x6b8a45),
                sun_dir: [d.x, d.y, d.z],
                sun_color: hex_lin(0xfff0dc),
                sun_intensity: 2.5,
                ambient: 0.72,
                fog_color: hex_lin(0xdcdfdc),
                fog_density: 0.008,
                clouds: 0.85,
                contrast: 1.06,
                ..base
            })
        }
        "dawn" | "sunrise" => {
            let base = playset_scene::presets::environment("day")?;
            let d = Vec3::new(0.621, -0.259, -0.740).normalize();
            Some(Environment {
                sky_zenith: hex_lin(0x5a77c6),
                sky_horizon: hex_lin(0xf7c8ae),
                ground: hex_lin(0x6b8448),
                sun_dir: [d.x, d.y, d.z],
                sun_color: hex_lin(0xffc79c),
                sun_intensity: 3.5,
                ambient: 0.5,
                fog_color: hex_lin(0xf0d0c0),
                fog_density: 0.0045,
                bloom: 0.34,
                contrast: 1.08,
                shadow_distance: 110.0,
                ..base
            })
        }
        _ => playset_scene::presets::environment(name),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackInfo {
    pub centreline: Vec<[f32; 3]>,
    pub width: f32,
    pub checkpoints: Vec<[f32; 3]>,
    pub closed: bool,
    #[serde(skip)]
    pub center: Vec<Vec3>,
}

#[derive(Clone, Debug)]
pub struct Rules {
    pub enabled: bool,
    pub pickup: bool,
    pub goal: bool,
    pub checkpoint: bool,
    pub hazard: bool,
    pub lives: bool,
    pub invuln: f32,
    pub goal_needs_all: bool,
    pub fall: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules { enabled: true, pickup: true, goal: true, checkpoint: true, hazard: true, lives: true, invuln: 1.2, goal_needs_all: false, fall: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CoreOptions {
    pub seed: u64,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
    pub skip_title: bool,
}

pub struct Core {
    pub status: Status,
    pub seed: u64,
    pub rng: Rng,
    pub store: Store,
    pub tags: Vec<String>,
    pub tag_ix: HashMap<String, u16>,
    pub physics: PhysicsWorld,
    pub body_ent: HashMap<BodyId, EntityId>,
    pub meshes: MeshRegistry,
    pub models: HashMap<String, Rc<Vec<ModelPart>>>,
    pub input: Input,
    pub prev_input: Input,
    pub cam: CamRig,
    pub last_camera: Camera,
    pub cam_faded: Vec<EntityId>,
    pub(crate) cam_bounds: HashMap<playset_scene::MeshId, Option<camera::MeshBounds>>,
    pub viewport: [f32; 2],
    pub env: Environment,
    pub fx: playset_fx::Fx,
    pub audio: Vec<AudioCmd>,
    pub muted_sfx: bool,
    pub subs: Vec<Sub>,
    pub next_handler: u32,
    pub timers: Vec<Timer>,
    pub next_timer: u32,
    pub tweens: Vec<Tween>,
    pub next_tween: u32,
    pub pending: Vec<f64>,
    pub events: Vec<GameEvent>,
    pub touching: HashSet<(EntityId, EntityId)>,
    pub phys_touch: HashSet<(EntityId, EntityId)>,
    pub juice: Juice,
    pub shake_scale: f32,
    pub hud: HudToggles,
    pub ui_items: Vec<HudItem>,
    pub popups: Vec<Popup>,
    pub banner_text: Option<(String, f32, f32)>,
    pub metrics: BTreeMap<String, Vec<(f32, f64)>>,
    pub tunables: Vec<Tunable>,
    pub tunable_values: BTreeMap<String, f64>,
    pub ctrl_overrides: BTreeMap<String, f64>,
    pub goal: Option<String>,
    pub title: String,
    pub has_title: bool,
    pub custom_controls: Option<String>,
    pub bot_hints: Option<serde_json::Value>,
    pub rules: Rules,
    pub spawn_point: Option<Vec3>,
    pub checkpoints: u32,
    pub respawn_timer: Option<f32>,
    pub kill_y: Option<f32>,
    pub warnings: Vec<Warning>,
    pub logs: Vec<String>,
    pub restart: bool,
    pub skip_title: bool,
    pub state: GameState,
    pub time: f32,
    pub real_time: f32,
    pub ended_at: f32,
    pub error_text: Option<String>,
    pub fade_a: f32,
    pub fade_in: f32,
    pub countdown: Option<f32>,
    pub timer_shown: bool,
    pub lives_touched: bool,
    pub last_goal_hint: f32,
    pub click_point: Vec3,
    pub default_player_health: f32,
    pub track: Option<TrackInfo>,
    pub track_grid: Vec<Vec3>,
    pub boost_chevrons: Vec<(EntityId, f32)>,
    pub boost_bodies: Vec<BodyId>,
    pub track_yaw: f32,
    pub race: Option<race::Race>,
    pub terrain: Option<terrain::Terrain>,
    pub sim_dt: f32,
    pub running: bool,
    pub loaded: bool,
    pub gravity: f32,
    pub music_on: bool,
    pub ground: Option<EntityId>,
    pub ground_size: f32,
    pub backdrop_ids: Vec<EntityId>,
    pub auto_decor: bool,
    pub begun: bool,
    pub lap_state: track::LapState,
    pub laps_to_win: Option<u32>,
}

impl Core {
    pub fn new(seed: u64) -> Core {
        Core::with_options(&CoreOptions { seed, ..CoreOptions::default() })
    }

    pub fn with_options(opts: &CoreOptions) -> Core {
        let mut rng = Rng::new(opts.seed);
        let mut juice = Juice::default();
        for p in juice.phase.iter_mut() {
            *p = rng.f32() * 100.0;
        }
        Core {
            status: Status { lives: 3, ..Status::default() },
            seed: opts.seed,
            rng,
            store: Store::default(),
            tags: Vec::new(),
            tag_ix: HashMap::new(),
            physics: PhysicsWorld::new(Vec3::new(0.0, -20.0, 0.0)),
            body_ent: HashMap::new(),
            meshes: MeshRegistry::default(),
            models: HashMap::new(),
            input: Input::default(),
            prev_input: Input::default(),
            cam: CamRig::default(),
            last_camera: Camera::default(),
            cam_faded: Vec::new(),
            cam_bounds: HashMap::new(),
            viewport: [1280.0, 720.0],
            env: env_preset("golden").unwrap_or_default(),
            fx: playset_fx::Fx::new(opts.seed ^ 0xf00d),
            audio: Vec::new(),
            muted_sfx: false,
            subs: Vec::new(),
            next_handler: 0,
            timers: Vec::new(),
            next_timer: 0,
            tweens: Vec::new(),
            next_tween: 0,
            pending: Vec::new(),
            events: Vec::new(),
            touching: HashSet::new(),
            phys_touch: HashSet::new(),
            juice,
            shake_scale: 1.0,
            hud: HudToggles::default(),
            ui_items: Vec::new(),
            popups: Vec::new(),
            banner_text: None,
            metrics: BTreeMap::new(),
            tunables: Vec::new(),
            tunable_values: opts.tunables.clone(),
            ctrl_overrides: opts.overrides.clone(),
            goal: None,
            title: String::new(),
            has_title: false,
            custom_controls: None,
            bot_hints: None,
            rules: Rules::default(),
            spawn_point: None,
            checkpoints: 0,
            respawn_timer: None,
            kill_y: None,
            warnings: Vec::new(),
            logs: Vec::new(),
            restart: false,
            skip_title: opts.skip_title,
            state: GameState::Playing,
            time: 0.0,
            real_time: 0.0,
            ended_at: 0.0,
            error_text: None,
            fade_a: 0.0,
            fade_in: 0.0,
            countdown: None,
            timer_shown: false,
            lives_touched: false,
            last_goal_hint: -10.0,
            click_point: Vec3::ZERO,
            default_player_health: 3.0,
            track: None,
            track_grid: Vec::new(),
            boost_chevrons: Vec::new(),
            boost_bodies: Vec::new(),
            track_yaw: 0.0,
            race: None,
            terrain: None,
            sim_dt: 0.0,
            running: false,
            loaded: false,
            gravity: 20.0,
            music_on: false,
            ground: None,
            ground_size: 240.0,
            backdrop_ids: Vec::new(),
            auto_decor: true,
            begun: false,
            lap_state: track::LapState::default(),
            laps_to_win: None,
        }
    }

    pub fn tag_id(&mut self, t: &str) -> u16 {
        if let Some(i) = self.tag_ix.get(t) {
            return *i;
        }
        let i = self.tags.len() as u16;
        self.tags.push(t.to_string());
        self.tag_ix.insert(t.to_string(), i);
        i
    }

    pub fn player_id(&self) -> Option<EntityId> {
        let t = self.tag_ix.get("player")?;
        self.store.iter().find(|e| e.tags.contains(t) && !e.dead).map(|e| e.id)
    }

    pub fn player_id_any(&self) -> Option<EntityId> {
        let t = self.tag_ix.get("player")?;
        self.store.iter().find(|e| e.tags.contains(t)).map(|e| e.id)
    }

    pub fn push_game_event(&mut self, kind: &str, a: Option<EntityId>, b: Option<EntityId>, value: f64, text: &str) {
        if self.events.len() > 4000 {
            return;
        }
        self.events.push(GameEvent { frame: self.status.frame, time: self.time, kind: kind.to_string(), a: a.map(|x| x.0), b: b.map(|x| x.0), value, text: text.to_string() });
    }

    pub fn warn(&mut self, line: Option<u32>, msg: String) {
        if self.warnings.iter().any(|w| w.message == msg) {
            return;
        }
        if self.warnings.len() < 200 {
            self.warnings.push(Warning { line, message: msg });
        }
    }

    pub fn move_entity(&mut self, id: EntityId, pos: Vec3, rot: Option<Quat>) {
        let Some(e) = self.store.get_mut(id) else { return };
        e.pos = pos;
        if let Some(r) = rot {
            e.rot = r;
        }
        let (body, rot, off) = (e.body_id, e.rot, e.pose_off);
        if let Some(b) = body {
            self.physics.set_pose(b, pos + rot * off, rot);
        }
    }

    pub fn set_velocity(&mut self, id: EntityId, v: Vec3) {
        let Some(e) = self.store.get_mut(id) else { return };
        e.vel = v;
        if let Some(p) = e.projectile.as_mut() {
            p.vel = v;
        }
        if let Some(b) = e.body_id {
            self.physics.set_velocity(b, v);
        }
    }

    pub fn win(&mut self, msg: &str) {
        if self.state != GameState::Playing {
            return;
        }
        self.state = GameState::Won;
        self.stop_race_audio();
        self.status.won = true;
        self.status.message = msg.to_string();
        self.ended_at = self.real_time;
        self.push_game_event("win", None, None, self.status.score, msg);
        self.emit_global(EvKind::Win, 0.0, 0.0);
        self.sfx("win", 0.9, 1.0, 0.0);
        self.slowmo(0.25, 0.9);
        self.shake(0.2);
        if let Some(p) = self.player_id() {
            let pos = self.store.get(p).map(|e| e.pos).unwrap_or_default();
            self.fx_at("confetti", pos + Vec3::Y * 2.0, None, 1.6);
        }
    }

    pub fn lose(&mut self, msg: &str) {
        if self.state != GameState::Playing {
            return;
        }
        self.state = GameState::Lost;
        self.stop_race_audio();
        self.status.lost = true;
        self.status.message = msg.to_string();
        self.ended_at = self.real_time;
        self.push_game_event("lose", None, None, self.status.score, msg);
        self.emit_global(EvKind::Lose, 0.0, 0.0);
        self.sfx("lose", 0.9, 1.0, 0.0);
        self.slowmo(0.35, 0.8);
    }

    pub fn set_input(&mut self, input: &Input) {
        self.prev_input = std::mem::replace(&mut self.input, input.clone());
    }

    pub fn finish_load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        self.state = if self.has_title && !self.skip_title { GameState::Title } else { GameState::Playing };
        if self.state == GameState::Playing {
            self.emit_global(EvKind::Start, 0.0, 0.0);
        }
        if self.kill_y.is_none() {
            let mut lo = f32::MAX;
            for e in self.store.iter() {
                if e.body == BodyMode::Static {
                    let y = e.world_center().y - e.world_half().y;
                    lo = lo.min(y);
                }
            }
            self.kill_y = Some(if lo == f32::MAX { -30.0 } else { lo - 12.0 });
        }
        if self.auto_decor {
            if let Err(e) = self.dress_play_space() {
                self.warn(None, format!("auto decor: {e}"));
            }
        }
        self.auto_camera();
        self.last_camera = self.update_camera(0.0);
    }

    fn start_pressed(&self) -> bool {
        let i = &self.input;
        let p = &self.prev_input;
        (i.jump && !p.jump) || (i.fire && !p.fire) || (i.action && !p.action) || (i.pointer_down && !p.pointer_down) || (i.pause && !p.pause)
    }

    pub fn begin_step(&mut self) -> (bool, f32) {
        self.finish_load();
        self.begun = true;
        self.events.clear();
        self.real_time += DT;
        self.status.frame += 1;
        let mut run = false;
        let mut dt = 0.0;
        match self.state {
            GameState::Title => {
                if self.real_time > 0.25 && self.start_pressed() {
                    self.state = GameState::Playing;
                    self.sfx("go", 0.8, 1.0, 0.0);
                    self.emit_global(EvKind::Start, 0.0, 0.0);
                    self.push_game_event("start", None, None, 0.0, "");
                }
            }
            GameState::Won | GameState::Lost => {
                if self.real_time - self.ended_at > 1.2 && self.start_pressed() {
                    self.restart = true;
                }
                if self.juice.slow_left > 0.0 {
                    dt = DT * self.time_scale();
                }
            }
            GameState::Playing => {
                if self.juice.hitstop > 0.0 {
                    self.juice.hitstop -= DT;
                } else {
                    run = true;
                    dt = DT * self.time_scale();
                }
            }
        }
        self.sim_dt = dt;
        self.running = run;
        if run {
            self.time += dt;
            self.status.time = self.time;
            self.ui_items.clear();
            self.step_timers();
            self.input_events();
            if let Some(end) = self.countdown {
                if self.time >= end {
                    self.countdown = None;
                    let hs: Vec<u32> = self.subs.iter().filter(|s| s.kind == EvKind::Timer && s.key == "countdown").map(|s| s.handler).collect();
                    if hs.is_empty() {
                        self.lose("Time's up");
                    }
                    for h in hs {
                        self.emit(h, 0.0, 0.0, 0.0);
                    }
                }
            }
        }
        (run, dt)
    }

    pub fn end_step(&mut self) {
        if !self.begun {
            return;
        }
        self.begun = false;
        let dt = self.sim_dt;
        if dt > 0.0 {
            if self.state == GameState::Playing {
                self.drive_players();
                self.step_ai(dt);
            }
            self.step_weapons(dt);
            self.step_projectiles(dt);
            for e in self.store.iter_mut() {
                e.prev_pos = e.pos;
                e.driven = false;
            }
            let t1 = self.time + dt;
            let spinners: Vec<(playset_physics::BodyId, Vec3, Quat)> = self
                .store
                .iter()
                .filter(|e| e.body == BodyMode::Kinematic && e.ctrl.is_none() && e.ai.is_none() && e.parent.is_none() && (e.spin != Vec3::ZERO || e.bob != 0.0))
                .filter_map(|e| {
                    let (p, r) = e.animated_pose(t1);
                    Some((e.body_id?, p + r * e.pose_off, r))
                })
                .collect();
            for (b, p, r) in spinners {
                self.physics.move_kinematic(b, p, r);
            }
            let contacts = self.physics.step(dt);
            self.sync_from_physics(dt);
            self.step_lifetimes(dt);
            self.detect_touches(&contacts);
            self.step_tweens(dt);
            self.step_boost_pads();
            if self.race.is_some() {
                self.step_race(dt);
            } else {
                self.step_laps();
            }
            self.check_falls();
            if let Some(t) = self.respawn_timer.as_mut() {
                *t -= dt;
                let left = *t;
                if left <= 0.0 {
                    self.respawn_timer = None;
                    self.respawn_player();
                    self.fade_in = 0.4;
                    self.fade_a = 1.0;
                } else if left < 0.3 {
                    self.fade_a = 1.0 - left / 0.3;
                }
            } else if self.fade_in > 0.0 {
                self.fade_in = (self.fade_in - dt).max(0.0);
                self.fade_a = self.fade_in / 0.4;
            }
            self.fx.update(dt);
        }
        self.step_juice(DT);
        self.step_squash(DT);
        self.step_popups(DT);
        for e in self.store.iter_mut() {
            if e.flash > 0.0 {
                e.flash = (e.flash - DT).max(0.0);
            }
            if e.invuln > 0.0 && dt > 0.0 {
                e.invuln = (e.invuln - dt).max(0.0);
            }
        }
        if let Some(p) = self.player_id_any().and_then(|p| self.store.get(p)) {
            self.status.health = p.health;
            self.status.max_health = Some(p.max_health);
        }
        self.status.state = self.state;
        self.status.checkpoints = self.checkpoints;
        self.last_camera = self.update_camera(DT);
    }

    fn sync_from_physics(&mut self, dt: f32) {
        let ids: Vec<EntityId> = self.store.iter().filter(|e| e.body_id.is_some() && matches!(e.body, BodyMode::Dynamic | BodyMode::Kinematic)).map(|e| e.id).collect();
        let mut landed = Vec::new();
        let mut jumped = Vec::new();
        for id in ids {
            let (b, off, has_ctrl, kinematic_ai) = {
                let e = self.store.get(id).unwrap();
                (e.body_id.unwrap(), e.pose_off, e.ctrl.is_some(), e.body == BodyMode::Kinematic && e.ctrl.is_none())
            };
            if kinematic_ai {
                if let Some(e) = self.store.get_mut(id) {
                    e.vel = (e.pos - e.prev_pos) / dt.max(1e-5);
                    e.anim_dist += Vec3::new(e.vel.x, 0.0, e.vel.z).length() * dt;
                    e.anim_time += dt;
                }
                continue;
            }
            let Some((p, r)) = self.physics.pose(b) else { continue };
            let v = self.physics.velocity(b).unwrap_or_default();
            let st = if has_ctrl { self.physics.controller_state(b) } else { None };
            let e = self.store.get_mut(id).unwrap();
            let old_yaw = e.yaw();
            e.rot = r;
            e.pos = p - r * off;
            e.vel = v;
            if let Some(s) = st {
                if s.just_landed {
                    landed.push((id, s.vertical_speed.min(v.y)));
                }
                if s.just_jumped {
                    jumped.push(id);
                }
                e.ctrl_state = s;
            }
            let ny = e.yaw();
            let mut dy = ny - old_yaw;
            while dy > std::f32::consts::PI {
                dy -= std::f32::consts::TAU;
            }
            while dy < -std::f32::consts::PI {
                dy += std::f32::consts::TAU;
            }
            e.turn = dy / dt.max(1e-5);
            e.anim_time += dt;
            e.anim_dist += if e.ctrl.is_some() { e.ctrl_state.speed.abs() } else { Vec3::new(v.x, 0.0, v.z).length() } * dt;
        }
        for (id, vy) in landed {
            let k = (-vy / 14.0).clamp(0.12, 0.45);
            self.squash(id, k);
            self.emit_entity_event(EvKind::Land, id, -vy as f64);
            if -vy > 6.0 {
                let pos = self.store.get(id).map(|e| e.pos).unwrap_or_default();
                self.fx_at("dust", pos, None, (-vy / 12.0).clamp(0.5, 1.4));
                self.sfx("land", 0.35, 1.0, 0.0);
            }
        }
        for id in jumped {
            self.squash(id, -0.22);
            self.emit_entity_event(EvKind::Jump, id, 0.0);
            let p = 1.0 + self.rng.range(-0.05, 0.05);
            self.sfx("jump", 0.5, p, 0.0);
        }
        for e in self.store.iter_mut() {
            if e.body_id.is_none() && e.parent.is_none() && e.projectile.is_none() && e.ai.is_none() {
                e.vel = Vec3::ZERO;
            }
        }
    }

    fn step_projectiles(&mut self, dt: f32) {
        let ids: Vec<EntityId> = self.store.iter().filter(|e| e.projectile.is_some() && !e.taken).map(|e| e.id).collect();
        for id in ids {
            let (pos, mut p) = {
                let e = self.store.get(id).unwrap();
                (e.pos, e.projectile.clone().unwrap())
            };
            p.vel.y -= p.gravity * self.gravity * dt;
            let step = p.vel * dt;
            let len = step.length();
            let owner_body = p.owner.and_then(|o| self.store.get(o)).and_then(|e| e.body_id);
            if len > 1e-5 {
                if let Some(h) = self.physics.raycast(pos, step / len, len, owner_body) {
                    let hit_ent = self.body_ent.get(&h.body).copied();
                    let solid_static = hit_ent.and_then(|x| self.store.get(x)).map(|e| e.body == BodyMode::Static).unwrap_or(true);
                    if solid_static && p.damage >= 0.0 {
                        self.fx_at("spark", h.point, None, 0.6);
                        self.move_entity(id, h.point, None);
                        self.kill_soon(id);
                        continue;
                    }
                }
            }
            if let Some(e) = self.store.get_mut(id) {
                e.vel = p.vel;
                e.projectile = Some(p.clone());
                if p.vel.length_squared() > 1e-4 {
                    let d = p.vel.normalize();
                    e.rot = Quat::from_rotation_arc(Vec3::Z, d);
                }
            }
            self.move_entity(id, pos + step, None);
        }
    }

    fn step_lifetimes(&mut self, dt: f32) {
        let mut dead = Vec::new();
        for e in self.store.iter_mut() {
            if let Some(l) = e.life.as_mut() {
                *l -= dt;
                if *l <= 0.0 {
                    dead.push(e.id);
                }
            }
        }
        for id in dead {
            self.destroy(id);
        }
    }

    fn check_falls(&mut self) {
        if !self.rules.fall || self.state != GameState::Playing {
            return;
        }
        let ky = self.kill_y.unwrap_or(-30.0);
        let mut fallen: Vec<EntityId> = self.store.iter().filter(|e| !e.dead && e.pos.y < ky && (e.ctrl.is_some() || e.body == BodyMode::Dynamic || e.projectile.is_some())).map(|e| e.id).collect();
        if let Some(pid) = self.player_id() {
            if !fallen.contains(&pid) && self.cam.target == Some(pid) && self.store.get(pid).is_some_and(|e| !e.dead && e.ctrl.is_some() && !e.ctrl_state.grounded && e.vel.y < -4.0 && e.pos.y < self.cam.stand_y - 14.0) {
                let p = self.store.get(pid).map(|e| e.pos).unwrap_or_default();
                let excl = self.store.get(pid).and_then(|e| e.body_id);
                if self.physics.raycast(p, Vec3::NEG_Y, 200.0, excl).is_none() {
                    fallen.push(pid);
                }
            }
        }
        let ptag = self.tag_ix.get("player").copied();
        for id in fallen {
            let is_player = ptag.map(|t| self.store.get(id).map(|e| e.tags.contains(&t)).unwrap_or(false)).unwrap_or(false);
            if is_player {
                self.push_game_event("fell", Some(id), None, ky as f64, "");
                self.die(id);
                if self.respawn_timer.is_some() {
                    self.respawn_timer = Some(0.55);
                }
            } else {
                self.destroy(id);
            }
        }
    }

    pub fn shoot(&mut self, from: Vec3, vel: Vec3, prefab: &str, damage: f32, owner: Option<EntityId>, tags: &[&str], life: f32) -> Option<EntityId> {
        let is_sphere = matches!(prefab, "sphere" | "ball" | "orb");
        let color = if owner.map(|o| self.store.get(o).map(|e| self.has_tag_name(e, "player")).unwrap_or(false)).unwrap_or(false) { "#ffe066" } else { "#ff5a3c" };
        let mut opts = vec![
            ("at", Val::from(from)),
            ("tag", Val::List(tags.iter().map(|t| Val::from(*t)).collect())),
            ("body", Val::from("none")),
            ("life", Val::from(life)),
            ("vel", Val::from(vel)),
            ("color", Val::from(color)),
            ("emissive", Val::from(2.5f32)),
            ("shadow", Val::Bool(false)),
        ];
        if is_sphere {
            opts.push(("scale", Val::from(0.35f32)));
        }
        let id = self.spawn(prefab, &Val::map(opts)).ok()?;
        if let Some(e) = self.store.get_mut(id) {
            e.projectile = Some(world::Projectile { vel, damage, owner, gravity: 0.0 });
            e.light = Some(([1.0, 0.6, 0.3], 1.2, 3.0));
        }
        Some(id)
    }

    pub fn frame(&self) -> Frame {
        self.build_frame(self.last_camera)
    }

    pub fn take_new_meshes(&mut self) -> Vec<(MeshId, MeshData)> {
        std::mem::take(&mut self.meshes.fresh)
    }

    pub fn all_meshes(&self) -> Vec<(MeshId, MeshData)> {
        self.meshes.all.iter().map(|(id, m)| (*id, (**m).clone())).collect()
    }

    pub fn take_audio(&mut self) -> Vec<AudioCmd> {
        std::mem::take(&mut self.audio)
    }

    pub fn restart_requested(&self) -> bool {
        self.restart
    }

    pub fn entity_obs(&self, e: &world::Entity) -> EntityObs {
        EntityObs {
            id: e.id.0,
            prefab: e.prefab.clone(),
            tags: e.tags.iter().map(|t| self.tags[*t as usize].clone()).collect(),
            pos: e.pos.into(),
            center: e.world_center().into(),
            vel: e.vel.into(),
            yaw: e.yaw(),
            half_extents: e.world_half().into(),
            body: e.body.name().into(),
            controller: e.control.clone(),
            ai: e.ai.as_ref().map(|a| a.kind.name().to_string()),
            grounded: e.ctrl_state.grounded,
            health: e.health,
            line: e.line,
        }
    }

    pub fn observe(&self) -> Observation {
        let mut ents: Vec<EntityObs> = self.store.iter().filter(|e| !e.taken && !e.decor).map(|e| self.entity_obs(e)).collect();
        ents.sort_by_key(|e| e.id & world::INDEX_MASK);
        Observation {
            status: self.status.clone(),
            player: self.player_id_any().map(|p| p.0),
            camera_follow: self.cam.target.map(|t| t.0),
            camera_yaw: self.cam.yaw,
            camera_mode: self.cam.kind.name().into(),
            entities: ents,
            events: self.events.clone(),
        }
    }

    pub fn entities_with_tag(&self, tag: &str) -> Vec<EntityObs> {
        match self.tag_ix.get(tag) {
            Some(t) => self.store.iter().filter(|e| e.tags.contains(t) && !e.taken).map(|e| self.entity_obs(e)).collect(),
            None => Vec::new(),
        }
    }

    pub fn input_for_world_dir(&self, dir: [f32; 3]) -> [f32; 2] {
        let d = Vec3::new(dir[0], 0.0, dir[2]);
        let yaw = self.cam.yaw;
        let fwd = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let right = fwd.cross(Vec3::Y);
        let v = glam::Vec2::new(d.dot(right), d.dot(fwd));
        if v.length() > 1.0 {
            v.normalize().into()
        } else {
            v.into()
        }
    }
}
