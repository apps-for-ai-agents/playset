use glam::{Quat, Vec3, Vec4};

use crate::val::{did_you_mean, rot_from_val, Opts, Val};
use crate::world::EntityId;
use crate::Core;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    Linear,
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    SineIn,
    SineOut,
    SineInOut,
    ExpoOut,
    BackIn,
    BackOut,
    BackInOut,
    ElasticOut,
    BounceOut,
}

pub const EASE_NAMES: &[&str] = &[
    "linear", "quadIn", "quadOut", "quadInOut", "cubicIn", "cubicOut", "cubicInOut", "sineIn", "sineOut", "sineInOut", "expoOut", "backIn", "backOut", "backInOut",
    "elasticOut", "bounceOut",
];

impl Ease {
    pub fn parse(s: &str) -> Option<Ease> {
        let n = s.to_lowercase().replace(['-', '_', ' '], "");
        let n = n.strip_prefix("ease").unwrap_or(&n).to_string();
        let swap = |n: &str| -> String {
            for dir in ["inout", "out", "in"] {
                if let Some(rest) = n.strip_prefix(dir) {
                    return format!("{rest}{dir}");
                }
            }
            n.to_string()
        };
        let n = swap(&n);
        Some(match n.as_str() {
            "linear" | "none" | "" => Ease::Linear,
            "quadin" => Ease::QuadIn,
            "quadout" | "out" | "smooth" => Ease::QuadOut,
            "quadinout" | "inout" | "smoothstep" => Ease::QuadInOut,
            "in" => Ease::QuadIn,
            "cubicin" => Ease::CubicIn,
            "cubicout" => Ease::CubicOut,
            "cubicinout" => Ease::CubicInOut,
            "sinein" => Ease::SineIn,
            "sineout" => Ease::SineOut,
            "sineinout" | "sine" => Ease::SineInOut,
            "expoout" | "expo" => Ease::ExpoOut,
            "backin" => Ease::BackIn,
            "backout" | "back" | "overshoot" => Ease::BackOut,
            "backinout" => Ease::BackInOut,
            "elasticout" | "elastic" | "spring" => Ease::ElasticOut,
            "bounceout" | "bounce" => Ease::BounceOut,
            _ => return None,
        })
    }
    pub fn apply(self, t: f32) -> f32 {
        use std::f32::consts::PI;
        let t = t.clamp(0.0, 1.0);
        let c1 = 1.70158;
        let c2 = c1 * 1.525;
        let c3 = c1 + 1.0;
        match self {
            Ease::Linear => t,
            Ease::QuadIn => t * t,
            Ease::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::QuadInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Ease::CubicIn => t * t * t,
            Ease::CubicOut => 1.0 - (1.0 - t).powi(3),
            Ease::CubicInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Ease::SineIn => 1.0 - (t * PI / 2.0).cos(),
            Ease::SineOut => (t * PI / 2.0).sin(),
            Ease::SineInOut => -((PI * t).cos() - 1.0) / 2.0,
            Ease::ExpoOut => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f32.powf(-10.0 * t)
                }
            }
            Ease::BackIn => c3 * t * t * t - c1 * t * t,
            Ease::BackOut => 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2),
            Ease::BackInOut => {
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2)) / 2.0
                } else {
                    ((2.0 * t - 2.0).powi(2) * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0
                }
            }
            Ease::ElasticOut => {
                if t <= 0.0 || t >= 1.0 {
                    t
                } else {
                    2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * (2.0 * PI / 3.0)).sin() + 1.0
                }
            }
            Ease::BounceOut => {
                let n1 = 7.5625;
                let d1 = 2.75;
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t = t - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    let t = t - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / d1;
                    n1 * t * t + 0.984375
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prop {
    Pos,
    Move,
    X,
    Y,
    Z,
    Scale,
    Rot,
    Spin,
    Tint,
    Emissive,
    Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Once,
    Loop,
    Yoyo,
}

#[derive(Clone, Debug)]
pub struct Tween {
    pub id: u32,
    pub target: EntityId,
    pub prop: Prop,
    pub to: Vec4,
    pub rot_to: Quat,
    pub from: Vec4,
    pub rot_from: Quat,
    pub t: f32,
    pub dur: f32,
    pub delay: f32,
    pub ease: Ease,
    pub mode: Mode,
    pub repeat: i32,
    pub forward: bool,
    pub handler: Option<u32>,
    pub started: bool,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub id: u32,
    pub handler: u32,
    pub at: f32,
    pub every: Option<f32>,
    pub left: Option<u32>,
}

impl Core {
    pub fn add_tween(&mut self, target: EntityId, props: &Val, opts: &Val, handler: Option<u32>) -> Result<u32, String> {
        if self.store.get(target).is_none() {
            return Err("g.tween: the entity no longer exists.".into());
        }
        let mut o = Opts::new(opts, "g.tween")?;
        let dur = o.num_or(&["time", "duration", "dur", "seconds", "t"], 0.5)?.max(0.0001);
        let delay = o.num_or(&["delay", "wait"], 0.0)?;
        let ease = match o.str(&["ease", "easing"])? {
            Some(s) => Ease::parse(s).ok_or_else(|| format!("g.tween: unknown ease \"{s}\".{} Use one of: {}.", did_you_mean(s, EASE_NAMES.iter().copied()), EASE_NAMES.join(", ")))?,
            None => Ease::QuadInOut,
        };
        let yoyo = o.bool(&["yoyo", "pingpong"]).unwrap_or(false);
        let looped = o.bool(&["loop", "forever"]).unwrap_or(false);
        let repeat = o.num(&["repeat", "times"])?.map(|r| r as i32);
        o.take(&["done", "then", "onDone"]);
        o.finish(&["time", "delay", "ease", "yoyo", "loop", "repeat", "done"])?;
        let mode = if yoyo {
            Mode::Yoyo
        } else if looped || repeat.is_some() {
            Mode::Loop
        } else {
            Mode::Once
        };
        let repeat = repeat.unwrap_or(if mode == Mode::Once { 0 } else { -1 });
        let Val::Map(m) = props else {
            return Err(format!("g.tween(entity, props, opts): props must be an object like {{ pos: [0, 3, 0] }}, got {}.", props.describe()));
        };
        self.next_tween += 1;
        let id = self.next_tween;
        let mut first = true;
        for (k, v) in m {
            let prop = match k.as_str() {
                "pos" | "at" | "position" => Prop::Pos,
                "move" | "by" | "offset" => Prop::Move,
                "x" => Prop::X,
                "y" => Prop::Y,
                "z" => Prop::Z,
                "scale" | "size" => Prop::Scale,
                "rot" | "rotation" | "yaw" | "angle" => Prop::Rot,
                "spin" | "turn" => Prop::Spin,
                "color" | "tint" | "colour" => Prop::Tint,
                "emissive" | "glow" => Prop::Emissive,
                "action" | "open" => Prop::Action,
                other => {
                    let known = ["pos", "move", "x", "y", "z", "scale", "rot", "spin", "color", "emissive", "action"];
                    return Err(format!("g.tween: cannot tween '{other}'.{} Tweenable: {}. For your own numbers use g.tween(obj, {{ field: value }}).", did_you_mean(other, known.iter().copied()), known.join(", ")));
                }
            };
            let mut to = Vec4::ZERO;
            let mut rot_to = Quat::IDENTITY;
            match prop {
                Prop::Pos | Prop::Move => to = v.vec3().ok_or_else(|| format!("g.tween: '{k}' must be [x, y, z], got {}.", v.describe()))?.extend(0.0),
                Prop::Scale => to = v.vec3().ok_or_else(|| format!("g.tween: 'scale' must be a number or [x, y, z], got {}.", v.describe()))?.extend(0.0),
                Prop::X | Prop::Y | Prop::Z | Prop::Emissive | Prop::Spin | Prop::Action => to = Vec4::splat(v.f32().ok_or_else(|| format!("g.tween: '{k}' must be a number, got {}.", v.describe()))?),
                Prop::Rot => rot_to = rot_from_val(v).ok_or_else(|| format!("g.tween: 'rot' must be degrees or [x, y, z] degrees, got {}.", v.describe()))?,
                Prop::Tint => {
                    let c = v.color().ok_or_else(|| format!("g.tween: 'color' must be a colour, got {}.", v.describe()))?;
                    to = Vec4::new(c[0], c[1], c[2], 1.0);
                }
            }
            self.tweens.retain(|t| !(t.target == target && t.prop == prop && t.mode != Mode::Once && mode != Mode::Once));
            self.tweens.push(Tween {
                id,
                target,
                prop,
                to,
                rot_to,
                from: Vec4::ZERO,
                rot_from: Quat::IDENTITY,
                t: 0.0,
                dur,
                delay,
                ease,
                mode,
                repeat,
                forward: true,
                handler: if first { handler } else { None },
                started: false,
            });
            first = false;
        }
        Ok(id)
    }

    fn tween_read(&self, id: EntityId, prop: Prop) -> (Vec4, Quat) {
        let Some(e) = self.store.get(id) else { return (Vec4::ZERO, Quat::IDENTITY) };
        match prop {
            Prop::Pos | Prop::Move => (e.pos.extend(0.0), Quat::IDENTITY),
            Prop::X => (Vec4::splat(e.pos.x), Quat::IDENTITY),
            Prop::Y => (Vec4::splat(e.pos.y), Quat::IDENTITY),
            Prop::Z => (Vec4::splat(e.pos.z), Quat::IDENTITY),
            Prop::Scale => (e.scale.extend(0.0), Quat::IDENTITY),
            Prop::Rot | Prop::Spin => (Vec4::splat(e.yaw().to_degrees()), e.rot),
            Prop::Tint => (Vec4::from(e.tint), Quat::IDENTITY),
            Prop::Emissive => (Vec4::splat(e.emissive), Quat::IDENTITY),
            Prop::Action => (Vec4::splat(e.action), Quat::IDENTITY),
        }
    }

    pub fn step_tweens(&mut self, dt: f32) {
        let mut done_handlers = Vec::new();
        let mut i = 0;
        while i < self.tweens.len() {
            let mut tw = self.tweens[i].clone();
            if self.store.get(tw.target).is_none() {
                self.tweens.remove(i);
                continue;
            }
            if tw.delay > 0.0 {
                tw.delay -= dt;
                self.tweens[i] = tw;
                i += 1;
                continue;
            }
            if !tw.started {
                let (f, q) = self.tween_read(tw.target, tw.prop);
                tw.from = f;
                tw.rot_from = q;
                if tw.prop == Prop::Move {
                    tw.to = f + tw.to;
                }
                if tw.prop == Prop::Spin {
                    tw.rot_to = q * Quat::from_rotation_y(tw.to.x.to_radians());
                }
                tw.started = true;
            }
            tw.t += dt / tw.dur;
            let mut finished = false;
            if tw.t >= 1.0 {
                match tw.mode {
                    Mode::Once => {
                        tw.t = 1.0;
                        finished = true;
                    }
                    Mode::Loop | Mode::Yoyo => {
                        if tw.repeat == 0 {
                            tw.t = 1.0;
                            finished = true;
                        } else {
                            if tw.repeat > 0 {
                                tw.repeat -= 1;
                            }
                            tw.t -= 1.0;
                            if tw.mode == Mode::Yoyo {
                                tw.forward = !tw.forward;
                            } else if tw.prop == Prop::Spin {
                                tw.rot_from = tw.rot_to;
                                tw.rot_to = tw.rot_to * Quat::from_rotation_y(tw.to.x.to_radians());
                            }
                        }
                    }
                }
            }
            let lin = if tw.forward { tw.t } else { 1.0 - tw.t };
            let k = tw.ease.apply(lin);
            let v = tw.from + (tw.to - tw.from) * k;
            let q = tw.rot_from.slerp(tw.rot_to, k);
            self.tween_write(tw.target, tw.prop, v, q);
            if finished {
                if let Some(h) = tw.handler {
                    done_handlers.push((h, tw.target));
                }
                self.tweens.remove(i);
            } else {
                self.tweens[i] = tw;
                i += 1;
            }
        }
        for (h, t) in done_handlers {
            self.emit(h, t.0 as f64, 0.0, 0.0);
        }
    }

    fn tween_write(&mut self, id: EntityId, prop: Prop, v: Vec4, q: Quat) {
        let Some(e) = self.store.get(id) else { return };
        let pos = e.pos;
        match prop {
            Prop::Pos | Prop::Move => self.move_entity(id, v.truncate(), None),
            Prop::X => self.move_entity(id, Vec3::new(v.x, pos.y, pos.z), None),
            Prop::Y => self.move_entity(id, Vec3::new(pos.x, v.x, pos.z), None),
            Prop::Z => self.move_entity(id, Vec3::new(pos.x, pos.y, v.x), None),
            Prop::Rot | Prop::Spin => self.move_entity(id, pos, Some(q)),
            Prop::Scale => {
                if let Some(e) = self.store.get_mut(id) {
                    e.scale = v.truncate();
                }
            }
            Prop::Tint => {
                if let Some(e) = self.store.get_mut(id) {
                    e.tint = v.into();
                }
            }
            Prop::Emissive => {
                if let Some(e) = self.store.get_mut(id) {
                    e.emissive = v.x;
                }
            }
            Prop::Action => {
                if let Some(e) = self.store.get_mut(id) {
                    e.action = v.x;
                }
            }
        }
    }

    pub fn add_timer(&mut self, handler: u32, delay: f32, every: Option<f32>, times: Option<u32>) -> u32 {
        self.next_timer += 1;
        let id = self.next_timer;
        self.timers.push(Timer { id, handler, at: self.time + delay.max(0.0), every, left: times });
        id
    }

    pub fn step_timers(&mut self) {
        let now = self.time;
        let mut fire = Vec::new();
        self.timers.retain_mut(|t| {
            if now + 1e-6 >= t.at {
                fire.push(t.handler);
                match t.every {
                    Some(e) => {
                        if let Some(l) = t.left.as_mut() {
                            *l = l.saturating_sub(1);
                            if *l == 0 {
                                return false;
                            }
                        }
                        t.at += e.max(1.0 / 120.0);
                        true
                    }
                    None => false,
                }
            } else {
                true
            }
        });
        for h in fire {
            self.emit(h, 0.0, 0.0, 0.0);
        }
    }
}
