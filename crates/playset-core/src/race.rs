use glam::{Quat, Vec3};
use playset_scene::AudioCmd;

use crate::val::{Opts, Val};
use crate::world::{CtrlKind, EntityId};
use crate::{Core, GameState};

pub const RACE_OPTS: &[&str] = &["laps", "rivals", "opponents", "kart", "prefab", "color", "colors", "countdown", "win", "skill", "grid", "music", "scrape", "boosts", "rubberBand"];

pub const SCRAPE_DRAG: f32 = 0.28;
pub const LEAD_EASE_PER_M: f32 = 0.006;
pub const LEAD_EASE_MAX: f32 = 0.12;

#[derive(Clone, Debug, Default)]
pub struct Racer {
    pub id: EntityId,
    pub idx: usize,
    pub init: bool,
    pub sector: usize,
    pub mask: u32,
    pub laps: u32,
    pub progress: f32,
    pub lap_start: f32,
    pub last_lap: Option<f32>,
    pub best: Option<f32>,
    pub finished: Option<(u32, f32)>,
    pub player: bool,
    pub last_good: usize,
    pub lane: f32,
    pub stuck: f32,
    pub reverse: f32,
    pub off_road: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Race {
    pub laps: u32,
    pub racers: Vec<Racer>,
    pub go_at: f32,
    pub started: bool,
    pub count_shown: i32,
    pub finished: u32,
    pub win_place: u32,
    pub start_time: f32,
    pub engine: Option<u32>,
    pub skid: Option<u32>,
    pub scrape: f32,
    pub rubber_band: Option<bool>,
    pub length: f32,
}

const COLORS: &[&str] = &["#2f7de1", "#f2c230", "#33b35a", "#9b5de5", "#ff8c42", "#20c4c4", "#ef5da8"];

impl Core {
    pub fn race_running(&self) -> bool {
        self.race.as_ref().map(|r| r.started).unwrap_or(true)
    }

