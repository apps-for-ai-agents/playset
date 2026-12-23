use std::collections::HashMap;
use std::rc::Rc;

use glam::{Mat4, Quat, Vec3};
use playset_mesh::{ColliderHint, Params, Rig};
use playset_physics::{BodyDesc, BodyKind, ControllerDesc, Shape};
use playset_scene::{flags, MeshData, MeshId};

use crate::ai::Ai;
use crate::meshgen;
use crate::val::{did_you_mean, rot_from_val, Opts, Val};
use crate::world::{BodyMode, CtrlKind, Entity, EntityId, Skel, VisualPart};
use crate::Core;

#[derive(Clone, Debug)]
pub enum LocalShape {
    None,
    Box { half: Vec3, center: Vec3 },
    Sphere { radius: f32, center: Vec3 },
    Capsule { half_height: f32, radius: f32, center: Vec3 },
    Cylinder { half_height: f32, radius: f32, center: Vec3 },
    Cone { half_height: f32, radius: f32, center: Vec3 },
    Hull,
    Prism { points: Vec<Vec3> },
    Mesh,
}

const FLOOR_CLEAR: f32 = 0.04;
const FLOOR_TOP: f32 = 0.15;

#[derive(Clone, Debug)]
pub struct PartEntry {
    pub mesh: MeshId,
    pub local: Mat4,
    pub skel: Option<Rc<Skel>>,
    pub idx: usize,
    pub flags: u32,
}

#[derive(Clone, Debug)]
pub struct PrefabEntry {
    pub parts: Vec<PartEntry>,
    pub shape: LocalShape,
    pub rig: Rig,
    pub flags: u32,
    pub lo: Vec3,
    pub hi: Vec3,
    pub points: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
    pub sockets: Vec<(String, Vec3)>,
}

#[derive(Default)]
pub struct MeshRegistry {
    pub cache: HashMap<String, Rc<PrefabEntry>>,
    pub next: MeshId,
    pub fresh: Vec<(MeshId, MeshData)>,
    pub all: Vec<(MeshId, Rc<MeshData>)>,
}

impl MeshRegistry {
    pub fn add(&mut self, mesh: MeshData) -> MeshId {
        self.next += 1;
        let id = self.next;
        let rc = Rc::new(mesh);
        self.all.push((id, rc.clone()));
        self.fresh.push((id, (*rc).clone()));
        id
    }
}

pub const SPAWN_OPTS: &[&str] = &[
    "at", "pos", "position", "rot", "rotation", "yaw", "angle", "scale", "size", "color", "colour", "tint", "emissive", "glow", "tag", "tags", "body",
    "mass", "density", "bounce", "restitution", "friction", "control", "controller", "ai", "health", "hp", "name", "parent", "attach", "shadow",
    "outline", "spin", "bob", "light", "label", "bar", "life", "lifetime", "line", "visible", "params", "value", "gravity", "damping", "lockRotation",
    "ccd", "vel", "velocity", "unlit", "glass", "wind", "weapon", "speed", "jump", "points", "track", "radius", "width", "height", "depth", "length", "sides", "seed",
];

fn part_rig(n: &str) -> Option<Rig> {
    match n {
        "wheel" | "wheels" | "wheel_fl" | "wheel_fr" | "wheel_bl" | "wheel_br" | "prop" | "rotor" | "turret" | "driver" => Some(Rig::Vehicle),
        "spin" | "orbit" => Some(Rig::Spinner),
        "lid" | "door" | "cap" | "top" | "recoil" => Some(Rig::None),
        "wing_l" | "wing_r" => Some(Rig::Flyer),
        "fin_l" | "fin_r" => Some(Rig::Swimmer),
        "leg_l" | "leg_r" | "arm_l" | "arm_r" | "head" => Some(Rig::Biped),
        _ => None,
    }
}

fn shape_half_y(s: &Shape) -> f32 {
    match s {
        Shape::Box { half } => half.y,
        Shape::Sphere { radius } => *radius,
        Shape::Capsule { half_height, radius } => half_height + radius,
        Shape::Cylinder { half_height, .. } | Shape::Cone { half_height, .. } => *half_height,
        Shape::Convex { points } => points.iter().map(|p| p.y.abs()).fold(0.0, f32::max),
        _ => 0.5,
    }
}

fn hint_to_shape(h: &ColliderHint) -> LocalShape {
    match h {
        ColliderHint::None => LocalShape::None,
        ColliderHint::Box { half, center } => LocalShape::Box { half: *half, center: *center },
        ColliderHint::Sphere { radius, center } => LocalShape::Sphere { radius: *radius, center: *center },
        ColliderHint::Capsule { half_height, radius, center } => LocalShape::Capsule { half_height: *half_height, radius: *radius, center: *center },
        ColliderHint::Cylinder { half_height, radius, center } => LocalShape::Cylinder { half_height: *half_height, radius: *radius, center: *center },
        ColliderHint::Convex => LocalShape::Hull,
        ColliderHint::TriMesh => LocalShape::Mesh,
        ColliderHint::Hull { points } => LocalShape::Prism { points: points.clone() },
    }
}

