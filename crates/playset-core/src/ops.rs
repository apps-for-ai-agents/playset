use glam::{Quat, Vec3};
use playset_scene::{flags, presets, AudioCmd};

use crate::ai::Ai;
use crate::events::{EvKind, Sub, Subject};
use crate::meshgen;
use crate::val::{did_you_mean, rot_from_val, Opts, Val};
use crate::world::{BodyMode, EntityId};
use crate::{Core, Tunable};

pub type OpFn = fn(&mut Core, &[Val]) -> Result<Val, String>;

pub struct OpDef {
    pub name: &'static str,
    pub f: OpFn,
}

macro_rules! ops {
    ($($name:literal => $f:expr),* $(,)?) => {
        pub static OPS: &[OpDef] = &[$(OpDef { name: $name, f: $f }),*];
    };
}

ops! {
    "begin" => op_begin,
    "end" => op_end,
    "log" => op_log,
    "error_text" => op_error_text,
    "title" => op_title,
    "goal" => op_goal,
    "world" => op_world,
    "rules" => op_rules,
    "hud" => op_hud,
    "track" => op_track,
    "laps" => op_laps,
    "spawn" => op_spawn,
    "model" => op_model,
    "destroy" => op_destroy,
    "alive" => op_alive,
    "get" => op_get,
    "set" => op_set,
    "tag" => op_tag,
    "has" => op_has,
    "find" => op_find,
    "all" => op_all,
    "near" => op_near,
    "count" => op_count,
    "push" => op_push,
    "look_at" => op_look_at,
    "attach" => op_attach,
    "damage" => op_damage,
    "heal" => op_heal,
    "kill" => op_kill,
    "squash" => op_squash,
    "swing" => op_swing,
    "flash_entity" => op_flash_entity,
    "set_ai" => op_set_ai,
    "ray" => op_ray,
    "shoot" => op_shoot,
    "on" => op_on,
    "off" => op_off,
    "timer" => op_timer,
    "tween" => op_tween,
    "countdown" => op_countdown,
    "game_get" => op_game_get,
    "game_set" => op_game_set,
    "win" => op_win,
    "lose" => op_lose,
    "restart" => op_restart,
    "shake" => op_shake,
    "hitstop" => op_hitstop,
    "slowmo" => op_slowmo,
    "flash" => op_flash,
    "fx" => op_fx,
    "banner" => op_banner,
    "popup" => op_popup,
    "ui" => op_ui,
    "sfx" => op_sfx,
    "music" => op_music,
    "music_stop" => op_music_stop,
    "music_intensity" => op_music_intensity,
    "loop_start" => op_loop_start,
    "loop_set" => op_loop_set,
    "loop_stop" => op_loop_stop,
    "volume" => op_volume,
    "camera" => op_camera,
    "camera_get" => op_camera_get,
    "tune" => op_tune,
    "metric" => op_metric,
    "bot" => op_bot,
    "input" => op_input,
    "key" => op_key,
    "seed" => op_seed,
    "rand" => op_rand,
    "names" => op_list_names,
    "scatter" => op_scatter,
    "race" => op_race,
    "light" => op_light,
}

pub fn op_names() -> Vec<&'static str> {
    OPS.iter().map(|o| o.name).collect()
}

pub fn op_id(name: &str) -> Option<u32> {
    OPS.iter().position(|o| o.name == name).map(|i| i as u32)
}

pub fn call(core: &mut Core, id: u32, args: &[Val]) -> Result<Val, String> {
    match OPS.get(id as usize) {
        Some(op) => (op.f)(core, args),
        None => Err(format!("unknown op id {id}")),
    }
}

pub fn call_named(core: &mut Core, name: &str, args: &[Val]) -> Result<Val, String> {
    match op_id(name) {
        Some(id) => call(core, id, args),
        None => Err(format!("unknown op \"{name}\"")),
    }
}

fn arg(a: &[Val], i: usize) -> &Val {
    a.get(i).unwrap_or(&Val::Nil)
}

fn ent(c: &Core, a: &[Val], i: usize, what: &str) -> Result<EntityId, String> {
    let v = arg(a, i);
    let n = v.num().ok_or_else(|| format!("{what}: expected an entity, got {}.", v.describe()))?;
    let id = EntityId(n as u32);
    if c.store.get(id).is_none() {
        return Err(format!("{what}: that entity was destroyed. Check e.alive before using an entity you kept."));
    }
    Ok(id)
}

fn vec(a: &[Val], i: usize, what: &str) -> Result<Vec3, String> {
    let v = arg(a, i);
    v.vec3().ok_or_else(|| format!("{what}: expected [x, y, z], got {}.", v.describe()))
}

fn s<'a>(a: &'a [Val], i: usize) -> &'a str {
    arg(a, i).str().unwrap_or("")
}

fn num(a: &[Val], i: usize, d: f32) -> f32 {
    arg(a, i).f32().unwrap_or(d)
}

fn op_begin(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    let (run, dt) = c.begin_step();
    let mut out = Vec::with_capacity(3 + c.pending.len());
    out.push(Val::Num(if run { 1.0 } else { 0.0 }));
    out.push(Val::Num(dt as f64));
    out.push(Val::Num(c.time as f64));
    for x in c.pending.drain(..) {
        out.push(Val::Num(x));
    }
    Ok(Val::List(out))
}

fn op_end(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    c.end_step();
    Ok(Val::Nil)
}

fn op_log(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let msg = s(a, 1).to_string();
    if c.logs.len() < 5000 {
        c.logs.push(msg);
    }
    Ok(Val::Nil)
}

fn op_error_text(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.error_text = arg(a, 0).str().map(|x| x.to_string());
    Ok(Val::Nil)
}

fn op_title(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.title = s(a, 0).to_string();
    c.has_title = !c.title.is_empty();
    c.custom_controls = match a.get(1) {
        Some(Val::Str(t)) if !t.trim().is_empty() => Some(t.trim().to_string()),
        _ => None,
    };
    Ok(Val::Nil)
}

fn op_goal(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.goal = Some(s(a, 0).to_string());
    Ok(Val::Nil)
}

pub const WORLD_OPTS: &[&str] = &[
    "sky", "fog", "ground", "groundSize", "water", "gravity", "killY", "bloom", "outline", "toon", "exposure", "saturation", "contrast", "sun", "ambient", "clouds",
    "stars", "vignette", "ao", "sunColor", "sunIntensity", "skyColor", "horizon", "fogColor", "waterColor", "shadowDistance", "backdrop", "terrain", "decor",
];

