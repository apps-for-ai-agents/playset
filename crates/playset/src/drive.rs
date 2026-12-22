use playset_playtest::bots::{self, Bot, BotKind, Ctx};
use playset_playtest::media::Image;
use playset_playtest::sim::{GameLoader, GameSim, LoadOpts, Sim};
use playset_playtest::run::{bot_rng, Pilot};
use playset_playtest::skill::Skill;
use playset_playtest::world::World;
use playset_render::{RenderOptions, Renderer};
use playset_scene::{AudioCmd, Camera, Frame, Input};
use std::collections::BTreeMap;

pub struct DriveOpts {
    pub seed: u64,
    pub skill: Skill,
    pub bot: Option<String>,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
}

impl Default for DriveOpts {
    fn default() -> Self {
        DriveOpts { seed: 1, skill: Skill::Expert, bot: None, tunables: BTreeMap::new(), overrides: BTreeMap::new() }
    }
}

pub struct Driver {
    pub sim: GameSim,
    pub world: World,
    pub bot_name: String,
    bot: Option<Box<dyn Bot>>,
    script: bool,
    ctx: Ctx,
    pilot: Pilot,
    pub error: Option<String>,
    pub audio: Vec<(f32, AudioCmd)>,
    pub loader: GameLoader,
}

impl Driver {
    pub fn new(path: &str, o: &DriveOpts) -> Result<Driver, String> {
        let loader = GameLoader::from_path(path)?;
        let lo = LoadOpts { seed: o.seed, tunables: o.tunables.clone(), overrides: o.overrides.clone(), ..LoadOpts::default() };
        let game = loader.load_game(&lo).map_err(|e| format_err(&loader, &e))?;
        let mut sim = GameSim { game };
        let obs = sim.observe();
        let mut world = World::read(&sim, &obs);
        world.learn(&loader, &lo, &obs);
        let race = world.race_laps.is_some();
        let has_script = sim.game.has_bot() || race;
        let kind = match o.bot.as_deref() {
            None | Some("auto") => {
                if has_script {
                    Some(BotKind::Script)
                } else {
                    Some(BotKind::for_genre(world.genre))
                }
            }
            Some("none") | Some("idle") => None,
            Some(b) => Some(BotKind::parse(b).ok_or_else(|| format!("unknown bot \"{b}\"; bots: platformer, kart, marble, twinstick, topdown, pointer, explorer, script, none"))?),
        };
        let bot_name = match kind {
            Some(BotKind::Script) if race && !sim.game.has_bot() => "racing line".to_string(),
            Some(k) => k.name().to_string(),
            None => "none".into(),
        };
        let skill = o.skill.params();
        let ctx = Ctx { rng: bot_rng(o.seed, o.skill, kind.unwrap_or(BotKind::Idle)), skill, dt: sim.dt(), gave_up: Vec::new(), jumps: 0 };
        let pilot = Pilot::new(&skill);
        let script = kind == Some(BotKind::Script);
        let bot = match kind {
            Some(BotKind::Script) | None => None,
            Some(k) => Some(bots::make(k)),
        };
        Ok(Driver { sim, world, bot_name, bot, script, ctx, pilot, error: None, audio: Vec::new(), loader })
    }

    pub fn time(&self) -> f32 {
        self.sim.game.status().time
    }

    pub fn step(&mut self) {
        if self.error.is_some() {
            let _ = self.sim.game.step(&Input::default());
            self.collect_audio();
            return;
        }
        let obs = self.sim.observe();
        let input = if self.script {
            match self.sim.bot_input() {
                Some(Ok(i)) => i,
                Some(Err(e)) => {
                    self.error = Some(format!("bot: {}", e.message));
                    Input::default()
                }
                None => Input::default(),
            }
        } else if let Some(b) = self.bot.as_mut() {
            let seen = self.pilot.see(&obs);
            let raw = b.act(&seen, &self.world, &mut self.ctx);
            if self.bot_name == "pointer" {
                raw
            } else {
                self.pilot.press(raw)
            }
        } else {
            Input::default()
        };
        if let Err(e) = self.sim.game.step(&input) {
            self.error = Some(e.to_string());
        }
        self.collect_audio();
    }

    fn collect_audio(&mut self) {
        let t = self.time();
        for c in self.sim.game.take_audio() {
            self.audio.push((t, c));
        }
    }

    pub fn run_to(&mut self, t: f32) {
        let max = ((t - self.time()).max(0.0) * 60.0) as u64 + 120;
        for _ in 0..max {
            if self.time() + 1e-4 >= t {
                break;
            }
            self.step();
        }
    }

