use crate::report::Finding;
use crate::sim::{LoadOpts, Loader, Obs, Sim};
use crate::world::{Genre, ENEMY};
use glam::{Mat4, Vec3};
use playset_scene::{Camera, Input};
use serde::{Deserialize, Serialize};

pub const PLAYER_MIN: f32 = 1.0 / 14.0;
pub const ENEMY_MIN: f32 = 1.0 / 25.0;
pub const PLAYER_MAX: f32 = 1.0 / 3.0;
pub const PLAYER_GOAL: f32 = 0.1;
pub const ENEMY_GOAL: f32 = 1.0 / 18.0;
pub const PLAYER_FAR_VIEW_GOAL: f32 = 1.0 / 8.0;
pub const ENEMY_FAR_VIEW_GOAL: f32 = 1.0 / 14.0;
const FAR_VIEW_SLACK: f32 = 0.9;
pub const PLAYER_CLOSE_GOAL: f32 = 0.2;
pub const ASPECT: f32 = 16.0 / 9.0;
pub const VIEW_PX: u32 = 720;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goals {
    pub player: f32,
    pub enemy: f32,
    pub player_min: f32,
    pub enemy_min: f32,
}

pub fn goals(genre: Genre) -> Goals {
    match genre {
        Genre::TwinStick | Genre::TopDown => Goals { player: PLAYER_FAR_VIEW_GOAL, enemy: ENEMY_FAR_VIEW_GOAL, player_min: PLAYER_FAR_VIEW_GOAL * FAR_VIEW_SLACK, enemy_min: ENEMY_FAR_VIEW_GOAL * FAR_VIEW_SLACK },
        _ => Goals { player: PLAYER_GOAL, enemy: ENEMY_GOAL, player_min: PLAYER_MIN, enemy_min: ENEMY_MIN },
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Framing {
    pub player: Option<f32>,
    pub enemies: Vec<f32>,
    pub player_name: Option<String>,
    pub enemy_name: Option<String>,
}

pub fn frac(cam: &Camera, pos: Vec3, half: Vec3) -> Option<f32> {
    let corners: Vec<Vec3> = (0..8)
        .map(|i| pos + half * Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 }))
        .collect();
    frac_of(cam, pos, &corners)
}

pub fn frac_of(cam: &Camera, pos: Vec3, pts: &[Vec3]) -> Option<f32> {
    let eye = Vec3::from(cam.eye);
    let target = Vec3::from(cam.target);
    if (target - eye).length_squared() < 1e-8 || pts.is_empty() {
        return None;
    }
    let view: Mat4 = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::from(cam.up).normalize_or(Vec3::Y));
    let ortho = cam.ortho_height > 0.0;
    let t = (cam.fov_y.clamp(0.05, 3.0) * 0.5).tan();
    let ndc = |p: Vec3| -> Option<(f32, f32)> {
        let v = view.transform_point3(p);
        let z = -v.z;
        if ortho {
            let h = cam.ortho_height * 0.5;
            return Some((v.x / (h * ASPECT), v.y / h));
        }
        if z < cam.near.max(0.05) {
            return None;
        }
        Some((v.x / (z * t * ASPECT), v.y / (z * t)))
    };
    let (cx, cy) = ndc(pos)?;
    if cx.abs() > 1.0 || cy.abs() > 1.0 {
        return None;
    }
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for p in pts {
        let (_, y) = ndc(*p)?;
        lo = lo.min(y);
        hi = hi.max(y);
    }
    Some(((hi - lo) * 0.5).clamp(0.0, 1.0))
}

pub fn measure(obs: &Obs, sim: Option<&dyn Sim>) -> Option<Framing> {
    let cam = obs.camera.as_ref()?;
    let size = |e: &crate::sim::Ent| {
        let pts = sim.map(|s| s.shape_points(e.id)).unwrap_or_default();
        if pts.is_empty() {
            frac(cam, e.pos, e.half)
        } else {
            frac_of(cam, e.pos, &pts)
        }
    };
    let player = obs.player_ent().and_then(|p| size(p));
    let pid = obs.player;
    let eye = Vec3::from(cam.eye);
    let reach = obs.player_ent().map(|p| (p.pos - eye).length() * 1.5).unwrap_or(f32::MAX);
    let mut enemies = Vec::new();
    let mut enemy_name = None;
    for e in obs.entities.iter().filter(|e| Some(e.id) != pid && e.has_any(ENEMY) && (e.pos - eye).length() <= reach) {
        if let Some(f) = size(e) {
            enemies.push(f);
            enemy_name.get_or_insert_with(|| e.prefab.clone());
        }
    }
    Some(Framing { player, enemies, player_name: obs.player_ent().map(|p| p.prefab.clone()), enemy_name })
}