fn op_world(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let mut o = Opts::new(arg(a, 0), "g.world")?;
    let sky_given = if let Some(sky) = o.str(&["sky", "preset", "env", "environment"])? {
        c.env = crate::env_preset(sky).ok_or_else(|| format!("g.world: unknown sky \"{sky}\".{} Skies: {}.", did_you_mean(sky, crate::SKIES.iter().copied()), crate::SKIES.join(", ")))?;
        true
    } else {
        false
    };
    if !sky_given {
        c.env = crate::env_preset("golden").unwrap();
    }
    if let Some(d) = o.bool(&["decor", "decoration", "dress"]) {
        c.auto_decor = d;
    }
    if let Some(f) = o.num(&["fog"])? {
        let base = c.env.fog_density.max(0.002);
        c.env.fog_density = if f <= 0.0 { 0.0 } else { base * (f * 2.0).powf(1.6) };
    }
    if let Some(v) = o.num(&["bloom"])? {
        c.env.bloom = v;
    }
    if let Some(v) = o.num(&["outline"])? {
        c.env.outline = v;
    }
    if let Some(v) = o.num(&["toon"])? {
        c.env.toon = v;
    }
    if let Some(v) = o.num(&["exposure"])? {
        c.env.exposure = v;
    }
    if let Some(v) = o.num(&["saturation"])? {
        c.env.saturation = v;
    }
    if let Some(v) = o.num(&["contrast"])? {
        c.env.contrast = v;
    }
    if let Some(v) = o.num(&["ambient"])? {
        c.env.ambient = v;
    }
    if let Some(v) = o.num(&["clouds"])? {
        c.env.clouds = v;
    }
    if let Some(v) = o.num(&["stars"])? {
        c.env.stars = v;
    }
    if let Some(v) = o.num(&["vignette"])? {
        c.env.vignette = v;
    }
    if let Some(v) = o.num(&["ao"])? {
        c.env.ao = v;
    }
    if let Some(v) = o.num(&["sunIntensity"])? {
        c.env.sun_intensity = v;
    }
    if let Some(v) = o.num(&["shadowDistance"])? {
        c.env.shadow_distance = v;
    }
    if let Some(v) = o.color(&["sunColor"])? {
        c.env.sun_color = v;
    }
    if let Some(v) = o.color(&["skyColor", "zenith"])? {
        c.env.sky_zenith = v;
    }
    if let Some(v) = o.color(&["horizon"])? {
        c.env.sky_horizon = v;
    }
    if let Some(v) = o.color(&["fogColor"])? {
        c.env.fog_color = v;
    }
    if let Some(v) = o.color(&["waterColor"])? {
        c.env.water_color = v;
    }
    match o.take(&["sun"]) {
        Some(Val::Num(deg)) => {
            let el = (*deg as f32).to_radians();
            let az = 0.6f32;
            c.env.sun_dir = (-Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos())).normalize().into();
        }
        Some(v) => {
            let d = v.vec3().ok_or("g.world: 'sun' must be an elevation in degrees or a direction [x, y, z].")?;
            let d = if d.y > 0.0 { -d } else { d };
            c.env.sun_dir = d.normalize_or(Vec3::NEG_Y).into();
        }
        None => {}
    }
    match o.take(&["water"]) {
        Some(Val::Bool(false)) => c.env.water_level = None,
        Some(Val::Bool(true)) => c.env.water_level = Some(0.0),
        Some(v) => c.env.water_level = Some(v.f32().ok_or("g.world: 'water' must be a height in metres or true.")?),
        None => {}
    }
    if let Some(gv) = o.num(&["gravity"])? {
        c.gravity = gv.abs();
        c.physics.gravity = Vec3::new(0.0, -gv.abs(), 0.0);
    }
    if let Some(k) = o.num(&["killY", "fallY"])? {
        c.kill_y = Some(k);
    }
    let gsize = o.num_or(&["groundSize", "size"], 240.0)?;
    let mut ground = o.take(&["ground", "floor"]).cloned();
    let backdrop = o.take(&["backdrop"]).cloned();
    let mut terrain = o.take(&["terrain"]).cloned();
    o.finish(WORLD_OPTS)?;
    if let Some(Val::Str(gs)) = &ground {
        if crate::terrain::TERRAIN_STYLES.contains(&gs.as_str()) && gs != "flat" {
            terrain = Some(Val::Str(gs.clone()));
            ground = None;
        }
    }
    c.ground_size = gsize;
    if let Some(tv) = &terrain {
        let style = match tv {
            Val::Str(s) => s.clone(),
            Val::Bool(true) => "hills".to_string(),
            Val::Bool(false) | Val::Nil => String::new(),
            v => return Err(format!("g.world: 'terrain' is one of {}, got {}.", crate::terrain::TERRAIN_STYLES.join(", "), v.describe())),
        };
        if !style.is_empty() {
            if !crate::terrain::TERRAIN_STYLES.contains(&style.as_str()) {
                return Err(format!("g.world: unknown terrain \"{style}\".{} Terrains: {}.", did_you_mean(&style, crate::terrain::TERRAIN_STYLES.iter().copied()), crate::terrain::TERRAIN_STYLES.join(", ")));
            }
            if let Some(gid) = c.ground.take() {
                c.destroy(gid);
            }
            let size = if style == "island" { gsize.max(480.0) } else { gsize.max(300.0) };
            c.ground_size = size;
            c.env.open_below = false;
            let t = crate::terrain::Terrain::new(&style, size, (size / 3.0).round().clamp(64.0, 200.0) as usize, c.seed);
            if let Some(w) = t.water {
                c.env.water_level = Some(w);
            }
            c.terrain = Some(t);
            c.build_terrain();
            let bstyle = match &backdrop {
                Some(Val::Str(s)) => s.clone(),
                Some(Val::Bool(true)) => "mountains".to_string(),
                None if style != "island" => "hills".to_string(),
                _ => "none".to_string(),
            };
            c.backdrop(&bstyle)?;
            return Ok(Val::Nil);
        }
    }
    let gcolor = match &ground {
        Some(Val::Bool(false)) => None,
        None | Some(Val::Bool(true)) => Some(c.env.ground),
        Some(Val::Str(s)) if s == "grass" => playset_scene::parse_color("#6a8a3f"),
        Some(v) => Some(v.color().ok_or_else(|| format!("g.world: 'ground' must be a colour name, true or false, got {}.", v.describe()))?),
    };
    if let Some(gid) = c.ground.take() {
        c.destroy(gid);
    }
    c.env.open_below = gcolor.is_none();
    if gcolor.is_none() {
        let h = c.env.sky_horizon;
        let lum = h[0] * 0.2126 + h[1] * 0.7152 + h[2] * 0.0722;
        c.env.ground = [0.45f32, 0.85, 1.4].map(|k| (k * lum).min(1.0));
        c.env.fog_color = h;
        c.env.fog_density *= 0.45;
    }
    if let Some(col) = gcolor {
        let mesh = meshgen::ground_mesh(col, gsize, c.seed);
        let id = c.spawn_mesh_entity("ground", mesh, BodyMode::None, &["ground"], flags::RECEIVE_SHADOW);
        let mut d = playset_physics::BodyDesc::new(playset_physics::BodyKind::Static, playset_physics::Shape::Box { half: Vec3::new(gsize * 0.5, 1.0, gsize * 0.5) }, Vec3::new(0.0, -1.0, 0.0));
        d.user = id.0 as u64;
        d.friction = 0.9;
        let b = c.physics.add(&d);
        c.body_ent.insert(b, id);
        if let Some(e) = c.store.get_mut(id) {
            e.body_id = Some(b);
            e.body = BodyMode::Static;
            e.center = Vec3::new(0.0, -1.0, 0.0);
            e.half = Vec3::new(gsize * 0.5, 1.0, gsize * 0.5);
        }
        c.env.ground = col;
        c.ground = Some(id);
    }
    let bstyle = match &backdrop {
        None | Some(Val::Bool(true)) => if gcolor.is_some() { "mountains".to_string() } else { "none".to_string() },
        Some(Val::Bool(false)) | Some(Val::Nil) => "none".to_string(),
        Some(Val::Str(s)) => s.clone(),
        Some(v) => return Err(format!("g.world: 'backdrop' is true, false or one of mountains, hills, desert, snow, none; got {}.", v.describe())),
    };
    if !["mountains", "hills", "desert", "dunes", "snow", "none"].contains(&bstyle.as_str()) {
        return Err(format!("g.world: unknown backdrop \"{bstyle}\".{} Use mountains, hills, desert, snow or none.", did_you_mean(&bstyle, ["mountains", "hills", "desert", "snow", "none"].into_iter())));
    }
    c.backdrop(&bstyle)?;
    Ok(Val::Nil)
}