    pub fn start_race(&mut self, opts: &Val) -> Result<Val, String> {
        let mut o = Opts::new(opts, "g.race")?;
        let laps = o.num_or(&["laps"], 3.0)?.max(1.0) as u32;
        let rivals = o.num_or(&["rivals", "opponents"], 5.0)?.clamp(0.0, 7.0) as usize;
        let prefab = o.str(&["kart", "prefab"])?.unwrap_or("kart").to_string();
        let color = o.take(&["color"]).cloned();
        let colors = o.take(&["colors"]).cloned();
        let countdown = o.num_or(&["countdown"], 3.0)?.clamp(0.0, 10.0);
        let win_place = o.num_or(&["win"], 1.0)?.max(1.0) as u32;
        let skill = o.take(&["skill"]).cloned();
        let grid_slot = o.num(&["grid"])?;
        let music = o.take(&["music"]).cloned();
        let scrape = o.num_or(&["scrape"], SCRAPE_DRAG)?.max(0.0);
        let boosts = o.take(&["boosts"]).cloned();
        let rubber_band = o.bool(&["rubberBand"]);
        o.finish(RACE_OPTS)?;
        if self.track.is_none() {
            self.build_track(&Val::Nil)?;
        }
        let grid = self.track_grid.clone();
        let yaw = self.track_yaw;
        let mut ids = Vec::new();
        let (smin, smax) = match &skill {
            Some(Val::Num(n)) => (*n as f32, *n as f32),
            Some(Val::List(l)) if l.len() == 2 => (l[0].f32().unwrap_or(0.85), l[1].f32().unwrap_or(0.95)),
            _ => (0.76, 0.9),
        };
        for i in 0..rivals {
            let at = grid.get(i).copied().unwrap_or(Vec3::ZERO);
            let col = match &colors {
                Some(Val::List(l)) if !l.is_empty() => l[i % l.len()].clone(),
                _ => Val::Str(COLORS[i % COLORS.len()].into()),
            };
            let sk = if rivals > 1 { smax - (smax - smin) * i as f32 / (rivals - 1) as f32 } else { smax };
            let so = vec![
                ("at".to_string(), Val::from(at)),
                ("rot".to_string(), Val::from(yaw.to_degrees())),
                ("control".to_string(), Val::Str("kart".into())),
                ("ai".to_string(), Val::Map(vec![("type".into(), Val::Str("racer".into())), ("skill".into(), Val::from(sk))])),
                ("color".to_string(), col),
                ("tags".to_string(), Val::List(vec![Val::Str("rival".into()), Val::Str("racer".into())])),
            ];
            ids.push(self.spawn(&prefab, &Val::Map(so))?);
        }
        let player = match self.player_id_any() {
            Some(p) => p,
            None => {
                let slot = grid_slot.map(|g| g as usize).unwrap_or(rivals).min(grid.len().saturating_sub(1));
                let at = grid.get(slot).copied().unwrap_or(Vec3::ZERO);
                let mut so = vec![
                    ("at".to_string(), Val::from(at)),
                    ("rot".to_string(), Val::from(yaw.to_degrees())),
                    ("control".to_string(), Val::Str("kart".into())),
                    ("tags".to_string(), Val::List(vec![Val::Str("player".into()), Val::Str("racer".into())])),
                ];
                so.push(("color".to_string(), color.unwrap_or(Val::Str("#e5484d".into()))));
                self.spawn(&prefab, &Val::Map(so))?
            }
        };
        let mut racers = vec![Racer { id: player, player: true, ..Racer::default() }];
        for e in self.store.iter() {
            if e.id != player && e.ai.as_ref().is_some_and(|a| a.kind == crate::ai::AiKind::Racer) {
                let k = racers.len() as f32;
                racers.push(Racer { id: e.id, lane: ((k * 0.618).fract() - 0.5) * 0.7, ..Racer::default() });
            }
        }
        let length = self.track.as_ref().map(|t| (0..t.center.len()).map(|i| t.center[i].distance(t.center[(i + 1) % t.center.len()])).sum()).unwrap_or(0.0);
        self.laps_to_win = Some(laps);
        self.hud.score = Some(false);
        self.hud.lives = Some(false);
        self.hud.health = Some(false);
        self.rules.fall = false;
        if let Some(b) = &boosts {
            if self.boost_bodies.is_empty() {
                self.place_boosts(b, "g.race")?;
            }
        }
        self.race = Some(Race { laps, racers, go_at: countdown, started: countdown <= 0.0, count_shown: -1, win_place, scrape, rubber_band, length, ..Race::default() });
        if let Some(Val::Str(m)) = &music {
            self.audio.push(AudioCmd::Music { style: m.clone(), bpm: 0.0, key: String::new(), seed: self.seed });
            self.music_on = true;
        }
        Ok(Val::map(vec![("player", Val::from(player.0)), ("rivals", Val::List(ids.iter().map(|i| Val::from(i.0)).collect()))]))
    }