pub fn median(v: &[f32]) -> Option<f32> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    Some(s[s.len() / 2])
}

pub fn one_in(f: f32) -> String {
    if f > 0.34 {
        return format!("{:.0} %", f * 100.0);
    }
    format!("1/{:.0}", (1.0 / f.max(1e-4)).round())
}

#[derive(Clone, Debug, PartialEq)]
pub struct CamCall {
    pub line: u32,
    pub method: String,
    pub text: String,
    pub fixed: bool,
    pub height: Option<f32>,
    pub distance: Option<f32>,
}

fn num_after(s: &str, key: &str) -> Option<f32> {
    let i = s.find(&format!("{key}:"))? + key.len() + 1;
    let rest = s[i..].trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub fn camera_call(source: &str) -> Option<CamCall> {
    let mut found = None;
    for (i, l) in source.lines().enumerate() {
        let code = l.split("//").next().unwrap_or("");
        for m in ["topdown", "follow", "chase", "orbit", "side", "fixed"] {
            if let Some(k) = code.find(&format!("g.camera.{m}(")) {
                let text = code[k..].trim_end().to_string();
                found = Some(CamCall { line: i as u32 + 1, method: m.to_string(), fixed: m == "fixed", height: num_after(&text, "height"), distance: num_after(&text, "distance").or_else(|| num_after(&text, "dist")), text });
            }
        }
    }
    found
}

pub fn rig_for(genre: Genre) -> &'static str {
    match genre {
        Genre::TwinStick | Genre::TopDown => "topdown",
        Genre::Kart | Genre::Flyer => "chase",
        _ => "follow",
    }
}

fn shim(method: &str, height: f32, distance: f32) -> String {
    format!("{{ const __cam = g.camera.{method}; g.camera.{method} = (e, o) => __cam(e, Object.assign({{}}, o || {{}}, {{ height: {height:.2}, distance: {distance:.2} }})); }} ")
}

fn player_frac(loader: &dyn Loader, steps: usize) -> Option<(f32, Camera, Vec3)> {
    let mut sim = loader.load(&LoadOpts { seed: 1, ..LoadOpts::default() }).ok()?;
    let mut fr = Vec::new();
    let mut last = None;
    for k in 0..steps {
        if sim.step(&Input::default()).is_err() {
            break;
        }
        if k >= steps / 2 && k % 5 == 0 {
            let obs = sim.observe();
            if let (Some(c), Some(p)) = (obs.camera.clone(), obs.player_ent()) {
                let pts = sim.shape_points(p.id);
                let f = if pts.is_empty() { frac(&c, p.pos, p.half) } else { frac_of(&c, p.pos, &pts) };
                if let Some(f) = f {
                    fr.push(f);
                    last = Some((c, p.pos));
                }
            }
        }
    }
    let (c, p) = last?;
    Some((median(&fr)?, c, p))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Retune {
    pub height: f32,
    pub distance: f32,
    pub player: f32,
    pub enemy: Option<f32>,
    pub measured: bool,
}

fn rig_offset(cam: &Camera) -> Vec3 {
    (Vec3::from(cam.eye) - Vec3::from(cam.target)) / playset_core::camera::arm_scale(cam.fov_y.to_degrees())
}

pub fn retune(loader: &dyn Loader, call: &CamCall, cam: &Camera, now: f32, goal: f32, enemy_now: Option<f32>) -> Retune {
    let off = rig_offset(cam);
    let h0 = call.height.unwrap_or(off.y).max(0.1);
    let d0 = call.distance.unwrap_or_else(|| Vec3::new(off.x, 0.0, off.z).length());
    let mut k = goal_scale(now, goal);
    let mut best = Retune { height: h0 * k, distance: d0 * k, player: goal, enemy: enemy_now.map(|e| e / k), measured: false };
    for _ in 0..3 {
        let (h, d) = (round_to(h0 * k), round_to(d0 * k));
        let Some(l) = loader.patched(&shim(&call.method, h, d)) else { break };
        let Some((f, _, _)) = player_frac(l.as_ref(), 90) else { break };
        best = Retune { height: h, distance: d, player: f, enemy: enemy_now.map(|e| e * f / now.max(1e-4)), measured: true };
        if (f / goal - 1.0).abs() < 0.08 {
            break;
        }
        k *= goal_scale(f, goal);
    }
    best
}

fn goal_scale(now: f32, goal: f32) -> f32 {
    (now / goal).clamp(0.2, 5.0)
}

fn round_to(v: f32) -> f32 {
    if v >= 4.0 {
        v.round()
    } else {
        (v * 2.0).round() / 2.0
    }
}

fn num(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    }
}