fn op_rules(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let mut o = Opts::new(arg(a, 0), "g.rules")?;
    if let Some(v) = o.bool(&["all", "enabled", "defaults"]) {
        c.rules.enabled = v;
    }
    if let Some(v) = o.bool(&["pickup", "pickups", "coin"]) {
        c.rules.pickup = v;
    }
    if let Some(v) = o.bool(&["goal"]) {
        c.rules.goal = v;
    }
    if let Some(v) = o.bool(&["checkpoint", "checkpoints"]) {
        c.rules.checkpoint = v;
    }
    if let Some(v) = o.bool(&["hazard", "hazards", "enemy"]) {
        c.rules.hazard = v;
    }
    if let Some(v) = o.bool(&["respawn", "lives"]) {
        c.rules.lives = v;
    }
    if let Some(v) = o.bool(&["fall", "falling"]) {
        c.rules.fall = v;
    }
    if let Some(v) = o.bool(&["collectAll", "goalNeedsAll", "needAll"]) {
        c.rules.goal_needs_all = v;
    }
    if let Some(v) = o.num(&["invuln", "invincible", "mercy"])? {
        c.rules.invuln = v;
    }
    if let Some(v) = o.num(&["health", "playerHealth"])? {
        c.default_player_health = v.max(1.0);
        if let Some(p) = c.player_id_any() {
            if let Some(e) = c.store.get_mut(p) {
                e.health = Some(v);
                e.max_health = v;
            }
        }
    }
    if let Some(k) = o.num(&["killY", "fallY"])? {
        c.kill_y = Some(k);
    }
    o.finish(&["all", "pickup", "goal", "checkpoint", "hazard", "respawn", "fall", "collectAll", "invuln", "health", "killY"])?;
    Ok(Val::Nil)
}

fn op_hud(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let v = arg(a, 0);
    if let Val::Bool(b) = v {
        c.hud.score = Some(*b);
        c.hud.timer = Some(*b);
        c.hud.health = Some(*b);
        c.hud.lives = Some(*b);
        return Ok(Val::Nil);
    }
    let mut o = Opts::new(v, "g.hud")?;
    c.hud.score = o.bool(&["score"]).or(c.hud.score);
    c.hud.timer = o.bool(&["timer", "time", "clock"]).or(c.hud.timer);
    c.hud.health = o.bool(&["health", "hp"]).or(c.hud.health);
    c.hud.lives = o.bool(&["lives"]).or(c.hud.lives);
    if let Some(l) = o.str(&["scoreLabel", "label"])? {
        c.hud.label_score = l.to_uppercase();
    }
    o.finish(&["score", "timer", "health", "lives", "scoreLabel"])?;
    if c.hud.timer == Some(true) {
        c.timer_shown = true;
    }
    Ok(Val::Nil)
}

fn op_track(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.build_track(arg(a, 0))
}

fn op_laps(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.laps_to_win = arg(a, 0).num().map(|n| n.max(1.0) as u32);
    Ok(Val::Nil)
}

fn op_spawn(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let name = match arg(a, 0) {
        Val::Str(s) => s.clone(),
        other => return Err(format!("g.spawn(prefab, opts): prefab must be a name like \"tree\" or \"box\", got {}.", other.describe())),
    };
    let id = c.spawn(&name, arg(a, 1))?;
    Ok(Val::from(id.0))
}

fn op_model(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let name = s(a, 0).to_string();
    if name.is_empty() {
        return Err("g.model(name, parts): name must be a string.".into());
    }
    c.register_model(&name, arg(a, 1))?;
    Ok(Val::Nil)
}

fn op_destroy(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    if let Some(n) = arg(a, 0).num() {
        c.destroy(EntityId(n as u32));
    }
    Ok(Val::Nil)
}

fn op_alive(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let ok = arg(a, 0).num().map(|n| c.store.get(EntityId(n as u32)).map(|e| !e.dead && !e.taken).unwrap_or(false)).unwrap_or(false);
    Ok(Val::Bool(ok))
}

pub const ENTITY_PROPS: &[&str] = &[
    "pos", "x", "y", "z", "vel", "rot", "yaw", "scale", "color", "emissive", "visible", "health", "maxHealth", "tags", "prefab", "grounded", "speed", "state", "forward",
    "home", "body", "ai", "dead", "line", "value", "label", "spin", "bob", "worldPos", "action", "muzzle",
];