fn color_hex(c: [f32; 3]) -> String {
    let to = |x: f32| {
        let s = if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (s.clamp(0.0, 1.0) * 255.0).round() as u32
    };
    format!("#{:02x}{:02x}{:02x}", to(c[0]), to(c[1]), to(c[2]))
}

fn collect_geometry(parts: &[(MeshData, Mat4)]) -> (Vec3, Vec3, Vec<Vec3>, Vec<[u32; 3]>) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    let mut pts = Vec::new();
    let mut tris = Vec::new();
    for (m, xf) in parts {
        let base = pts.len() as u32;
        for v in &m.vertices {
            let p = xf.transform_point3(Vec3::from(v.pos));
            lo = lo.min(p);
            hi = hi.max(p);
            pts.push(p);
        }
        for t in m.indices.chunks(3) {
            if t.len() == 3 {
                tris.push([base + t[0], base + t[1], base + t[2]]);
            }
        }
    }
    if pts.is_empty() {
        lo = Vec3::splat(-0.5);
        hi = Vec3::splat(0.5);
    }
    (lo, hi, pts, tris)
}

pub fn prefab_names() -> Vec<String> {
    let mut v: Vec<String> = playset_mesh::prefab_names().iter().map(|s| s.to_string()).collect();
    for p in meshgen::PRIMITIVES {
        if !v.iter().any(|x| x == p) {
            v.push(p.to_string());
        }
    }
    v
}

impl Core {
    pub fn resolve_prefab(&mut self, name: &str, color: Option<[f32; 3]>, raw_color: Option<&Val>, extra: &Params) -> Result<Rc<PrefabEntry>, String> {
        let mut params = extra.clone();
        if let Some(c) = color {
            let v = raw_color.and_then(|v| v.str().filter(|s| !crate::val::TOY_PALETTE.iter().any(|(n, _)| n.eq_ignore_ascii_case(s))).map(|s| s.to_string())).unwrap_or_else(|| color_hex(c));
            params.insert("color".into(), serde_json::Value::String(v));
        }
        let key = format!("{name}|{}", serde_json::to_string(&params).unwrap_or_default());
        if let Some(e) = self.meshes.cache.get(&key) {
            return Ok(e.clone());
        }
        if let Some(model) = self.models.get(name).cloned() {
            let mut parts = Vec::new();
            let mut geo = Vec::new();
            let mut sockets = Vec::new();
            for mp in model.iter() {
                for p in &mp.entry.parts {
                    let local = mp.local * p.local;
                    parts.push(PartEntry { local, ..p.clone() });
                }
                for (n, sp) in &mp.entry.sockets {
                    sockets.push((n.clone(), mp.local.transform_point3(*sp)));
                }
                let (lo, hi) = (mp.entry.lo, mp.entry.hi);
                let corners = [
                    Vec3::new(lo.x, lo.y, lo.z),
                    Vec3::new(hi.x, lo.y, lo.z),
                    Vec3::new(lo.x, hi.y, lo.z),
                    Vec3::new(hi.x, hi.y, lo.z),
                    Vec3::new(lo.x, lo.y, hi.z),
                    Vec3::new(hi.x, lo.y, hi.z),
                    Vec3::new(lo.x, hi.y, hi.z),
                    Vec3::new(hi.x, hi.y, hi.z),
                ];
                let mut md = MeshData::default();
                for c in corners {
                    md.vertices.push(playset_scene::Vertex::new(c.into(), [0.0, 1.0, 0.0], [1.0; 4]));
                }
                geo.push((md, mp.local));
            }
            let (lo, hi, pts, _) = collect_geometry(&geo);
            let half = (hi - lo) * 0.5;
            let entry = Rc::new(PrefabEntry {
                parts,
                shape: LocalShape::Box { half, center: (hi + lo) * 0.5 },
                rig: Rig::None,
                flags: flags::DEFAULT,
                lo,
                hi,
                points: pts,
                tris: Vec::new(),
                sockets,
            });
            self.meshes.cache.insert(key, entry.clone());
            return Ok(entry);
        }
        if let Some(p) = playset_mesh::prefab(name, &params) {
            let rest = p.pose(&playset_mesh::AnimState::default());
            let animated = p.rig != Rig::None || p.parts.iter().any(|q| matches!(q.name.as_str(), "lid" | "door" | "cap" | "top" | "recoil"));
            let skel_prefab = playset_mesh::Prefab {
                parts: p.parts.iter().map(|q| playset_mesh::Part { name: q.name.clone(), mesh: MeshData::default(), pivot: q.pivot }).collect(),
                collider: p.collider.clone(),
                rig: p.rig,
                flags: p.flags,
                anim: p.anim,
                sockets: p.sockets.clone(),
            };
            let skel = Rc::new(Skel { prefab: skel_prefab, rest: rest.clone(), animated });
            let sockets: Vec<(String, Vec3)> = p.sockets.iter().map(|s| (s.name.clone(), Vec3::from(s.pos))).collect();
            let mut parts = Vec::new();
            let mut geo = Vec::new();
            for (i, part) in p.parts.into_iter().enumerate() {
                let m = rest.get(i).copied().unwrap_or(Mat4::from_translation(part.pivot));
                geo.push((part.mesh.clone(), m));
                let id = self.meshes.add(part.mesh);
                parts.push(PartEntry { mesh: id, local: Mat4::IDENTITY, skel: Some(skel.clone()), idx: i, flags: p.flags });
            }
            let (lo, hi, pts, tris) = collect_geometry(&geo);
            let shape = hint_to_shape(&p.collider);
            let entry = Rc::new(PrefabEntry { parts, shape, rig: p.rig, flags: p.flags, lo, hi, points: pts, tris, sockets });
            self.meshes.cache.insert(key, entry.clone());
            return Ok(entry);
        }
        let c = color.unwrap_or_else(|| self.default_color(name));
        if let Some((mesh, shape)) = meshgen::primitive(name, c) {
            let (lo, hi, pts, tris) = collect_geometry(&[(mesh.clone(), Mat4::IDENTITY)]);
            let id = self.meshes.add(mesh);
            let entry = Rc::new(PrefabEntry {
                parts: vec![PartEntry { mesh: id, local: Mat4::IDENTITY, skel: None, idx: 0, flags: flags::DEFAULT }],
                shape,
                rig: Rig::None,
                flags: flags::DEFAULT,
                lo,
                hi,
                points: pts,
                tris,
                sockets: Vec::new(),
            });
            self.meshes.cache.insert(key, entry.clone());
            return Ok(entry);
        }
        let names = prefab_names();
        let mut all: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let models: Vec<String> = self.models.keys().cloned().collect();
        all.extend(models.iter().map(|s| s.as_str()));
        let mut hint = did_you_mean(name, all.iter().copied());
        if hint.is_empty() {
            let sug = playset_mesh::suggest(name);
            if !sug.is_empty() {
                hint = format!(" Closest: {}.", sug.join(", "));
            }
        }
        Err(format!("g.spawn: unknown prefab \"{name}\".{hint} Run g.names(\"prefabs\") for the list ({} built in), or make your own with g.model(name, parts).", all.len()))
    }