    pub fn step_race(&mut self, dt: f32) {
        let Some(mut race) = self.race.take() else { return };
        if self.state != GameState::Playing {
            self.race = Some(race);
            return;
        }
        if !race.started {
            race.go_at -= dt;
            let left = race.go_at.ceil() as i32;
            if left != race.count_shown && left >= 1 && left <= 3 {
                race.count_shown = left;
                self.banner(&left.to_string(), 0.9);
                self.sfx("countdown", 0.8, 1.0, 0.0);
            }
            if race.go_at <= 0.0 {
                race.started = true;
                race.start_time = self.time;
                self.banner("GO!", 1.0);
                self.sfx("go", 1.0, 1.0, 0.0);
                self.shake(0.15);
                for r in race.racers.iter_mut() {
                    r.lap_start = self.time;
                }
            }
        }
        let Some(track) = self.track.clone() else {
            self.race = Some(race);
            return;
        };
        let n = track.center.len();
        if n < 8 {
            self.race = Some(race);
            return;
        }
        let water = self.terrain.as_ref().and_then(|t| t.water).or(self.env.water_level);
        let ky = self.kill_y.unwrap_or(-30.0);
        let mut events: Vec<(EntityId, u32, f32, bool)> = Vec::new();
        let mut respawn: Vec<(EntityId, usize)> = Vec::new();
        let mut scrape: Vec<(EntityId, Vec3)> = Vec::new();
        for r in race.racers.iter_mut() {
            let Some(e) = self.store.get(r.id) else { continue };
            let pos = e.pos;
            let best = if !r.init {
                (0..n).min_by(|a, b| track.center[*a].distance_squared(pos).total_cmp(&track.center[*b].distance_squared(pos))).unwrap_or(0)
            } else {
                let mut bi = r.idx;
                let mut bd = f32::MAX;
                for k in 0..40 {
                    let i = (r.idx + n - 12 + k) % n;
                    let d = track.center[i].distance_squared(pos);
                    if d < bd {
                        bd = d;
                        bi = i;
                    }
                }
                bi
            };
            let off = Vec3::new(track.center[best].x - pos.x, 0.0, track.center[best].z - pos.z).length();
            let drowned = water.is_some_and(|w| pos.y < w - 0.6);
            if race.started && off > track.width * 0.5 + 0.55 && off < track.width * 0.5 + 3.0 && e.vel.length() > 6.0 {
                scrape.push((r.id, e.vel));
            }
            if drowned || pos.y < ky || off > track.width * 3.0 {
                respawn.push((r.id, r.last_good));
            } else if off < track.width * 0.6 {
                r.last_good = best;
            }
            r.idx = best;
            r.off_road = off > track.width * 0.5 + 1.0;
            let spd = e.ctrl_state.speed.abs();
            if race.started && r.finished.is_none() && spd < 1.5 && r.reverse <= 0.0 {
                r.stuck += dt;
                if r.stuck > 1.0 {
                    r.stuck = 0.0;
                    r.reverse = 0.9;
                }
            } else {
                r.stuck = 0.0;
                r.reverse = (r.reverse - dt).max(0.0);
            }
            let sector = best * 8 / n;
            if !r.init {
                r.init = true;
                r.sector = sector;
                r.mask = 1 << sector;
            } else if sector != r.sector {
                r.mask |= 1 << sector;
                if sector == 0 && r.sector == 7 && (r.mask & 0xfe) == 0xfe && race.started && r.finished.is_none() {
                    r.laps += 1;
                    r.mask = 1;
                    let lap_t = self.time - r.lap_start;
                    r.lap_start = self.time;
                    r.last_lap = Some(lap_t);
                    r.best = Some(r.best.map(|b| b.min(lap_t)).unwrap_or(lap_t));
                    if r.laps >= race.laps {
                        race.finished += 1;
                        r.finished = Some((race.finished, self.time - race.start_time));
                    }
                    events.push((r.id, r.laps, lap_t, r.player));
                }
                r.sector = sector;
            }
            let extra = if r.finished.is_some() { 1000.0 - r.finished.unwrap().0 as f32 } else { 0.0 };
            let before_line = r.laps == 0 && r.sector == 7 && r.mask & 0x7e == 0;
            r.progress = extra + r.laps as f32 + best as f32 / n as f32 - if before_line { 1.0 } else { 0.0 };
        }
        let race_scrape = race.scrape;
        for (id, v) in scrape {
            let k = 1.0 - race_scrape * dt;
            self.set_velocity(id, Vec3::new(v.x * k, v.y, v.z * k));
        }
        for (id, idx) in respawn {
            let i = idx % n;
            let p = track.center[i] + Vec3::Y * 0.8;
            let t = (track.center[(i + 2) % n] - track.center[i]).normalize_or(Vec3::Z);
            let rot = Quat::from_rotation_y(t.x.atan2(t.z));
            self.fx_at("splash", self.store.get(id).map(|e| e.pos).unwrap_or(p), None, 1.0);
            self.move_entity(id, p, Some(rot));
            self.set_velocity(id, Vec3::ZERO);
            if race.racers.iter().any(|r| r.id == id && r.player) {
                self.sfx("splash", 0.8, 1.0, 0.0);
                self.flash_screen([1.0, 1.0, 1.0], 0.25, 0.4);
                self.push_game_event("fell", Some(id), None, 0.0, "");
            }
        }
        let mut order: Vec<(EntityId, f32)> = race.racers.iter().map(|r| (r.id, r.progress)).collect();
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        let place = order.iter().position(|(id, _)| race.racers.first().is_some_and(|r| r.id == *id)).map(|p| p as u32 + 1).unwrap_or(1);
        self.status.place = Some(place);
        let total = race.laps;
        let count = race.racers.len() as u32;
        for (id, lap, lap_t, is_player) in events {
            if !is_player {
                continue;
            }
            self.push_game_event("lap", Some(id), None, lap as f64, &format!("{lap_t:.2}"));
            let hs: Vec<u32> = self.subs.iter().filter(|s| s.kind == crate::events::EvKind::Timer && s.key == "lap").map(|s| s.handler).collect();
            for h in &hs {
                self.emit(*h, lap as f64, lap_t as f64, 0.0);
            }
            if lap >= total {
                let r = race.racers.iter().find(|r| r.player).cloned().unwrap_or_default();
                let fin = r.finished.map(|f| f.0).unwrap_or(place);
                let msg = format!("{} of {count}  ·  {}  ·  best lap {}", crate::track::ordinal(fin), crate::hud::fmt_time(r.finished.map(|f| f.1).unwrap_or(self.time)), crate::hud::fmt_time(r.best.unwrap_or(lap_t)));
                if fin <= race.win_place {
                    self.win(&msg);
                } else {
                    self.lose(&msg);
                }
            } else {
                self.sfx("checkpoint", 0.9, 1.0, 0.0);
                if lap + 1 == total {
                    self.banner("Final lap!", 1.6);
                } else {
                    self.banner(&format!("Lap {}/{}", lap + 1, total), 1.4);
                }
                self.pop_text(self.store.get(id).map(|e| e.pos + Vec3::Y * 2.0).unwrap_or(Vec3::ZERO), &crate::hud::fmt_time(lap_t));
            }
        }
        self.race = Some(race);
        self.step_kart_juice(dt);
    }

