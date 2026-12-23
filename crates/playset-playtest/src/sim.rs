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
    Lap { n: u32 },
    Fell { id: u32 },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CamProbe {
    pub eye: Vec3,
    pub inside: Option<String>,
    pub close: Option<f32>,
    pub pulled: bool,
    pub sky: bool,
}

pub const CAM_CLOSE_M: f32 = 1.2;
const CAM_NEAR_M: f32 = 0.1;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RacerObs {
    pub id: u32,
    pub player: bool,
    pub laps: u32,
    pub progress: f32,
    pub best: Option<f32>,
    pub finished: Option<(u32, f32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RaceObs {
    pub laps: u32,
    pub started: bool,
    pub place: u32,
    pub win_place: u32,
    pub racers: Vec<RacerObs>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeaponObs {
    pub kind: String,
    pub reach: f32,
    pub arc: f32,
    pub cooldown: f32,
    pub ready: bool,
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
    pub input_map: Option<[[f32; 2]; 2]>,
    pub entities: Vec<Ent>,
    pub events: Vec<Event>,
    #[serde(default)]
    pub frozen: bool,
    #[serde(default)]
    pub race: Option<RaceObs>,
    #[serde(default)]
    pub weapon: Option<WeaponObs>,
}

impl Obs {
    pub fn to_input(&self, dir: Vec3) -> [f32; 2] {
        match self.input_map {
            Some([cx, cz]) => {
                let d = Vec3::new(dir.x, 0.0, dir.z);
                let d = if d.length() > 1.0 { d.normalize() } else { d };
                let v = [d.x * cx[0] + d.z * cz[0], d.x * cx[1] + d.z * cz[1]];
                let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
                if l > 1.0 {
                    [v[0] / l, v[1] / l]
                } else {
                    v
                }
            }
            None => move_input(dir, self.camera.as_ref()),
        }
    }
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
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub source_line: String,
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
        SimError { message, line, column, stack: text.to_string(), hint: String::new(), source_line: String::new() }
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
    pub title: bool,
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
    fn ground_height(&self, _x: f32, _z: f32, _from: f32) -> Option<f32> {
        None
    }
    fn camera_probe(&self) -> Option<CamProbe> {
        None
    }
    fn hud_texts(&self) -> Vec<String> {
        Vec::new()
    }
    fn control_hints(&self) -> Vec<String> {
        Vec::new()
    }
    fn pointer_game(&self) -> bool {
        false
    }
    fn sample_tops(&self, _id: u32, _lo: Vec3, _hi: Vec3, _nx: usize, _nz: usize) -> Option<Vec<Option<(Vec3, Vec3)>>> {
        None
    }
    fn static_overlap(&self, _center: Vec3, _half: Vec3) -> Vec<u32> {
        Vec::new()
    }
    fn shape_points(&self, _id: u32) -> Vec<Vec3> {
        Vec::new()
    }
    fn capabilities(&self, ctrl: &ControllerDesc, body_height: f32) -> crate::world::Caps {
        crate::world::measured_caps(ctrl, self.gravity(), body_height)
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
    fn patched(&self, _prefix: &str) -> Option<Box<dyn Loader>> {
        None
    }
}

pub struct GameSim {
    pub game: playset_script::Game,
}

fn body_of(s: &str) -> Body {
    match s {
        "static" => Body::Static,
        "dynamic" => Body::Dynamic,
        "kinematic" => Body::Kinematic,
        "sensor" => Body::Sensor,
        _ => Body::None,
    }
}

pub fn ent_of(e: &playset_core::EntityObs) -> Ent {
    let yaw = e.yaw;
    let pos = Vec3::from(e.center);
    Ent {
        id: e.id,
        prefab: e.prefab.clone(),
        tags: e.tags.clone(),
        pos,
        vel: Vec3::from(e.vel),
        fwd: Vec3::new(yaw.sin(), 0.0, yaw.cos()),
        half: Vec3::from(e.half_extents),
        body: body_of(&e.body),
        controller: e.controller.clone(),
        ai: e.ai.clone(),
        grounded: e.grounded,
        health: e.health,
        line: e.line,
    }
}

pub fn event_of(ev: &playset_core::GameEvent, score: f64) -> Option<Event> {
    let a = ev.a.unwrap_or(0);
    let b = ev.b.unwrap_or(0);
    Some(match ev.kind.as_str() {
        "spawned" => Event::Spawned { id: a },
        "destroyed" => Event::Destroyed { id: a },
        "touch" => Event::Touch { a, b },
        "score" => Event::Score { delta: ev.value, total: score },
        "hit" => Event::Hit { target: a, amount: ev.value as f32 },
        "died" => Event::Died { id: a },
        "fell" => Event::Fell { id: a },
        "checkpoint" => Event::Checkpoint { index: ev.value as u32 },
        "lap" => Event::Lap { n: ev.value as u32 },
        "metric" => Event::Metric { name: ev.text.clone(), value: ev.value },
        "interact" => Event::Interact { id: a },
        "wave" => Event::Wave { n: ev.value as u32 },
        "win" => Event::Win { message: ev.text.clone() },
        "lose" => Event::Lose { message: ev.text.clone() },
        _ => return None,
    })
}

pub fn sim_error(e: &playset_script::ScriptError) -> SimError {
    SimError {
        message: e.message.clone(),
        line: e.line,
        column: e.column,
        stack: e.stack.clone(),
        hint: e.hint.clone().unwrap_or_default(),
        source_line: e.source_line.clone().unwrap_or_default(),
    }
}

pub fn obs_of(o: &playset_core::Observation, camera: Camera, input_map: Option<[[f32; 2]; 2]>) -> Obs {
    let s = &o.status;
    Obs {
        frame: s.frame,
        time: s.time,
        won: s.won,
        lost: s.lost,
        message: s.message.clone(),
        score: s.score,
        health: s.health,
        lives: Some(s.lives as f32),
        wave: None,
        player: o.player,
        camera_follow: o.camera_follow,
        camera: Some(camera),
        input_map,
        entities: o.entities.iter().map(ent_of).collect(),
        events: o.events.iter().filter_map(|e| event_of(e, s.score)).collect(),
        frozen: false,
        race: None,
        weapon: None,
    }
}

pub fn sample_tops(c: &playset_core::Core, id: u32, lo: Vec3, hi: Vec3, nx: usize, nz: usize) -> Vec<Option<(Vec3, Vec3)>> {
    let mut v = Vec::with_capacity(nx * nz);
    let len = hi.y - lo.y + 1.0;
    for j in 0..nz {
        for i in 0..nx {
            let x = lo.x + (i as f32 + 0.5) * (hi.x - lo.x) / nx as f32;
            let z = lo.z + (j as f32 + 0.5) * (hi.z - lo.z) / nz as f32;
            let first = c.physics.raycast_filtered(Vec3::new(x, hi.y + 0.5, z), -Vec3::Y, len, None, playset_physics::Group::World.bit(), false);
            v.push(first.filter(|h| c.physics.user(h.body) == Some(id as u64)).map(|h| (h.point, h.normal)));
        }
    }
    v
}

pub fn camera_probe(c: &playset_core::Core) -> CamProbe {
    let cam = c.last_camera;
    let eye = Vec3::from(cam.eye);
    let mut inside = None;
    let me = c.player_id().and_then(|id| c.store.get(id));
    let mine = me.and_then(|e| e.body_id);
    for b in c.physics.overlap_shape(&playset_physics::Shape::Sphere { radius: CAM_NEAR_M }, eye, glam::Quat::IDENTITY, u32::MAX, false) {
        if Some(b) == mine || c.physics.kind(b) == Some(playset_physics::BodyKind::Sensor) {
            continue;
        }
        let ent = c.physics.user(b).and_then(|u| c.store.get(playset_core::world::EntityId(u as u32)));
        if ent.is_some_and(|e| !e.visible) {
            continue;
        }
        inside = Some(ent.map(|e| e.prefab.clone()).unwrap_or_else(|| "a solid".into()));
        break;
    }
    let follows = matches!(c.cam.kind, playset_core::camera::RigKind::Follow | playset_core::camera::RigKind::Chase | playset_core::camera::RigKind::TopDown) && c.cam.target.is_some() && c.cam.target == c.player_id();
    let close = me.filter(|_| follows).and_then(|e| {
        let head = e.pos + Vec3::Y * ((e.half.y * e.scale.y).max(0.3) * 1.5).clamp(0.4, 1.6);
        let d = (eye - head).length();
        (d < CAM_CLOSE_M).then_some(d)
    });
    if inside.is_none() && c.terrain_height(eye.x, eye.z).is_some_and(|h| h > eye.y + 0.05) {
        inside = Some("terrain".into());
    }
    let water = c.terrain.as_ref().and_then(|t| t.water);
    let fwd = (Vec3::from(cam.target) - eye).normalize_or(Vec3::Z);
    let right = fwd.cross(Vec3::from(cam.up)).normalize_or(Vec3::X);
    let up = right.cross(fwd);
    let th = (cam.fov_y * 0.5).tan();
    let tw = th * 16.0 / 9.0;
    let far = cam.far.min(600.0);
    let mut hit = false;
    'rays: for i in 0..5 {
        for j in 0..3 {
            let u = -1.0 + 2.0 * (i as f32 + 0.5) / 5.0;
            let v = -1.0 + 2.0 * (j as f32 + 0.5) / 3.0;
            let d = (fwd + right * u * tw + up * v * th).normalize_or(fwd);
            if water.is_some_and(|w| d.y < -0.01 && (eye.y - w) / -d.y < far) || !c.physics.raycast_all(eye, d, far, true).is_empty() {
                hit = true;
                break 'rays;
            }
        }
    }
    let pulled = (c.cam.out_eye - c.cam.eye).length() > 0.05;
    CamProbe { eye, inside, close, pulled, sky: !hit && !c.env.deep_space }
}

pub fn observe_game(game: &playset_script::Game) -> Obs {
    let cam = game.with_core(|c| c.last_camera);
    let map = [game.input_for_world_dir([1.0, 0.0, 0.0]), game.input_for_world_dir([0.0, 0.0, 1.0])];
    let mut o = obs_of(&game.observe(), cam, Some(map));
    game.with_core(|c| {
        if let Some(w) = o.player.and_then(|p| c.store.get(playset_core::world::EntityId(p))).and_then(|e| e.weapon.as_ref()) {
            o.weapon = Some(WeaponObs { kind: w.kind.clone(), reach: w.reach, arc: w.arc, cooldown: w.cooldown, ready: w.swing.is_none() && w.cool <= 0.0 });
        }
        if let Some(r) = &c.race {
            o.frozen = !r.started;
            o.race = Some(RaceObs {
                laps: r.laps,
                started: r.started,
                place: c.status.place.unwrap_or(1),
                win_place: r.win_place,
                racers: r.racers.iter().map(|x| RacerObs { id: x.id.0, player: x.player, laps: x.laps, progress: x.progress, best: x.best, finished: x.finished }).collect(),
            });
        }
    });
    o
}

impl Sim for GameSim {
    fn step(&mut self, input: &Input) -> Result<(), SimError> {
        self.game.step(input).map_err(|e| sim_error(&e))
    }
    fn control_hints(&self) -> Vec<String> {
        self.game.with_core(|c| c.player_controls().1.iter().map(|h| h.text()).collect())
    }
    fn pointer_game(&self) -> bool {
        self.game.with_core(|c| {
            let (ctrl, hints) = c.player_controls();
            ctrl.is_none() && hints.iter().any(|h| h.input == "pointer")
        })
    }
    fn hud_texts(&self) -> Vec<String> {
        self.game.with_core(|c| {
            let mut items = Vec::new();
            c.build_hud(&mut items, 0.0);
            items
                .into_iter()
                .filter_map(|i| match i {
                    playset_scene::HudItem::Text { text, .. } | playset_scene::HudItem::WorldText { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        })
    }
    fn observe(&self) -> Obs {
        observe_game(&self.game)
    }
    fn bot_input(&mut self) -> Option<Result<Input, SimError>> {
        self.game.bot_input().map(|r| r.map_err(|e| sim_error(&e)))
    }
    fn tunables(&self) -> Vec<Tunable> {
        self.game
            .tunables()
            .iter()
            .map(|t| Tunable { name: t.name.clone(), value: t.value, min: t.min.unwrap_or(t.default * 0.25), max: t.max.unwrap_or(t.default * 2.0), line: t.line })
            .collect()
    }
    fn track(&self) -> Option<Track> {
        self.game.track().map(|t| Track {
            centre: t.centreline.iter().map(|p| Vec3::from(*p)).collect(),
            width: t.width,
            closed: t.closed,
            checkpoints: t.checkpoints.iter().map(|p| Vec3::from(*p)).collect(),
        })
    }
    fn goal_text(&self) -> Option<String> {
        self.game.goal_text()
    }
    fn warnings(&self) -> Vec<Warning> {
        self.game.warnings().iter().map(|w| Warning { line: w.line, message: w.message.clone() }).collect()
    }
    fn gravity(&self) -> f32 {
        self.game.with_core(|c| c.gravity)
    }
    fn ground_height(&self, x: f32, z: f32, from: f32) -> Option<f32> {
        self.game.with_core(|c| c.physics.ground_height(x, z, from))
    }
    fn camera_probe(&self) -> Option<CamProbe> {
        Some(self.game.with_core(camera_probe))
    }
    fn sample_tops(&self, id: u32, lo: Vec3, hi: Vec3, nx: usize, nz: usize) -> Option<Vec<Option<(Vec3, Vec3)>>> {
        Some(self.game.with_core(|c| sample_tops(c, id, lo, hi, nx, nz)))
    }
    fn shape_points(&self, id: u32) -> Vec<Vec3> {
        self.game.with_core(|c| {
            let eid = playset_core::world::EntityId(id);
            let Some(e) = c.store.get(eid) else { return Vec::new() };
            if !e.visible {
                return Vec::new();
            }
            let world = c.world_matrix(eid);
            let anim = playset_mesh::AnimState {
                time: c.time + e.bob_phase,
                speed: if e.ctrl.is_some() { e.ctrl_state.speed } else { Vec3::new(e.vel.x, 0.0, e.vel.z).length() },
                vertical_speed: e.vel.y,
                grounded: e.ctrl_state.grounded || e.ctrl.is_none(),
                turn: e.turn,
                action: e.action,
                distance: e.anim_dist,
            };
            let mut posed: Vec<(*const playset_core::world::Skel, Vec<glam::Mat4>)> = Vec::new();
            let mut out = Vec::new();
            for p in &e.visual {
                let pm = match &p.skel {
                    None => glam::Mat4::IDENTITY,
                    Some(s) if !s.animated => s.rest.get(p.idx).copied().unwrap_or(glam::Mat4::IDENTITY),
                    Some(s) => {
                        let ptr = std::rc::Rc::as_ptr(s);
                        if !posed.iter().any(|(q, _)| *q == ptr) {
                            posed.push((ptr, s.prefab.pose(&anim)));
                        }
                        posed.iter().find(|(q, _)| *q == ptr).and_then(|(_, v)| v.get(p.idx).copied()).unwrap_or(glam::Mat4::IDENTITY)
                    }
                };
                let Some((_, mesh)) = c.meshes.all.iter().find(|(m, _)| *m == p.mesh) else { continue };
                let m = world * p.local * pm;
                let step = (mesh.vertices.len() / 200).max(1);
                out.extend(mesh.vertices.iter().step_by(step).map(|v| m.transform_point3(Vec3::from(v.pos))));
            }
            out
        })
    }
    fn static_overlap(&self, center: Vec3, half: Vec3) -> Vec<u32> {
        self.game.with_core(|c| {
            let shape = playset_physics::Shape::Box { half: half.max(Vec3::splat(0.05)) };
            c.physics
                .overlap_shape(&shape, center, glam::Quat::IDENTITY, u32::MAX, false)
                .into_iter()
                .filter(|b| c.physics.kind(*b) == Some(playset_physics::BodyKind::Static))
                .filter_map(|b| c.physics.user(b).map(|u| u as u32))
                .collect()
        })
    }
}

pub const OVERRIDES: &[&str] = &["speed", "jump_height", "top_speed", "turn", "accel", "torque", "max_speed", "dash", "air_control"];

pub struct GameLoader {
    pub path: String,
    pub source: String,
}

impl GameLoader {
    pub fn from_path(path: &str) -> Result<GameLoader, String> {
        let source = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Ok(GameLoader { path: path.to_string(), source })
    }
    pub fn file_name(&self) -> String {
        std::path::Path::new(&self.path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| "game.js".into())
    }
    pub fn load_game(&self, opts: &LoadOpts) -> Result<playset_script::Game, SimError> {
        let lo = playset_script::LoadOptions {
            seed: opts.seed,
            tunables: opts.tunables.clone(),
            overrides: opts.overrides.clone(),
            skip_title: !opts.title,
            file_name: self.file_name(),
            ..playset_script::LoadOptions::default()
        };
        let mut g = playset_script::Game::load_with(&self.source, &lo).map_err(|e| sim_error(&e))?;
        g.set_viewport(1280.0, 720.0);
        Ok(g)
    }
}

impl Loader for GameLoader {
    fn load(&self, opts: &LoadOpts) -> Result<Box<dyn Sim>, SimError> {
        Ok(Box::new(GameSim { game: self.load_game(opts)? }))
    }
    fn label(&self) -> String {
        self.file_name()
    }
    fn source(&self) -> Option<&str> {
        Some(&self.source)
    }
    fn supports(&self, key: &str) -> bool {
        OVERRIDES.contains(&key)
    }
    fn patched(&self, prefix: &str) -> Option<Box<dyn Loader>> {
        Some(Box::new(GameLoader { path: self.path.clone(), source: format!("{prefix}{}", self.source) }))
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