    fn meshgen_ramp_faces_neg_z(&self, entry: &PrefabEntry) -> bool {
        let top = entry.hi.y - (entry.hi.y - entry.lo.y) * 0.05;
        let (mut zs, mut n) = (0.0, 0);
        for p in entry.points.iter().filter(|p| p.y >= top) {
            zs += p.z;
            n += 1;
        }
        n > 0 && zs / (n as f32) < (entry.hi.z + entry.lo.z) * 0.5
    }

    pub fn default_color(&self, name: &str) -> [f32; 3] {
        let n = match name {
            "sphere" | "ball" | "orb" => "#e8e4dc",
            "cylinder" | "pillar" | "column" => "#c9c2b4",
            "cone" => "#f2a541",
            "plane" | "tile" | "floor" => "#d8cfbf",
            "ramp" | "wedge" | "slope" => "#d8cfbf",
            _ => "#e0d8c8",
        };
        playset_scene::parse_color(n).unwrap()
    }

    pub fn spawn(&mut self, name: &str, opts_val: &Val) -> Result<EntityId, String> {
        let mut o = Opts::new(opts_val, "g.spawn")?;
        let pos = o.vec3(&["at", "pos", "position"])?.unwrap_or(Vec3::ZERO);
        let rot = match o.take(&["rot", "rotation", "yaw", "angle"]) {
            Some(v) => rot_from_val(v).ok_or_else(|| format!("g.spawn: 'rot' must be a yaw angle in degrees (e.g. 90) or [x, y, z] degrees, got {}.", v.describe()))?,
            None => Quat::IDENTITY,
        };
        let mut scale = o.vec3(&["scale"])?.unwrap_or(Vec3::ONE);
        let mut metres: [Option<f32>; 3] = [None; 3];
        let mut uniform_m: Option<f32> = None;
        match o.take(&["size"]) {
            None => {}
            Some(Val::Num(n)) => uniform_m = Some(*n as f32),
            Some(v) => {
                let m = v.vec3().ok_or_else(|| format!("g.spawn: 'size' must be [width, height, depth] in metres or one number, got {}.", v.describe()))?;
                metres = [Some(m.x), Some(m.y), Some(m.z)];
            }
        }
        if matches!(name, "ramp" | "wedge" | "slope") && metres.iter().all(|m| m.is_none()) && uniform_m.is_none() && scale != Vec3::ONE {
            metres = [Some(scale.x), Some(scale.y), Some(scale.z)];
            scale = Vec3::ONE;
        }
        if let Some(w) = o.num(&["width"])? {
            metres[0] = Some(w);
        }
        if let Some(h) = o.num(&["height"])? {
            metres[1] = Some(h);
        }
        if let Some(d) = o.num(&["depth", "length"])? {
            metres[2] = Some(d);
        }
        if let Some(r) = o.num(&["radius"])? {
            uniform_m = Some(r * 2.0);
        }
        let raw_color = o.take(&["color", "colour"]);
        let raw_color_none = raw_color.is_none();
        let color = match raw_color {
            Some(v) => Some(v.color().ok_or_else(|| {
                let hint = v.str().map(|s| did_you_mean(s, playset_scene::presets::NAMED_COLORS.iter().map(|(n, _)| *n))).unwrap_or_default();
                format!("g.spawn: 'color' must be a colour name like \"crimson\" or hex like \"#ff8800\", got {}.{hint}", v.describe())
            })?),
            None => None,
        };
        let tint = o.color(&["tint"])?;
        let emissive = o.num(&["emissive", "glow"])?.unwrap_or(0.0);
        let mut tags: Vec<String> = Vec::new();
        if let Some(t) = o.take(&["tag", "tags"]) {
            match t {
                Val::Str(s) => tags.extend(s.split([',', ' ']).filter(|x| !x.is_empty()).map(|x| x.to_string())),
                Val::List(l) => {
                    for x in l {
                        if let Some(s) = x.str() {
                            tags.push(s.to_string());
                        }
                    }
                }
                other => return Err(format!("g.spawn: 'tag' must be a string or an array of strings, got {}.", other.describe())),
            }
        }
        let mut params = Params::new();
        if let Some(Val::Map(m)) = o.take(&["params"]) {
            for (k, v) in m {
                params.insert(k.clone(), v.to_json());
            }
        }
        if let Some(s) = o.num(&["seed"])? {
            params.insert("seed".into(), serde_json::json!(s));
        }
        if let Some(s) = o.num(&["sides"])? {
            params.insert("sides".into(), serde_json::json!(s));
        }
        let entry = self.resolve_prefab(name, color, raw_color, &params)?;
        let native = entry.hi - entry.lo;
        if let Some(u) = uniform_m {
            let big = native.max_element();
            scale = Vec3::splat(if big > 1e-3 { u / big } else { u });
        }
        for (i, m) in metres.iter().enumerate() {
            if let Some(m) = m {
                scale[i] = if native[i] > 1e-3 { m / native[i] } else { *m };
            }
        }
        let rot = if matches!(name, "ramp" | "wedge" | "slope") && self.meshgen_ramp_faces_neg_z(&entry) { rot * Quat::from_rotation_y(std::f32::consts::PI) } else { rot };

        let mut pos = pos;
        if playset_mesh::resolve_name(name) == Some("dungeon_floor") && self.ground.is_some() && self.terrain.is_none() {
            let top = pos.y + FLOOR_TOP * scale.y;
            if (-0.5..FLOOR_CLEAR).contains(&top) {
                pos.y += FLOOR_CLEAR - top;
            }
        }
        let id = self.store.alloc();
        let mut e = Entity::new(id, name, pos);
        e.rot = rot;
        e.scale = scale;
        e.emissive = emissive;
        if let Some(t) = tint {
            e.tint = [t[0], t[1], t[2], 1.0];
        }
        e.flags = entry.flags;
        for p in &entry.parts {
            e.visual.push(VisualPart { mesh: p.mesh, local: p.local, skel: p.skel.clone(), idx: p.idx, flags: p.flags, tint: [1.0; 4] });
        }
        for (n, sp) in &entry.sockets {
            match n.as_str() {
                "light" => {
                    e.light_off = *sp;
                    e.light = Some(([1.0, 0.62, 0.3], 2.6, 7.0));
                }
                "muzzle" => e.muzzle = Some(*sp),
                _ => {}
            }
        }
        e.center = (entry.lo + entry.hi) * 0.5;
        e.half = ((entry.hi - entry.lo) * 0.5).max(Vec3::splat(0.05));
        e.radius = e.half.max_element();
        if let Some(false) = o.bool(&["shadow"]) {
            e.flags &= !flags::CAST_SHADOW;
        }
        if let Some(true) = o.bool(&["outline"]) {
            e.flags |= flags::OUTLINE;
        }
        if let Some(true) = o.bool(&["unlit"]) {
            e.flags |= flags::UNLIT;
        }
        if let Some(true) = o.bool(&["glass"]) {
            e.flags |= flags::GLASS;
        }
        if let Some(true) = o.bool(&["wind"]) {
            e.flags |= flags::WIND;
        }
        if let Some(false) = o.bool(&["visible"]) {
            e.visible = false;
        }
        if let Some(v) = o.take(&["spin"]) {
            e.spin = match v {
                Val::Num(n) => Vec3::new(0.0, *n as f32, 0.0),
                Val::Bool(true) => Vec3::new(0.0, 90.0, 0.0),
                other => other.vec3().unwrap_or(Vec3::ZERO),
            };
        }
        if let Some(v) = o.take(&["bob"]) {
            e.bob = match v {
                Val::Bool(true) => 0.2,
                other => other.f32().unwrap_or(0.0),
            };
            e.bob_phase = self.rng.f32() * std::f32::consts::TAU;
        }
        if let Some(v) = o.take(&["light"]) {
            let (c, i, r) = match v {
                Val::Bool(true) => (e.tint_or(color), 2.0, 6.0),
                Val::Str(_) | Val::List(_) => (v.color().unwrap_or([1.0, 0.8, 0.5]), 2.0, 6.0),
                Val::Map(_) => (
                    v.get("color").and_then(Val::color).unwrap_or([1.0, 0.8, 0.5]),
                    v.get("intensity").and_then(Val::f32).unwrap_or(2.0),
                    v.get("range").and_then(Val::f32).unwrap_or(6.0),
                ),
                _ => ([1.0, 0.8, 0.5], 2.0, 6.0),
            };
            e.light = if matches!(v, Val::Bool(false)) { None } else { Some((c, i, r)) };
        }
        e.label = o.str(&["label"])?.map(|s| s.to_string());
        e.show_bar = o.bool(&["bar"]).unwrap_or(false);
        e.life = o.num(&["life", "lifetime"])?;
        e.line = o.num(&["line"])?.map(|l| l as u32);
        e.pickup_value = o.num(&["value"])?.unwrap_or(1.0);
        if let Some(h) = o.num(&["health", "hp"])? {
            e.health = Some(h);
            e.max_health = h;
        }
        if let Some(v) = o.take(&["weapon"]) {
            e.weapon = crate::world::parse_weapon(v)?;
        }
        for t in &tags {
            let tid = self.tag_id(t);
            if !e.tags.contains(&tid) {
                e.tags.push(tid);
            }
        }
        let is_player = tags.iter().any(|t| t == "player");

        let ctrl_val = o.take(&["control", "controller"]);
        let mut ctrl_kind = None;
        let mut ctrl_desc = None;
        if let Some(cv) = ctrl_val {
            let speed = o.num(&["speed"])?;
            let jump = o.num(&["jump"])?;
            let (k, d) = self.parse_controller(cv, speed, jump)?;
            ctrl_kind = Some(k);
            ctrl_desc = Some(d);
        }
        let ai = match o.take(&["ai"]) {
            Some(v) => Some(Ai::parse(v, pos)?),
            None => None,
        };
        if ctrl_val.is_none() {
            o.take(&["speed", "jump"]);
        }
        o.take(&["points", "track", "data", "name"]);

        let body_explicit = match o.take(&["body"]) {
            Some(Val::Str(s)) => Some(BodyMode::parse(s).ok_or_else(|| format!("g.spawn: unknown body \"{s}\".{} Use one of: {}.", did_you_mean(s, BodyMode::NAMES.iter().copied()), BodyMode::NAMES.join(", ")))?),
            Some(Val::Bool(false)) => Some(BodyMode::None),
            Some(Val::Bool(true)) => Some(BodyMode::Static),
            Some(other) => return Err(format!("g.spawn: 'body' must be one of {}, got {}.", BodyMode::NAMES.join(", "), other.describe())),
            None => None,
        };
        let sensor_tag = tags.iter().any(|t| matches!(t.as_str(), "pickup" | "goal" | "checkpoint" | "hazard" | "coin" | "trigger" | "zone"));
        let body = body_explicit.unwrap_or(if ctrl_desc.is_some() {
            BodyMode::Dynamic
        } else if ai.is_some() {
            BodyMode::Kinematic
        } else if sensor_tag {
            BodyMode::Sensor
        } else if matches!(entry.shape, LocalShape::None) {
            BodyMode::None
        } else {
            BodyMode::Static
        });
        e.body = body;
        if raw_color_none && body == BodyMode::Static && matches!(name, "block" | "box" | "cube" | "platform_block") && scale.x >= 1.2 && scale.z >= 1.2 && scale.y <= scale.x.max(scale.z) {
            let mid = match self.meshes.cache.get("__grass_block").and_then(|en| en.parts.first().map(|p| p.mesh)) {
                Some(m) => m,
                None => {
                    let m = self.meshes.add(crate::meshgen::grass_block_mesh());
                    let mut en = (*entry).clone();
                    if let Some(p) = en.parts.first_mut() {
                        p.mesh = m;
                    }
                    self.meshes.cache.insert("__grass_block".into(), Rc::new(en));
                    m
                }
            };
            if let Some(v) = e.visual.first_mut() {
                v.mesh = mid;
                v.skel = None;
                v.local = Mat4::IDENTITY;
            }
            e.visual.truncate(1);
        }
        let density = o.num(&["mass", "density"])?;
        let bounce = o.num(&["bounce", "restitution"])?;
        let friction = o.num(&["friction"])?;
        let gravity = o.num(&["gravity"])?;
        let damping = o.num(&["damping"])?;
        let lock = o.bool(&["lockRotation"]);
        let ccd = o.bool(&["ccd"]);
        let vel = o.vec3(&["vel", "velocity"])?;
        let parent = o.take(&["parent", "attach"]).and_then(Val::num).map(|n| EntityId(n as u32));
        o.finish(SPAWN_OPTS)?;

        e.ctrl = ctrl_kind;
        e.control = ctrl_desc.clone();
        e.ai = ai;
        if e.health.is_none() && (is_player || e.ai.is_some() && self.has_tag_name(&e, "enemy")) {
            let h = if is_player { self.default_player_health } else { 1.0 };
            e.health = Some(h);
            e.max_health = h;
        }
        if let Some(p) = parent {
            if self.store.get(p).is_some() {
                e.parent = Some(p);
                e.body = BodyMode::None;
            }
        }
        if matches!(e.body, BodyMode::Static | BodyMode::Dynamic | BodyMode::Kinematic) {
            let shape = self.make_shape(&entry, e.scale, e.body == BodyMode::Static);
            if let Some((shape, center)) = shape {
                let kind = match e.body {
                    BodyMode::Static => BodyKind::Static,
                    BodyMode::Dynamic => BodyKind::Dynamic,
                    _ => BodyKind::Kinematic,
                };
                let mut d = BodyDesc::new(kind, shape, e.pos + e.rot * center);
                d.rot = e.rot;
                d.user = id.0 as u64;
                if let Some(v) = density {
                    d.density = v;
                }
                if let Some(v) = bounce {
                    d.restitution = v;
                }
                if let Some(v) = friction {
                    d.friction = v;
                }
                if let Some(v) = gravity {
                    d.gravity_scale = v;
                }
                if let Some(v) = damping {
                    d.linear_damping = v;
                }
                if let Some(v) = lock {
                    d.lock_rotation = v;
                }
                if let Some(v) = ccd {
                    d.ccd = v;
                }
                if ctrl_kind.is_some() {
                    d.ccd = true;
                    if ctrl_kind != Some(CtrlKind::Marble) {
                        d.lock_rotation = true;
                    }
                }
                let base_ctrl = matches!(ctrl_kind, Some(CtrlKind::Platformer) | Some(CtrlKind::Kart) | Some(CtrlKind::TwinStick) | Some(CtrlKind::TopDown));
                e.pose_off = if base_ctrl { center - Vec3::Y * shape_half_y(&d.shape) } else { center };
                let bid = self.physics.add(&d);
                self.body_ent.insert(bid, id);
                e.body_id = Some(bid);
                if let Some(c) = ctrl_desc {
                    self.physics.set_controller(bid, c);
                }
                if let Some(v) = vel {
                    self.physics.set_velocity(bid, v);
                }
            } else {
                e.body = BodyMode::None;
            }
        }
        if e.body_id.is_none() {
            if let Some(v) = vel {
                e.vel = v;
                if e.body != BodyMode::Static {
                    e.projectile = Some(crate::world::Projectile { vel: v, damage: 0.0, owner: None, gravity: gravity.unwrap_or(0.0) });
                }
            }
        }
        e.home = e.pos;
        e.prev_pos = e.pos;
        if is_player && self.spawn_point.is_none() {
            self.spawn_point = Some(e.pos);
        }
        self.store.insert(e);
        self.push_game_event("spawned", Some(id), None, 0.0, name);
        Ok(id)
    }