impl Core {
    pub fn get_prop(&self, id: EntityId, prop: &str) -> Result<Val, String> {
        let e = self.store.get(id).ok_or("entity was destroyed")?;
        Ok(match prop {
            "pos" | "position" => Val::from(e.pos),
            "worldPos" => Val::from(self.world_pos(id)),
            "x" => Val::from(e.pos.x),
            "y" => Val::from(e.pos.y),
            "z" => Val::from(e.pos.z),
            "vel" | "velocity" => Val::from(e.vel),
            "rot" | "yaw" | "angle" => Val::from(e.yaw().to_degrees()),
            "rotq" => {
                let q = e.rot;
                Val::List(vec![Val::from(q.x), Val::from(q.y), Val::from(q.z), Val::from(q.w)])
            }
            "scale" | "size" => Val::from(e.scale),
            "color" | "tint" => Val::List(e.tint[..3].iter().map(|x| Val::from(*x)).collect()),
            "emissive" | "glow" => Val::from(e.emissive),
            "visible" => Val::Bool(e.visible),
            "health" | "hp" => Val::from(e.health),
            "maxHealth" => Val::from(e.max_health),
            "tags" => Val::List(e.tags.iter().map(|t| Val::from(self.tags[*t as usize].as_str())).collect()),
            "prefab" | "kind" => Val::from(e.prefab.as_str()),
            "grounded" | "onGround" => Val::Bool(if e.ctrl.is_some() { e.ctrl_state.grounded } else { true }),
            "speed" => Val::from(if e.ctrl.is_some() { e.ctrl_state.speed } else { e.vel.length() }),
            "state" => Val::map(vec![
                ("grounded", Val::Bool(e.ctrl_state.grounded)),
                ("speed", Val::from(e.ctrl_state.speed)),
                ("verticalSpeed", Val::from(e.ctrl_state.vertical_speed)),
                ("drifting", Val::Bool(e.ctrl_state.drifting)),
                ("boost", Val::from(e.ctrl_state.boost)),
                ("justJumped", Val::Bool(e.ctrl_state.just_jumped)),
                ("justLanded", Val::Bool(e.ctrl_state.just_landed)),
            ]),
            "forward" => Val::from(e.forward()),
            "home" => Val::from(e.home),
            "body" => Val::from(e.body.name()),
            "ai" => Val::from(e.ai.as_ref().map(|a| a.kind.name())),
            "dead" => Val::Bool(e.dead || e.taken),
            "line" => Val::from(e.line),
            "value" => Val::from(e.pickup_value),
            "label" => Val::from(e.label.clone()),
            "spin" => Val::from(e.spin.y),
            "bob" => Val::from(e.bob),
            "action" | "open" => Val::from(e.action),
            "muzzle" => Val::from(self.world_matrix(id).transform_point3(e.muzzle.unwrap_or(Vec3::new(0.0, e.center.y + e.half.y * 0.3, e.half.z + 0.3)))),
            other => return Err(format!("entity has no property '{other}'.{} Properties: {}.", did_you_mean(other, ENTITY_PROPS.iter().copied()), ENTITY_PROPS.join(", "))),
        })
    }

    pub fn set_prop(&mut self, id: EntityId, prop: &str, v: &Val) -> Result<(), String> {
        let bad = |what: &str| format!("e.{prop} = ...: expected {what}, got {}.", v.describe());
        let (pos, rot) = {
            let e = self.store.get(id).ok_or("entity was destroyed")?;
            (e.pos, e.rot)
        };
        match prop {
            "pos" | "position" => {
                let p = v.vec3().ok_or_else(|| bad("[x, y, z]"))?;
                self.move_entity(id, p, None);
            }
            "x" => self.move_entity(id, Vec3::new(v.f32().ok_or_else(|| bad("a number"))?, pos.y, pos.z), None),
            "y" => self.move_entity(id, Vec3::new(pos.x, v.f32().ok_or_else(|| bad("a number"))?, pos.z), None),
            "z" => self.move_entity(id, Vec3::new(pos.x, pos.y, v.f32().ok_or_else(|| bad("a number"))?), None),
            "vel" | "velocity" => {
                let vv = v.vec3().ok_or_else(|| bad("[x, y, z] in m/s"))?;
                self.set_velocity(id, vv);
            }
            "rot" | "yaw" | "angle" | "rotation" => {
                let q = rot_from_val(v).ok_or_else(|| bad("degrees or [x, y, z] degrees"))?;
                self.move_entity(id, pos, Some(q));
            }
            "rotq" => {
                let l = v.list().filter(|l| l.len() == 4).ok_or_else(|| bad("[x, y, z, w]"))?;
                let q = Quat::from_xyzw(l[0].f32().unwrap_or(0.0), l[1].f32().unwrap_or(0.0), l[2].f32().unwrap_or(0.0), l[3].f32().unwrap_or(1.0)).normalize();
                self.move_entity(id, pos, Some(q));
            }
            _ => {
                let _ = rot;
                let e = self.store.get_mut(id).unwrap();
                match prop {
                    "scale" | "size" => e.scale = v.vec3().ok_or_else(|| bad("a number or [x, y, z]"))?,
                    "color" | "tint" => {
                        let c = v.color().ok_or_else(|| bad("a colour name or hex"))?;
                        e.tint = [c[0], c[1], c[2], e.tint[3]];
                    }
                    "emissive" | "glow" => e.emissive = v.f32().ok_or_else(|| bad("a number"))?,
                    "visible" => e.visible = v.truthy(),
                    "health" | "hp" => {
                        let h = v.f32().ok_or_else(|| bad("a number"))?;
                        e.health = Some(h);
                        if h > e.max_health {
                            e.max_health = h;
                        }
                    }
                    "maxHealth" => e.max_health = v.f32().ok_or_else(|| bad("a number"))?,
                    "label" => e.label = v.str().map(|x| x.to_string()),
                    "bar" => e.show_bar = v.truthy(),
                    "value" => e.pickup_value = v.f32().ok_or_else(|| bad("a number"))?,
                    "spin" => e.spin = if let Val::Num(n) = v { Vec3::new(0.0, *n as f32, 0.0) } else { v.vec3().unwrap_or(Vec3::ZERO) },
                    "bob" => e.bob = v.f32().unwrap_or(0.0),
                    "action" | "open" => e.action = if let Val::Bool(b) = v { if *b { 1.0 } else { 0.0 } } else { v.f32().unwrap_or(0.0) },
                    "life" => e.life = v.f32(),
                    "light" => {
                        e.light = match v {
                            Val::Nil | Val::Bool(false) => None,
                            Val::Map(_) => Some((v.get("color").and_then(Val::color).unwrap_or([1.0, 0.8, 0.5]), v.get("intensity").and_then(Val::f32).unwrap_or(2.0), v.get("range").and_then(Val::f32).unwrap_or(6.0))),
                            other => Some((other.color().unwrap_or([1.0, 0.8, 0.5]), 2.0, 6.0)),
                        }
                    }
                    other => {
                        let settable = ["pos", "x", "y", "z", "vel", "rot", "scale", "color", "emissive", "visible", "health", "maxHealth", "label", "bar", "value", "spin", "bob", "life", "light", "action"];
                        return Err(format!("cannot set e.{other}.{} Settable: {}. Keep your own values in e.data.", did_you_mean(other, settable.iter().copied()), settable.join(", ")));
                    }
                }
            }
        }
        Ok(())
    }
}

fn op_get(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "entity")?;
    c.get_prop(id, s(a, 1))
}

fn op_set(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "entity")?;
    c.set_prop(id, s(a, 1), arg(a, 2))?;
    Ok(Val::Nil)
}

fn op_tag(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.tag")?;
    let t = s(a, 1).to_string();
    let on = !matches!(arg(a, 2), Val::Bool(false));
    let tid = c.tag_id(&t);
    let e = c.store.get_mut(id).unwrap();
    if on {
        if !e.tags.contains(&tid) {
            e.tags.push(tid);
        }
    } else {
        e.tags.retain(|x| *x != tid);
    }
    Ok(Val::Nil)
}

fn op_has(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let Some(n) = arg(a, 0).num() else { return Ok(Val::Bool(false)) };
    let Some(e) = c.store.get(EntityId(n as u32)) else { return Ok(Val::Bool(false)) };
    Ok(Val::Bool(c.has_tag_name(e, s(a, 1))))
}

