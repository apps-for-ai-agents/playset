use crate::character::Platformer;
use crate::conv::*;
use crate::movers::{Marble, Mover};
use crate::projectile::{Projectile, ProjectileDesc};
use crate::shapes::{local_aabb, shared};
use crate::tuning::Tuning;
use crate::vehicles::{Flyer, Kart};
use crate::*;
use rapier3d::dynamics::{
    CoefficientCombineRule, FixedJointBuilder, ImpulseJointHandle, RevoluteJointBuilder, RigidBodyBuilder, RigidBodyHandle, RigidBodySet, RigidBodyType, RopeJointBuilder,
    SoftBodySet, SoftBodyTearEvent, SpringJointBuilder,
};
use rapier3d::geometry::{
    ActiveCollisionTypes, Collider, ColliderBuilder, ColliderHandle, ColliderSet, CollisionEvent, CollisionEventFlags, ContactPair,
    InteractionGroups, InteractionTestMode, Ray, SharedShape,
};
use rapier3d::math::{Pose, Real, Vector};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::pipeline::{ActiveEvents, EventHandler, QueryFilter};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

type RWorld = rapier3d::pipeline::PhysicsWorld;

pub(crate) const SKIN: f32 = 0.015;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CK(u32, u32);

impl CK {
    fn of(h: ColliderHandle) -> CK {
        let (a, b) = h.into_raw_parts();
        CK(a, b)
    }