    fn make_shape(&self, entry: &PrefabEntry, scale: Vec3, is_static: bool) -> Option<(Shape, Vec3)> {
        let s = scale.abs().max(Vec3::splat(1e-3));
        let max_xz = s.x.max(s.z);
        Some(match &entry.shape {
            LocalShape::None => return None,
            LocalShape::Box { half, center } => (Shape::Box { half: *half * s }, *center * s),
            LocalShape::Sphere { radius, center } => (Shape::Sphere { radius: radius * s.max_element() }, *center * s),
            LocalShape::Capsule { half_height, radius, center } => (Shape::Capsule { half_height: half_height * s.y, radius: radius * max_xz }, *center * s),
            LocalShape::Cylinder { half_height, radius, center } => (Shape::Cylinder { half_height: half_height * s.y, radius: radius * max_xz }, *center * s),
            LocalShape::Cone { half_height, radius, center } => (Shape::Cone { half_height: half_height * s.y, radius: radius * max_xz }, *center * s),
            LocalShape::Hull => {
                let mut pts: Vec<Vec3> = entry.points.iter().map(|p| *p * s).collect();
                pts.dedup_by(|a, b| a.distance_squared(*b) < 1e-8);
                (Shape::Convex { points: pts }, Vec3::ZERO)
            }
            LocalShape::Prism { points } => (Shape::Convex { points: points.iter().map(|p| *p * s).collect() }, Vec3::ZERO),
            LocalShape::Mesh => {
                if is_static && !entry.tris.is_empty() {
                    (Shape::TriMesh { vertices: entry.points.iter().map(|p| *p * s).collect(), indices: entry.tris.clone() }, Vec3::ZERO)
                } else {
                    let half = (entry.hi - entry.lo) * 0.5 * s;
                    (Shape::Box { half: half.max(Vec3::splat(0.02)) }, (entry.hi + entry.lo) * 0.5 * s)
                }
            }
        })
    }