fn tagged(c: &Core, tag: &str) -> Vec<EntityId> {
    match c.tag_ix.get(tag) {
        Some(t) => c.store.iter().filter(|e| e.tags.contains(t) && !e.taken && !e.dead).map(|e| e.id).collect(),
        None => Vec::new(),
    }
}

fn op_find(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let tag = s(a, 0);
    let mut ids = tagged(c, tag);
    if let Some(from) = arg(a, 1).vec3() {
        ids.sort_by(|x, y| {
            let dx = c.store.get(*x).map(|e| e.pos.distance_squared(from)).unwrap_or(f32::MAX);
            let dy = c.store.get(*y).map(|e| e.pos.distance_squared(from)).unwrap_or(f32::MAX);
            dx.total_cmp(&dy)
        });
    }
    Ok(ids.first().map(|i| Val::from(i.0)).unwrap_or(Val::Nil))
}

fn op_all(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let ids = if arg(a, 0).is_nil() { c.store.iter().filter(|e| !e.taken && !e.dead).map(|e| e.id).collect() } else { tagged(c, s(a, 0)) };
    Ok(Val::List(ids.into_iter().map(|i| Val::from(i.0)).collect()))
}

fn op_near(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let p = vec(a, 0, "g.near(pos, radius, tag)")?;
    let r = num(a, 1, 5.0);
    let tag = arg(a, 2).str().map(|x| x.to_string());
    let tid = tag.as_ref().and_then(|t| c.tag_ix.get(t).copied());
    if tag.is_some() && tid.is_none() {
        return Ok(Val::List(Vec::new()));
    }
    let mut v: Vec<(f32, EntityId)> = c
        .store
        .iter()
        .filter(|e| !e.taken && !e.dead && e.prefab != "ground" && tid.map(|t| e.tags.contains(&t)).unwrap_or(true))
        .map(|e| (e.pos.distance(p), e.id))
        .filter(|(d, _)| *d <= r)
        .collect();
    v.sort_by(|x, y| x.0.total_cmp(&y.0));
    Ok(Val::List(v.into_iter().map(|(_, i)| Val::from(i.0)).collect()))
}

fn op_count(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    Ok(Val::from(c.count_tag(s(a, 0))))
}

fn op_push(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.push")?;
    let imp = vec(a, 1, "e.push(impulse)")?;
    match c.store.get(id).and_then(|e| e.body_id) {
        Some(b) if matches!(c.store.get(id).map(|e| e.body), Some(BodyMode::Dynamic)) => c.physics.apply_impulse(b, imp),
        _ => {
            let v = c.store.get(id).map(|e| e.vel).unwrap_or_default();
            c.set_velocity(id, v + imp);
        }
    }
    Ok(Val::Nil)
}

fn op_look_at(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.lookAt")?;
    let t = vec(a, 1, "e.lookAt(target)")?;
    let pos = c.store.get(id).unwrap().pos;
    let d = Vec3::new(t.x - pos.x, 0.0, t.z - pos.z);
    if d.length_squared() > 1e-6 {
        let yaw = d.x.atan2(d.z);
        c.move_entity(id, pos, Some(Quat::from_rotation_y(yaw)));
    }
    Ok(Val::Nil)
}

fn op_attach(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let child = ent(c, a, 0, "e.attach")?;
    let parent = match arg(a, 1) {
        Val::Nil => None,
        _ => Some(ent(c, a, 1, "e.attach(parent)")?),
    };
    let offset = arg(a, 2).vec3().unwrap_or(Vec3::ZERO);
    if let Some(b) = c.store.get(child).and_then(|e| e.body_id) {
        c.physics.remove(b);
        c.body_ent.remove(&b);
    }
    let e = c.store.get_mut(child).unwrap();
    e.body_id = None;
    e.body = BodyMode::None;
    e.parent = parent;
    if parent.is_some() {
        e.pos = offset;
    }
    Ok(Val::Nil)
}

fn op_damage(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.damage")?;
    let from = arg(a, 2).num().map(|n| EntityId(n as u32));
    c.damage(id, num(a, 1, 1.0), from);
    Ok(Val::Nil)
}

fn op_heal(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.heal")?;
    let n = num(a, 1, 1.0);
    let e = c.store.get_mut(id).unwrap();
    let max = if e.max_health > 0.0 { e.max_health } else { f32::MAX };
    let h = e.health.get_or_insert(0.0);
    *h = (*h + n).min(max);
    Ok(Val::Nil)
}

fn op_kill(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.kill")?;
    c.die(id);
    Ok(Val::Nil)
}

fn op_swing(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.swing")?;
    if c.store.get(id).is_some_and(|e| e.weapon.is_none()) {
        return Err("e.swing: this entity has no weapon; spawn it with weapon: \"sword\".".into());
    }
    Ok(Val::Bool(c.start_swing(id)))
}

fn op_squash(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.squash")?;
    c.squash(id, num(a, 1, 0.3));
    Ok(Val::Nil)
}

fn op_flash_entity(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.flash")?;
    let col = arg(a, 1).color().unwrap_or([1.0, 1.0, 1.0]);
    let e = c.store.get_mut(id).unwrap();
    e.flash = num(a, 2, 0.18).min(1.0);
    e.flash_color = col;
    Ok(Val::Nil)
}

fn op_set_ai(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "e.ai")?;
    let home = c.store.get(id).unwrap().pos;
    let ai = match arg(a, 1) {
        Val::Nil | Val::Bool(false) => None,
        v => Some(Ai::parse(v, home)?),
    };
    let e = c.store.get_mut(id).unwrap();
    e.home = home;
    e.ai = ai;
    Ok(Val::Nil)
}

fn op_ray(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let from = vec(a, 0, "g.ray(from, dir, maxDistance)")?;
    let dir = vec(a, 1, "g.ray(from, dir, maxDistance)")?.normalize_or(Vec3::NEG_Y);
    let max = num(a, 2, 100.0);
    let excl = arg(a, 3).num().and_then(|n| c.store.get(EntityId(n as u32))).and_then(|e| e.body_id);
    match c.physics.raycast(from, dir, max, excl) {
        Some(h) => Ok(Val::map(vec![
            ("entity", Val::from(c.body_ent.get(&h.body).map(|e| e.0))),
            ("point", Val::from(h.point)),
            ("normal", Val::from(h.normal)),
            ("distance", Val::from(h.distance)),
        ])),
        None => Ok(Val::Nil),
    }
}