    pub fn racer_info(&self) -> Option<(u32, u32, u32, f32, Option<f32>, u32)> {
        let race = self.race.as_ref()?;
        let r = race.racers.iter().find(|r| r.player)?;
        let cur = if race.started { self.time - r.lap_start } else { 0.0 };
        Some(((r.laps + 1).min(race.laps), race.laps, self.status.place.unwrap_or(1), cur, r.best, race.racers.len() as u32))
    }

    pub fn race_finished_by_player(&self) -> bool {
        self.race.as_ref().is_some_and(|race| race.racers.iter().any(|r| r.player && (r.finished.is_some() || r.laps >= race.laps)))
    }

    pub fn racer_progress(&self, id: EntityId) -> Option<f32> {
        self.race.as_ref()?.racers.iter().find(|r| r.id == id).map(|r| r.progress)
    }

    pub fn rival_pace(&self, id: EntityId) -> f32 {
        let Some(race) = self.race.as_ref().filter(|r| r.rubber_band != Some(false)) else { return 1.0 };
        let (Some(me), Some(player)) = (self.racer_progress(id), self.player_progress()) else { return 1.0 };
        let eases = race.rubber_band.unwrap_or(!self.boost_bodies.is_empty());
        let ease = if eases { ((me - player).max(0.0) * race.length * LEAD_EASE_PER_M).min(LEAD_EASE_MAX) } else { 0.0 };
        let catch_up = ((player - me - 0.06).max(0.0) * 0.8).min(0.04);
        1.0 - ease + catch_up
    }

    pub fn player_progress(&self) -> Option<f32> {
        self.race.as_ref()?.racers.iter().find(|r| r.player).map(|r| r.progress)
    }

