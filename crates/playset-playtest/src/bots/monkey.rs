use super::{Bot, Ctx};
use crate::sim::Obs;
use crate::world::World;
use glam::Vec3;
use playset_scene::Input;
use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};

const BACK_P: f32 = 0.25;
const CIRCLE_P: f32 = 0.3;
const CIRCLE_REACH: f32 = 20.0;
const CIRCLE_MAX_S: f32 = 14.0;
const HUG_GAP: f32 = 0.25;
const STALL_S: f32 = 2.5;

#[derive(Default, Clone, Copy, PartialEq)]
enum Mode {
    #[default]
    Roam,
    Back { turn_at: f32, side: f32 },
    Circle { id: u32, sign: f32 },
}

#[derive(Default)]
pub struct Monkey {
    dir: Vec3,
    hold: f32,
    visits: HashMap<(i32, i32), u32>,
    buttons: (bool, bool, bool, bool),
    pointer: Option<[f32; 2]>,
    mode: Mode,
    lap: f32,
    last_ang: Option<f32>,
    circled: HashSet<u32>,
    moved: (Vec3, f32),
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn obstacle(world: &World, at: Vec3, done: &HashSet<u32>) -> Option<u32> {
    world
        .statics
        .iter()
        .filter(|(lo, hi, id)| {
            let size = (*hi - *lo).max_element().max(0.0);
            let flat = Vec3::new(hi.x - lo.x, 0.0, hi.z - lo.z).max_element();
            !done.contains(id) && hi.y - lo.y > 0.5 && hi.y > world.floor_y + 0.5 && flat >= 0.6 && size <= 30.0 && !(at.x > lo.x && at.x < hi.x && at.z > lo.z && at.z < hi.z)
        })
        .map(|(lo, hi, id)| {
            let q = at.clamp(*lo, *hi);
            (Vec3::new(at.x - q.x, 0.0, at.z - q.z).length(), *id)
        })
        .filter(|(d, _)| *d < CIRCLE_REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

impl Monkey {
    fn circle(&mut self, id: u32, sign: f32, p: Vec3, r: f32, world: &World) -> Option<Vec3> {
        let (lo, hi, _) = world.statics.iter().find(|s| s.2 == id)?;
        let c = (*lo + *hi) * 0.5;
        let q = p.clamp(*lo, *hi);
        let mut n = Vec3::new(p.x - q.x, 0.0, p.z - q.z);
        let surf = n.length();
        if surf < 1e-3 {
            n = Vec3::new(p.x - c.x, 0.0, p.z - c.z);
        }
        let n = n.normalize_or(Vec3::X);
        let a = (p.z - c.z).atan2(p.x - c.x);
        if surf < 1.5 {
            if let Some(l) = self.last_ang {
                self.lap += wrap(a - l);
            }
            self.last_ang = Some(a);
        }
        if surf > 3.0 {
            return Some(-n);
        }
        let t = Vec3::new(-n.z, 0.0, n.x) * sign;
        let pull = ((r + HUG_GAP) - surf).clamp(-1.0, 1.0);
        Some((t + n * pull).normalize_or(t))
    }
}

impl Bot for Monkey {
    fn act(&mut self, seen: &Obs, world: &World, ctx: &mut Ctx) -> Input {
        let mut input = Input::default();
        let me = seen.player_ent();
        if let Some(p) = me {
            let key = ((p.pos.x / 2.0).floor() as i32, (p.pos.z / 2.0).floor() as i32);
            *self.visits.entry(key).or_insert(0) += 1;
            if (p.pos - self.moved.0).length() > 1.0 {
                self.moved = (p.pos, 0.0);
            } else {
                self.moved.1 += ctx.dt;
            }
        }
        self.hold -= ctx.dt;
        if let Mode::Circle { .. } = self.mode {
            if self.lap.abs() >= TAU || self.moved.1 > STALL_S {
                self.hold = 0.0;
            }
        }
        if self.hold <= 0.0 {
            self.mode = Mode::Roam;
            self.hold = ctx.rng.range(0.2, 2.0);
            let follows = seen.camera_follow.is_some() && seen.camera_follow == seen.player;
            let r = if follows { ctx.rng.f32() } else { 1.0 };
            if follows && r < BACK_P {
                let first = ctx.rng.range(0.6, 2.0);
                let then = ctx.rng.range(0.8, 2.5);
                self.hold = first + then;
                self.mode = Mode::Back { turn_at: then, side: if ctx.rng.chance(0.5) { 1.0 } else { -1.0 } };
            } else if let (true, Some(p)) = (follows && r < BACK_P + CIRCLE_P, me) {
                if let Some(id) = obstacle(world, p.pos, &self.circled) {
                    self.circled.insert(id);
                    self.hold = CIRCLE_MAX_S;
                    self.lap = 0.0;
                    self.last_ang = None;
                    self.moved = (p.pos, 0.0);
                    self.mode = Mode::Circle { id, sign: if ctx.rng.chance(0.5) { 1.0 } else { -1.0 } };
                }
            }
            if self.mode == Mode::Roam {
                let mut best = (u32::MAX, Vec3::X);
                if let (Some(p), true) = (me, ctx.rng.chance(0.6)) {
                    for k in 0..8 {
                        let a = k as f32 * TAU / 8.0;
                        let d = Vec3::new(a.cos(), 0.0, a.sin());
                        let q = p.pos + d * 4.0;
                        let v = *self.visits.get(&((q.x / 2.0).floor() as i32, (q.z / 2.0).floor() as i32)).unwrap_or(&0);
                        if v < best.0 {
                            best = (v, d);
                        }
                    }
                    self.dir = best.1;
                } else {
                    let a = ctx.rng.range(0.0, TAU);
                    self.dir = if ctx.rng.chance(0.1) { Vec3::ZERO } else { Vec3::new(a.cos(), 0.0, a.sin()) };
                }
            }
            self.buttons = (ctx.rng.chance(0.35), ctx.rng.chance(0.4), ctx.rng.chance(0.15), ctx.rng.chance(0.1));
            self.pointer = if ctx.rng.chance(0.3) { Some([ctx.rng.f32(), ctx.rng.f32()]) } else { None };
        }
        match self.mode {
            Mode::Back { turn_at, side } => {
                input.move_dir = if self.hold > turn_at { [0.0, -1.0] } else { [side * 0.7071, -0.7071] };
            }
            Mode::Circle { id, sign } => {
                let r = me.map(|e| e.half.x.max(e.half.z)).unwrap_or(0.4);
                match me.and_then(|p| self.circle(id, sign, p.pos, r, world)) {
                    Some(d) => input.move_dir = seen.to_input(d),
                    None => self.hold = 0.0,
                }
            }
            Mode::Roam => input.move_dir = seen.to_input(self.dir),
        }
        let calm = self.mode != Mode::Roam;
        input.jump = !calm && self.buttons.0 && ctx.rng.chance(0.5);
        input.fire = self.buttons.1;
        input.action = self.buttons.2 && ctx.rng.chance(0.2);
        input.alt = !calm && self.buttons.3;
        input.aim = input.move_dir;
        input.aim_active = self.buttons.1;
        if let Some(p) = self.pointer {
            input.pointer = Some(p);
            input.pointer_down = ctx.rng.chance(0.3);
        }
        input
    }
}
