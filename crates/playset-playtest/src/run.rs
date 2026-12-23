use crate::bots::{self, kart::Route, BotKind, Ctx, GiveUp};
use crate::sim::{Event, LoadOpts, Loader, Obs, SimError, Warning};
use crate::skill::{Eyes, Rng, Skill};
use crate::world::{Genre, World, ENEMY, PICKUP};
use glam::Vec3;
use playset_scene::Input;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunSpec {
    pub index: usize,
    pub bot: BotKind,
    pub skill: Skill,
    pub seed: u64,
    pub max_time: f32,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won,
    Lost,
    Timeout,
    Error,
    Nan,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Won => "won",
            Outcome::Lost => "lost",
            Outcome::Timeout => "timeout",
            Outcome::Error => "error",
            Outcome::Nan => "nan",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Spell {
    pub at: Vec3,
    pub start: f32,
    pub len: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunResult {
    pub spec: RunSpec,
    pub outcome: Outcome,
    pub time: f32,
    pub message: String,
    pub score: f64,
    pub error: Option<SimError>,
    pub path: Vec<(f32, Vec3)>,
    pub progress: f32,
    pub progress_at: Vec3,
    pub pickups_total: usize,
    pub pickups_taken: Vec<u32>,
    pub gave_up: Vec<GiveUp>,
    pub quiet: Spell,
    pub idle_time: f32,
    pub stuck: Vec<Spell>,
    pub fell: Option<(f32, Vec3, Vec3)>,
    pub damage: Vec<(f32, f32)>,
    pub enemy_min_dist: Option<f32>,
    pub enemies_seen: usize,
    pub counts: BTreeMap<String, Vec<u32>>,
    pub total_counts: Vec<u32>,
    pub step_us_mean: f32,
    pub step_us_max: f32,
    pub steps: u64,
    pub nan: Option<(f32, String)>,
    pub waves: Vec<(u32, f32)>,
    pub loss_at: Option<Vec3>,
    pub score_times: Vec<(f32, f64)>,
    pub warnings: Vec<Warning>,
    pub jumps: u32,
    pub script_bot: bool,
    pub laps: u32,
    #[serde(default)]
    pub race_end: Option<RaceEnd>,
    #[serde(default)]
    pub rival_top: Option<(u32, f32)>,
    #[serde(default)]
    pub player_top: f32,
    #[serde(default)]
    pub place_changes: u32,
    #[serde(default)]
    pub frozen_time: f32,
    #[serde(default)]
    pub falls: Vec<(f32, Vec3)>,
    #[serde(default)]
    pub boosts: u32,
    #[serde(default)]
    pub camera: Vec<CamIssue>,
    #[serde(default)]
    pub launch: Option<(f32, Vec3, f32, Option<f32>)>,
    #[serde(default)]
    pub edge_falls: Vec<EdgeFall>,
    #[serde(default)]
    pub frame_player: Vec<f32>,
    #[serde(default)]
    pub frame_enemy: Vec<f32>,
    #[serde(skip)]
    pub frame_cam: Option<playset_scene::Camera>,
    #[serde(default)]
    pub frame_names: (Option<String>, Option<String>),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EdgeFall {
    pub t: f32,
    pub from: Vec3,
    pub speed: f32,
    pub dir: Vec3,
    pub seen: Option<f32>,
    pub knocked: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CamIssue {
    pub kind: String,
    pub start: f32,
    pub len: f32,
    pub eye: Vec3,
    pub player: Vec3,
    pub what: String,
    #[serde(default)]
    pub keys: String,
    #[serde(default)]
    pub dist: f32,
}

pub fn keys_of(i: &Input) -> String {
    let [x, y] = i.move_dir;
    let mut k: Vec<&str> = Vec::new();
    if y > 0.35 {
        k.push("W");
    }
    if y < -0.35 {
        k.push("S");
    }
    if x < -0.35 {
        k.push("A");
    }
    if x > 0.35 {
        k.push("D");
    }
    if i.jump {
        k.push("Space");
    }
    if k.is_empty() {
        "no keys".into()
    } else {
        k.join("+")
    }
}

#[derive(Default)]
pub struct KeyLog {
    cur: String,
    since: f32,
    prev: Option<(String, f32)>,
}

impl KeyLog {
    pub fn see(&mut self, i: &Input, now: f32) {
        let k = keys_of(i);
        if k != self.cur {
            if now - self.since >= 0.25 && !self.cur.is_empty() {
                self.prev = Some((self.cur.clone(), now - self.since));
            }
            self.cur = k;
            self.since = now;
        }
    }

    pub fn text(&self, now: f32) -> String {
        let t = now - self.since;
        match &self.prev {
            Some((p, d)) if t < 0.15 => format!("after {p} for {d:.1} s, now {}", self.cur),
            Some((p, d)) if t < 3.0 => format!("{p} for {d:.1} s, then {} for {t:.1} s", self.cur),
            _ => format!("holding {} for {t:.1} s", self.cur),
        }
    }
}

pub fn bot_rng(seed: u64, skill: Skill, bot: BotKind) -> Rng {
    Rng::new(seed ^ ((skill as u64 + 1) << 32) ^ ((bot as u64 + 7) << 40))
}

pub struct Pilot {
    eyes: Eyes,
    motor: std::collections::VecDeque<Input>,
    frames: usize,
}

impl Pilot {
    pub fn new(skill: &crate::skill::SkillParams) -> Pilot {
        Pilot { eyes: Eyes::new(skill.reaction_frames), motor: std::collections::VecDeque::new(), frames: skill.motor_frames }
    }
    pub fn see(&mut self, obs: &Obs) -> Obs {
        let mut delayed = self.eyes.see(obs.clone()).clone();
        if let (Some(pid), Some(me)) = (obs.player, obs.player_ent()) {
            if let Some(slot) = delayed.entities.iter_mut().find(|e| e.id == pid) {
                *slot = me.clone();
            } else {
                delayed.entities.push(me.clone());
            }
            delayed.player = Some(pid);
        }
        delayed.camera = obs.camera;
        delayed.time = obs.time;
        delayed.weapon = obs.weapon.clone();
        delayed
    }
    pub fn press(&mut self, raw: Input) -> Input {
        self.motor.push_back(raw);
        if self.motor.len() > self.frames {
            self.motor.pop_front().unwrap_or_default()
        } else {
            Input::default()
        }
    }
}

pub const CAM_MIN_S: f32 = 0.3;
pub const NOVICE_FIRST_LOOK_S: f32 = 2.5;
pub const NOVICE_FIRST_LOOK_SPREAD_S: f32 = 1.0;

pub fn novice_first_look(seed: u64) -> f32 {
    let u = Rng::new(seed ^ 0x4c6f_6f6b).f32();
    NOVICE_FIRST_LOOK_S + NOVICE_FIRST_LOOK_SPREAD_S * (2.0 * u - 1.0)
}
pub const LAUNCH_VY: f32 = 40.0;

#[allow(clippy::too_many_arguments)]
pub fn cam_track(slot: &mut Option<CamIssue>, on: bool, kind: &str, now: f32, eye: Vec3, player: Vec3, what: &str, keys: &dyn Fn() -> String, dist: f32, out: &mut Vec<CamIssue>) {
    match (on, slot.as_mut()) {
        (true, None) => *slot = Some(CamIssue { kind: kind.into(), start: now, len: 0.0, eye, player, what: what.into(), keys: keys(), dist }),
        (true, Some(s)) => {
            s.len = now - s.start;
            if dist < s.dist {
                s.dist = dist;
                s.eye = eye;
                s.player = player;
            }
        }
        (false, Some(_)) => {
            if let Some(s) = slot.take() {
                if s.len >= CAM_MIN_S && out.len() < 8 {
                    out.push(s);
                }
            }
        }
        (false, None) => {}
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RaceEnd {
    pub place: u32,
    pub racers: u32,
    pub laps: u32,
    pub laps_done: u32,
    pub player_time: Option<f32>,
    pub winner_time: Option<f32>,
    pub winner: Option<u32>,
    pub win_place: u32,
}

impl RunResult {
    fn empty(spec: RunSpec) -> RunResult {
        RunResult {
            spec,
            outcome: Outcome::Timeout,
            time: 0.0,
            message: String::new(),
            score: 0.0,
            error: None,
            path: Vec::new(),
            progress: 0.0,
            progress_at: Vec3::ZERO,
            pickups_total: 0,
            pickups_taken: Vec::new(),
            gave_up: Vec::new(),
            quiet: Spell::default(),
            idle_time: 0.0,
            stuck: Vec::new(),
            fell: None,
            damage: Vec::new(),
            enemy_min_dist: None,
            enemies_seen: 0,
            counts: BTreeMap::new(),
            total_counts: Vec::new(),
            step_us_mean: 0.0,
            step_us_max: 0.0,
            steps: 0,
            nan: None,
            waves: Vec::new(),
            loss_at: None,
            score_times: Vec::new(),
            warnings: Vec::new(),
            jumps: 0,
            script_bot: false,
            laps: 0,
            race_end: None,
            rival_top: None,
            player_top: 0.0,
            place_changes: 0,
            frozen_time: 0.0,
            falls: Vec::new(),
            edge_falls: Vec::new(),
            frame_player: Vec::new(),
            frame_enemy: Vec::new(),
            frame_cam: None,
            frame_names: (None, None),
            boosts: 0,
            camera: Vec::new(),
            launch: None,
        }
    }
    pub fn won(&self) -> bool {
        self.outcome == Outcome::Won
    }
}

fn finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn noisy(mut input: Input, rng: &mut Rng, deg: f32) -> Input {
    if deg > 0.0 {
        let a = (rng.normal() * deg).to_radians();
        let (s, c) = a.sin_cos();
        let [x, y] = input.move_dir;
        input.move_dir = [x * c - y * s, x * s + y * c];
    }
    input
}

pub const CLOSE_GAP_M: f32 = 45.0;

#[derive(Default)]
struct RaceDriver {
    queue: std::collections::VecDeque<Input>,
    wobble: f32,
    lift: f32,
}

impl RaceDriver {
    fn drive(&mut self, line: Input, skill: Skill, frozen: bool, dt: f32, rng: &mut Rng) -> Input {
        let (delay, sigma, lifts) = match skill {
            Skill::Expert => (0, 0.0, 0.0),
            Skill::Good => (4, 0.3, 0.06),
            Skill::Novice => (9, 0.75, 0.2),
        };
        self.queue.push_back(line);
        let mut out = self.queue.front().cloned().unwrap_or_default();
        while self.queue.len() > delay {
            out = self.queue.pop_front().unwrap_or_default();
        }
        if frozen {
            return out;
        }
        self.wobble += -2.0 * self.wobble * dt + sigma * dt.sqrt() * rng.normal();
        if self.lift > 0.0 {
            self.lift -= dt;
        } else if rng.f32() < lifts * dt {
            self.lift = 0.6;
        }
        out.move_dir[0] = (out.move_dir[0] + self.wobble).clamp(-1.0, 1.0);
        if self.lift > 0.0 {
            out.move_dir[1] = out.move_dir[1].min(0.4);
        }
        out
    }
}

struct ProgressMeter {
    route: Option<Route>,
    seg: Option<usize>,
    lap_s: f32,
    laps: u32,
    start_cost: Option<f32>,
    genre: Genre,
    crossed: bool,
}

impl ProgressMeter {
    fn new(world: &World) -> ProgressMeter {
        let route = if world.genre == Genre::Kart || (world.track.is_some() && world.goals.is_empty()) {
            let r = Route::new(world.route(), world.track.as_ref().map(|t| t.closed).unwrap_or(false));
            if r.len > 1.0 {
                Some(r)
            } else {
                None
            }
        } else {
            None
        };
        ProgressMeter { route, seg: None, lap_s: 0.0, laps: 0, start_cost: None, genre: world.genre, crossed: false }
    }

    fn measure(&mut self, obs: &Obs, world: &World, taken: usize) -> Option<f32> {
        if let Some(r) = &obs.race {
            if let Some(me) = r.racers.iter().find(|x| x.player) {
                self.laps = me.laps;
                if me.laps == 0 && !self.crossed {
                    if me.progress.fract() < 0.5 && r.started {
                        self.crossed = true;
                    } else {
                        return Some(0.0);
                    }
                }
                return Some((me.progress / r.laps.max(1) as f32).clamp(0.0, 1.0));
            }
        }
        for e in &obs.events {
            if let Event::Metric { name, value } = e {
                if name == "progress" {
                    return Some(*value as f32);
                }
            }
        }
        let me = obs.player_ent()?;
        if let Some(r) = &self.route {
            let (seg, s, _) = r.project(me.pos, self.seg, 10);
            if let Some(prev) = self.seg {
                if r.closed && prev + 3 > r.segs() && seg < 3 {
                    self.laps += 1;
                }
            }
            self.seg = Some(seg);
            self.lap_s = s;
            return Some((self.laps as f32 * r.len + s) / r.len.max(1.0));
        }
        if let Some(g) = world.goals.first() {
            let cost = goal_cost(world, me.pos, me.bottom(), me.half, g.pos, g.half);
            let start = *self.start_cost.get_or_insert(cost.max(0.1));
            return Some((1.0 - cost / start).clamp(0.0, 1.0));
        }
        if !world.pickups.is_empty() {
            return Some(taken as f32 / world.pickups.len() as f32);
        }
        let _ = self.genre;
        None
    }
}

pub fn goal_cost(world: &World, pos: Vec3, feet_y: f32, half: Vec3, gpos: Vec3, ghalf: Vec3) -> f32 {
    if let Some(c) = world.caps.as_ref() {
        let feet = Vec3::new(pos.x, feet_y, pos.z);
        if let Some(s) = world.nav.surface_at(feet).or_else(|| world.nav.nearest_surface(feet)) {
            let touch = world.nav.touch_set(gpos, ghalf, half, c);
            if touch.contains(&s) {
                return (gpos - pos).length();
            }
            if let Some(path) = world.nav.path(s, &touch) {
                let mut cost = 0.0;
                let mut at = pos;
                for e in &path {
                    cost += (e.from_pt - at).length() + (e.to_pt - e.from_pt).length();
                    at = e.to_pt;
                }
                return cost + (gpos - at).length();
            }
            if let Some(&t) = touch.first() {
                let ts = &world.nav.surfaces[t];
                return (ts.centre() - pos).length() * 1.5 + 20.0;
            }
        }
    }
    (gpos - pos).length()
}

pub fn run_one(loader: &dyn Loader, world: &World, spec: &RunSpec) -> RunResult {
    let mut res = RunResult::empty(spec.clone());
    let opts = LoadOpts { seed: spec.seed, tunables: spec.tunables.clone(), overrides: spec.overrides.clone(), ..LoadOpts::default() };
    let mut sim = match loader.load(&opts) {
        Ok(s) => s,
        Err(e) => {
            res.outcome = Outcome::Error;
            res.message = e.message.clone();
            res.error = Some(e);
            return res;
        }
    };
    res.warnings = sim.warnings();
    let dt = sim.dt();
    let skill = spec.skill.params();
    let mut ctx = Ctx { rng: bot_rng(spec.seed, spec.skill, spec.bot), skill, dt, gave_up: Vec::new(), jumps: 0 };
    let mut bot = bots::make(spec.bot);
    let mut pilot = Pilot::new(&skill);
    let mut script_queue: std::collections::VecDeque<Input> = std::collections::VecDeque::new();
    let mut meter = ProgressMeter::new(world);
    let pickup_ids: HashSet<u32> = world.pickups.iter().map(|p| p.id).collect();
    res.pickups_total = pickup_ids.len();
    let mut alive_pickups = pickup_ids.clone();
    let max_steps = (spec.max_time / dt).ceil() as u64;
    let mut obs = sim.observe();
    let mut last_event_t = 0.0f32;
    let mut last_place: Option<u32> = None;
    let mut last_score = obs.score;
    let mut last_health = obs.health;
    let mut total_us = 0f64;
    let mut window: Vec<StuckSample> = Vec::new();
    let mut stuck_open: Option<Spell> = None;
    let mut last_ground = world.start;
    let mut ground_t = 0.0f32;
    let mut ground_vel = Vec3::ZERO;
    let mut cam_hist: std::collections::VecDeque<(f32, playset_scene::Camera)> = std::collections::VecDeque::new();
    let mut edge_open = false;
    let mut last_pid: Option<u32> = None;
    let mut fell_since: Option<(f32, Vec3, Vec3)> = None;
    let mut enemies_ids: HashSet<u32> = HashSet::new();
    let mut input = Input::default();
    let mut race_driver = RaceDriver::default();
    let boost_at = if world.genre == Genre::Kart { world.caps.as_ref().map(|c| c.top_speed * 1.08).filter(|t| *t > 1.0) } else { None };
    let mut boosting = false;
    let mut cam_inside: Option<CamIssue> = None;
    let mut last_hit: Option<f32> = None;
    let mut cam_sky: Option<CamIssue> = None;
    let mut cam_close: Option<CamIssue> = None;
    let mut keylog = KeyLog::default();
    let track_len = world.track_length().max(1.0);
    let fall_y = world.bounds.0.y.min(world.floor_y) - 15.0;
    let mut first_look = world.race_laps.is_none() && !matches!(spec.bot, BotKind::Pointer | BotKind::Idle | BotKind::Explorer);
    let mut look_from: Option<f32> = None;
    let look_for = novice_first_look(spec.seed);
    for step in 0..max_steps {
        let seen_owned = pilot.see(&obs);
        let seen: &Obs = &seen_owned;
        if spec.bot == BotKind::Script {
            match sim.bot_input() {
                Some(Ok(i)) if world.race_laps.is_some() => {
                    res.script_bot = true;
                    input = race_driver.drive(i, spec.skill, obs.frozen, dt, &mut ctx.rng);
                }
                Some(Ok(i)) => {
                    res.script_bot = true;
                    script_queue.push_back(i);
                    while script_queue.len() > skill.reaction_frames.max(1) {
                        input = noisy(script_queue.pop_front().unwrap(), &mut ctx.rng, skill.aim_noise_deg * 0.5);
                    }
                }
                Some(Err(e)) => {
                    res.outcome = Outcome::Error;
                    res.message = e.message.clone();
                    res.error = Some(e);
                    res.time = obs.time;
                    break;
                }
                None => input = Input::default(),
            }
        } else {
            let raw = bot.act(seen, world, &mut ctx);
            input = if spec.bot == BotKind::Pointer { raw } else { pilot.press(raw) };
        }
        if spec.skill == Skill::Novice && first_look && !obs.frozen && obs.race.is_none() {
            if look_from.is_none() {
                look_from = Some(obs.time);
            }
            if obs.time - look_from.unwrap_or(0.0) < look_for {
                input = Input::default();
            } else {
                first_look = false;
            }
        }
        let t0 = Instant::now();
        keylog.see(&input, obs.time);
        let r = sim.step(&input);
        let us = t0.elapsed().as_secs_f64() * 1e6;
        total_us += us;
        res.step_us_max = res.step_us_max.max(us as f32);
        res.steps = step + 1;
        if let Err(e) = r {
            res.outcome = Outcome::Error;
            res.message = e.message.clone();
            res.error = Some(e);
            res.time = obs.time;
            break;
        }
        let before = obs.player_ent().map(|p| p.pos);
        last_pid = obs.player.or(last_pid);
        obs = sim.observe();
        let now = obs.time;
        let frozen = obs.frozen;
        if frozen {
            last_event_t = now;
            res.frozen_time += dt;
            window.clear();
        }
        if let Some(r) = &obs.race {
            if r.started && last_place.is_some_and(|p| p != r.place) {
                last_event_t = now;
                res.place_changes += 1;
            }
            last_place = Some(r.place);
        }
        for ev in &obs.events {
            if let Event::Died { id } = ev {
                if world.genre != Genre::Flyer && Some(*id) == obs.player.or(last_pid) && now - ground_t > 0.35 && !edge_open && res.edge_falls.len() < 32 {
                    edge_open = true;
                    let seen = cam_hist.iter().filter(|c| c.0 <= ground_t && ground_t - c.0 < 4.0).find(|c| crate::bots::in_view(&c.1, last_ground, 0.0)).map(|c| ground_t - c.0);
                    let h = Vec3::new(ground_vel.x, 0.0, ground_vel.z);
                    res.edge_falls.push(EdgeFall { t: ground_t, from: last_ground, speed: h.length(), dir: h.normalize_or_zero(), seen, knocked: last_hit.is_some_and(|t| ground_t - t < 1.0) });
                }
            }
        }
        for ev in &obs.events {
            if let Event::Hit { target, .. } = ev {
                if Some(*target) == obs.player {
                    last_hit = Some(now);
                }
            }
            match ev {
                Event::Score { .. } | Event::Hit { .. } | Event::Died { .. } | Event::Checkpoint { .. } | Event::Interact { .. } | Event::Lap { .. } => last_event_t = now,
                Event::Destroyed { id } => {
                    if alive_pickups.remove(id) {
                        res.pickups_taken.push(*id);
                        last_event_t = now;
                    }
                }
                Event::Wave { n } => {
                    res.waves.push((*n, now));
                    last_event_t = now;
                }
                Event::Fell { id } if Some(*id) == obs.player => {
                    if let Some(p) = before {
                        res.falls.push((now, p));
                    }
                }
                _ => {}
            }
        }
        if obs.score != last_score {
            res.score_times.push((now, obs.score));
            last_score = obs.score;
            last_event_t = now;
        }
        if let (Some(a), Some(b)) = (last_health, obs.health) {
            if b < a - 1e-4 {
                res.damage.push((now, a - b));
                last_event_t = now;
            }
        }
        last_health = obs.health;
        if now - last_event_t > res.quiet.len {
            res.quiet = Spell { at: last_ground, start: last_event_t, len: now - last_event_t };
        }
        if step % 15 == 0 && !alive_pickups.is_empty() {
            let present: HashSet<u32> = obs.entities.iter().filter(|e| e.has_any(PICKUP)).map(|e| e.id).collect();
            let gone: Vec<u32> = alive_pickups.iter().filter(|id| !present.contains(id)).copied().collect();
            for id in gone {
                alive_pickups.remove(&id);
                res.pickups_taken.push(id);
                last_event_t = now;
            }
        }
        if let Some(me) = obs.player_ent() {
            if !finite(me.pos) || !finite(me.vel) {
                res.outcome = Outcome::Nan;
                res.nan = Some((now, format!("player position {:?} velocity {:?}", me.pos, me.vel)));
                res.time = now;
                break;
            }
            let hs = Vec3::new(me.vel.x, 0.0, me.vel.z).length();
            if hs < 0.3 && me.vel.y.abs() < 0.3 && !frozen {
                res.idle_time += dt;
            }
            res.player_top = res.player_top.max(hs);
            if me.vel.y > LAUNCH_VY && res.launch.is_none() && world.genre != Genre::Flyer {
                res.launch = Some((now, me.pos, me.vel.y, last_hit));
            }
            if let Some(top) = boost_at {
                if hs > top && !boosting {
                    res.boosts += 1;
                    last_event_t = now;
                }
                boosting = hs > top * 0.97;
            }
            if me.grounded {
                last_ground = me.pos;
                ground_t = now;
                ground_vel = me.vel;
                fell_since = None;
                edge_open = false;
            }
            if step % 60 == 30 && !frozen && now > 1.0 {
                if let Some(fr) = crate::framing::measure(&obs, Some(sim.as_ref())) {
                    if let Some(p) = fr.player {
                        res.frame_player.push(p);
                        if res.frame_cam.is_none() {
                            res.frame_cam = obs.camera.clone();
                        }
                    }
                    if res.frame_enemy.len() < 400 {
                        res.frame_enemy.extend(fr.enemies.iter().take(16));
                    }
                    if res.frame_names.0.is_none() {
                        res.frame_names.0 = fr.player_name.clone();
                    }
                    if res.frame_names.1.is_none() {
                        res.frame_names.1 = fr.enemy_name.clone();
                    }
                }
            }
            if step % 3 == 0 {
                if let Some(c) = obs.camera.clone() {
                    cam_hist.push_back((now, c));
                    while cam_hist.front().is_some_and(|c| now - c.0 > 5.0) {
                        cam_hist.pop_front();
                    }
                }
            }
            if me.pos.y < fall_y && fell_since.is_none() && res.fell.is_none() {
                fell_since = Some((now, last_ground, me.pos));
            }
            if let Some((t, from, at)) = fell_since {
                if now - t > 2.0 && !obs.lost && !obs.won {
                    res.fell = Some((t, from, at));
                }
            }
            if step % 5 == 0 && obs.race.is_some() {
                if let (Some(r), false) = (&obs.race, frozen) {
                    let mine = r.racers.iter().find(|x| x.player).map(|x| x.progress);
                    let close = mine.is_some_and(|m| r.racers.iter().any(|x| !x.player && x.finished.is_none() && (x.progress - m).abs() * track_len < CLOSE_GAP_M));
                    if close {
                        last_event_t = now;
                    }
                }
                for e in obs.entities.iter().filter(|e| Some(e.id) != obs.player && (e.has("rival") || e.has("racer"))) {
                    let v = Vec3::new(e.vel.x, 0.0, e.vel.z).length();
                    if res.rival_top.is_none_or(|r| v > r.1) {
                        res.rival_top = Some((e.id, v));
                    }
                }
            }
            if step % 15 == 0 && !frozen {
                res.path.push((now, me.pos));
                window.push(StuckSample { t: now, pos: me.pos, push: input.move_dir });
                while window.first().is_some_and(|w| now - w.t > 3.0) {
                    window.remove(0);
                }
                let span = window.first().map(|w| now - w.t).unwrap_or(0.0);
                if stuck_window(&window, me.pos) {
                    match stuck_open.as_mut() {
                        Some(s) => s.len = now - s.start,
                        None => stuck_open = Some(Spell { at: me.pos, start: now - span, len: span }),
                    }
                } else if let Some(s) = stuck_open.take() {
                    res.stuck.push(s);
                }
                if let Some(p) = meter.measure(&obs, world, res.pickups_taken.len()) {
                    if p > res.progress + 1e-4 {
                        res.progress = p;
                        res.progress_at = me.pos;
                    }
                }
            }
            if step % 5 == 0 {
                for e in obs.entities.iter().filter(|e| e.has_any(ENEMY)) {
                    enemies_ids.insert(e.id);
                    let d = (e.pos - me.pos).length() - e.half.max_element() - me.half.max_element();
                    res.enemy_min_dist = Some(res.enemy_min_dist.map_or(d, |m: f32| m.min(d)));
                }
            }
        }
        if step % 6 == 0 {
            if let Some(p) = sim.camera_probe() {
                let pp = obs.player_ent().map(|e| e.pos).unwrap_or(Vec3::ZERO);
                let keys = || keylog.text(now);
                cam_track(&mut cam_inside, p.inside.is_some(), "inside", now, p.eye, pp, p.inside.as_deref().unwrap_or(""), &keys, 0.0, &mut res.camera);
                cam_track(&mut cam_close, p.close.is_some() && p.inside.is_none(), "close", now, p.eye, pp, if p.pulled { "pulled" } else { "" }, &keys, p.close.unwrap_or(0.0), &mut res.camera);
                cam_track(&mut cam_sky, p.sky && p.inside.is_none(), "sky", now, p.eye, pp, "", &keys, 0.0, &mut res.camera);
            }
        }
        if step % 60 == 0 {
            res.total_counts.push(obs.entities.len() as u32);
            let mut by: BTreeMap<&str, u32> = BTreeMap::new();
            for e in &obs.entities {
                let k = e.tags.first().map(|s| s.as_str()).unwrap_or(e.prefab.as_str());
                *by.entry(k).or_insert(0) += 1;
            }
            let n = res.total_counts.len();
            for (k, v) in by {
                let series = res.counts.entry(k.to_string()).or_insert_with(|| vec![0; n - 1]);
                series.resize(n - 1, 0);
                series.push(v);
            }
            for series in res.counts.values_mut() {
                series.resize(n, 0);
            }
        }
        if obs.won || obs.lost {
            res.outcome = if obs.won { Outcome::Won } else { Outcome::Lost };
            res.message = obs.message.clone();
            res.time = now;
            if obs.lost {
                res.loss_at = obs.player_ent().map(|p| p.pos);
            }
            break;
        }
        res.time = now;
    }
    if let Some(s) = stuck_open.take() {
        res.stuck.push(s);
    }
    for s in [cam_inside.take(), cam_close.take(), cam_sky.take()].into_iter().flatten() {
        if s.len >= CAM_MIN_S && res.camera.len() < 8 {
            res.camera.push(s);
        }
    }
    if res.outcome == Outcome::Won {
        res.progress = res.progress.max(1.0);
    }
    res.score = obs.score;
    res.laps = meter.laps;
    if let Some(r) = &obs.race {
        let me = r.racers.iter().find(|x| x.player);
        let winner = r.racers.iter().filter_map(|x| x.finished.map(|f| (x.id, f))).min_by(|a, b| a.1 .0.cmp(&b.1 .0));
        res.race_end = Some(RaceEnd {
            place: me.and_then(|m| m.finished.map(|f| f.0)).unwrap_or(r.place),
            racers: r.racers.len() as u32,
            laps: r.laps,
            laps_done: me.map(|m| m.laps).unwrap_or(0),
            player_time: me.and_then(|m| m.finished.map(|f| f.1)),
            winner_time: winner.map(|w| w.1 .1),
            winner: winner.map(|w| w.0),
            win_place: r.win_place,
        });
    }
    res.enemies_seen = enemies_ids.len();
    res.step_us_mean = if res.steps > 0 { (total_us / res.steps as f64) as f32 } else { 0.0 };
    res.gave_up = ctx.gave_up;
    res.jumps = ctx.jumps;
    let mut w = sim.warnings();
    for x in w.drain(..) {
        if !res.warnings.contains(&x) {
            res.warnings.push(x);
        }
    }
    res
}

#[derive(Clone, Copy, Debug)]
pub struct StuckSample {
    pub t: f32,
    pub pos: Vec3,
    pub push: [f32; 2],
}

pub const STUCK_WINDOW_S: f32 = 2.7;
pub const STUCK_MOVED_M: f32 = 1.0;
pub const STUCK_PUSHING: f32 = 0.7;
pub const STUCK_STEADY: f32 = 0.5;

pub fn stuck_window(window: &[StuckSample], now_pos: Vec3) -> bool {
    let (Some(first), Some(last)) = (window.first(), window.last()) else { return false };
    if last.t - first.t <= STUCK_WINDOW_S {
        return false;
    }
    let moved = window.iter().map(|w| (w.pos - now_pos).length()).fold(0.0, f32::max);
    let pushes: Vec<glam::Vec2> = window.iter().map(|w| glam::Vec2::from(w.push)).filter(|v| v.x.abs() + v.y.abs() > 0.5).collect();
    let pushing = pushes.len() as f32 / window.len() as f32;
    let steady = pushes.iter().map(|v| v.normalize_or_zero()).sum::<glam::Vec2>().length() / pushes.len().max(1) as f32;
    moved < STUCK_MOVED_M && pushing > STUCK_PUSHING && steady > STUCK_STEADY
}

pub fn threads() -> usize {
    std::env::var("PLAYSET_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 16))
}

pub fn run_many(loader: &dyn Loader, world: &World, specs: &[RunSpec], threads: usize) -> Vec<RunResult> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, RunResult)>> = Mutex::new(Vec::with_capacity(specs.len()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1).min(specs.len().max(1)) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= specs.len() {
                    break;
                }
                let r = run_one(loader, world, &specs[i]);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}