    pub fn frame(&self) -> Frame {
        self.sim.game.frame()
    }
}

pub fn format_err(loader: &GameLoader, e: &playset_playtest::sim::SimError) -> String {
    let mut s = format!("{}:{}: {}", loader.file_name(), e.line.map(|l| l.to_string()).unwrap_or_else(|| "?".into()), e.message);
    if !e.source_line.is_empty() {
        s.push_str(&format!("\n    {}", e.source_line.trim()));
    }
    if !e.hint.is_empty() {
        s.push_str(&format!("\n  hint: {}", e.hint));
    }
    s
}

pub struct View {
    pub renderer: Renderer,
    pub w: u32,
    pub h: u32,
}

impl View {
    pub fn new(w: u32, h: u32) -> Result<View, String> {
        let renderer = Renderer::new_offscreen_blocking(w, h, RenderOptions::default())?;
        Ok(View { renderer, w, h })
    }

    pub fn sync(&mut self, d: &mut Driver) {
        for (id, m) in d.sim.game.take_new_meshes() {
            self.renderer.upload_mesh(id, &m);
        }
    }

    pub fn shoot(&mut self, frame: &Frame) -> Image {
        self.renderer.render(frame);
        let px = self.renderer.capture();
        Image::from_rgba(self.w, self.h, px)
    }

    pub fn capture(&mut self, d: &mut Driver, camera: Option<Camera>) -> Image {
        self.sync(d);
        let mut f = d.frame();
        if let Some(c) = camera {
            f.camera = c;
            f.hud.clear();
        }
        self.shoot(&f)
    }
}

pub const ANGLES: &[&str] = &["game", "overview", "top", "side", "front", "player"];

pub fn fit_camera(dir: glam::Vec3, up: glam::Vec3, lo: glam::Vec3, hi: glam::Vec3, fov: f32, aspect: f32) -> Camera {
    let centre = (lo + hi) * 0.5;
    let dir = dir.normalize_or_zero();
    let fwd = -dir;
    let right = fwd.cross(up).normalize_or_zero();
    let u = right.cross(fwd);
    let t = (fov * 0.5).tan().max(0.05);
    let mut dist: f32 = 1.0;
    for i in 0..8 {
        let c = glam::Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
        let r = c - centre;
        let need = (r.dot(right).abs() / (t * aspect)).max(r.dot(u).abs() / t) - r.dot(fwd);
        dist = dist.max(need);
    }
    let dist = dist * 1.06 + 0.5;
    let eye = centre + dir * dist;
    Camera { eye: eye.into(), target: centre.into(), up: up.into(), fov_y: fov, near: 0.1, far: dist * 3.0 + 300.0, ortho_height: 0.0 }
}

pub fn angle_camera(angle: &str, d: &Driver, base: &Camera, aspect: f32) -> Result<Option<Camera>, String> {
    let (lo, hi) = interest_bounds(d);
    let ext = hi - lo;
    let long_z = ext.z > ext.x * 1.15;
    let fov = if base.fov_y > 0.2 && base.fov_y < 2.5 { base.fov_y } else { 50f32.to_radians() };
    let y = glam::Vec3::Y;
    let player = d.sim.observe().player_ent().map(|p| p.pos).unwrap_or(d.world.start);
    Ok(match angle {
        "game" => None,
        "overview" | "three-quarter" | "3q" => {
            let dir = if long_z { glam::Vec3::new(0.8, 0.62, 0.3) } else { glam::Vec3::new(0.3, 0.62, 0.8) };
            Some(fit_camera(dir, y, lo, hi, fov, aspect))
        }
        "top" => {
            let up = if long_z { glam::Vec3::X } else { glam::Vec3::NEG_Z };
            Some(fit_camera(y, up, lo, hi, fov, aspect))
        }
        "side" => {
            let dir = if long_z { glam::Vec3::new(1.0, 0.3, 0.0) } else { glam::Vec3::new(0.0, 0.3, 1.0) };
            Some(fit_camera(dir, y, lo, hi, fov, aspect))
        }
        "front" => {
            let dir = if long_z { glam::Vec3::new(0.0, 0.35, -1.0) } else { glam::Vec3::new(-1.0, 0.35, 0.0) };
            Some(fit_camera(dir, y, lo, hi, fov, aspect))
        }
        "player" => {
            let back = glam::Vec3::new(-6.0, 5.0, -6.0);
            Some(Camera { eye: (player + back).into(), target: (player + glam::Vec3::Y * 0.8).into(), up: [0.0, 1.0, 0.0], fov_y: fov, near: 0.1, far: 500.0, ortho_height: 0.0 })
        }
        other => return Err(format!("unknown angle \"{other}\"; angles: {}, all", ANGLES.join(", "))),
    })
}