fn op_shoot(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let from = vec(a, 0, "g.shoot(from, velocity, opts)")?;
    let vel = vec(a, 1, "g.shoot(from, velocity, opts)")?;
    let mut o = Opts::new(arg(a, 2), "g.shoot")?;
    let prefab = o.str(&["prefab", "shape"])?.unwrap_or("sphere").to_string();
    let damage = o.num_or(&["damage"], 1.0)?;
    let owner = o.take(&["owner", "from", "by"]).and_then(Val::num).map(|n| EntityId(n as u32));
    let life = o.num_or(&["life", "lifetime"], 3.0)?;
    let gravity = o.num_or(&["gravity"], 0.0)?;
    let size = o.num(&["size", "scale"])?;
    let color = o.color(&["color"])?;
    let mut tags: Vec<String> = vec!["bullet".into()];
    match o.take(&["tag", "tags"]) {
        Some(Val::Str(t)) => tags.push(t.clone()),
        Some(Val::List(l)) => tags.extend(l.iter().filter_map(|x| x.str().map(|s| s.to_string()))),
        _ => {}
    }
    o.finish(&["prefab", "damage", "owner", "life", "gravity", "size", "color", "tag"])?;
    let owner_is_player = owner.map(|o| c.store.get(o).map(|e| c.has_tag_name(e, "player")).unwrap_or(false)).unwrap_or(false);
    if !owner_is_player && !tags.iter().any(|t| t == "hazard") && owner.is_some() {
        tags.push("hazard".into());
    }
    let tag_refs: Vec<&str> = tags.iter().map(|s| s.as_str()).collect();
    let id = c.shoot(from, vel, &prefab, damage, owner, &tag_refs, life).ok_or("g.shoot: could not spawn the projectile.")?;
    if let Some(e) = c.store.get_mut(id) {
        if let Some(p) = e.projectile.as_mut() {
            p.gravity = gravity;
        }
        if let Some(sz) = size {
            e.scale = Vec3::splat(sz);
        }
        if let Some(col) = color {
            e.tint = [col[0] * 2.0, col[1] * 2.0, col[2] * 2.0, 1.0];
        }
    }
    Ok(Val::from(id.0))
}

fn op_on(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let kind_s = s(a, 0);
    let kind = EvKind::parse(kind_s).ok_or_else(|| format!("unknown event \"{kind_s}\".{} Events: {}.", did_you_mean(kind_s, EvKind::NAMES.iter().copied()), EvKind::NAMES.join(", ")))?;
    let subject = match arg(a, 1) {
        Val::Num(n) => Subject::Entity(EntityId(*n as u32)),
        Val::Str(t) => Subject::Tag(c.tag_id(t)),
        _ => Subject::Any,
    };
    let other = match arg(a, 2) {
        Val::Str(t) if !t.is_empty() && t != "*" && t != "any" => Some(c.tag_id(t)),
        _ => None,
    };
    let key = arg(a, 3).str().unwrap_or("").to_string();
    c.next_handler += 1;
    let h = c.next_handler;
    c.subs.push(Sub { kind, subject, other, key, handler: h, once: false });
    Ok(Val::from(h))
}

fn op_off(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let h = num(a, 0, -1.0) as u32;
    c.subs.retain(|s| s.handler != h);
    c.timers.retain(|t| t.handler != h);
    c.tweens.retain(|t| t.handler != Some(h) && t.id != h);
    Ok(Val::Nil)
}

fn op_timer(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let delay = num(a, 0, 1.0);
    let every = arg(a, 1).f32();
    let times = arg(a, 2).num().map(|n| n as u32);
    if !delay.is_finite() || delay < 0.0 {
        return Err("g.after(seconds, fn): seconds must be a number >= 0.".into());
    }
    c.next_handler += 1;
    let h = c.next_handler;
    c.add_timer(h, delay, every, times);
    Ok(Val::from(h))
}

fn op_tween(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let id = ent(c, a, 0, "g.tween")?;
    let want = arg(a, 3).truthy();
    let h = if want {
        c.next_handler += 1;
        Some(c.next_handler)
    } else {
        None
    };
    let tid = c.add_tween(id, arg(a, 1), arg(a, 2), h)?;
    Ok(Val::List(vec![Val::from(tid), Val::from(h)]))
}

fn op_countdown(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let secs = num(a, 0, 60.0);
    c.countdown = Some(c.time + secs);
    c.timer_shown = true;
    if arg(a, 1).truthy() {
        c.next_handler += 1;
        let h = c.next_handler;
        c.subs.push(Sub { kind: EvKind::Timer, subject: Subject::Any, other: None, key: "countdown".into(), handler: h, once: true });
        return Ok(Val::from(h));
    }
    Ok(Val::Nil)
}

fn op_game_get(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    Ok(match s(a, 0) {
        "score" => Val::Num(c.status.score),
        "lives" => Val::from(c.status.lives),
        "health" => Val::from(c.player_id_any().and_then(|p| c.store.get(p)).and_then(|e| e.health)),
        "maxHealth" => Val::from(c.player_id_any().and_then(|p| c.store.get(p)).map(|e| e.max_health)),
        "time" => Val::from(c.time),
        "realTime" => Val::from(c.real_time),
        "frame" => Val::from(c.status.frame as f64),
        "dt" => Val::from(c.sim_dt),
        "state" => Val::from(c.state.name()),
        "timeLeft" => Val::from(c.countdown.map(|e| (e - c.time).max(0.0))),
        "lap" => Val::from(c.racer_info().map(|r| r.0).unwrap_or(c.lap_state.laps + 1)),
        "place" => Val::from(c.racer_info().map(|r| r.2).unwrap_or_else(|| c.race_place())),
        "checkpoints" => Val::from(c.checkpoints),
        "click" => Val::from(c.click_point),
        "player" => Val::from(c.player_id().map(|p| p.0)),
        other => return Err(format!("g.{other} is not a game value.")),
    })
}

fn op_game_set(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let v = arg(a, 1);
    let n = v.num().ok_or_else(|| format!("g.{} must be a number, got {}.", s(a, 0), v.describe()));
    match s(a, 0) {
        "score" => {
            let nv = n?;
            let d = nv - c.status.score;
            c.status.score = nv;
            if d != 0.0 {
                c.push_game_event("score", None, None, d, "");
            }
        }
        "lives" => {
            c.status.lives = n? as i32;
            c.lives_touched = true;
        }
        "health" => {
            let h = n? as f32;
            if let Some(p) = c.player_id_any() {
                let e = c.store.get_mut(p).unwrap();
                e.health = Some(h);
                if h > e.max_health {
                    e.max_health = h;
                }
                if h <= 0.0 && !e.dead {
                    c.die(p);
                }
            } else {
                c.default_player_health = h.max(1.0);
            }
        }
        "maxHealth" => {
            let h = n? as f32;
            if let Some(p) = c.player_id_any() {
                c.store.get_mut(p).unwrap().max_health = h;
            }
        }
        other => return Err(format!("g.{other} cannot be set.")),
    }
    Ok(Val::Nil)
}

fn op_win(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let m = arg(a, 0).str().unwrap_or("You win!").to_string();
    c.win(&m);
    Ok(Val::Nil)
}

fn op_lose(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let m = arg(a, 0).str().unwrap_or("Game over").to_string();
    c.lose(&m);
    Ok(Val::Nil)
}

fn op_restart(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    c.restart = true;
    Ok(Val::Nil)
}