    fn step_kart_juice(&mut self, dt: f32) {
        let karts: Vec<(EntityId, Vec3, Vec3, playset_physics::ControllerState, bool)> = self
            .store
            .iter()
            .filter(|e| e.ctrl == Some(CtrlKind::Kart) && !e.dead)
            .map(|e| (e.id, e.pos, e.forward(), e.ctrl_state, e.ai.is_none() && self.has_tag_name(e, "player")))
            .collect();
        let top = 24.0f32;
        for (id, pos, fwd, st, player) in karts {
            let right = fwd.cross(Vec3::Y);
            let rear = pos - fwd * 0.9 + Vec3::Y * 0.15;
            let off_road = self.race.as_ref().and_then(|r| r.racers.iter().find(|x| x.id == id)).map(|x| x.off_road).unwrap_or(false);
            if st.drifting && st.grounded && st.speed > 6.0 {
                let col = match st.drift_level {
                    0 => [0.85, 0.85, 0.85],
                    1 => [0.3, 0.65, 1.0],
                    2 => [1.0, 0.6, 0.15],
                    _ => [0.85, 0.35, 1.0],
                };
                for s in [-1.0f32, 1.0] {
                    let opts = playset_fx::EmitOpts { color: Some(col), scale: 1.0, count: None, dir: Some(-fwd + Vec3::Y * 0.45 + right * 0.25 * s) };
                    self.fx.emit("drift_sparks", rear + right * 0.6 * s, &opts);
                }
                if self.rng.f32() < 0.25 {
                    self.fx_at("skid", rear, None, 0.6);
                }
            }
            let wn = st.wall_normal;
            let scraping = wn != Vec3::ZERO && st.speed.abs() > 4.0;
            if scraping {
                let side = pos - wn * 0.75 + Vec3::Y * 0.35;
                let opts = playset_fx::EmitOpts { color: Some([1.0, 0.7, 0.3]), scale: 0.8, count: Some(if st.wall_hit > 3.0 { 10 } else { 3 }), dir: Some(wn + Vec3::Y * 0.6 - fwd * 0.5) };
                self.fx.emit("spark", side, &opts);
                if player && st.wall_hit > 3.0 {
                    self.sfx("hit", (0.25 + st.wall_hit * 0.04).min(0.7), 0.7, 0.0);
                    self.shake((st.wall_hit * 0.02).min(0.25));
                }
            }
            if st.boost > 0.05 {
                for s in [-1.0f32, 1.0] {
                    let opts = playset_fx::EmitOpts { color: None, scale: 1.0, count: None, dir: Some(-fwd) };
                    self.fx.emit("boost_flame", pos - fwd * 1.05 + Vec3::Y * 0.42 + right * 0.16 * s, &opts);
                }
            }
            if off_road && st.grounded && st.speed.abs() > 4.0 {
                let opts = playset_fx::EmitOpts { color: None, scale: 1.0, count: None, dir: Some(-fwd + Vec3::Y * 0.6) };
                self.fx.emit("dirt", rear, &opts);
            }
            if st.grounded && st.speed.abs() < 2.0 && self.rng.f32() < 0.12 {
                let opts = playset_fx::EmitOpts { color: None, scale: 1.0, count: Some(1), dir: Some(-fwd + Vec3::Y * 0.3) };
                self.fx.emit("exhaust", pos - fwd * 1.0 + Vec3::Y * 0.35 + right * 0.16, &opts);
            }
            if player && (st.speed.abs() > top * 0.85 || st.boost > 0.05) {
                let (eye, look) = (self.cam.out_eye, self.cam.out_look);
                let cf = (look - eye).normalize_or(fwd);
                let opts = playset_fx::EmitOpts { color: None, scale: 1.0, count: None, dir: Some(cf) };
                self.fx.carry = fwd * st.speed;
                self.fx.emit("speed_lines", eye, &opts);
            }
            let prev_boost = self.store.get(id).map(|e| e.prev_boost).unwrap_or(0.0);
            if st.boost > 0.05 && prev_boost <= 0.05 {
                self.fx_at("boost", rear, None, 1.0);
                if player {
                    if st.surface == playset_physics::Surface::Boost {
                        self.sfx("whoosh", 0.9, 1.1, 0.0);
                    }
                    self.sfx("boost", 0.9, 1.0, 0.0);
                    self.shake(0.12);
                }
            }
            if let Some(e) = self.store.get_mut(id) {
                e.prev_boost = st.boost;
            }
            if player {
                let top = 26.0;
                let pitch = 0.7 + (st.speed.abs() / top).min(1.3) * 0.9 + st.boost * 0.2;
                let vol = 0.35 + (st.throttle.abs() * 0.25);
                match self.race.as_ref().and_then(|r| r.engine) {
                    Some(lid) => self.audio.push(AudioCmd::LoopSet { id: lid, volume: vol, pitch }),
                    None => {
                        self.next_handler += 1;
                        let lid = self.next_handler;
                        self.audio.push(AudioCmd::LoopStart { id: lid, name: "engine".into(), volume: vol, pitch });
                        if let Some(r) = self.race.as_mut() {
                            r.engine = Some(lid);
                        }
                    }
                }
                let skid_on = (st.drifting && st.grounded && st.speed > 6.0) || scraping;
                let (svol, spitch) = if scraping { (0.55, 1.45) } else { (0.4, 1.0) };
                match (skid_on, self.race.as_ref().and_then(|r| r.skid)) {
                    (true, None) => {
                        self.next_handler += 1;
                        let lid = self.next_handler;
                        self.audio.push(AudioCmd::LoopStart { id: lid, name: "skid".into(), volume: svol, pitch: spitch });
                        if let Some(r) = self.race.as_mut() {
                            r.skid = Some(lid);
                        }
                    }
                    (true, Some(lid)) => self.audio.push(AudioCmd::LoopSet { id: lid, volume: svol, pitch: spitch }),
                    (false, Some(lid)) => {
                        self.audio.push(AudioCmd::LoopStop { id: lid });
                        if let Some(r) = self.race.as_mut() {
                            r.skid = None;
                        }
                    }
                    _ => {}
                }
            }
        }
        let _ = dt;
    }

