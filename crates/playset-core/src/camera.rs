use glam::{Quat, Vec3};
use playset_physics::{BodyId, Shape};
use playset_scene::{Camera, MeshData};
use std::rc::Rc;

use crate::val::{did_you_mean, Opts, Val};
use crate::world::{CtrlKind, Entity, EntityId, VisualPart};
use crate::Core;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigKind {
    Follow,
    Chase,
    Orbit,
    TopDown,
    Side,
    Fixed,
}

impl RigKind {
    pub const NAMES: &'static [&'static str] = &["follow", "chase", "orbit", "topdown", "side", "fixed"];
    pub fn name(self) -> &'static str {
        RigKind::NAMES[self as usize]
    }
    pub fn parse(s: &str) -> Option<RigKind> {
        Some(match s.to_lowercase().replace(['-', '_', ' '], "").as_str() {
            "follow" | "thirdperson" | "third" => RigKind::Follow,
            "chase" | "kart" | "behind" | "car" => RigKind::Chase,
            "orbit" | "turntable" | "spin" => RigKind::Orbit,
            "topdown" | "top" | "overhead" | "iso" | "isometric" => RigKind::TopDown,
            "side" | "sidescroller" | "2d" | "platformer2d" => RigKind::Side,
            "fixed" | "static" | "still" => RigKind::Fixed,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CamRig {
    pub kind: RigKind,
    pub target: Option<EntityId>,
    pub point: Vec3,
    pub eye_fixed: Vec3,
    pub distance: f32,
    pub height: f32,
    pub fov: f32,
    pub smooth: f32,
    pub look_ahead: f32,
    pub auto_turn: bool,
    pub orbit_speed: f32,
    pub explicit: bool,
    pub eye: Vec3,
    pub look: Vec3,
    pub yaw: f32,
    pub fov_cur: f32,
    pub ahead: Vec3,
    pub init: bool,
    pub ground_y: f32,
    pub kick: f32,
    pub arm: f32,
    pub lift: f32,
    pub out_eye: Vec3,
    pub out_look: Vec3,
    pub frozen: bool,
    pub stand_y: f32,
}

impl Default for CamRig {
    fn default() -> Self {
        CamRig {
            kind: RigKind::Orbit,
            target: None,
            point: Vec3::ZERO,
            eye_fixed: Vec3::new(0.0, 8.0, 14.0),
            distance: 22.0,
            height: 10.0,
            fov: 55.0,
            smooth: 6.0,
            look_ahead: 0.35,
            auto_turn: true,
            orbit_speed: 6.0,
            explicit: false,
            eye: Vec3::new(0.0, 8.0, 14.0),
            look: Vec3::ZERO,
            yaw: 0.0,
            fov_cur: 55.0,
            ahead: Vec3::ZERO,
            init: false,
            ground_y: 0.0,
            kick: 0.0,
            arm: f32::MAX,
            lift: 0.0,
            out_eye: Vec3::new(0.0, 8.0, 14.0),
            out_look: Vec3::ZERO,
            frozen: false,
            stand_y: 0.0,
        }
    }
}

fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

fn wrap(a: f32) -> f32 {
    let mut a = a;
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub fn arm_scale(fov: f32) -> f32 {
    if (fov - TOPDOWN_FOV).abs() < 0.01 {
        TOPDOWN_DOLLY
    } else {
        1.0
    }
}

pub const KART_CHASE_DIST: f32 = 4.4;
pub const KART_CHASE_HEIGHT: f32 = 1.9;

pub fn rig_defaults(kind: RigKind, ctrl: Option<CtrlKind>) -> (f32, f32, f32) {
    match (kind, ctrl) {
        (RigKind::Follow, Some(CtrlKind::Marble)) => (7.2, 3.4, 58.0),
        (RigKind::Follow, Some(CtrlKind::Platformer)) => (6.4, 2.7, 55.0),
        (RigKind::Follow, _) => (7.0, 3.0, 55.0),
        (RigKind::Chase, Some(CtrlKind::Flyer)) => (10.0, 3.0, 62.0),
        (RigKind::Chase, Some(CtrlKind::Kart)) => (KART_CHASE_DIST, KART_CHASE_HEIGHT, 58.0),
        (RigKind::Chase, _) => (7.0, 3.0, 60.0),
        (RigKind::Orbit, _) => (22.0, 10.0, 50.0),
        (RigKind::TopDown, Some(CtrlKind::TwinStick)) => (5.6, 8.0, TOPDOWN_FOV),
        (RigKind::TopDown, _) => (6.0, 7.7, TOPDOWN_FOV),
        (RigKind::Side, _) => (16.0, 2.5, 45.0),
        (RigKind::Fixed, _) => (10.0, 6.0, 55.0),
    }
}

fn see_through_prefabs() -> &'static std::collections::HashSet<&'static str> {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        playset_mesh::prefab_info().into_iter().filter(|i| matches!(i.category, "nature" | "pickup" | "farm") && !matches!(i.name, "cliff" | "boulder" | "mountain")).map(|i| i.name).collect()
    })
}

fn pickup_prefabs() -> &'static std::collections::HashSet<&'static str> {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    SET.get_or_init(|| playset_mesh::prefab_info().into_iter().filter(|i| i.category == "pickup").map(|i| i.name).collect())
}

pub(crate) fn is_decor(v: &VisualPart) -> bool {
    v.skel.as_ref().and_then(|s| s.prefab.parts.get(v.idx)).is_some_and(|p| p.name == "decor")
}

#[derive(Clone, Debug)]
pub(crate) struct MeshBounds {
    lo: Vec3,
    hi: Vec3,
    mesh: Rc<MeshData>,
}

impl MeshBounds {
    fn hit(&self, from: Vec3, delta: Vec3) -> bool {
        let inv = delta.recip();
        let a = (self.lo - from) * inv;
        let b = (self.hi - from) * inv;
        let near = a.min(b).max_element().max(0.0);
        let far = a.max(b).min_element().min(0.999);
        if near > far {
            return false;
        }
        let at = |i: u32| Vec3::from(self.mesh.vertices[i as usize].pos);
        self.mesh.indices.chunks_exact(3).any(|t| {
            let p = at(t[0]);
            let (e1, e2) = (at(t[1]) - p, at(t[2]) - p);
            let n = delta.cross(e2);
            let det = e1.dot(n);
            if det.abs() < 1e-12 {
                return false;
            }
            let s = from - p;
            let u = s.dot(n) / det;
            let q = s.cross(e1);
            let v = delta.dot(q) / det;
            let k = e2.dot(q) / det;
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && k > 0.0 && k < 0.999
        })
    }
}

const GROUND_MESHES: [&str; 6] = ["terrain", "track", "curb", "start_line", "verge", "track_wall"];
const HUGE: f32 = 30.0;
const FLAT: f32 = 0.35;

const TOPDOWN_FOV: f32 = 30.0;
const TOPDOWN_DOLLY: f32 = 1.546;
const MIN_ARM: f32 = 1.7;
const MAX_PITCH: f32 = 80.0;
const TOPDOWN_LIFT: f32 = 20.0;
const TOPDOWN_MIN_ARM: f32 = 0.6;
const EYE_R: f32 = 0.3;

impl Core {
    fn arm_solid(&self, body: BodyId, excl: Option<BodyId>) -> Option<&crate::world::Entity> {
        if Some(body) == excl {
            return None;
        }
        let e = self.body_ent.get(&body).and_then(|id| self.store.get(*id))?;
        Some(e)
    }

    fn arm_free(&self, from: Vec3, dir: Vec3, len: f32, excl: Option<BodyId>) -> f32 {
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(dir).normalize_or(Vec3::Y);
        let mut free = len;
        for off in [Vec3::ZERO, side * 0.4, -side * 0.4, up * 0.35, -up * 0.35] {
            let tip = from + dir * len + off;
            let d = tip - from;
            let dl = d.length();
            if dl < 1e-3 {
                continue;
            }
            for h in self.physics.raycast_all(from, d / dl, dl, false) {
                if h.distance < 0.02 {
                    continue;
                }
                let Some(he) = self.arm_solid(h.body, excl) else { continue };
                let wh = he.world_half();
                if he.body != crate::world::BodyMode::Static || self.camera_ignores(he) || wh.x.max(wh.z) < 0.9 {
                    continue;
                }
                free = free.min((h.distance * len / dl - 0.45).max(0.0));
                break;
            }
        }
        free
    }

    fn eye_blockers(&self, eye: Vec3, excl: Option<BodyId>) -> (bool, Vec<EntityId>) {
        let mut hard = false;
        let mut soft = Vec::new();
        for b in self.physics.overlap_shape(&Shape::Sphere { radius: EYE_R }, eye, Quat::IDENTITY, u32::MAX, false) {
            let Some(he) = self.arm_solid(b, excl) else { continue };
            if self.has_tag_name(he, "player") || he.dead {
                continue;
            }
            if self.foliage(he) {
                soft.push(he.id);
            } else {
                hard = true;
                soft.push(he.id);
            }
        }
        (hard, soft)
    }

    fn foliage(&self, e: &crate::world::Entity) -> bool {
        let name = playset_mesh::resolve_name(&e.prefab).unwrap_or(e.prefab.as_str());
        see_through_prefabs().contains(name) && !name.contains("rock") && !name.contains("stone")
    }

    fn clear_eye(&self, head: Vec3, dir: Vec3, arm: f32, floor: f32, top: f32, lift_first: bool, excl: Option<BodyId>, fade: &mut Vec<EntityId>) -> Vec3 {
        let eye = head + dir * arm;
        let (hard, soft) = self.eye_blockers(eye, excl);
        if !hard {
            fade.extend(soft);
            return eye;
        }
        let yaw_d = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::NEG_Z);
        let p0 = dir.y.clamp(-1.0, 1.0).asin();
        let pitched = |k: i32| {
            let p = (p0 + (k as f32 * 10.0).to_radians()).min(top);
            yaw_d * p.cos() + Vec3::Y * p.sin()
        };
        if lift_first {
            for k in 1..=8 {
                let q = head + pitched(k) * arm;
                let (h, s) = self.eye_blockers(q, excl);
                if !h {
                    fade.extend(s);
                    return q;
                }
            }
        }
        let mut a = arm - 0.25;
        while a >= floor {
            let p = head + dir * a;
            let (h, s) = self.eye_blockers(p, excl);
            if !h {
                fade.extend(s);
                return p;
            }
            a -= 0.25;
        }
        for k in 1..=8 {
            let d = pitched(k);
            for a in [arm, floor] {
                let q = head + d * a;
                let (h, s) = self.eye_blockers(q, excl);
                if !h {
                    fade.extend(s);
                    return q;
                }
            }
        }
        fade.extend(soft);
        eye
    }

    fn occluders(&self, eye: Vec3, to: Vec3, excl: Option<BodyId>, fade: &mut Vec<EntityId>) {
        let d = to - eye;
        let dl = d.length();
        if dl < 0.3 {
            return;
        }
        for h in self.physics.raycast_all(eye, d / dl, dl - 0.25, false) {
            let Some(he) = self.arm_solid(h.body, excl) else { continue };
            if !self.may_fade(he) || he.world_half().max_element() > HUGE || self.island(he) {
                continue;
            }
            fade.push(he.id);
        }
    }

    fn may_fade(&self, e: &Entity) -> bool {
        if e.dead || e.ai.is_some() || e.ctrl.is_some() || e.projectile.is_some() {
            return false;
        }
        if ["player", "enemy", "pickup"].iter().any(|t| self.has_tag_name(e, t)) {
            return false;
        }
        let name = playset_mesh::resolve_name(&e.prefab).unwrap_or(e.prefab.as_str());
        !pickup_prefabs().contains(name) && !GROUND_MESHES.contains(&name)
    }

    fn island(&self, e: &Entity) -> bool {
        playset_mesh::resolve_name(&e.prefab) == Some("floating_island")
    }

    fn mesh_bounds(&mut self, mesh: playset_scene::MeshId) -> Option<MeshBounds> {
        let all = &self.meshes.all;
        self.cam_bounds
            .entry(mesh)
            .or_insert_with(|| {
                let (_, data) = all.iter().find(|(id, _)| *id == mesh)?;
                let (lo, hi) = data.bounds();
                Some(MeshBounds { lo: Vec3::from(lo), hi: Vec3::from(hi), mesh: data.clone() })
            })
            .clone()
    }

    fn scenery(&mut self, eye: Vec3, targets: &[Vec3], fade: &mut Vec<EntityId>) {
        let seen: Vec<(EntityId, Vec<(playset_scene::MeshId, glam::Mat4)>)> = self
            .store
            .iter()
            .filter(|e| e.visible && !e.visual.is_empty() && self.may_fade(e))
            .map(|e| {
                let world = self.world_matrix(e.id);
                let island = self.island(e);
                let parts = e
                    .visual
                    .iter()
                    .filter(|v| !island || is_decor(v))
                    .map(|v| {
                        let pose = v.skel.as_ref().and_then(|s| s.rest.get(v.idx).copied()).unwrap_or(glam::Mat4::IDENTITY);
                        (v.mesh, world * v.local * pose)
                    })
                    .collect();
                (e.id, parts)
            })
            .collect();
        let (from, to) = targets.iter().fold((eye, eye), |(a, b), t| (a.min(*t), b.max(*t)));
        for (id, parts) in seen {
            let mut lo = Vec3::splat(f32::MAX);
            let mut hi = Vec3::splat(f32::MIN);
            let mut placed = Vec::with_capacity(parts.len());
            for (mesh, m) in parts {
                let Some(b) = self.mesh_bounds(mesh) else { continue };
                let c = m.transform_point3((b.lo + b.hi) * 0.5);
                let h = (b.hi - b.lo) * 0.5;
                let h = m.x_axis.truncate().abs() * h.x + m.y_axis.truncate().abs() * h.y + m.z_axis.truncate().abs() * h.z;
                lo = lo.min(c - h);
                hi = hi.max(c + h);
                placed.push((b, m));
            }
            let size = hi - lo;
            if placed.is_empty() || size.y < FLAT || size.max_element() > HUGE * 2.0 || lo.cmpgt(to).any() || hi.cmplt(from).any() {
                continue;
            }
            let blocks = placed.iter().any(|(b, m)| {
                let inv = m.inverse();
                let from = inv.transform_point3(eye);
                targets.iter().any(|t| b.hit(from, inv.transform_point3(*t) - from))
            });
            if blocks {
                fade.push(id);
            }
        }
    }

    fn near_eye(&self, eye: Vec3, out: &mut Vec<EntityId>) {
        for e in self.store.iter() {
            if e.dead || !e.visible || e.visual.is_empty() || e.parent.is_some() {
                continue;
            }
            let h = e.world_half();
            if h.max_element() > HUGE || !self.may_fade(e) {
                continue;
            }
            let d = (eye - e.world_center()).abs() - h;
            if d.max_element() < 0.35 {
                out.push(e.id);
            }
        }
    }

    fn fade_occluders(&mut self, now: &[EntityId], inside: &[EntityId], dt: f32, snap: bool) {
        let mut keep: Vec<EntityId> = Vec::new();
        let mut ids: Vec<EntityId> = self.cam_faded.clone();
        for id in now.iter().chain(inside.iter()) {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        for id in ids {
            let held = inside.contains(&id);
            let on = held || now.contains(&id);
            let Some(e) = self.store.get_mut(id) else { continue };
            let goal = if on { 1.0 } else { 0.0 };
            e.cam_fade = if snap || held { goal } else { e.cam_fade + (goal - e.cam_fade) * damp(if on { 10.0 } else { 4.0 }, dt) };
            if e.cam_fade > 0.01 || on {
                keep.push(id);
            } else {
                e.cam_fade = 0.0;
            }
        }
        self.cam_faded = keep;
    }

    pub fn camera_clearance(&self) -> Option<(f32, Vec<String>)> {
        let eye = Vec3::from(self.last_camera.eye);
        let p = self.store.get(self.player_id()?)?;
        let head = p.pos + Vec3::Y * (p.half.y * p.scale.y * 1.5).clamp(0.4, 1.6);
        let mut inside = Vec::new();
        for b in self.physics.overlap_shape(&Shape::Sphere { radius: 0.12 }, eye, Quat::IDENTITY, u32::MAX, false) {
            if Some(b) == p.body_id {
                continue;
            }
            if let Some(e) = self.body_ent.get(&b).and_then(|id| self.store.get(*id)) {
                if e.cam_fade < 0.5 {
                    inside.push(e.prefab.clone());
                }
            }
        }
        Some((eye.distance(head), inside))
    }

    pub fn camera_ignores(&self, e: &crate::world::Entity) -> bool {
        if e.decor || !e.visible || self.has_tag_name(e, "player") {
            return true;
        }
        if e.world_half().max_element() < 1.1 {
            return true;
        }
        let name = playset_mesh::resolve_name(&e.prefab).unwrap_or(e.prefab.as_str());
        see_through_prefabs().contains(name)
    }

    pub fn set_camera(&mut self, kind_name: &str, target: &Val, opts: &Val) -> Result<(), String> {
        let kind = RigKind::parse(kind_name).ok_or_else(|| format!("g.camera: unknown mode \"{kind_name}\".{} Use one of: {}.", did_you_mean(kind_name, RigKind::NAMES.iter().copied()), RigKind::NAMES.join(", ")))?;
        let mut o = Opts::new(opts, "g.camera")?;
        let mut rig = CamRig { kind, explicit: true, ..CamRig::default() };
        match target {
            Val::Num(n) => rig.target = Some(EntityId(*n as u32)),
            Val::Nil => {}
            v => rig.point = v.vec3().ok_or_else(|| format!("g.camera.{kind_name}: target must be an entity or [x, y, z], got {}.", v.describe()))?,
        }
        let ctrl = rig.target.and_then(|t| self.store.get(t)).and_then(|e| e.ctrl);
        let (mut d, mut h, f) = rig_defaults(kind, ctrl);
        if kind == RigKind::TopDown && o.has(&["distance", "dist"]) != o.has(&["height"]) {
            (d, h) = if ctrl == Some(CtrlKind::TwinStick) { (8.0, 11.5) } else { (7.0, 9.0) };
        }
        rig.distance = o.num_or(&["distance", "dist"], d)?;
        rig.height = o.num_or(&["height"], h)?;
        rig.fov = o.num_or(&["fov"], f)?;
        rig.smooth = o.num_or(&["smooth", "smoothing"], if kind == RigKind::Chase { 10.0 } else { 6.0 })?;
        let walker = matches!(ctrl, Some(CtrlKind::TopDown) | Some(CtrlKind::TwinStick));
        rig.look_ahead = o.num_or(&["lookAhead", "ahead"], if walker && kind == RigKind::Follow { 0.12 } else { 0.35 })?;
        rig.auto_turn = o.bool(&["turn", "autoTurn"]).unwrap_or(!(walker && kind == RigKind::Follow));
        rig.orbit_speed = o.num_or(&["speed", "spin"], 6.0)?;
        if let Some(y) = o.num(&["yaw", "angle"])? {
            rig.yaw = y.to_radians();
        } else {
            rig.yaw = self.cam.yaw;
        }
        if let Some(e) = o.vec3(&["eye", "from"])? {
            rig.eye_fixed = e;
        }
        if kind == RigKind::Fixed && !o.has(&["eye", "from"]) {
            rig.eye_fixed = rig.point + Vec3::new(0.0, rig.height, rig.distance);
        }
        o.finish(&["distance", "height", "fov", "smooth", "lookAhead", "turn", "speed", "yaw", "eye"])?;
        rig.init = false;
        self.cam = rig;
        Ok(())
    }

    pub fn auto_camera(&mut self) {
        if self.cam.explicit {
            return;
        }
        let player = self.player_id().or_else(|| self.store.iter().find(|e| e.ctrl.is_some() && e.ai.is_none()).map(|e| e.id));
        let Some(pid) = player else { return };
        if self.cam.target == Some(pid) {
            return;
        }
        let ctrl = self.store.get(pid).and_then(|e| e.ctrl);
        let kind = match ctrl {
            Some(CtrlKind::Kart) | Some(CtrlKind::Flyer) => RigKind::Chase,
            Some(CtrlKind::TwinStick) | Some(CtrlKind::TopDown) => RigKind::TopDown,
            _ => RigKind::Follow,
        };
        let (d, h, f) = rig_defaults(kind, ctrl);
        let yaw = self.store.get(pid).map(|e| e.yaw()).unwrap_or(0.0);
        let smooth = if kind == RigKind::Chase { 10.0 } else { 6.0 };
        self.cam = CamRig { kind, target: Some(pid), distance: d, height: h, fov: f, yaw, init: false, smooth, ..CamRig::default() };
    }

    pub fn update_camera(&mut self, dt: f32) -> Camera {
        self.auto_camera();
        let mut rig = self.cam.clone();
        if rig.target.is_none() && matches!(rig.kind, RigKind::Follow | RigKind::Chase | RigKind::TopDown | RigKind::Side) {
            rig.target = self.player_id();
        }
        let tgt = rig.target.and_then(|t| self.store.get(t));
        let twide = tgt.map(|e| e.world_half()).map_or(0.3, |h| h.x.max(h.z).max(0.2));
        let (tpos, tvel, tyaw, grounded, theight) = match tgt {
            Some(e) => (e.pos, e.vel, e.yaw(), e.ctrl_state.grounded || e.ctrl.is_none(), (e.half.y * e.scale.y).max(0.3)),
            None => (rig.point, Vec3::ZERO, 0.0, true, 0.5),
        };
        let speed = Vec3::new(tvel.x, 0.0, tvel.z).length();
        let rolling = tgt.is_some_and(|e| e.ctrl == Some(CtrlKind::Marble));
        let snap = !rig.init;
        let k = if snap { 1.0 } else { damp(rig.smooth, dt) };
        let mut fov = rig.fov;
        let (eye_goal, look_goal) = match rig.kind {
            RigKind::Follow => {
                if rig.auto_turn && speed > 1.2 && !snap {
                    let vdir = tvel.normalize_or_zero();
                    let heading = vdir.x.atan2(vdir.z);
                    let fwd = Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
                    let along = Vec3::new(vdir.x, 0.0, vdir.z).normalize_or_zero().dot(fwd);
                    if along > -0.35 {
                        let rate = if rolling { 2.4 } else { 1.1 } * (speed / 7.0).clamp(0.0, 1.0) * (1.0 - along.max(0.0) * 0.3);
                        rig.yaw += wrap(heading - rig.yaw) * damp(rate, dt);
                    }
                }
                if grounded || snap {
                    rig.ground_y = tpos.y;
                } else {
                    let lo = rig.ground_y - 0.5;
                    let hi = rig.ground_y + 3.0;
                    if tpos.y < lo || tpos.y > hi {
                        rig.ground_y += (tpos.y - rig.ground_y) * damp(3.0, dt);
                    }
                }
                let ahead_goal = Vec3::new(tvel.x, 0.0, tvel.z) * if rolling { rig.look_ahead.max(0.5) } else { rig.look_ahead };
                let ahead_goal = ahead_goal.clamp_length_max(if rolling { 6.0 } else { 3.5 });
                rig.ahead = if snap { ahead_goal } else { rig.ahead.lerp(ahead_goal, damp(2.5, dt)) };
                let base = Vec3::new(tpos.x, rig.ground_y.max(tpos.y - 4.0), tpos.z);
                let look = base + Vec3::Y * (theight * 0.9 + 0.4) + rig.ahead;
                let back = -Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
                (look + back * rig.distance + Vec3::Y * rig.height, look - back * (rig.distance * 0.45))
            }
            RigKind::Chase => {
                let want = tyaw;
                rig.yaw = if snap { want } else { rig.yaw + wrap(want - rig.yaw) * damp(4.5, dt) };
                let back = -Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
                let fwd = -back;
                let d = rig.distance + speed * 0.02;
                fov = rig.fov + (speed * 0.3).min(9.0);
                let vdir = Vec3::new(tvel.x, 0.0, tvel.z).normalize_or(fwd);
                let ahead_dir = (fwd * 0.6 + vdir * 0.4).normalize_or(fwd);
                let look = tpos + ahead_dir * (rig.distance * 0.7) + Vec3::Y * 1.0;
                (tpos + back * d + Vec3::Y * rig.height, look)
            }
            RigKind::Orbit => {
                rig.yaw += rig.orbit_speed.to_radians() * dt;
                let back = -Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
                (tpos + back * rig.distance + Vec3::Y * rig.height, tpos + Vec3::Y * 0.8)
            }
            RigKind::TopDown => {
                let ahead_goal = (Vec3::new(tvel.x, 0.0, tvel.z) * rig.look_ahead * 0.6).clamp_length_max(2.5);
                rig.ahead = if snap { ahead_goal } else { rig.ahead.lerp(ahead_goal, damp(2.0, dt)) };
                let back = -Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
                let look = tpos + rig.ahead;
                (look + (back * rig.distance + Vec3::Y * rig.height) * arm_scale(rig.fov), look)
            }
            RigKind::Side => {
                let ahead_goal = Vec3::new(tvel.x * rig.look_ahead, 0.0, 0.0).clamp_length_max(3.0);
                rig.ahead = if snap { ahead_goal } else { rig.ahead.lerp(ahead_goal, damp(2.0, dt)) };
                let look = Vec3::new(tpos.x, tpos.y + 1.2, tpos.z) + rig.ahead;
                (look + Vec3::new(0.0, rig.height, rig.distance), look)
            }
            RigKind::Fixed => (rig.eye_fixed, if rig.target.is_some() { tpos + Vec3::Y * 0.6 } else { rig.point }),
        };
        if snap || (grounded && tgt.is_some_and(|e| e.ctrl.is_some())) {
            rig.stand_y = tpos.y;
        }
        let falling = tgt.is_some_and(|e| e.ctrl.is_some() && !e.ctrl_state.grounded && e.vel.y < -3.0) && matches!(rig.kind, RigKind::Follow | RigKind::Chase) && !snap && tpos.y < rig.stand_y - 1.5;
        rig.frozen = falling;
        let vert_k = if snap { 1.0 } else { damp(rig.smooth * 0.8, dt) };
        let kl = if snap { 1.0 } else { damp(rig.smooth * 1.6, dt) };
        let (eye_goal, look_goal) = if rig.kind == RigKind::Chase && !snap {
            let hv = Vec3::new(tvel.x, 0.0, tvel.z) * dt;
            (eye_goal + hv * (1.0 - k) / k.max(1e-4), look_goal + hv * (1.0 - kl) / kl.max(1e-4))
        } else {
            (eye_goal, look_goal)
        };
        if rig.frozen {
            let goal = Vec3::new(tpos.x, tpos.y.max(rig.stand_y - 2.5), tpos.z);
            rig.look = rig.look.lerp(goal, damp(3.0, dt));
        } else {
            rig.eye = Vec3::new(rig.eye.x + (eye_goal.x - rig.eye.x) * k, rig.eye.y + (eye_goal.y - rig.eye.y) * vert_k, rig.eye.z + (eye_goal.z - rig.eye.z) * k);
            rig.look = if snap { look_goal } else { rig.look.lerp(look_goal, kl) };
            if rig.kind == RigKind::TopDown || (rig.kind == RigKind::Follow && !rig.auto_turn) {
                rig.eye = rig.look + (eye_goal - look_goal);
            }
            if matches!(rig.kind, RigKind::Follow | RigKind::Chase | RigKind::TopDown) && tgt.is_some() && grounded {
                rig.eye.y = rig.eye.y.max(tpos.y + 0.6);
            }
        }
        rig.out_eye = rig.eye;
        rig.out_look = rig.look;
        let boosting = tgt.map(|e| e.ctrl_state.boost > 0.05).unwrap_or(false) && rig.kind == RigKind::Chase;
        let mut fade: Vec<EntityId> = Vec::new();
        let mut inside: Vec<EntityId> = Vec::new();
        if matches!(rig.kind, RigKind::Follow | RigKind::Chase | RigKind::TopDown) && !rig.frozen {
            if let Some(e) = tgt {
                let excl = e.body_id;
                let head = tpos + Vec3::Y * (theight * 1.5).clamp(0.4, 1.6);
                let to = rig.eye - head;
                let len = to.length();
                if len > 0.3 {
                    let dir0 = to / len;
                    let yaw_d = Vec3::new(dir0.x, 0.0, dir0.z).try_normalize().unwrap_or(-Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos()));
                    let pitch0 = dir0.y.clamp(-1.0, 1.0).asin();
                    let top = MAX_PITCH.to_radians().max(pitch0);
                    let high = rig.kind == RigKind::TopDown;
                    let reach = if high { (pitch0 + TOPDOWN_LIFT.to_radians()).min(top) } else { top };
                    let arm_dir = |p: f32| yaw_d * p.cos() + Vec3::Y * p.sin();
                    let free0 = self.arm_free(head, dir0, len, excl);
                    let mut want = 0.0f32;
                    if free0 < len * 0.8 {
                        let mut best = free0;
                        for k in 1..=8 {
                            let lift = (k as f32 * 10.0).to_radians().min(reach - pitch0);
                            if lift <= want {
                                break;
                            }
                            let f = self.arm_free(head, arm_dir(pitch0 + lift), len, excl);
                            if f > best + 0.25 {
                                best = f;
                                want = lift;
                            }
                            if f >= len * 0.8 {
                                break;
                            }
                        }
                        if high && best < len * 0.8 {
                            want = 0.0;
                        }
                    }
                    rig.lift = if snap { want } else { rig.lift + (want - rig.lift) * damp(if want > rig.lift { 9.0 } else { 2.0 }, dt) };
                    let mut dir = if rig.lift > 1e-3 { arm_dir((pitch0 + rig.lift).min(top)) } else { dir0 };
                    let mut free = self.arm_free(head, dir, len, excl);
                    if !high && free < len * 0.8 && want > rig.lift + 1e-3 {
                        rig.lift = want;
                        dir = arm_dir((pitch0 + want).min(top));
                        free = self.arm_free(head, dir, len, excl);
                    }
                    rig.arm = if high {
                        len
                    } else if snap || free < rig.arm {
                        free
                    } else {
                        (rig.arm + (free - rig.arm) * damp(2.2, dt)).min(len)
                    };
                    let floor = if high { len * TOPDOWN_MIN_ARM } else { MIN_ARM.min(len) };
                    let arm = rig.arm.clamp(floor, len);
                    let eye = self.clear_eye(head, dir, arm, floor, top, high, excl, &mut inside);
                    rig.out_eye = eye;
                    let squeeze = (1.0 - eye.distance(head) / len).clamp(0.0, 1.0);
                    if squeeze > 0.0 {
                        let aim = Vec3::new(head.x, rig.look.y, head.z);
                        rig.out_look = rig.look.lerp(aim, squeeze);
                    }
                    let mid = tpos + Vec3::Y * theight;
                    self.occluders(eye, head, excl, &mut fade);
                    self.near_eye(eye, &mut inside);
                    self.occluders(eye, mid, excl, &mut fade);
                    let side = (eye - mid).cross(Vec3::Y).normalize_or(Vec3::X) * twide * 0.8;
                    let targets: Vec<Vec3> = [0.35, 1.0, 1.75].iter().flat_map(|k| [-1.0, 0.0, 1.0].map(|s| tpos + Vec3::Y * theight * *k + side * s)).collect();
                    self.scenery(eye, &targets, &mut fade);
                }
            }
        }
        self.fade_occluders(&fade, &inside, dt, snap);
        rig.kick = if boosting { (rig.kick + dt / 0.15).min(1.0) } else { (rig.kick - dt / 0.5).max(0.0) };
        rig.fov_cur = if snap { fov } else { rig.fov_cur + (fov - rig.fov_cur) * damp(3.0, dt) };
        if matches!(rig.kind, RigKind::Side | RigKind::Fixed) {
            let d = rig.look - rig.eye;
            if Vec3::new(d.x, 0.0, d.z).length() > 0.1 {
                rig.yaw = d.x.atan2(d.z);
            }
        }
        rig.init = true;
        self.cam = rig;
        let (shake_pos, shake_roll) = self.shake_offset();
        let eye = self.cam.out_eye + shake_pos;
        let look = self.cam.out_look + shake_pos * 0.6;
        let fwd = (look - eye).normalize_or(Vec3::NEG_Z);
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = (right.cross(fwd) + right * shake_roll).normalize();
        Camera { eye: eye.into(), target: look.into(), up: up.into(), fov_y: (self.cam.fov_cur + 9.0 * self.cam.kick * self.cam.kick * (3.0 - 2.0 * self.cam.kick)).to_radians(), near: 0.1, far: 600.0, ortho_height: 0.0 }
    }
}