fn op_shake(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.shake(num(a, 0, 0.4));
    Ok(Val::Nil)
}

fn op_hitstop(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.hitstop(num(a, 0, 0.06));
    Ok(Val::Nil)
}

fn op_slowmo(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.slowmo(num(a, 0, 0.3), num(a, 1, 1.0));
    Ok(Val::Nil)
}

fn op_flash(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let col = match arg(a, 0) {
        Val::Nil => [1.0, 1.0, 1.0],
        v => v.color().ok_or_else(|| format!("g.flash(color, seconds): bad colour {}.", v.describe()))?,
    };
    c.flash_screen(col, num(a, 2, 0.5), num(a, 1, 0.25));
    Ok(Val::Nil)
}

fn op_fx(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let preset = s(a, 0).to_string();
    let pos = vec(a, 1, "g.fx(preset, pos)")?;
    let mut o = Opts::new(arg(a, 2), "g.fx")?;
    let color = o.color(&["color"])?;
    let scale = o.num_or(&["scale", "size"], 1.0)?;
    let count = o.num(&["count", "amount"])?.map(|n| n as u32);
    let dir = o.vec3(&["dir", "direction"])?;
    o.finish(&["color", "scale", "count", "dir"])?;
    let names = playset_fx::Fx::preset_names();
    let ok = c.fx.emit(&preset, pos, &playset_fx::EmitOpts { color, scale, count, dir });
    if !ok && !names.is_empty() && !names.contains(&preset.as_str()) {
        return Err(format!("g.fx: unknown effect \"{preset}\".{} Effects: {}.", did_you_mean(&preset, names.iter().copied()), names.join(", ")));
    }
    Ok(Val::Nil)
}

fn op_banner(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let t = match arg(a, 0) {
        Val::Str(s) => s.clone(),
        Val::Num(n) => format!("{n}"),
        v => v.describe(),
    };
    c.banner(&t, num(a, 1, 1.6));
    Ok(Val::Nil)
}

fn op_popup(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let p = vec(a, 0, "g.popup(pos, text)")?;
    let t = match arg(a, 1) {
        Val::Str(s) => s.clone(),
        Val::Num(n) => format!("{n}"),
        v => v.describe(),
    };
    c.pop_text(p, &t);
    if let Some(col) = arg(a, 2).color() {
        if let Some(last) = c.popups.last_mut() {
            last.color = [col[0], col[1], col[2], 1.0];
        }
    }
    Ok(Val::Nil)
}

fn op_ui(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let kind = s(a, 0).to_string();
    c.ui_item(&kind, arg(a, 1), arg(a, 2))?;
    Ok(Val::Nil)
}

fn audio_opts(v: &Val) -> (f32, f32, f32) {
    (v.get("volume").and_then(Val::f32).unwrap_or(0.8), v.get("pitch").and_then(Val::f32).unwrap_or(1.0), v.get("pan").and_then(Val::f32).unwrap_or(0.0))
}

const SFX_ALIASES: &[(&str, &str)] = &[
    ("doublejump", "double_jump"), ("smallexplosion", "small_explosion"), ("explode", "explosion"), ("boom", "explosion"), ("pickup_coin", "coin"),
    ("collect", "pickup"), ("item", "pickup"), ("power_up", "powerup"), ("damage", "hurt"), ("die", "death"), ("gameover", "lose"), ("game_over", "lose"),
    ("victory", "win"), ("fanfare", "win"), ("fire", "shoot"), ("blaster", "shoot"), ("pew", "laser"), ("hover", "ui_hover"), ("confirm", "select"),
    ("cancel", "back"), ("beep", "countdown"), ("start", "go"), ("spell", "magic"), ("sparkle", "magic"), ("treasure", "chest"), ("place_block", "place"),
    ("pour", "water_pour"), ("water", "splash"), ("sword", "swing"), ("slash", "swing"), ("arrow", "bow"), ("kill", "enemy_die"), ("levelup", "level_up"),
    ("deny", "error"), ("denied", "error"), ("buzz", "error"), ("bubble", "pop"), ("dash_whoosh", "dash"), ("stomp", "boing"), ("lap", "checkpoint"),
];

const MUSIC_ALIASES: &[(&str, &str)] = &[
    ("happy", "upbeat"), ("pop", "upbeat"), ("adventure", "upbeat"), ("chip", "chiptune"), ("8bit", "chiptune"), ("retro", "chiptune"), ("arcade", "chiptune"),
    ("lo_fi", "lofi"), ("chill", "lofi"), ("race", "racing"), ("action", "racing"), ("suspense", "tense"), ("stealth", "tense"), ("heroic", "epic"),
    ("battle", "epic"), ("orchestral", "epic"), ("horror", "spooky"), ("halloween", "spooky"), ("creepy", "spooky"), ("fight", "boss"), ("ambient", "calm"),
    ("peaceful", "calm"), ("relax", "calm"), ("farm", "cozy"), ("village", "cozy"), ("victory", "win"), ("gameover", "lose"), ("game_over", "lose"),
];

fn canon_audio(name: &str, aliases: &[(&str, &str)]) -> String {
    let n = name.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    aliases.iter().find(|(a, _)| *a == n).map(|(_, b)| b.to_string()).unwrap_or(n)
}

fn op_sfx(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let name = canon_audio(s(a, 0), SFX_ALIASES);
    let names = playset_audio::Mixer::sfx_names();
    if !names.is_empty() && !names.contains(&name.as_str()) {
        return Err(format!("g.sfx: unknown sound \"{name}\".{} Sounds: {}.", did_you_mean(&name, names.iter().copied()), names.join(", ")));
    }
    let (v, p, pan) = audio_opts(arg(a, 1));
    let jitter = 1.0 + c.rng.range(-0.03, 0.03);
    c.audio.push(AudioCmd::Sfx { name, volume: v, pitch: p * jitter, pan });
    Ok(Val::Nil)
}

fn op_music(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let style = canon_audio(s(a, 0), MUSIC_ALIASES);
    let styles = playset_audio::Mixer::music_styles();
    if !styles.is_empty() && !styles.contains(&style.as_str()) {
        return Err(format!("g.music: unknown style \"{style}\".{} Styles: {}.", did_you_mean(&style, styles.iter().copied()), styles.join(", ")));
    }
    let o = arg(a, 1);
    let bpm = o.get("bpm").and_then(Val::f32).unwrap_or(0.0);
    let key = o.get("key").and_then(Val::str).unwrap_or("").to_string();
    let seed = o.get("seed").and_then(Val::num).map(|n| n as u64).unwrap_or(c.seed);
    c.audio.push(AudioCmd::Music { style, bpm, key, seed });
    c.music_on = true;
    Ok(Val::Nil)
}

fn op_music_stop(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    c.audio.push(AudioCmd::StopMusic);
    c.music_on = false;
    Ok(Val::Nil)
}

fn op_music_intensity(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.audio.push(AudioCmd::MusicIntensity(num(a, 0, 0.5).clamp(0.0, 1.0)));
    Ok(Val::Nil)
}