    fn handle(self) -> ColliderHandle {
        ColliderHandle::from_raw_parts(self.0, self.1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct JointId(pub u32);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum JointDesc {
    Hinge { a: BodyId, b: Option<BodyId>, anchor: Vec3, axis: Vec3, limits: Option<[f32; 2]>, motor_speed: Option<f32> },
    Fixed { a: BodyId, b: Option<BodyId>, anchor: Vec3 },
    Rope { a: BodyId, b: Option<BodyId>, anchor_a: Vec3, anchor_b: Vec3, length: f32 },
    Spring { a: BodyId, b: Option<BodyId>, anchor_a: Vec3, anchor_b: Vec3, rest: f32, stiffness: f32, damping: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeHit {
    pub body: BodyId,
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
}

pub(crate) struct Entry {
    pub handle: RigidBodyHandle,
    pub collider: Option<ColliderHandle>,
    pub kind: BodyKind,
    pub user: u64,
    pub group: Group,
    pub mask: u32,
    pub surface: Surface,
    pub kin_vel: Option<(Vec3, Vec3)>,
    pub kin_target: Option<(Vec3, Quat)>,
    pub aabb: (Vec3, Vec3),
}

pub(crate) enum Ctrl {
    Platformer(Box<Platformer>),
    Kart(Box<Kart>),
    Marble(Box<Marble>),
    Mover(Box<Mover>),
    Flyer(Box<Flyer>),
}

impl Ctrl {
    fn input(&mut self, i: &ControlInput) {
        match self {
            Ctrl::Platformer(c) => c.input = *i,
            Ctrl::Kart(c) => c.input = *i,
            Ctrl::Marble(c) => c.input = *i,
            Ctrl::Mover(c) => c.input = *i,
            Ctrl::Flyer(c) => c.input = *i,
        }
    }

    fn state(&self) -> ControllerState {
        match self {
            Ctrl::Platformer(c) => c.state(),
            Ctrl::Kart(c) => c.state(),
            Ctrl::Marble(c) => c.state(),
            Ctrl::Mover(c) => c.state(),
            Ctrl::Flyer(c) => c.state(),
        }
    }

    fn tuning(&self) -> Tuning {
        match self {
            Ctrl::Platformer(c) => Tuning::Platformer(c.t.clone()),
            Ctrl::Kart(c) => Tuning::Kart(c.t.clone()),
            Ctrl::Marble(c) => Tuning::Marble(c.t.clone()),
            Ctrl::Mover(c) => Tuning::Mover(c.t.clone()),
            Ctrl::Flyer(c) => Tuning::Flyer(c.t.clone()),
        }
    }
}

#[derive(Default)]
struct Collector {
    events: Mutex<Vec<(ColliderHandle, ColliderHandle, bool, bool)>>,
}

impl EventHandler for Collector {
    fn handle_collision_event(&self, _bodies: &RigidBodySet, _colliders: &ColliderSet, event: CollisionEvent, _pair: Option<&ContactPair>) {
        let (a, b, started, flags) = match event {
            CollisionEvent::Started(a, b, f) => (a, b, true, f),
            CollisionEvent::Stopped(a, b, f) => (a, b, false, f),
        };
        if let Ok(mut v) = self.events.lock() {
            v.push((a, b, started, flags.contains(CollisionEventFlags::SENSOR)));
        }
    }

    fn handle_contact_force_event(&self, _dt: Real, _bodies: &RigidBodySet, _colliders: &ColliderSet, _pair: &ContactPair, _f: Real) {}

    fn handle_soft_body_tear_event(&self, _soft_bodies: &SoftBodySet, _event: &SoftBodyTearEvent) {}
}

pub struct PhysicsWorld {
    pub gravity: Vec3,
    pub(crate) rw: RWorld,
    pub(crate) entries: BTreeMap<u32, Entry>,
    pub(crate) ctrls: BTreeMap<u32, Ctrl>,
    pub(crate) projectiles: BTreeMap<u32, Projectile>,
    joints: BTreeMap<u32, ImpulseJointHandle>,
    anchor: Option<RigidBodyHandle>,
    next_id: u32,
    next_joint: u32,
    pending: BTreeSet<CK>,
    removed: BTreeMap<CK, u32>,
    touching: BTreeSet<(u32, u32)>,
    queued: Vec<ContactEvent>,
    expired: Vec<BodyId>,
    collector: Collector,
    pub(crate) time: f64,
    pub(crate) steps: u64,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        PhysicsWorld::new(Vec3::new(0.0, -9.81, 0.0))
    }
}

pub(crate) fn groups_of(member: u32, filter: u32) -> InteractionGroups {
    InteractionGroups::new(member.into(), filter.into(), InteractionTestMode::And)
}

impl PhysicsWorld {
    pub fn new(gravity: Vec3) -> Self {
        let mut rw = RWorld::default();
        rw.gravity = rv(gravity);
        rw.integration_parameters.dt = STEP;
        PhysicsWorld {
            gravity,
            rw,
            entries: BTreeMap::new(),
            ctrls: BTreeMap::new(),
            projectiles: BTreeMap::new(),
            joints: BTreeMap::new(),
            anchor: None,
            next_id: 1,
            next_joint: 1,
            pending: BTreeSet::new(),
            removed: BTreeMap::new(),
            touching: BTreeSet::new(),
            queued: Vec::new(),
            expired: Vec::new(),
            collector: Collector::default(),
            time: 0.0,
            steps: 0,
        }
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn body_count(&self) -> usize {
        self.entries.len() + self.projectiles.len()
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn add(&mut self, desc: &BodyDesc) -> BodyId {
        let id = self.alloc_id();
        let mut rb = match desc.kind {
            BodyKind::Static => RigidBodyBuilder::fixed(),
            BodyKind::Dynamic => RigidBodyBuilder::dynamic(),
            BodyKind::Kinematic | BodyKind::Sensor => RigidBodyBuilder::kinematic_position_based(),
        }
        .pose(rpose(desc.pos, desc.rot.normalize()))
        .linear_damping(desc.linear_damping.max(0.0))
        .angular_damping(desc.angular_damping.max(0.0))
        .gravity_scale(desc.gravity_scale)
        .ccd_enabled(desc.ccd)
        .user_data(id as u128);
        if desc.lock_rotation {
            rb = rb.lock_rotations();
        }
        let handle = self.rw.bodies.insert(rb);
        let group = if desc.kind == BodyKind::Sensor { Group::Trigger } else { Group::World };
        let shape = shared(&desc.shape);
        let aabb = local_aabb(&shape);
        let sensor = desc.kind == BodyKind::Sensor;
        let co = ColliderBuilder::new(shape)
            .density(desc.density.max(1e-4))
            .friction(desc.friction.max(0.0))
            .restitution(desc.restitution.clamp(0.0, 1.0))
            .sensor(sensor)
            .collision_groups(groups_of(group.bit(), group.filter()))
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .active_collision_types(if sensor { sensor_types() } else { ActiveCollisionTypes::default() })
            .user_data(id as u128)
            .build();
        let ch = self.rw.colliders.insert_with_parent(co, handle, &mut self.rw.bodies);
        self.pending.insert(CK::of(ch));
        self.entries.insert(
            id,
            Entry {
                handle,
                collider: Some(ch),
                kind: desc.kind,
                user: desc.user,
                group,
                mask: group.filter(),
                surface: Surface::Default,
                kin_vel: None,
                kin_target: None,
                aabb,
            },
        );
        BodyId(id)
    }

    pub fn remove(&mut self, id: BodyId) {
        if self.projectiles.remove(&id.0).is_some() {
            return;
        }
        let Some(e) = self.entries.remove(&id.0) else { return };
        self.ctrls.remove(&id.0);
        if let Some(ch) = e.collider {
            self.removed.insert(CK::of(ch), id.0);
            self.pending.remove(&CK::of(ch));
        }
        let gone: Vec<(u32, u32)> = self.touching.iter().copied().filter(|(a, b)| *a == id.0 || *b == id.0).collect();
        for (a, b) in gone {
            self.touching.remove(&(a, b));
            self.queued.push(ContactEvent::Stopped { a: BodyId(a), b: BodyId(b) });
        }
        let dead: Vec<u32> = self.joints.iter().filter(|(_, h)| self.rw.impulse_joints.get(**h).is_some_and(|j| j.body1() == e.handle || j.body2() == e.handle)).map(|(k, _)| *k).collect();
        for k in dead {
            self.joints.remove(&k);
        }
        self.rw.remove_body(e.handle);
    }

    pub fn contains(&self, id: BodyId) -> bool {
        self.entries.contains_key(&id.0) || self.projectiles.contains_key(&id.0)
    }

    pub fn kind(&self, id: BodyId) -> Option<BodyKind> {
        self.entries.get(&id.0).map(|e| e.kind)
    }

    pub fn user(&self, id: BodyId) -> Option<u64> {
        self.entries.get(&id.0).map(|e| e.user).or_else(|| self.projectiles.get(&id.0).map(|p| p.desc.user))
    }

    pub fn set_group(&mut self, id: BodyId, group: Group) {
        self.set_groups(id, group.bit(), group.filter());
        if let Some(e) = self.entries.get_mut(&id.0) {
            e.group = group;
        }
    }

    pub fn set_groups(&mut self, id: BodyId, member: u32, filter: u32) {
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        e.mask = filter;
        if let Some(ch) = e.collider {
            if let Some(co) = self.rw.colliders.get_mut(ch) {
                co.set_collision_groups(groups_of(member, filter));
            }
        }
    }

    pub fn group(&self, id: BodyId) -> Option<Group> {
        self.entries.get(&id.0).map(|e| e.group)
    }

    pub fn set_surface(&mut self, id: BodyId, surface: Surface) {
        if let Some(e) = self.entries.get_mut(&id.0) {
            e.surface = surface;
        }
    }

    pub fn surface(&self, id: BodyId) -> Surface {
        self.entries.get(&id.0).map(|e| e.surface).unwrap_or_default()
    }

    pub fn set_enabled(&mut self, id: BodyId, enabled: bool) {
        if let Some(e) = self.entries.get(&id.0) {
            if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                rb.set_enabled(enabled);
            }
        }
    }

    pub fn set_sensor(&mut self, id: BodyId, sensor: bool) {
        if let Some(e) = self.entries.get(&id.0) {
            if let Some(co) = e.collider.and_then(|c| self.rw.colliders.get_mut(c)) {
                co.set_sensor(sensor);
                co.set_active_collision_types(if sensor { sensor_types() } else { ActiveCollisionTypes::default() });
            }
        }
    }

    pub fn set_shape(&mut self, id: BodyId, shape: &Shape) {
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        let s = shared(shape);
        e.aabb = local_aabb(&s);
        if let Some(ch) = e.collider {
            if let Some(co) = self.rw.colliders.get_mut(ch) {
                co.set_shape(s);
            }
            self.pending.insert(CK::of(ch));
        }
    }

    pub fn local_bounds(&self, id: BodyId) -> Option<(Vec3, Vec3)> {
        self.entries.get(&id.0).map(|e| e.aabb)
    }

    pub fn mass(&self, id: BodyId) -> f32 {
        self.entries.get(&id.0).and_then(|e| self.rw.bodies.get(e.handle)).map(|rb| rb.mass()).unwrap_or(0.0)
    }

    pub fn set_controller(&mut self, id: BodyId, ctrl: ControllerDesc) {
        self.set_controller_tuned(id, Tuning::from_desc(&ctrl));
    }

    pub fn set_controller_tuned(&mut self, id: BodyId, tuning: Tuning) {
        let Some(e) = self.entries.get(&id.0) else { return };
        let Some(rb) = self.rw.bodies.get(e.handle) else { return };
        let pose = *rb.position();
        let rot = gq(pose.rotation);
        let (lo, hi) = e.aabb;
        let center_local = (lo + hi) * 0.5;
        let half = (hi - lo) * 0.5;
        let wc = gv(pose.transform_point(rv(center_local)));
        let base = Vec3::new(wc.x, wc.y - half.y, wc.z);
        let fwd = rot * Vec3::Z;
        let yaw = if horizontal(fwd).length() > 1e-3 { yaw_of(fwd) } else { 0.0 };
        let group = if e.group == Group::World || e.group == Group::Trigger { Group::Player } else { e.group };
        let handle = e.handle;
        if let Some(ch) = e.collider {
            self.rw.remove_collider(ch);
            self.pending.remove(&CK::of(ch));
        }
        let ctrl = match tuning {
            Tuning::Platformer(mut t) => {
                if half.x > 0.05 && half.y > 0.05 {
                    t.radius = half.x.min(half.z).clamp(0.15, 1.2);
                    t.height = (half.y * 2.0).max(t.radius * 2.0 + 0.1);
                }
                Ctrl::Platformer(Box::new(Platformer::new(t, base, yaw)))
            }
            Tuning::Kart(t) => Ctrl::Kart(Box::new(Kart::new(t, yaw))),
            Tuning::Marble(mut t) => {
                if half.x > 0.05 {
                    t.radius = half.x.max(half.y).max(half.z).clamp(0.1, 3.0);
                }
                Ctrl::Marble(Box::new(Marble::new(t)))
            }
            Tuning::Mover(mut t) => {
                if half.x > 0.05 && half.y > 0.05 {
                    t.radius = half.x.min(half.z).clamp(0.15, 1.5);
                    t.height = (half.y * 2.0).max(t.radius * 2.0 + 0.1);
                }
                Ctrl::Mover(Box::new(Mover::new(t, yaw)))
            }
            Tuning::Flyer(t) => Ctrl::Flyer(Box::new(Flyer::new(t, yaw))),
        };
        let (shape, offset, body_type, body_pos, friction, restitution, density) = match &ctrl {
            Ctrl::Platformer(c) => (
                SharedShape::capsule_y((c.t.height * 0.5 - c.t.radius).max(0.0), c.t.radius),
                Vec3::Y * (c.t.height * 0.5),
                RigidBodyType::KinematicPositionBased,
                base,
                0.0,
                0.0,
                1.0,
            ),
            Ctrl::Kart(c) => (SharedShape::ball(c.t.radius), Vec3::Y * c.t.radius, RigidBodyType::Dynamic, base, 0.0, 0.0, 300.0 / (4.18879 * c.t.radius.powi(3))),
            Ctrl::Marble(c) => (SharedShape::ball(c.t.radius), Vec3::ZERO, RigidBodyType::Dynamic, wc, c.t.friction, c.t.restitution, 1.0),
            Ctrl::Mover(c) => (
                SharedShape::capsule_y((c.t.height * 0.5 - c.t.radius).max(0.0), c.t.radius),
                Vec3::Y * (c.t.height * 0.5),
                RigidBodyType::Dynamic,
                base,
                0.0,
                0.0,
                70.0 / (std::f32::consts::PI * c.t.radius * c.t.radius * c.t.height),
            ),
            Ctrl::Flyer(c) => (SharedShape::ball(c.t.radius), Vec3::ZERO, RigidBodyType::Dynamic, wc, 0.0, 0.0, 1.0),
        };
        let aabb = {
            let (a, b) = local_aabb(&shape);
            (a + offset, b + offset)
        };
        if let Some(rb) = self.rw.bodies.get_mut(handle) {
            rb.set_body_type(body_type, true);
            rb.set_position(rpose(body_pos, Quat::IDENTITY), true);
            rb.set_linvel(Vector::ZERO, true);
            rb.set_angvel(Vector::ZERO, true);
            match &ctrl {
                Ctrl::Marble(c) => {
                    rb.lock_rotations(false, true);
                    rb.set_angular_damping(c.t.angular_damping);
                    rb.set_linear_damping(0.02);
                    rb.set_gravity_scale(1.0, true);
                    rb.enable_ccd(true);
                }
                Ctrl::Kart(c) => {
                    rb.lock_rotations(true, true);
                    rb.set_gravity_scale(c.t.gravity_scale, true);
                    rb.set_linear_damping(0.0);
                    rb.enable_ccd(true);
                }
                Ctrl::Flyer(_) => {
                    rb.lock_rotations(true, true);
                    rb.set_gravity_scale(0.0, true);
                    rb.set_linear_damping(0.0);
                    rb.enable_ccd(true);
                }
                Ctrl::Mover(_) => {
                    rb.lock_rotations(true, true);
                    rb.set_gravity_scale(1.0, true);
                    rb.set_linear_damping(0.0);
                }
                Ctrl::Platformer(_) => {}
            }
        }
        let co = ColliderBuilder::new(shape)
            .position(Pose::from_translation(rv(offset)))
            .density(density)
            .friction(friction)
            .friction_combine_rule(if friction == 0.0 { CoefficientCombineRule::Min } else { CoefficientCombineRule::Average })
            .restitution(restitution)
            .restitution_combine_rule(if restitution == 0.0 { CoefficientCombineRule::Min } else { CoefficientCombineRule::Average })
            .collision_groups(groups_of(group.bit(), group.filter()))
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .active_collision_types(ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_KINEMATIC)
            .user_data(id.0 as u128)
            .build();
        let ch = self.rw.colliders.insert_with_parent(co, handle, &mut self.rw.bodies);
        self.pending.insert(CK::of(ch));
        if let Some(e) = self.entries.get_mut(&id.0) {
            e.collider = Some(ch);
            e.group = group;
            e.mask = group.filter();
            e.aabb = aabb;
            e.kin_vel = None;
            e.kin_target = None;
            e.kind = if body_type == RigidBodyType::Dynamic { BodyKind::Dynamic } else { BodyKind::Kinematic };
        }
        self.ctrls.insert(id.0, ctrl);
    }

    pub fn add_controller(&mut self, ctrl: ControllerDesc, base: Vec3, yaw: f32) -> BodyId {
        let shape = match ctrl {
            ControllerDesc::Platformer { .. } => Shape::Capsule { half_height: 0.5, radius: 0.35 },
            ControllerDesc::TwinStick { .. } | ControllerDesc::TopDown { .. } => Shape::Capsule { half_height: 0.4, radius: 0.4 },
            ControllerDesc::Marble { .. } | ControllerDesc::Kart { .. } => Shape::Sphere { radius: 0.5 },
            ControllerDesc::Flyer { .. } => Shape::Sphere { radius: 0.6 },
        };
        let mut d = BodyDesc::new(BodyKind::Dynamic, shape, base);
        let (lo, hi) = {
            let s = shared(&d.shape);
            local_aabb(&s)
        };
        d.pos = base + Vec3::Y * (-lo.y);
        d.rot = Quat::from_rotation_y(yaw);
        let _ = hi;
        let id = self.add(&d);
        self.set_controller(id, ctrl);
        id
    }

    pub fn controller(&self, id: BodyId) -> Option<ControllerDesc> {
        self.ctrls.get(&id.0).map(|c| match c.tuning() {
            Tuning::Platformer(t) => ControllerDesc::Platformer { speed: t.speed, jump_height: t.jump_height, air_control: t.air_control },
            Tuning::Kart(t) => ControllerDesc::Kart { top_speed: t.top_speed, accel: t.accel, turn: t.turn, drift: t.drift },
            Tuning::Marble(t) => ControllerDesc::Marble { torque: t.roll_accel, max_speed: t.max_speed, jump_height: t.jump_height },
            Tuning::Mover(t) => {
                if t.aim {
                    ControllerDesc::TwinStick { speed: t.speed, dash: t.dash_distance }
                } else {
                    ControllerDesc::TopDown { speed: t.speed }
                }
            }
            Tuning::Flyer(t) => ControllerDesc::Flyer { speed: t.speed, turn: t.turn },
        })
    }

    pub fn clear_controller(&mut self, id: BodyId) {
        if self.ctrls.remove(&id.0).is_some() {
            if let Some(e) = self.entries.get(&id.0) {
                if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                    if rb.is_kinematic() {
                        rb.set_body_type(RigidBodyType::Dynamic, true);
                        rb.lock_rotations(true, true);
                    }
                }
            }
            if let Some(e) = self.entries.get_mut(&id.0) {
                e.kind = BodyKind::Dynamic;
            }
            let gone: Vec<(u32, u32)> = self.touching.iter().copied().filter(|(a, _)| *a == id.0).collect();
            for (a, b) in gone {
                self.touching.remove(&(a, b));
                self.queued.push(ContactEvent::Stopped { a: BodyId(a), b: BodyId(b) });
            }
        }
    }

    pub fn tuning(&self, id: BodyId) -> Option<Tuning> {
        self.ctrls.get(&id.0).map(|c| c.tuning())
    }

    pub fn tune(&mut self, id: BodyId, name: &str, value: f32) -> bool {
        let Some(c) = self.ctrls.get_mut(&id.0) else { return false };
        let mut t = c.tuning();
        if !t.set(name, value) {
            return false;
        }
        match (c, t) {
            (Ctrl::Platformer(c), Tuning::Platformer(t)) => c.t = t,
            (Ctrl::Kart(c), Tuning::Kart(t)) => c.t = t,
            (Ctrl::Marble(c), Tuning::Marble(t)) => c.t = t,
            (Ctrl::Mover(c), Tuning::Mover(t)) => c.t = t,
            (Ctrl::Flyer(c), Tuning::Flyer(t)) => c.t = t,
            _ => return false,
        }
        true
    }

    pub fn reach(&self, id: BodyId) -> Option<Reach> {
        self.tuning(id).map(|t| capabilities_with(&t, self.gravity.length()))
    }

    pub fn drive(&mut self, id: BodyId, input: &ControlInput) {
        if let Some(c) = self.ctrls.get_mut(&id.0) {
            c.input(input);
        }
    }

    pub fn controller_state(&self, id: BodyId) -> Option<ControllerState> {
        self.ctrls.get(&id.0).map(|c| c.state())
    }

    pub fn pose(&self, id: BodyId) -> Option<(Vec3, Quat)> {
        if let Some(p) = self.projectiles.get(&id.0) {
            return Some(p.pose());
        }
        if let Some(c) = self.ctrls.get(&id.0) {
            let e = self.entries.get(&id.0)?;
            let rb = self.rw.bodies.get(e.handle)?;
            return Some(match c {
                Ctrl::Platformer(c) => (c.pos, Quat::from_rotation_y(c.yaw)),
                Ctrl::Kart(c) => (gv(rb.translation()), c.visual_rot()),
                Ctrl::Mover(c) => (gv(rb.translation()), Quat::from_rotation_y(c.yaw)),
                Ctrl::Flyer(c) => (gv(rb.translation()), c.visual_rot()),
                Ctrl::Marble(_) => (gv(rb.translation()), gq(rb.rotation().normalize())),
            });
        }
        let e = self.entries.get(&id.0)?;
        if let Some(t) = e.kin_target {
            return Some(t);
        }
        let rb = self.rw.bodies.get(e.handle)?;
        Some((gv(rb.translation()), gq(*rb.rotation())))
    }

    pub fn set_pose(&mut self, id: BodyId, pos: Vec3, rot: Quat) {
        let rot = rot.normalize();
        if let Some(p) = self.projectiles.get_mut(&id.0) {
            p.pos = pos;
            return;
        }
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        if let Some(c) = self.ctrls.get_mut(&id.0) {
            let f = rot * Vec3::Z;
            let yaw = if horizontal(f).length() > 1e-3 { yaw_of(f) } else { 0.0 };
            match c {
                Ctrl::Platformer(c) => c.teleport(pos, yaw),
                Ctrl::Kart(c) => c.teleport(yaw),
                Ctrl::Mover(c) => c.yaw = yaw,
                Ctrl::Flyer(c) => c.teleport(yaw),
                Ctrl::Marble(_) => {}
            }
            if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                let r = if matches!(c, Ctrl::Marble(_)) { rot } else { Quat::IDENTITY };
                rb.set_position(rpose(pos, r), true);
                if !matches!(c, Ctrl::Platformer(_)) {
                    rb.set_linvel(Vector::ZERO, true);
                    rb.set_angvel(Vector::ZERO, true);
                }
            }
            if let Some(ch) = e.collider {
                self.pending.insert(CK::of(ch));
            }
            return;
        }
        let Some(rb) = self.rw.bodies.get_mut(e.handle) else { return };
        let cur = gv(rb.translation());
        if rb.is_kinematic() && (pos - cur).length() < 3.0 && self.steps > 0 {
            rb.set_next_kinematic_position(rpose(pos, rot));
            e.kin_target = Some((pos, rot));
        } else {
            rb.set_position(rpose(pos, rot), true);
            e.kin_target = None;
            if let Some(ch) = e.collider {
                self.pending.insert(CK::of(ch));
            }
        }
    }

    pub fn teleport(&mut self, id: BodyId, pos: Vec3, rot: Quat) {
        if let Some(e) = self.entries.get_mut(&id.0) {
            if !self.ctrls.contains_key(&id.0) {
                if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                    rb.set_position(rpose(pos, rot.normalize()), true);
                    e.kin_target = None;
                    if let Some(ch) = e.collider {
                        self.pending.insert(CK::of(ch));
                    }
                    return;
                }
            }
        }
        self.set_pose(id, pos, rot);
    }

    pub fn move_kinematic(&mut self, id: BodyId, pos: Vec3, rot: Quat) {
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        let Some(rb) = self.rw.bodies.get_mut(e.handle) else { return };
        if rb.is_kinematic() && !self.ctrls.contains_key(&id.0) {
            rb.set_next_kinematic_position(rpose(pos, rot.normalize()));
            e.kin_target = Some((pos, rot.normalize()));
        } else {
            self.set_pose(id, pos, rot);
        }
    }

    pub fn velocity(&self, id: BodyId) -> Option<Vec3> {
        if let Some(p) = self.projectiles.get(&id.0) {
            return Some(p.vel);
        }
        if let Some(Ctrl::Platformer(c)) = self.ctrls.get(&id.0) {
            return Some(c.velocity());
        }
        let e = self.entries.get(&id.0)?;
        if let Some((lv, _)) = e.kin_vel {
            return Some(lv);
        }
        self.rw.bodies.get(e.handle).map(|rb| gv(rb.linvel()))
    }

    pub fn angular_velocity(&self, id: BodyId) -> Option<Vec3> {
        let e = self.entries.get(&id.0)?;
        if let Some((_, av)) = e.kin_vel {
            return Some(av);
        }
        self.rw.bodies.get(e.handle).map(|rb| gv(rb.angvel()))
    }

    pub fn set_velocity(&mut self, id: BodyId, vel: Vec3) {
        if let Some(p) = self.projectiles.get_mut(&id.0) {
            p.vel = vel;
            return;
        }
        if let Some(Ctrl::Platformer(c)) = self.ctrls.get_mut(&id.0) {
            c.set_velocity(vel);
            return;
        }
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        let Some(rb) = self.rw.bodies.get_mut(e.handle) else { return };
        if rb.is_kinematic() {
            let av = e.kin_vel.map(|k| k.1).unwrap_or(Vec3::ZERO);
            e.kin_vel = if vel == Vec3::ZERO && av == Vec3::ZERO { None } else { Some((vel, av)) };
        } else if rb.is_dynamic() {
            rb.set_linvel(rv(vel), true);
        }
    }

    pub fn set_angular_velocity(&mut self, id: BodyId, av: Vec3) {
        let Some(e) = self.entries.get_mut(&id.0) else { return };
        let Some(rb) = self.rw.bodies.get_mut(e.handle) else { return };
        if rb.is_kinematic() {
            let lv = e.kin_vel.map(|k| k.0).unwrap_or(Vec3::ZERO);
            e.kin_vel = if lv == Vec3::ZERO && av == Vec3::ZERO { None } else { Some((lv, av)) };
        } else if rb.is_dynamic() {
            rb.set_angvel(rv(av), true);
        }
    }

    pub fn apply_impulse(&mut self, id: BodyId, impulse: Vec3) {
        if let Some(c) = self.ctrls.get_mut(&id.0) {
            match c {
                Ctrl::Platformer(c) => {
                    c.knock(impulse / 70.0);
                    return;
                }
                Ctrl::Mover(c) => c.knock(),
                Ctrl::Kart(c) => c.knock(),
                _ => {}
            }
        }
        let Some(e) = self.entries.get(&id.0) else { return };
        if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
            if rb.is_dynamic() {
                rb.apply_impulse(rv(impulse), true);
            }
        }
    }

    pub fn apply_impulse_at(&mut self, id: BodyId, impulse: Vec3, point: Vec3) {
        let Some(e) = self.entries.get(&id.0) else { return };
        if self.ctrls.contains_key(&id.0) {
            self.apply_impulse(id, impulse);
            return;
        }
        if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
            if rb.is_dynamic() {
                rb.apply_impulse_at_point(rv(impulse), rv(point), true);
            }
        }
    }