    pub fn stop_race_audio(&mut self) {
        if let Some(r) = self.race.as_mut() {
            for lid in [r.engine.take(), r.skid.take()].into_iter().flatten() {
                self.audio.push(AudioCmd::LoopStop { id: lid });
            }
        }
    }
}

impl Core {
    fn track_follow_input(&self) -> Option<playset_scene::Input> {
        let track = self.track.as_ref()?;
        let e = self.store.get(self.player_id()?)?;
        if e.ctrl != Some(CtrlKind::Kart) {
            return None;
        }
        let n = track.center.len();
        if n < 4 {
            return None;
        }
        let pos = e.pos;
        let idx = (0..n).min_by(|a, b| track.center[*a].distance_squared(pos).total_cmp(&track.center[*b].distance_squared(pos)))?;
        let spd = e.ctrl_state.speed;
        let look = (3.0 + spd * 0.32).clamp(3.0, 10.0) as usize;
        let j = if track.closed { (idx + look) % n } else { (idx + look).min(n - 1) };
        let tgt = track.center[j];
        let f = e.forward();
        let to = Vec3::new(tgt.x - pos.x, 0.0, tgt.z - pos.z).normalize_or_zero();
        let right = Vec3::new(-f.z, 0.0, f.x);
        let steer = (to.dot(right) * 2.5).clamp(-1.0, 1.0);
        let thr = if to.dot(f) < 0.0 { -0.6 } else if steer.abs() > 0.8 && spd > 15.0 { 0.6 } else { 1.0 };
        Some(playset_scene::Input { move_dir: [steer, thr], ..Default::default() })
    }

    pub fn race_bot_input(&self) -> Option<playset_scene::Input> {
        let Some(race) = self.race.as_ref() else { return self.track_follow_input() };
        let id = race.racers.iter().find(|r| r.player)?.id;
        let (steer, thr) = self.racer_drive(id, 1.0)?;
        Some(playset_scene::Input { move_dir: [steer, thr], ..Default::default() })
    }

    pub fn racer_drive(&self, id: EntityId, skill: f32) -> Option<(f32, f32)> {
        let race = self.race.as_ref()?;
        let track = self.track.as_ref()?;
        let r = race.racers.iter().find(|r| r.id == id)?;
        let e = self.store.get(id)?;
        let n = track.center.len();
        if n < 4 || !r.init {
            return None;
        }
        if !race.started {
            return Some((0.0, 0.0));
        }
        let pos = e.pos;
        let fwd = e.forward();
        let f = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
        let spd = e.ctrl_state.speed;
        let look = (3.0 + spd * 0.32).clamp(3.0, 10.0) as usize;
        let i0 = (r.idx + look) % n;
        let tan = (track.center[(i0 + 1) % n] - track.center[(i0 + n - 1) % n]).normalize_or(Vec3::Z);
        let right = Vec3::new(tan.z, 0.0, -tan.x).normalize_or_zero();
        let hw = track.width * 0.5;
        let mut lane = r.lane;
        for o in race.racers.iter() {
            if o.id == id {
                continue;
            }
            let Some(oe) = self.store.get(o.id) else { continue };
            let d = oe.pos - pos;
            let ahead = d.dot(f);
            if ahead > 0.0 && ahead < 9.0 {
                let lat = d.dot(right) / hw;
                if (lat - lane).abs() < 0.45 {
                    lane = if lat > 0.0 { lat - 0.55 } else { lat + 0.55 };
                }
            }
        }
        let lane = lane.clamp(-0.6, 0.6);
        let tp = track.center[i0] + right * lane * hw;
        let to = Vec3::new(tp.x - pos.x, 0.0, tp.z - pos.z).normalize_or_zero();
        let side = to.dot(f.cross(Vec3::Y));
        let ang = side.atan2(to.dot(f));
        if r.reverse > 0.0 {
            return Some(((-ang * 3.0).clamp(-1.0, 1.0), -1.0));
        }
        let steer = (ang * 2.4).clamp(-1.0, 1.0);
        let corner = (1.0 - (ang.abs() - 0.35).max(0.0) * 1.1).clamp(0.45, 1.0);
        Some((steer, (skill * corner).clamp(0.2, 1.0)))
    }
}