fn op_loop_start(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.next_handler += 1;
    let id = c.next_handler;
    let (v, p, _) = audio_opts(arg(a, 1));
    c.audio.push(AudioCmd::LoopStart { id, name: s(a, 0).to_string(), volume: v, pitch: p });
    Ok(Val::from(id))
}

fn op_loop_set(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let (v, p, _) = audio_opts(arg(a, 1));
    c.audio.push(AudioCmd::LoopSet { id: num(a, 0, 0.0) as u32, volume: v, pitch: p });
    Ok(Val::Nil)
}

fn op_loop_stop(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.audio.push(AudioCmd::LoopStop { id: num(a, 0, 0.0) as u32 });
    Ok(Val::Nil)
}

fn op_volume(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.audio.push(AudioCmd::Master(num(a, 0, 1.0).clamp(0.0, 2.0)));
    Ok(Val::Nil)
}

fn op_camera(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let mode = s(a, 0).to_string();
    if mode == "shake" {
        c.shake_scale = num(a, 1, 1.0);
        return Ok(Val::Nil);
    }
    c.set_camera(&mode, arg(a, 1), arg(a, 2))?;
    Ok(Val::Nil)
}

fn op_camera_get(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    let cam = c.last_camera;
    Ok(Val::map(vec![
        ("eye", Val::from(cam.eye)),
        ("target", Val::from(cam.target)),
        ("yaw", Val::from(c.cam.yaw.to_degrees())),
        ("mode", Val::from(c.cam.kind.name())),
        ("fov", Val::from(cam.fov_y.to_degrees())),
    ]))
}

fn op_tune(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let name = s(a, 0).to_string();
    if name.is_empty() {
        return Err("g.tune(name, value, { min, max }): name must be a string.".into());
    }
    let default = arg(a, 1).num().ok_or_else(|| format!("g.tune(\"{name}\", value): value must be a number."))?;
    let o = arg(a, 2);
    let min = o.get("min").and_then(Val::num);
    let max = o.get("max").and_then(Val::num);
    let line = arg(a, 3).num().map(|n| n as u32);
    let value = c.tunable_values.get(&name).copied().unwrap_or(default);
    if let Some(t) = c.tunables.iter_mut().find(|t| t.name == name) {
        t.value = value;
    } else {
        c.tunables.push(Tunable { name, value, default, min, max, line });
    }
    Ok(Val::Num(value))
}

fn op_metric(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let name = s(a, 0).to_string();
    let v = arg(a, 1).num().unwrap_or(0.0);
    let t = c.time;
    let series = c.metrics.entry(name.clone()).or_default();
    if series.len() < 20000 {
        series.push((t, v));
    }
    c.push_game_event("metric", None, None, v, &name);
    Ok(Val::Nil)
}

fn op_bot(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.bot_hints = Some(arg(a, 0).to_json());
    Ok(Val::Nil)
}

fn op_input(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    let i = &c.input;
    Ok(Val::map(vec![
        ("move", Val::List(vec![Val::from(i.move_dir[0]), Val::from(i.move_dir[1])])),
        ("aim", Val::List(vec![Val::from(i.aim[0]), Val::from(i.aim[1])])),
        ("jump", Val::Bool(i.jump)),
        ("fire", Val::Bool(i.fire)),
        ("action", Val::Bool(i.action)),
        ("alt", Val::Bool(i.alt)),
        ("pointer", match i.pointer {
            Some(p) => Val::List(vec![Val::from(p[0]), Val::from(p[1])]),
            None => Val::Nil,
        }),
        ("pointerDown", Val::Bool(i.pointer_down)),
        ("keys", Val::List(i.keys.iter().map(|k| Val::from(k.as_str())).collect())),
    ]))
}

fn op_key(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let k = s(a, 0).to_string();
    let now = c.key_down(&k, &c.input);
    if arg(a, 1).truthy() {
        let before = c.key_down(&k, &c.prev_input);
        return Ok(Val::Bool(now && !before));
    }
    Ok(Val::Bool(now))
}

fn op_seed(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    Ok(Val::Num((c.seed % (1u64 << 52)) as f64))
}

fn op_rand(c: &mut Core, _: &[Val]) -> Result<Val, String> {
    Ok(Val::Num(c.rng.f64()))
}

fn op_list_names(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let list: Vec<String> = match s(a, 0) {
        "prefabs" => {
            let mut v = crate::spawn::prefab_names();
            v.extend(c.models.keys().cloned());
            v
        }
        "sfx" => playset_audio::Mixer::sfx_names().iter().map(|s| s.to_string()).collect(),
        "music" => playset_audio::Mixer::music_styles().iter().map(|s| s.to_string()).collect(),
        "fx" => playset_fx::Fx::preset_names().iter().map(|s| s.to_string()).collect(),
        "sky" => crate::SKIES.iter().map(|s| s.to_string()).collect(),
        "colors" => presets::NAMED_COLORS.iter().map(|(n, _)| n.to_string()).collect(),
        "ease" => crate::tween::EASE_NAMES.iter().map(|s| s.to_string()).collect(),
        "control" => crate::world::CtrlKind::NAMES.iter().map(|s| s.to_string()).collect(),
        "ai" => crate::ai::AiKind::NAMES.iter().map(|s| s.to_string()).collect(),
        "camera" => crate::camera::RigKind::NAMES.iter().map(|s| s.to_string()).collect(),
        "props" => ENTITY_PROPS.iter().map(|s| s.to_string()).collect(),
        "spawn" => crate::spawn::SPAWN_OPTS.iter().map(|s| s.to_string()).collect(),
        "world" => WORLD_OPTS.iter().map(|s| s.to_string()).collect(),
        "scatter" => crate::scatter::SCATTER_OPTS.iter().map(|s| s.to_string()).collect(),
        "ops" => op_names().iter().map(|s| s.to_string()).collect(),
        other => return Err(format!("names: unknown list \"{other}\".")),
    };
    Ok(Val::List(list.into_iter().map(Val::Str).collect()))
}

fn op_race(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    c.start_race(arg(a, 0))
}

fn op_scatter(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let ids = c.scatter(arg(a, 0), arg(a, 1))?;
    Ok(Val::List(ids.into_iter().map(|i| Val::Num(i.0 as f64)).collect()))
}

fn op_light(c: &mut Core, a: &[Val]) -> Result<Val, String> {
    let p = vec(a, 0, "g.light(pos, opts)")?;
    let o = arg(a, 1);
    let col = o.get("color").and_then(Val::color).or_else(|| o.color()).unwrap_or([1.0, 0.8, 0.55]);
    let inten = o.get("intensity").and_then(Val::f32).unwrap_or(3.0);
    let range = o.get("range").and_then(Val::f32).unwrap_or(8.0);
    let id = c.store.alloc();
    let mut e = crate::world::Entity::new(id, "light", p);
    e.light = Some((col, inten, range));
    e.half = Vec3::splat(0.1);
    c.store.insert(e);
    Ok(Val::from(id.0))
}
