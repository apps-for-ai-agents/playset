use glam::Vec3;
use playset_scene::Camera;

use crate::val::{did_you_mean, Opts, Val};
use crate::world::{CtrlKind, EntityId};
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
    pub out_eye: Vec3,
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
            out_eye: Vec3::new(0.0, 8.0, 14.0),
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

pub fn rig_defaults(kind: RigKind, ctrl: Option<CtrlKind>) -> (f32, f32, f32) {
    match (kind, ctrl) {
        (RigKind::Follow, Some(CtrlKind::Marble)) => (7.2, 3.4, 58.0),
        (RigKind::Follow, Some(CtrlKind::Platformer)) => (6.4, 2.7, 55.0),
        (RigKind::Follow, _) => (7.0, 3.0, 55.0),
        (RigKind::Chase, Some(CtrlKind::Flyer)) => (10.0, 3.0, 62.0),
        (RigKind::Chase, Some(CtrlKind::Kart)) => (3.6, 1.6, 58.0),
        (RigKind::Chase, _) => (7.0, 3.0, 60.0),
        (RigKind::Orbit, _) => (22.0, 10.0, 50.0),
        (RigKind::TopDown, Some(CtrlKind::TwinStick)) => (8.0, 11.5, 45.0),
        (RigKind::TopDown, _) => (7.0, 9.0, 45.0),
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

impl Core {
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
        let (d, h, f) = rig_defaults(kind, ctrl);
        rig.distance = o.num_or(&["distance", "dist"], d)?;
        rig.height = o.num_or(&["height"], h)?;
        rig.fov = o.num_or(&["fov"], f)?;
        rig.smooth = o.num_or(&["smooth", "smoothing"], if kind == RigKind::Chase { 10.0 } else { 6.0 })?;
        rig.look_ahead = o.num_or(&["lookAhead", "ahead"], 0.35)?;
        rig.auto_turn = o.bool(&["turn", "autoTurn"]).unwrap_or(true);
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
                (look + back * rig.distance + Vec3::Y * rig.height, look)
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
            if rig.kind == RigKind::TopDown {
                rig.eye = rig.look + (eye_goal - look_goal);
            }
            if matches!(rig.kind, RigKind::Follow | RigKind::Chase | RigKind::TopDown) && tgt.is_some() && grounded {
                rig.eye.y = rig.eye.y.max(tpos.y + 0.6);
            }
        }
        rig.out_eye = rig.eye;
        if matches!(rig.kind, RigKind::Follow | RigKind::Chase | RigKind::TopDown) && !rig.frozen {
            if let Some(e) = tgt {
                let pivot = tpos + Vec3::Y * (theight * 1.5).clamp(0.4, 1.6);
                let to = rig.eye - pivot;
                let len = to.length();
                if len > 0.3 {
                    let dir = to / len;
                    let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
                    let up = side.cross(dir).normalize_or(Vec3::Y);
                    let excl = e.body_id;
                    let mut free = len;
                    for off in [Vec3::ZERO, side * 0.35, -side * 0.35, up * 0.25, -up * 0.25] {
                        let tip = rig.eye + off;
                        let d = tip - pivot;
                        let dl = d.length();
                        if dl < 1e-3 {
                            continue;
                        }
                        if let Some(h) = self.physics.raycast(pivot, d / dl, dl, excl) {
                            let solid = self.body_ent.get(&h.body).and_then(|id| self.store.get(*id)).is_some_and(|he| he.body == crate::world::BodyMode::Static && !self.camera_ignores(he));
                            if solid {
                                free = free.min((h.distance * len / dl - 0.4).max(0.25));
                            }
                        }
                    }
                    rig.arm = if snap || free < rig.arm { free } else { (rig.arm + (free - rig.arm) * damp(2.2, dt)).min(len) };
                    if rig.arm < len - 1e-3 {
                        rig.out_eye = pivot + dir * rig.arm;
                    }
                }
            }
        }
        let boosting = tgt.map(|e| e.ctrl_state.boost > 0.05).unwrap_or(false) && rig.kind == RigKind::Chase;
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
        let look = self.cam.look + shake_pos * 0.6;
        let fwd = (look - eye).normalize_or(Vec3::NEG_Z);
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = (right.cross(fwd) + right * shake_roll).normalize();
        Camera { eye: eye.into(), target: look.into(), up: up.into(), fov_y: (self.cam.fov_cur + 9.0 * self.cam.kick * self.cam.kick * (3.0 - 2.0 * self.cam.kick)).to_radians(), near: 0.1, far: 600.0, ortho_height: 0.0 }
    }
}