fn interest_bounds(d: &Driver) -> (glam::Vec3, glam::Vec3) {
    let w = &d.world;
    let mut lo = glam::Vec3::splat(f32::MAX);
    let mut hi = glam::Vec3::splat(f32::MIN);
    let mut add = |p: glam::Vec3, h: glam::Vec3| {
        lo = lo.min(p - h);
        hi = hi.max(p + h);
    };
    add(w.start, w.player_half);
    for (a, b, id) in &w.statics {
        if (*b - *a).x > 150.0 && (*b - *a).z > 150.0 {
            continue;
        }
        let _ = id;
        add((*a + *b) * 0.5, (*b - *a) * 0.5);
    }
    for t in w.pickups.iter().chain(&w.goals).chain(&w.enemies).chain(&w.hazards).chain(&w.checkpoints).chain(&w.interactables).chain(&w.spots).chain(&w.targets) {
        add(t.pos, t.half);
    }
    if let Some(tr) = &w.track {
        for p in &tr.centre {
            add(*p, glam::Vec3::splat(tr.width * 0.5));
        }
    }
    if lo.x > hi.x {
        return (glam::Vec3::splat(-10.0), glam::Vec3::splat(10.0));
    }
    lo.y = lo.y.max(-2.0);
    (lo, hi)
}

pub fn parse_size(s: &str) -> Result<(u32, u32), String> {
    let (a, b) = s.split_once(['x', 'X']).ok_or_else(|| format!("--size wants WxH like 1280x720, got \"{s}\""))?;
    let w: u32 = a.trim().parse().map_err(|_| format!("bad width in \"{s}\""))?;
    let h: u32 = b.trim().parse().map_err(|_| format!("bad height in \"{s}\""))?;
    if !(16..=4096).contains(&w) || !(16..=4096).contains(&h) {
        return Err(format!("size {w}x{h} out of range 16..4096"));
    }
    Ok((w, h))
}

pub fn parse_set(v: &str, tunables: &mut BTreeMap<String, f64>, overrides: &mut BTreeMap<String, f64>) -> Result<(), String> {
    let (k, val) = v.split_once('=').ok_or_else(|| format!("--set wants name=value, got \"{v}\""))?;
    let x: f64 = val.trim().parse().map_err(|_| format!("--set {k}: \"{val}\" is not a number"))?;
    let k = k.trim().to_string();
    if playset_playtest::sim::OVERRIDES.contains(&k.as_str()) {
        overrides.insert(k, x);
    } else {
        tunables.insert(k, x);
    }
    Ok(())
}

pub struct Args {
    pub pos: Vec<String>,
    pub flags: BTreeMap<String, Vec<String>>,
}

impl Args {
    pub fn parse(args: &[String], switches: &[&str]) -> Args {
        let mut pos = Vec::new();
        let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if let Some(name) = a.strip_prefix("--").or_else(|| if a.len() == 2 && a.starts_with('-') { Some(&a[1..]) } else { None }) {
                if let Some((k, v)) = name.split_once('=') {
                    flags.entry(k.to_string()).or_default().push(v.to_string());
                } else if switches.contains(&name) || i + 1 >= args.len() {
                    flags.entry(name.to_string()).or_default().push(String::new());
                } else {
                    flags.entry(name.to_string()).or_default().push(args[i + 1].clone());
                    i += 1;
                }
            } else {
                pos.push(a.clone());
            }
            i += 1;
        }
        Args { pos, flags }
    }
    pub fn get(&self, k: &str) -> Option<&str> {
        self.flags.get(k).and_then(|v| v.last()).map(|s| s.as_str())
    }
    pub fn has(&self, k: &str) -> bool {
        self.flags.contains_key(k)
    }
    pub fn all(&self, k: &str) -> Vec<String> {
        self.flags.get(k).cloned().unwrap_or_default()
    }
    pub fn num(&self, k: &str, d: f32) -> Result<f32, String> {
        match self.get(k) {
            None => Ok(d),
            Some(v) => v.parse().map_err(|_| format!("--{k} wants a number, got \"{v}\"")),
        }
    }
}