pub fn rewrite_call(text: &str, height: f32, distance: f32) -> String {
    let head = text.find('(').map(|i| &text[..=i]).unwrap_or("g.camera.topdown(");
    let inner = text.find('(').map(|i| &text[i + 1..]).unwrap_or("");
    let target = inner.split([',', ')']).next().unwrap_or("player").trim();
    let target = if target.is_empty() { "player" } else { target };
    let mut keep = String::new();
    if let (Some(a), Some(b)) = (inner.find('{'), inner.rfind('}')) {
        for part in inner[a + 1..b].split(',') {
            let key = part.split(':').next().unwrap_or("").trim();
            if !key.is_empty() && !matches!(key, "height" | "distance" | "dist") {
                keep.push_str(", ");
                keep.push_str(part.trim());
            }
        }
    }
    format!("{head}{target}, {{ height: {}, distance: {}{keep} }})", num(height), num(distance))
}

fn noun(name: Option<&str>, fallback: &str) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("the {n}"),
        _ => fallback.to_string(),
    }
}

fn plural(name: Option<&str>) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("{n}s"),
        _ => "enemies".into(),
    }
}

pub struct Measured<'a> {
    pub player: Option<f32>,
    pub enemies: Option<f32>,
    pub cam: Option<&'a Camera>,
    pub player_name: Option<&'a str>,
    pub enemy_name: Option<&'a str>,
    pub px: u32,
}