    pub fn apply_force(&mut self, id: BodyId, force: Vec3) {
        let Some(e) = self.entries.get(&id.0) else { return };
        if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
            if rb.is_dynamic() {
                rb.add_force(rv(force), true);
            }
        }
    }

    pub fn apply_torque_impulse(&mut self, id: BodyId, torque: Vec3) {
        let Some(e) = self.entries.get(&id.0) else { return };
        if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
            if rb.is_dynamic() {
                rb.apply_torque_impulse(rv(torque), true);
            }
        }
    }

    pub fn explode(&mut self, center: Vec3, radius: f32, impulse: f32) -> Vec<BodyId> {
        let hit = self.overlap_sphere(center, radius);
        for id in &hit {
            if let Some((p, _)) = self.pose(*id) {
                let d = p - center;
                let l = d.length().max(0.2);
                let k = impulse * (1.0 - (l / radius).min(1.0)).max(0.15);
                let dir = (d / l + Vec3::Y * 0.5).normalize();
                let m = self.mass(*id).max(1.0);
                if self.ctrls.contains_key(&id.0) {
                    self.knockback(*id, dir * k);
                } else {
                    self.apply_impulse(*id, dir * k * m.min(50.0));
                }
            }
        }
        hit
    }

    pub fn knockback(&mut self, id: BodyId, vel: Vec3) {
        match self.ctrls.get_mut(&id.0) {
            Some(Ctrl::Platformer(c)) => c.knock(vel),
            Some(_) => {
                if let Some(e) = self.entries.get(&id.0) {
                    if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                        rb.set_linvel(rb.linvel() + rv(vel), true);
                    }
                }
                if let Some(Ctrl::Mover(c)) = self.ctrls.get_mut(&id.0) {
                    c.knock();
                }
            }
            None => {
                let m = self.mass(id);
                self.apply_impulse(id, vel * m);
            }
        }
    }

    pub fn add_projectile(&mut self, desc: ProjectileDesc) -> BodyId {
        let id = self.alloc_id();
        self.projectiles.insert(id, Projectile::new(desc));
        BodyId(id)
    }

    pub fn projectile_alive(&self, id: BodyId) -> bool {
        self.projectiles.get(&id.0).is_some_and(|p| p.alive)
    }

    pub fn expired(&self) -> &[BodyId] {
        &self.expired
    }

    pub fn add_joint(&mut self, desc: &JointDesc) -> Option<JointId> {
        let (a, b) = match desc {
            JointDesc::Hinge { a, b, .. } | JointDesc::Fixed { a, b, .. } | JointDesc::Rope { a, b, .. } | JointDesc::Spring { a, b, .. } => (*a, *b),
        };
        let ha = self.entries.get(&a.0)?.handle;
        let hb = match b {
            Some(b) => self.entries.get(&b.0)?.handle,
            None => match self.anchor {
                Some(h) => h,
                None => {
                    let h = self.rw.bodies.insert(RigidBodyBuilder::fixed().user_data(0));
                    self.anchor = Some(h);
                    h
                }
            },
        };
        let pa = *self.rw.bodies.get(ha)?.position();
        let pb = *self.rw.bodies.get(hb)?.position();
        let la = |w: Vec3| pa.inverse_transform_point(rv(w));
        let lb = |w: Vec3| pb.inverse_transform_point(rv(w));
        let handle = match desc {
            JointDesc::Hinge { anchor, axis, limits, motor_speed, .. } => {
                let ax = axis.try_normalize().unwrap_or(Vec3::Y);
                let mut j = RevoluteJointBuilder::new(pa.rotation.inverse() * rv(ax)).local_anchor1(la(*anchor)).local_anchor2(lb(*anchor));
                if let Some(l) = limits {
                    j = j.limits(*l);
                }
                if let Some(s) = motor_speed {
                    j = j.motor_velocity(*s, 2.0);
                }
                let mut j = j.build();
                j.data.set_local_axis2(pb.rotation.inverse() * rv(ax));
                self.rw.impulse_joints.insert(ha, hb, j, true)
            }
            JointDesc::Fixed { anchor, .. } => {
                let rel = pb.rotation.inverse() * pa.rotation;
                let j = FixedJointBuilder::new()
                    .local_frame1(Pose::from_parts(la(*anchor), rapier3d::math::Rotation::IDENTITY))
                    .local_frame2(Pose::from_parts(lb(*anchor), rel))
                    .build();
                self.rw.impulse_joints.insert(ha, hb, j, true)
            }
            JointDesc::Rope { anchor_a, anchor_b, length, .. } => {
                let j = RopeJointBuilder::new(length.max(0.01)).local_anchor1(la(*anchor_a)).local_anchor2(lb(*anchor_b)).build();
                self.rw.impulse_joints.insert(ha, hb, j, true)
            }
            JointDesc::Spring { anchor_a, anchor_b, rest, stiffness, damping, .. } => {
                let j = SpringJointBuilder::new(rest.max(0.0), *stiffness, *damping).local_anchor1(la(*anchor_a)).local_anchor2(lb(*anchor_b)).build();
                self.rw.impulse_joints.insert(ha, hb, j, true)
            }
        };
        let id = self.next_joint;
        self.next_joint += 1;
        self.joints.insert(id, handle);
        Some(JointId(id))
    }

    pub fn remove_joint(&mut self, id: JointId) {
        if let Some(h) = self.joints.remove(&id.0) {
            self.rw.remove_impulse_joint(h);
        }
    }

    pub fn set_hinge_motor(&mut self, id: JointId, speed: f32, factor: f32) {
        if let Some(h) = self.joints.get(&id.0) {
            if let Some(j) = self.rw.impulse_joints.get_mut(*h, true) {
                j.data.set_motor_velocity(rapier3d::dynamics::JointAxis::AngX, speed, factor);
            }
        }
    }

    pub(crate) fn body_id_of(&self, ch: ColliderHandle) -> Option<u32> {
        if let Some(co) = self.rw.colliders.get(ch) {
            let id = co.user_data as u32;
            if id == 0 {
                None
            } else {
                Some(id)
            }
        } else {
            self.removed.get(&CK::of(ch)).copied()
        }
    }

    pub(crate) fn body_handle(&self, id: u32) -> Option<RigidBodyHandle> {
        self.entries.get(&id).map(|e| e.handle)
    }

    pub(crate) fn pass(co: &Collider, exclude: Option<RigidBodyHandle>, mask: u32, sensors: bool) -> bool {
        if !sensors && co.is_sensor() {
            return false;
        }
        if !co.is_enabled() {
            return false;
        }
        if exclude.is_some() && co.parent() == exclude {
            return false;
        }
        (u32::from(co.collision_groups().memberships) & mask) != 0
    }

    fn pending_pose(&self, ch: ColliderHandle) -> Option<Pose> {
        let co = self.rw.colliders.get(ch)?;
        let parent = co.parent()?;
        let rb = self.rw.bodies.get(parent)?;
        Some(match co.position_wrt_parent() {
            Some(p) => *rb.position() * *p,
            None => *rb.position(),
        })
    }

    pub(crate) fn ray_internal(&self, origin: Vec3, dir: Vec3, max: f32, exclude: Option<RigidBodyHandle>, mask: u32, sensors: bool, pending: bool) -> Option<(u32, Vec3, Vec3, f32)> {
        let d = dir.try_normalize()?;
        let ray = Ray::new(rv(origin), rv(d));
        let pend = &self.pending;
        let use_pending = pending && !pend.is_empty();
        let pred = |h: ColliderHandle, co: &Collider| (!use_pending || !pend.contains(&CK::of(h))) && Self::pass(co, exclude, mask, sensors);
        let filter = QueryFilter::default().predicate(&pred);
        let mut best: Option<(ColliderHandle, f32, Vec3)> = self
            .rw
            .cast_ray_and_get_normal(&ray, max, true, filter)
            .map(|(h, i)| (h, i.time_of_impact, gv(i.normal)));
        if use_pending {
            for &k in pend.iter() {
                let h = k.handle();
                let Some(co) = self.rw.colliders.get(h) else { continue };
                if !Self::pass(co, exclude, mask, sensors) {
                    continue;
                }
                let Some(pose) = self.pending_pose(h) else { continue };
                let lim = best.map(|b| b.1).unwrap_or(max);
                if let Some(i) = co.shape().cast_ray_and_get_normal(&pose, &ray, lim, true) {
                    if best.is_none_or(|b| i.time_of_impact < b.1) {
                        best = Some((h, i.time_of_impact, gv(i.normal)));
                    }
                }
            }
        }
        let (h, toi, n) = best?;
        let id = self.body_id_of(h)?;
        Some((id, origin + d * toi, n, toi))
    }

    pub(crate) fn cast_internal(
        &self,
        shape: &dyn rapier3d::parry::shape::Shape,
        pos: Vec3,
        rot: Quat,
        dir: Vec3,
        max: f32,
        skin: f32,
        exclude: Option<RigidBodyHandle>,
        mask: u32,
        sensors: bool,
    ) -> Option<(u32, Vec3, Vec3, f32, bool)> {
        let d = dir.try_normalize()?;
        let pend = &self.pending;
        let use_pending = !pend.is_empty();
        let pred = |h: ColliderHandle, co: &Collider| (!use_pending || !pend.contains(&CK::of(h))) && Self::pass(co, exclude, mask, sensors);
        let filter = QueryFilter::default().predicate(&pred);
        let opts = ShapeCastOptions { max_time_of_impact: max, target_distance: skin, stop_at_penetration: false, compute_impact_geometry_on_penetration: true };
        let pose = rpose(pos, rot);
        let mut best = self
            .rw
            .cast_shape(&pose, rv(d), shape, opts, filter)
            .map(|(h, hit)| (h, hit.time_of_impact, gv(hit.witness1), gv(hit.normal1)));
        if use_pending {
            for &k in pend.iter() {
                let h = k.handle();
                let Some(co) = self.rw.colliders.get(h) else { continue };
                if !Self::pass(co, exclude, mask, sensors) {
                    continue;
                }
                let Some(cp) = self.pending_pose(h) else { continue };
                let lim = best.map(|b| b.1).unwrap_or(max);
                let o = ShapeCastOptions { max_time_of_impact: lim, ..opts };
                if let Ok(Some(hit)) = rapier3d::parry::query::cast_shapes(&cp, Vector::ZERO, co.shape(), &pose, rv(d), shape, o) {
                    if best.is_none_or(|b| hit.time_of_impact < b.1) {
                        best = Some((h, hit.time_of_impact, gv(cp * hit.witness1), gv(cp.rotation * hit.normal1)));
                    }
                }
            }
        }
        let (h, toi, p, n) = best?;
        let id = self.body_id_of(h)?;
        let dynamic = self.rw.colliders.get(h).and_then(|c| c.parent()).and_then(|p| self.rw.bodies.get(p)).is_some_and(|rb| rb.is_dynamic());
        Some((id, p, n, toi, dynamic))
    }

    pub(crate) fn overlap_internal(&self, shape: &dyn rapier3d::parry::shape::Shape, pos: Vec3, rot: Quat, exclude: Option<RigidBodyHandle>, mask: u32, sensors: bool) -> Vec<(u32, ColliderHandle)> {
        let pend = &self.pending;
        let use_pending = !pend.is_empty();
        let pred = |h: ColliderHandle, co: &Collider| (!use_pending || !pend.contains(&CK::of(h))) && Self::pass(co, exclude, mask, sensors);
        let filter = QueryFilter::default().predicate(&pred);
        let pose = rpose(pos, rot);
        let mut out: Vec<(u32, ColliderHandle)> = self.rw.intersect_shape(pose, shape, filter).filter_map(|(h, _)| self.body_id_of(h).map(|id| (id, h))).collect();
        if use_pending {
            for &k in pend.iter() {
                let h = k.handle();
                let Some(co) = self.rw.colliders.get(h) else { continue };
                if !Self::pass(co, exclude, mask, sensors) {
                    continue;
                }
                let Some(cp) = self.pending_pose(h) else { continue };
                if rapier3d::parry::query::intersection_test(&cp, co.shape(), &pose, shape).is_ok_and(|i| i.intersecting) {
                    if let Some(id) = self.body_id_of(h) {
                        out.push((id, h));
                    }
                }
            }
        }
        out.sort_unstable_by_key(|x| x.0);
        out.dedup_by_key(|x| x.0);
        out
    }

    pub fn raycast(&self, origin: Vec3, dir: Vec3, max: f32, exclude: Option<BodyId>) -> Option<RayHit> {
        let ex = exclude.and_then(|e| self.body_handle(e.0));
        self.ray_internal(origin, dir, max, ex, u32::MAX, false, true).map(|(id, point, normal, distance)| RayHit { body: BodyId(id), point, normal, distance })
    }

    pub fn raycast_filtered(&self, origin: Vec3, dir: Vec3, max: f32, exclude: Option<BodyId>, mask: u32, sensors: bool) -> Option<RayHit> {
        let ex = exclude.and_then(|e| self.body_handle(e.0));
        self.ray_internal(origin, dir, max, ex, mask, sensors, true).map(|(id, point, normal, distance)| RayHit { body: BodyId(id), point, normal, distance })
    }

    pub fn raycast_all(&self, origin: Vec3, dir: Vec3, max: f32, sensors: bool) -> Vec<RayHit> {
        let Some(d) = dir.try_normalize() else { return Vec::new() };
        let ray = Ray::new(rv(origin), rv(d));
        let pred = |_h: ColliderHandle, co: &Collider| Self::pass(co, None, u32::MAX, sensors);
        let filter = QueryFilter::default().predicate(&pred);
        let mut out: Vec<RayHit> = self
            .rw
            .intersect_ray(ray, max, true, filter)
            .filter_map(|(h, _, i)| self.body_id_of(h).map(|id| RayHit { body: BodyId(id), point: origin + d * i.time_of_impact, normal: gv(i.normal), distance: i.time_of_impact }))
            .collect();
        out.sort_by(|a, b| a.distance.total_cmp(&b.distance).then(a.body.cmp(&b.body)));
        out
    }

    pub fn shape_cast(&self, shape: &Shape, pos: Vec3, rot: Quat, dir: Vec3, max: f32, exclude: Option<BodyId>) -> Option<ShapeHit> {
        let s = shared(shape);
        let ex = exclude.and_then(|e| self.body_handle(e.0));
        self.cast_internal(s.as_ref(), pos, rot, dir, max, 0.0, ex, u32::MAX, false)
            .map(|(id, point, normal, distance, _)| ShapeHit { body: BodyId(id), point, normal, distance })
    }

    pub fn sphere_cast(&self, origin: Vec3, radius: f32, dir: Vec3, max: f32, exclude: Option<BodyId>) -> Option<ShapeHit> {
        self.shape_cast(&Shape::Sphere { radius }, origin, Quat::IDENTITY, dir, max, exclude)
    }

    pub fn overlap_sphere(&self, center: Vec3, radius: f32) -> Vec<BodyId> {
        let s = SharedShape::ball(radius.max(1e-3));
        let mut out: Vec<BodyId> = self.overlap_internal(s.as_ref(), center, Quat::IDENTITY, None, u32::MAX, true).into_iter().map(|(id, _)| BodyId(id)).collect();
        for (id, p) in &self.projectiles {
            if p.alive && (p.pos - center).length() <= radius + p.desc.radius {
                out.push(BodyId(*id));
            }
        }
        out.sort_unstable();
        out
    }

    pub fn overlap_shape(&self, shape: &Shape, pos: Vec3, rot: Quat, mask: u32, sensors: bool) -> Vec<BodyId> {
        let s = shared(shape);
        self.overlap_internal(s.as_ref(), pos, rot, None, mask, sensors).into_iter().map(|(id, _)| BodyId(id)).collect()
    }

    pub fn ground_height(&self, x: f32, z: f32, from: f32) -> Option<f32> {
        self.ray_internal(Vec3::new(x, from, z), -Vec3::Y, from + 1000.0, None, Group::World.bit(), false, true).map(|h| h.1.y)
    }

    pub fn step(&mut self, dt: f32) -> Vec<ContactEvent> {
        let dt = if dt.is_finite() { dt.clamp(1.0 / 480.0, 1.0 / 15.0) } else { STEP };
        self.rw.gravity = rv(self.gravity);
        self.rw.integration_parameters.dt = dt;
        let mut events = std::mem::take(&mut self.queued);
        self.expired.clear();

        for e in self.entries.values_mut() {
            if e.kin_target.is_some() {
                continue;
            }
            if let Some((lv, av)) = e.kin_vel {
                if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                    let p = gv(rb.translation()) + lv * dt;
                    let q = if av.length_squared() > 0.0 { Quat::from_scaled_axis(av * dt) * gq(*rb.rotation()) } else { gq(*rb.rotation()) };
                    rb.set_next_kinematic_position(rpose(p, q.normalize()));
                }
            }
        }

        let mut ctrls = std::mem::take(&mut self.ctrls);
        for (id, c) in ctrls.iter_mut() {
            match c {
                Ctrl::Kart(k) => k.pre_step(self, *id, dt),
                Ctrl::Marble(m) => m.pre_step(self, *id, dt),
                Ctrl::Mover(m) => m.pre_step(self, *id, dt),
                Ctrl::Flyer(f) => f.pre_step(self, *id, dt),
                Ctrl::Platformer(p) => p.pre_step(self, *id),
            }
        }
        self.ctrls = ctrls;

        self.step_projectiles(dt, &mut events);

        self.rw.step_with_events(&(), &self.collector);
        self.pending.clear();
        for e in self.entries.values_mut() {
            e.kin_target = None;
        }

        let mut ctrls = std::mem::take(&mut self.ctrls);
        for (id, c) in ctrls.iter_mut() {
            match c {
                Ctrl::Platformer(p) => p.post_step(self, *id, dt),
                Ctrl::Kart(k) => k.post_step(self, *id, dt),
                Ctrl::Flyer(f) => f.post_step(self, *id, dt),
                Ctrl::Mover(m) => m.post_step(self, *id, dt),
                Ctrl::Marble(m) => m.post_step(self, *id, dt),
            }
        }
        self.ctrls = ctrls;

        self.character_touches(&mut events);
        self.rapier_events(&mut events);
        self.removed.clear();
        self.time += dt as f64;
        self.steps += 1;
        events
    }

    fn character_touches(&mut self, events: &mut Vec<ContactEvent>) {
        let chars: Vec<(u32, Vec3, f32, f32, Vec3)> = self
            .ctrls
            .iter()
            .filter_map(|(id, c)| match c {
                Ctrl::Platformer(p) => Some((*id, p.pos, p.t.radius, p.t.height, p.velocity())),
                _ => None,
            })
            .collect();
        if chars.is_empty() && self.touching.is_empty() {
            return;
        }
        let mut now: BTreeSet<(u32, u32)> = BTreeSet::new();
        let mut info: BTreeMap<(u32, u32), (f32, Vec3)> = BTreeMap::new();
        for (id, pos, r, h, vel) in chars {
            let Some(e) = self.entries.get(&id) else { continue };
            let pad = SKIN * 2.0 + 0.02;
            let shape = SharedShape::capsule_y((h * 0.5 - r).max(0.0), r + pad);
            let center = pos + Vec3::Y * (h * 0.5);
            let hits = self.overlap_internal(shape.as_ref(), center, Quat::IDENTITY, Some(e.handle), e.mask, true);
            for (other, ch) in hits {
                if other == id {
                    continue;
                }
                now.insert((id, other));
                if !self.touching.contains(&(id, other)) {
                    let (point, ovel) = match self.rw.colliders.get(ch) {
                        Some(co) => {
                            let pp = co.shape().project_point(co.position(), rv(center), true);
                            let ov = co.parent().and_then(|p| self.rw.bodies.get(p)).map(|rb| gv(rb.linvel())).unwrap_or(Vec3::ZERO);
                            (gv(pp.point), ov)
                        }
                        None => (center, Vec3::ZERO),
                    };
                    let n = (point - center).try_normalize().unwrap_or(-Vec3::Y);
                    let closing = (vel - ovel).dot(n).max(0.0);
                    info.insert((id, other), (closing, point));
                }
            }
        }
        for pair in self.touching.difference(&now) {
            events.push(ContactEvent::Stopped { a: BodyId(pair.0), b: BodyId(pair.1) });
        }
        for pair in now.difference(&self.touching) {
            let (impulse, point) = info.get(pair).copied().unwrap_or((0.0, Vec3::ZERO));
            events.push(ContactEvent::Started { a: BodyId(pair.0), b: BodyId(pair.1), impulse, point });
        }
        self.touching = now;
    }

    fn rapier_events(&mut self, events: &mut Vec<ContactEvent>) {
        let raw = match self.collector.events.lock() {
            Ok(mut v) => std::mem::take(&mut *v),
            Err(_) => return,
        };
        for (c1, c2, started, sensor) in raw {
            let (Some(a), Some(b)) = (self.body_id_of(c1), self.body_id_of(c2)) else { continue };
            if a == b {
                continue;
            }
            let pa = matches!(self.ctrls.get(&a), Some(Ctrl::Platformer(_)));
            let pb = matches!(self.ctrls.get(&b), Some(Ctrl::Platformer(_)));
            if pa || pb {
                continue;
            }
            if started {
                let (impulse, point) = if sensor {
                    let sp = |c: ColliderHandle| self.rw.colliders.get(c).map(|co| (co.is_sensor(), gv(co.position().translation)));
                    let p = match (sp(c1), sp(c2)) {
                        (Some((true, p)), _) => p,
                        (_, Some((true, p))) => p,
                        (Some((_, p1)), Some((_, p2))) => (p1 + p2) * 0.5,
                        _ => Vec3::ZERO,
                    };
                    (0.0, p)
                } else {
                    match self.rw.narrow_phase.contact_pair(c1, c2) {
                        Some(pair) => {
                            let imp = pair.total_impulse_magnitude();
                            let pt = self.contact_point(pair).unwrap_or(Vec3::ZERO);
                            (imp, pt)
                        }
                        None => (0.0, Vec3::ZERO),
                    }
                };
                events.push(ContactEvent::Started { a: BodyId(a), b: BodyId(b), impulse, point });
            } else {
                events.push(ContactEvent::Stopped { a: BodyId(a), b: BodyId(b) });
            }
        }
    }

    fn contact_point(&self, pair: &ContactPair) -> Option<Vec3> {
        let co1 = self.rw.colliders.get(pair.collider1)?;
        let mut best: Option<(f32, Vec3)> = None;
        for m in pair.manifolds() {
            for pt in m.points.iter() {
                let local = match m.subshape_poses.as_ref().and_then(|s| s.pos1) {
                    Some(sp) => sp * pt.local_p1,
                    None => pt.local_p1,
                };
                let w = gv(co1.position() * local);
                if best.is_none_or(|b| pt.dist < b.0) {
                    best = Some((pt.dist, w));
                }
            }
        }
        best.map(|b| b.1)
    }

    pub(crate) fn wall_contacts(&self, id: u32) -> Vec<(Vec3, u32)> {
        let Some(e) = self.entries.get(&id) else { return Vec::new() };
        let Some(ch) = e.collider else { return Vec::new() };
        let Some(me) = self.rw.colliders.get(ch) else { return Vec::new() };
        let mut out = Vec::new();
        for pair in self.rw.narrow_phase.contact_pairs_with(ch) {
            if !pair.has_any_active_contact() {
                continue;
            }
            let mine_first = pair.collider1 == ch;
            let other = if mine_first { pair.collider2 } else { pair.collider1 };
            let Some(oid) = self.body_id_of(other) else { continue };
            for m in pair.manifolds() {
                for pt in m.points.iter() {
                    if pt.dist > 0.03 {
                        continue;
                    }
                    let local = if mine_first {
                        match m.subshape_poses.as_ref().and_then(|s| s.pos1) {
                            Some(sp) => sp * pt.local_p1,
                            None => pt.local_p1,
                        }
                    } else {
                        match m.subshape_poses.as_ref().and_then(|s| s.pos2) {
                            Some(sp) => sp * pt.local_p2,
                            None => pt.local_p2,
                        }
                    };
                    out.push((gv(me.position() * local), oid));
                }
            }
        }
        out
    }

    pub(crate) fn collider_center(&self, id: u32) -> Option<Vec3> {
        let e = self.entries.get(&id)?;
        let co = self.rw.colliders.get(e.collider?)?;
        Some(gv(co.position().translation))
    }

    fn step_projectiles(&mut self, dt: f32, events: &mut Vec<ContactEvent>) {
        if self.projectiles.is_empty() {
            return;
        }
        let mut projs = std::mem::take(&mut self.projectiles);
        let g = self.gravity;
        let mut impulses: Vec<(u32, Vec3, Vec3)> = Vec::new();
        for (id, p) in projs.iter_mut() {
            if !p.alive {
                continue;
            }
            p.age += dt;
            if p.age > p.desc.lifetime {
                p.alive = false;
                self.expired.push(BodyId(*id));
                continue;
            }
            p.vel += g * p.desc.gravity_scale * dt;
            let mut remaining = p.vel * dt;
            let owner = p.desc.owner.and_then(|o| self.body_handle(o.0));
            let mask = p.desc.group.filter();
            let ball = SharedShape::ball(p.desc.radius.max(0.005));
            for _ in 0..4 {
                let len = remaining.length();
                if len < 1e-6 {
                    break;
                }
                let dir = remaining / len;
                let hit = if p.desc.radius < 0.01 {
                    self.ray_internal(p.pos, dir, len, owner, mask, false, true).map(|(id, pt, n, toi)| (id, pt, n, toi, false))
                } else {
                    self.cast_internal(ball.as_ref(), p.pos, Quat::IDENTITY, dir, len, 0.0, owner, mask, false)
                };
                match hit {
                    None => {
                        p.pos += remaining;
                        break;
                    }
                    Some((other, point, normal, toi, _)) => {
                        p.pos += dir * toi;
                        let speed = p.vel.length();
                        events.push(ContactEvent::Started { a: BodyId(*id), b: BodyId(other), impulse: p.desc.mass * speed, point });
                        impulses.push((other, p.vel * p.desc.mass, point));
                        p.hits += 1;
                        if p.bounces_left > 0 {
                            p.bounces_left -= 1;
                            let vn = p.vel.dot(normal);
                            if vn < 0.0 {
                                p.vel -= normal * vn * (1.0 + p.desc.restitution);
                            }
                            let rest = len - toi;
                            remaining = p.vel.try_normalize().unwrap_or(Vec3::ZERO) * rest * p.desc.restitution.max(0.3);
                            p.pos += normal * 1e-3;
                        } else {
                            p.alive = false;
                            p.vel = Vec3::ZERO;
                            self.expired.push(BodyId(*id));
                            break;
                        }
                    }
                }
            }
        }
        self.projectiles = projs;
        for (other, imp, point) in impulses {
            if let Some(e) = self.entries.get(&other) {
                if self.ctrls.contains_key(&other) {
                    continue;
                }
                if let Some(rb) = self.rw.bodies.get_mut(e.handle) {
                    if rb.is_dynamic() {
                        rb.apply_impulse_at_point(rv(imp), rv(point), true);
                    }
                }
            }
        }
    }
}

fn sensor_types() -> ActiveCollisionTypes {
    ActiveCollisionTypes::DYNAMIC_DYNAMIC | ActiveCollisionTypes::DYNAMIC_KINEMATIC | ActiveCollisionTypes::DYNAMIC_FIXED | ActiveCollisionTypes::KINEMATIC_KINEMATIC
}