    pub fn parse_controller(&self, v: &Val, speed: Option<f32>, jump: Option<f32>) -> Result<(CtrlKind, ControllerDesc), String> {
        let (kind_name, opts) = match v {
            Val::Str(s) => (s.as_str(), None),
            Val::Map(_) => (
                v.get("type").and_then(Val::str).or_else(|| v.get("kind").and_then(Val::str)).ok_or("control: an options object needs a type, e.g. { type: \"platformer\", speed: 6 }.")?,
                Some(v),
            ),
            other => return Err(format!("g.spawn: 'control' must be one of {} (or {{ type, ... }}), got {}.", CtrlKind::NAMES.join(", "), other.describe())),
        };
        let kind = CtrlKind::parse(kind_name).ok_or_else(|| format!("g.spawn: unknown control \"{kind_name}\".{} Use one of: {}.", did_you_mean(kind_name, CtrlKind::NAMES.iter().copied()), CtrlKind::NAMES.join(", ")))?;
        let mut o = Opts::new(opts.unwrap_or(&Val::Nil), "control")?;
        o.take(&["type", "kind"]);
        let ov = |k: &str| self.ctrl_overrides.get(k).map(|v| *v as f32);
        let sp = o.num(&["speed", "maxSpeed", "max_speed", "topSpeed", "top_speed"])?.or(speed);
        let jp = o.num(&["jump", "jumpHeight", "jump_height"])?.or(jump);
        let desc = match kind {
            CtrlKind::Platformer => ControllerDesc::Platformer {
                speed: ov("speed").or(sp).unwrap_or(6.5),
                jump_height: ov("jump_height").or(jp).unwrap_or(2.4),
                air_control: ov("air_control").or(o.num(&["airControl", "air_control"])?).unwrap_or(0.75),
            },
            CtrlKind::Kart => ControllerDesc::Kart {
                top_speed: ov("top_speed").or(ov("speed")).or(sp).unwrap_or(24.0),
                accel: ov("accel").or(o.num(&["accel", "acceleration"])?).unwrap_or(16.0),
                turn: ov("turn").or(o.num(&["turn", "steer", "handling"])?).unwrap_or(2.4),
                drift: o.bool(&["drift"]).unwrap_or(true),
            },
            CtrlKind::Marble => ControllerDesc::Marble {
                torque: ov("torque").or(o.num(&["torque", "accel", "power"])?).unwrap_or(14.0),
                max_speed: ov("max_speed").or(ov("speed")).or(sp).unwrap_or(14.0),
                jump_height: ov("jump_height").or(jp).unwrap_or(1.4),
            },
            CtrlKind::TwinStick => ControllerDesc::TwinStick { speed: ov("speed").or(sp).unwrap_or(7.5), dash: ov("dash").or(o.num(&["dash"])?).unwrap_or(16.0) },
            CtrlKind::TopDown => ControllerDesc::TopDown { speed: ov("speed").or(sp).unwrap_or(6.5) },
            CtrlKind::Flyer => ControllerDesc::Flyer { speed: ov("speed").or(sp).unwrap_or(14.0), turn: ov("turn").or(o.num(&["turn"])?).unwrap_or(1.8) },
        };
        o.finish(&["type", "speed", "jump", "jumpHeight", "airControl", "accel", "turn", "drift", "torque", "dash", "maxSpeed", "topSpeed"])?;
        Ok((kind, desc))
    }