pub fn findings(loader: &dyn Loader, genre: Genre, m: &Measured) -> Vec<Finding> {
    let mut out = Vec::new();
    let call = loader.source().and_then(camera_call);
    let line = call.as_ref().map(|c| c.line);
    let px = m.px;
    let who = noun(m.player_name, "the player");
    let them = plural(m.enemy_name);
    let sizes = || {
        let mut parts = Vec::new();
        if let Some(f) = m.player {
            parts.push(format!("{who} is {:.0} px tall in a {px} px view ({} of its height)", f * px as f32, one_in(f)));
        }
        if let Some(f) = m.enemies {
            parts.push(format!("{them} {:.0} px ({})", f * px as f32, one_in(f)));
        }
        parts.join(" and ")
    };
    let want = goals(genre);
    let far = m.player.is_some_and(|f| f < want.player_min) || m.enemies.is_some_and(|f| f < want.enemy_min);
    let close = !far && m.player.is_some_and(|f| f > PLAYER_MAX);
    if !far && !close {
        return out;
    }
    let (code, msg) = if far {
        ("camera_far", format!("the camera is so far away that {}; aim for the player at about {} of the view height and enemies at {} or more, or the action is unreadable specks", sizes(), one_in(want.player), one_in(want.enemy)))
    } else {
        ("camera_close", format!("the camera is so close that {}, which hides what is ahead", sizes()))
    };
    let mut f = Finding::warning(code, msg).line(line);
    let goal = if far {
        match (m.player, m.enemies) {
            (Some(pf), Some(ef)) => want.player.max(pf * want.enemy / ef.max(1e-4)).min(PLAYER_MAX * 0.75),
            _ => want.player,
        }
    } else {
        PLAYER_CLOSE_GOAL
    };
    let player_ok = m.player.map(|f| f >= want.player * FAR_VIEW_SLACK).unwrap_or(false);
    if far && player_ok {
        if let Some(ef) = m.enemies {
            let k = want.enemy / ef.max(1e-4);
            let name = m.enemy_name.unwrap_or("enemy");
            let spawn = loader.source().and_then(|src| src.lines().position(|l| l.contains(&format!("g.spawn(\"{name}\""))).map(|i| i as u32 + 1));
            let at = spawn.map(|l| format!("line {l}: ")).unwrap_or_default();
            let now = loader.source().zip(spawn).and_then(|(src, l)| {
                let mut t = String::new();
                for x in src.lines().skip(l as usize - 1).take(8) {
                    t.push_str(x);
                }
                num_after(&t, "size")
            });
            let fix = match now {
                Some(n) => format!("{at}spawn the {name}s with size: {} instead of {} to make them about {} of the view; the camera is fine for {who}", num(n * k), num(n), one_in(want.enemy)),
                None => format!("{at}spawn the {name}s with size: {} to make them about {} of the view; the camera is fine for {who}", num(k), one_in(want.enemy)),
            };
            out.push(Finding::warning(code, format!("{them} are {:.0} px tall in a {px} px view ({}), too small to read next to {who} at {}", ef * px as f32, one_in(ef), one_in(m.player.unwrap_or(0.0)))).line(spawn).fix(fix));
            return out;
        }
    }
    let fix = match (m.cam, m.player) {
        (Some(c), Some(pf)) => {
            let ratio = goal_scale(pf, goal);
            let eye_d = (Vec3::from(c.eye) - Vec3::from(c.target)).length();
            match call.as_ref() {
                Some(cl) if !cl.fixed && c.ortho_height <= 0.0 => {
                    let r = retune(loader, cl, c, pf, goal, m.enemies);
                    let then = if r.measured { "measured with that camera" } else { "estimated" };
                    let enemy = r.enemy.map(|e| format!(", {them} about {}", one_in(e))).unwrap_or_default();
                    let was = format!("height {}, distance {}", num(cl.height.unwrap_or(rig_offset(c).y)), num(cl.distance.unwrap_or_else(|| { let o = rig_offset(c); Vec3::new(o.x, 0.0, o.z).length() })));
                    format!(
                        "line {}: {}  (now {was}; {then}: {who} {:.0} px, {} of the view{enemy})",
                        cl.line,
                        rewrite_call(&cl.text, r.height, r.distance),
                        r.player * px as f32,
                        one_in(r.player)
                    )
                }
                Some(cl) if cl.fixed => format!(
                    "line {}: move the g.camera.fixed eye toward the player, from {} m away to about {} m, to make {who} {} of the view",
                    cl.line,
                    num(eye_d),
                    num(eye_d * ratio),
                    one_in(goal)
                ),
                _ if c.ortho_height > 0.0 => format!("make the orthographic view height {} instead of {} to make {who} {} of the view", num(c.ortho_height * ratio), num(c.ortho_height), one_in(goal)),
                _ => {
                    let o = rig_offset(c);
                    let (h, d) = (round_to(o.y * ratio), round_to(Vec3::new(o.x, 0.0, o.z).length() * ratio));
                    format!("add g.camera.{}(player, {{ height: {}, distance: {} }}) (estimated: {who} about {} of the view)", rig_for(genre), num(h), num(d), one_in(goal))
                }
            }
        }
        _ => "move the camera closer: a lower height and distance in g.camera.topdown or g.camera.follow".to_string(),
    };
    f = f.fix(fix);
    out.push(f);
    out
}

pub fn summary(f: &Framing, px: u32, genre: Genre) -> String {
    let want = goals(genre);
    let who = f.player_name.clone().unwrap_or_else(|| "player".into());
    let them = plural(f.enemy_name.as_deref());
    let mut parts = Vec::new();
    if let Some(p) = f.player {
        parts.push(format!("{who} {:.0} px tall ({} of the view)", p * px as f32, one_in(p)));
    }
    let e = median(&f.enemies);
    if let Some(e) = e {
        parts.push(format!("{them} {:.0} px ({}, {} in view)", e * px as f32, one_in(e), f.enemies.len()));
    }
    if parts.is_empty() {
        return String::new();
    }
    let mut why = Vec::new();
    if f.player.is_some_and(|p| p < want.player_min) {
        why.push(format!("{who} under {}", one_in(want.player_min)));
    }
    if e.is_some_and(|e| e < want.enemy_min) {
        why.push(format!("{them} under {}", one_in(want.enemy_min)));
    }
    let tag = if !why.is_empty() {
        format!(": camera_far ({}), playset check gives the camera fix", why.join(", "))
    } else if f.player.is_some_and(|p| p > PLAYER_MAX) {
        format!(": camera_close ({who} over 1/3), playset check gives the camera fix")
    } else {
        String::new()
    };
    format!("{}{tag}", parts.join(", "))
}
