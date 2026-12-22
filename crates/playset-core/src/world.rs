use glam::{Mat4, Quat, Vec3};
use playset_physics::{BodyId, ControllerDesc, ControllerState};
use playset_scene::MeshId;
use serde::{Deserialize, Serialize};

use crate::ai::Ai;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(pub u32);

pub const INDEX_BITS: u32 = 20;
pub const INDEX_MASK: u32 = (1 << INDEX_BITS) - 1;

impl EntityId {
    pub fn new(index: u32, gen: u32) -> EntityId {
        EntityId((index & INDEX_MASK) | ((gen & 0xfff) << INDEX_BITS))
    }
    pub fn index(self) -> usize {
        (self.0 & INDEX_MASK) as usize
    }
    pub fn gen(self) -> u32 {
        self.0 >> INDEX_BITS
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyMode {
    None,
    Static,
    Dynamic,
    Kinematic,
    Sensor,
}

impl BodyMode {
    pub fn name(self) -> &'static str {
        match self {
            BodyMode::None => "none",
            BodyMode::Static => "static",
            BodyMode::Dynamic => "dynamic",
            BodyMode::Kinematic => "kinematic",
            BodyMode::Sensor => "sensor",
        }
    }
    pub fn parse(s: &str) -> Option<BodyMode> {
        Some(match s {
            "none" | "ghost" | "decor" | "decoration" => BodyMode::None,
            "static" | "solid" | "fixed" | "wall" => BodyMode::Static,
            "dynamic" | "physics" | "rigid" | "prop" => BodyMode::Dynamic,
            "kinematic" | "moving" | "platform" => BodyMode::Kinematic,
            "sensor" | "trigger" | "area" | "zone" => BodyMode::Sensor,
            _ => return None,
        })
    }
    pub const NAMES: &'static [&'static str] = &["static", "dynamic", "kinematic", "sensor", "none"];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CtrlKind {
    Platformer,
    Kart,
    Marble,
    TwinStick,
    TopDown,
    Flyer,
}

impl CtrlKind {
    pub const NAMES: &'static [&'static str] = &["platformer", "kart", "marble", "twinstick", "topdown", "flyer"];
    pub fn parse(s: &str) -> Option<CtrlKind> {
        Some(match s.to_lowercase().replace(['-', '_', ' '], "").as_str() {
            "platformer" | "platform" | "character" | "player" | "thirdperson" | "walker" => CtrlKind::Platformer,
            "kart" | "car" | "racer" | "vehicle" | "racing" => CtrlKind::Kart,
            "marble" | "ball" | "roll" | "roller" => CtrlKind::Marble,
            "twinstick" | "shooter" | "twin" => CtrlKind::TwinStick,
            "topdown" | "top" | "rpg" => CtrlKind::TopDown,
            "flyer" | "fly" | "plane" | "flight" | "ship" | "bird" => CtrlKind::Flyer,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            CtrlKind::Platformer => "platformer",
            CtrlKind::Kart => "kart",
            CtrlKind::Marble => "marble",
            CtrlKind::TwinStick => "twinstick",
            CtrlKind::TopDown => "topdown",
            CtrlKind::Flyer => "flyer",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Skel {
    pub prefab: playset_mesh::Prefab,
    pub rest: Vec<Mat4>,
    pub animated: bool,
}

#[derive(Clone, Debug)]
pub struct VisualPart {
    pub mesh: MeshId,
    pub local: Mat4,
    pub skel: Option<std::rc::Rc<Skel>>,
    pub idx: usize,
    pub flags: u32,
    pub tint: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub vel: Vec3,
    pub damage: f32,
    pub owner: Option<EntityId>,
    pub gravity: f32,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub prefab: String,
    pub tags: Vec<u16>,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    pub parent: Option<EntityId>,
    pub visual: Vec<VisualPart>,
    pub visible: bool,
    pub tint: [f32; 4],
    pub emissive: f32,
    pub flash: f32,
    pub flash_color: [f32; 3],
    pub flags: u32,
    pub body: BodyMode,
    pub body_id: Option<BodyId>,
    pub center: Vec3,
    pub pose_off: Vec3,
    pub half: Vec3,
    pub radius: f32,
    pub control: Option<ControllerDesc>,
    pub ctrl: Option<CtrlKind>,
    pub ctrl_state: ControllerState,
    pub ai: Option<Ai>,
    pub vel: Vec3,
    pub prev_pos: Vec3,
    pub health: Option<f32>,
    pub max_health: f32,
    pub invuln: f32,
    pub squash: f32,
    pub squash_v: f32,
    pub spin: Vec3,
    pub bob: f32,
    pub bob_phase: f32,
    pub bob_offset: f32,
    pub light: Option<([f32; 3], f32, f32)>,
    pub label: Option<String>,
    pub show_bar: bool,
    pub life: Option<f32>,
    pub line: Option<u32>,
    pub anim_time: f32,
    pub anim_dist: f32,
    pub decor: bool,
    pub prev_boost: f32,
    pub action: f32,
    pub light_off: Vec3,
    pub muzzle: Option<Vec3>,
    pub turn: f32,
    pub home: Vec3,
    pub projectile: Option<Projectile>,
    pub weapon: Option<Weapon>,
    pub cam_fade: f32,
    pub knock: Vec3,
    pub pickup_value: f32,
    pub taken: bool,
    pub driven: bool,
    pub dead: bool,
}

#[derive(Clone, Debug)]
pub struct Weapon {
    pub kind: String,
    pub damage: f32,
    pub reach: f32,
    pub arc: f32,
    pub cooldown: f32,
    pub knock: f32,
    pub swing: Option<f32>,
    pub struck: bool,
    pub cool: f32,
}

impl Weapon {
    pub const KINDS: &'static [&'static str] = &["sword", "axe", "club", "hammer", "spear", "dagger", "staff"];

    pub fn new(kind: &str) -> Weapon {
        let (damage, reach, cooldown, knock) = match kind {
            "axe" | "hammer" | "club" => (2.0, 1.6, 0.6, 9.0),
            "spear" | "staff" => (1.0, 2.2, 0.5, 6.0),
            "dagger" => (1.0, 1.2, 0.22, 4.0),
            _ => (1.0, 1.6, 0.38, 7.0),
        };
        Weapon { kind: kind.to_string(), damage, reach, arc: 120.0, cooldown, knock, swing: None, struck: false, cool: 0.0 }
    }
}

impl Entity {
    pub fn new(id: EntityId, prefab: &str, pos: Vec3) -> Entity {
        Entity {
            id,
            prefab: prefab.to_string(),
            tags: Vec::new(),
            pos,
            rot: Quat::IDENTITY,
            scale: Vec3::ONE,
            parent: None,
            visual: Vec::new(),
            visible: true,
            tint: [1.0; 4],
            emissive: 0.0,
            flash: 0.0,
            flash_color: [1.0; 3],
            flags: playset_scene::flags::DEFAULT,
            body: BodyMode::None,
            body_id: None,
            center: Vec3::ZERO,
            pose_off: Vec3::ZERO,
            half: Vec3::splat(0.5),
            radius: 0.5,
            control: None,
            ctrl: None,
            ctrl_state: ControllerState::default(),
            ai: None,
            vel: Vec3::ZERO,
            prev_pos: pos,
            health: None,
            max_health: 0.0,
            invuln: 0.0,
            squash: 0.0,
            squash_v: 0.0,
            spin: Vec3::ZERO,
            bob: 0.0,
            bob_phase: 0.0,
            bob_offset: 0.0,
            light: None,
            label: None,
            show_bar: false,
            life: None,
            line: None,
            anim_time: 0.0,
            anim_dist: 0.0,
            decor: false,
            prev_boost: 0.0,
            action: 0.0,
            light_off: Vec3::new(0.0, 1.0, 0.0),
            muzzle: None,
            turn: 0.0,
            home: pos,
            projectile: None,
            weapon: None,
            cam_fade: 0.0,
            knock: Vec3::ZERO,
            pickup_value: 1.0,
            taken: false,
            driven: false,
            dead: false,
        }
    }
    pub fn yaw(&self) -> f32 {
        let f = self.rot * Vec3::Z;
        f.x.atan2(f.z)
    }
    pub fn animated_pose(&self, time: f32) -> (Vec3, Quat) {
        let mut pos = self.pos;
        let mut rot = self.rot;
        if self.bob != 0.0 {
            pos.y += (time * 2.4 + self.bob_phase).sin() * self.bob;
        }
        if self.spin != Vec3::ZERO {
            let a = self.spin * time;
            rot *= Quat::from_euler(glam::EulerRot::YXZ, a.y.to_radians(), a.x.to_radians(), a.z.to_radians());
        }
        (pos, rot)
    }
    pub fn is_scenery(&self) -> bool {
        self.decor || matches!(self.prefab.as_str(), "track" | "track_wall" | "track_wall_body" | "curb" | "verge" | "start_line" | "terrain" | "ground")
    }
    pub fn forward(&self) -> Vec3 {
        self.rot * Vec3::Z
    }
    pub fn world_half(&self) -> Vec3 {
        let h = self.half * self.scale.abs();
        let m = glam::Mat3::from_quat(self.rot);
        let ax = m.x_axis.abs() * h.x;
        let ay = m.y_axis.abs() * h.y;
        let az = m.z_axis.abs() * h.z;
        ax + ay + az
    }
    pub fn world_center(&self) -> Vec3 {
        self.pos + self.rot * (self.center * self.scale)
    }
}

pub struct Slot {
    pub gen: u32,
    pub ent: Option<Entity>,
}

#[derive(Default)]
pub struct Store {
    pub slots: Vec<Slot>,
    pub free: std::collections::VecDeque<u32>,
    pub count: usize,
}

impl Store {
    pub fn alloc(&mut self) -> EntityId {
        if self.free.len() > 64 {
            let idx = self.free.pop_front().unwrap();
            let slot = &mut self.slots[idx as usize];
            slot.gen = (slot.gen + 1) & 0xfff;
            EntityId::new(idx, slot.gen)
        } else {
            let idx = self.slots.len() as u32;
            self.slots.push(Slot { gen: 0, ent: None });
            EntityId::new(idx, 0)
        }
    }
    pub fn insert(&mut self, e: Entity) {
        let i = e.id.index();
        self.slots[i].ent = Some(e);
        self.count += 1;
    }
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        let s = self.slots.get(id.index())?;
        if s.gen != id.gen() {
            return None;
        }
        s.ent.as_ref()
    }
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        let s = self.slots.get_mut(id.index())?;
        if s.gen != id.gen() {
            return None;
        }
        s.ent.as_mut()
    }
    pub fn remove(&mut self, id: EntityId) -> Option<Entity> {
        let s = self.slots.get_mut(id.index())?;
        if s.gen != id.gen() {
            return None;
        }
        let e = s.ent.take();
        if e.is_some() {
            self.count -= 1;
            self.free.push_back(id.index() as u32);
        }
        e
    }
    pub fn ids(&self) -> Vec<EntityId> {
        self.slots.iter().filter_map(|s| s.ent.as_ref().map(|e| e.id)).collect()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Entity> {
        self.slots.iter().filter_map(|s| s.ent.as_ref())
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.slots.iter_mut().filter_map(|s| s.ent.as_mut())
    }
}

pub fn parse_weapon(v: &crate::val::Val) -> Result<Option<Weapon>, String> {
    use crate::val::{Opts, Val};
    let bad = |kind: &str| format!("g.spawn: unknown weapon \"{kind}\". Weapons: {}.", Weapon::KINDS.join(", "));
    match v {
        Val::Nil | Val::Bool(false) => Ok(None),
        Val::Bool(true) => Ok(Some(Weapon::new("sword"))),
        Val::Str(s) if Weapon::KINDS.contains(&s.as_str()) => Ok(Some(Weapon::new(s))),
        Val::Str(s) => Err(bad(s)),
        Val::Map(_) => {
            let mut o = Opts::new(v, "g.spawn weapon")?;
            let kind = o.str(&["type", "kind"])?.unwrap_or("sword").to_string();
            if !Weapon::KINDS.contains(&kind.as_str()) {
                return Err(bad(&kind));
            }
            let mut w = Weapon::new(&kind);
            w.damage = o.num_or(&["damage"], w.damage)?;
            w.reach = o.num_or(&["reach", "range"], w.reach)?.max(0.3);
            w.arc = o.num_or(&["arc"], w.arc)?.clamp(10.0, 360.0);
            w.cooldown = o.num_or(&["cooldown", "rate"], w.cooldown)?.max(0.1);
            w.knock = o.num_or(&["knockback", "knock"], w.knock)?.max(0.0);
            o.finish(&["type", "damage", "reach", "arc", "cooldown", "knockback"])?;
            Ok(Some(w))
        }
        other => Err(format!("g.spawn: 'weapon' must be a name like \"sword\" or {{ type, damage, reach, cooldown, knockback }}, got {}.", other.describe())),
    }
}