    pub fn destroy(&mut self, id: EntityId) {
        let children: Vec<EntityId> = self.store.iter().filter(|e| e.parent == Some(id)).map(|e| e.id).collect();
        for c in children {
            self.destroy(c);
        }
        if let Some(e) = self.store.remove(id) {
            if let Some(b) = e.body_id {
                self.physics.remove(b);
                self.body_ent.remove(&b);
            }
            self.touching.retain(|(a, b)| *a != id && *b != id);
            self.subs.retain(|s| s.subject != crate::events::Subject::Entity(id));
            self.tweens.retain(|t| t.target != id);
            self.push_game_event("destroyed", Some(id), None, 0.0, &e.prefab);
        }
    }

    pub fn register_model(&mut self, name: &str, parts: &Val) -> Result<(), String> {
        let list = parts.list().ok_or_else(|| format!("g.model(\"{name}\", parts): parts must be an array like [{{ prefab: \"box\", at: [0, 1, 0], size: [1, 2, 1], color: \"wood\" }}], got {}.", parts.describe()))?;
        if list.is_empty() {
            return Err(format!("g.model(\"{name}\"): parts is empty."));
        }
        let mut out = Vec::new();
        for (i, p) in list.iter().enumerate() {
            let mut o = Opts::new(p, "g.model part")?;
            let prefab = o.str(&["prefab", "shape", "type", "mesh"])?.ok_or_else(|| format!("g.model(\"{name}\"): part {i} needs a prefab, e.g. {{ prefab: \"box\" }}."))?.to_string();
            let at = o.vec3(&["at", "pos", "position"])?.unwrap_or(Vec3::ZERO);
            let rot = match o.take(&["rot", "rotation", "yaw"]) {
                Some(v) => rot_from_val(v).unwrap_or(Quat::IDENTITY),
                None => Quat::IDENTITY,
            };
            let mut scale = o.vec3(&["scale"])?.unwrap_or(Vec3::ONE);
            let size_m = match o.take(&["size"]) {
                None => None,
                Some(Val::Num(n)) => Some(Vec3::new(*n as f32, f32::NAN, f32::NAN)),
                Some(v) => Some(v.vec3().ok_or_else(|| format!("g.model(\"{name}\"): part {i} 'size' must be [w, h, d] in metres or one number, got {}.", v.describe()))?),
            };
            let raw = o.take(&["color", "colour"]);
            let color = match raw {
                Some(v) => Some(v.color().ok_or_else(|| format!("g.model(\"{name}\"): part {i} has a bad color {}.", v.describe()))?),
                None => None,
            };
            let glow = o.num(&["emissive", "glow"])?;
            let pname = o.str(&["name"])?.map(|s| s.to_string());
            o.finish(&["prefab", "at", "rot", "scale", "size", "color", "emissive", "name"])?;
            if prefab == name {
                return Err(format!("g.model(\"{name}\"): a part cannot be the model itself."));
            }
            let entry = self.resolve_prefab(&prefab, color, raw, &Params::new())?;
            if let Some(m) = size_m {
                let native = entry.hi - entry.lo;
                if m.y.is_nan() {
                    let big = native.max_element();
                    scale = Vec3::splat(if big > 1e-3 { m.x / big } else { m.x });
                } else {
                    for i in 0..3 {
                        scale[i] = if native[i] > 1e-3 { m[i] / native[i] } else { m[i] };
                    }
                }
            }
            let entry = if let Some(g) = glow {
                let mut e2 = (*entry).clone();
                for part in e2.parts.iter_mut() {
                    let md = self.meshes.all.iter().find(|(id, _)| *id == part.mesh).map(|(_, m)| (**m).clone());
                    if let Some(mut md) = md {
                        for v in md.vertices.iter_mut() {
                            v.mat[2] = g;
                        }
                        part.mesh = self.meshes.add(md);
                    }
                }
                Rc::new(e2)
            } else {
                entry
            };
            let entry = match pname.as_deref().map(|n| (n, part_rig(n))) {
                Some((n, Some(rig))) => {
                    let skel = Rc::new(Skel {
                        prefab: playset_mesh::Prefab {
                            parts: vec![playset_mesh::Part { name: n.to_string(), mesh: MeshData::default(), pivot: Vec3::ZERO }],
                            collider: ColliderHint::None,
                            rig,
                            flags: 0,
                            anim: playset_mesh::AnimParams::default(),
                            sockets: Vec::new(),
                        },
                        rest: vec![Mat4::IDENTITY],
                        animated: true,
                    });
                    let mut e2 = (*entry).clone();
                    for part in e2.parts.iter_mut() {
                        if let Some(old) = &part.skel {
                            part.local = part.local * old.rest.get(part.idx).copied().unwrap_or(Mat4::IDENTITY);
                        }
                        part.skel = Some(skel.clone());
                        part.idx = 0;
                    }
                    Rc::new(e2)
                }
                _ => entry,
            };
            out.push(ModelPart { entry, local: Mat4::from_scale_rotation_translation(scale, rot, at) });
        }
        self.models.insert(name.to_string(), Rc::new(out));
        self.meshes.cache.retain(|k, _| !k.starts_with(&format!("{name}|")));
        Ok(())
    }

    pub fn has_tag_name(&self, e: &Entity, tag: &str) -> bool {
        match self.tag_ix.get(tag) {
            Some(t) => e.tags.contains(t),
            None => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ModelPart {
    pub entry: Rc<PrefabEntry>,
    pub local: Mat4,
}

impl Entity {
    pub fn tint_or(&self, c: Option<[f32; 3]>) -> [f32; 3] {
        c.unwrap_or([self.tint[0], self.tint[1], self.tint[2]])
    }
}
