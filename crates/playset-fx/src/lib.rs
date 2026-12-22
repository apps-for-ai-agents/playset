use glam::Vec3;
use std::cell::Cell;
use playset_scene::{shapes, Particle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmitOpts {
    pub color: Option<[f32; 3]>,
    pub scale: f32,
    pub count: Option<u32>,
    pub dir: Option<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SizeCurve {
    Linear,
    Grow,
    Shrink,
    Pop,
    Puff,
}

#[derive(Clone, Copy, Debug)]
struct P {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    size0: f32,
    size1: f32,
    curve: SizeCurve,
    c0: [f32; 4],
    c1: [f32; 4],
    em0: f32,
    em1: f32,
    drag: f32,
    gravity: f32,
    shape: u8,
    rot: f32,
    spin: f32,
    floor: Option<f32>,
    bounce: f32,
    wobble: f32,
    seed: f32,
    drift: Vec3,
}

impl Default for P {
    fn default() -> Self {
        P {
            drift: Vec3::ZERO,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            age: 0.0,
            life: 1.0,
            size0: 0.2,
            size1: 0.0,
            curve: SizeCurve::Linear,
            c0: [1.0; 4],
            c1: [1.0, 1.0, 1.0, 0.0],
            em0: 0.0,
            em1: 0.0,
            drag: 0.0,
            gravity: 0.0,
            shape: shapes::SOFT,
            rot: 0.0,
            spin: 0.0,
            floor: None,
            bounce: 0.3,
            wobble: 0.0,
            seed: 0.0,
        }
    }
}

struct Emitter {
    id: u32,
    preset: String,
    pos: Vec3,
    opts: EmitOpts,
    remaining: f32,
    acc: f32,
}

pub struct Fx {
    pub seed: u64,
    state: Cell<u64>,
    parts: Vec<P>,
    emitters: Vec<Emitter>,
    next_id: u32,
    pub max_particles: usize,
    pub wind: Vec3,
    pub carry: Vec3,
}

const LINES_TAN: f32 = 0.65;
const LINES_ASPECT: f32 = 16.0 / 9.0;

const PRESETS: &[&str] = &[
    "explosion", "dust", "sparkle", "smoke", "confetti", "splash", "fire", "embers", "magic", "hit", "coin_burst", "trail", "skid",
    "boost", "snow", "rain", "leaves", "heal", "shockwave", "debris", "puff", "death", "jump", "land", "pickup", "portal",
    "spark", "drift_sparks", "boost_flame", "speed_lines", "exhaust", "dirt",
];

const RATE_PRESETS: &[(&str, f32)] = &[
    ("fire", 40.0),
    ("smoke", 10.0),
    ("embers", 14.0),
    ("trail", 50.0),
    ("skid", 30.0),
    ("boost", 60.0),
    ("drift_sparks", 90.0),
    ("boost_flame", 120.0),
    ("speed_lines", 80.0),
    ("exhaust", 14.0),
    ("dirt", 40.0),
    ("snow", 90.0),
    ("rain", 220.0),
    ("leaves", 6.0),
    ("magic", 20.0),
    ("dust", 12.0),
    ("portal", 30.0),
    ("heal", 16.0),
    ("sparkle", 10.0),
];

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}

fn hex(h: u32) -> [f32; 3] {
    let f = |v: u32| {
        let c = v as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    [f((h >> 16) & 255), f((h >> 8) & 255), f(h & 255)]
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Fx {
            seed,
            state: Cell::new(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1),
            parts: Vec::new(),
            emitters: Vec::new(),
            next_id: 1,
            max_particles: 6000,
            wind: Vec3::new(0.6, 0.0, 0.3),
            carry: Vec3::ZERO,
        }
    }

    pub fn preset_names() -> &'static [&'static str] {
        PRESETS
    }

    pub fn is_continuous(preset: &str) -> bool {
        RATE_PRESETS.iter().any(|(n, _)| *n == preset)
    }

    pub fn count(&self) -> usize {
        self.parts.len()
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.emitters.clear();
    }

    fn rnd(&self) -> f32 {
        let mut s = self.state.get();
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        self.state.set(s);
        (s >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rnd()
    }

    fn sphere(&self) -> Vec3 {
        loop {
            let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            let l = v.length_squared();
            if l > 1e-4 && l <= 1.0 {
                return v / l.sqrt();
            }
        }
    }

    fn hemi(&self, up: Vec3, spread: f32) -> Vec3 {
        let s = self.sphere();
        (up + s * spread).normalize_or(up)
    }

    fn push(&mut self, mut p: P) {
        p.seed = self.rnd() * 100.0;
        if self.parts.len() >= self.max_particles {
            let n = self.parts.len() / 16 + 1;
            self.parts.drain(0..n);
        }
        self.parts.push(p);
    }

    pub fn emit(&mut self, preset: &str, pos: Vec3, opts: &EmitOpts) -> bool {
        if !PRESETS.contains(&preset) {
            return false;
        }
        let rate = RATE_PRESETS.iter().find(|(n, _)| *n == preset).map(|x| x.1);
        let n = match (opts.count, rate) {
            (Some(c), _) => c.max(1),
            (None, Some(r)) => ((r / 60.0) * 2.0).ceil().max(1.0) as u32,
            (None, None) => 0,
        };
        self.spawn(preset, pos, opts, n);
        true
    }

    pub fn start(&mut self, preset: &str, pos: Vec3, opts: &EmitOpts, duration: f32) -> Option<u32> {
        if !PRESETS.contains(&preset) {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.emitters.push(Emitter { id, preset: preset.to_string(), pos, opts: opts.clone(), remaining: if duration <= 0.0 { f32::INFINITY } else { duration }, acc: 0.0 });
        Some(id)
    }

    pub fn move_emitter(&mut self, id: u32, pos: Vec3) {
        if let Some(e) = self.emitters.iter_mut().find(|e| e.id == id) {
            e.pos = pos;
        }
    }

    pub fn stop(&mut self, id: u32) {
        self.emitters.retain(|e| e.id != id);
    }

    fn spawn(&mut self, preset: &str, pos: Vec3, o: &EmitOpts, n: u32) {
        let sc = if o.scale > 0.0 { o.scale } else { 1.0 };
        let cnt = |default: u32| -> u32 { if o.count.is_some() { n } else { ((default as f32) * sc.sqrt()).round().max(1.0) as u32 } };
        let tint = o.color;
        let dir = o.dir.map(|d| d.normalize_or(Vec3::Y));
        match preset {
            "explosion" => {
                let fire = tint.unwrap_or(hex(0xffa53a));
                self.spawn("shockwave", pos, &EmitOpts { color: Some(tint.unwrap_or(hex(0xfff0c0))), scale: sc, count: None, dir: None }, 1);
                for _ in 0..cnt(26) {
                    let v = self.sphere() * self.range(3.0, 9.0) * sc + Vec3::Y * 2.0 * sc;
                    let life = self.range(0.35, 0.7);
                    self.push(P {
                        pos: pos + self.sphere() * 0.3 * sc,
                        vel: v,
                        life,
                        size0: self.range(0.45, 0.8) * sc,
                        size1: self.range(1.1, 1.6) * sc,
                        curve: SizeCurve::Puff,
                        c0: rgba([1.0, 0.95, 0.7], 1.0),
                        c1: rgba(fire, 0.0),
                        em0: 4.0,
                        em1: 0.6,
                        drag: 4.5,
                        gravity: -1.5,
                        shape: shapes::SOFT,
                        ..P::default()
                    });
                }
                for _ in 0..cnt(16) {
                    let v = self.hemi(Vec3::Y, 0.9) * self.range(1.0, 3.2) * sc;
                    self.push(P {
                        pos: pos + self.sphere() * 0.6 * sc,
                        vel: v,
                        life: self.range(1.2, 2.2),
                        size0: self.range(0.5, 0.9) * sc,
                        size1: self.range(1.6, 2.4) * sc,
                        curve: SizeCurve::Grow,
                        c0: [0.32, 0.29, 0.27, 0.85],
                        c1: [0.55, 0.53, 0.52, 0.0],
                        drag: 2.0,
                        gravity: -0.8,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-0.8, 0.8),
                        ..P::default()
                    });
                }
                self.spawn("debris", pos, &EmitOpts { color: Some(tint.unwrap_or(hex(0x3a3330))), scale: sc, count: None, dir: None }, 0);
                for _ in 0..cnt(22) {
                    let v = self.hemi(Vec3::Y, 1.2) * self.range(6.0, 14.0) * sc;
                    self.push(P {
                        pos,
                        vel: v,
                        life: self.range(0.4, 0.9),
                        size0: 0.09 * sc,
                        size1: 0.02 * sc,
                        c0: rgba([1.0, 0.85, 0.4], 1.0),
                        c1: rgba([1.0, 0.4, 0.1], 0.0),
                        em0: 6.0,
                        em1: 2.0,
                        drag: 1.2,
                        gravity: 14.0,
                        shape: shapes::STREAK,
                        ..P::default()
                    });
                }
            }
            "debris" => {
                let c = tint.unwrap_or(hex(0x6b5a4a));
                for _ in 0..cnt(12) {
                    let v = self.hemi(Vec3::Y, 0.8) * self.range(4.0, 9.0) * sc;
                    let shard = self.rnd() < 0.5;
                    let k = self.range(0.7, 1.3);
                    self.push(P {
                        pos: pos + Vec3::Y * 0.2,
                        vel: v,
                        life: self.range(1.6, 2.6),
                        size0: self.range(0.14, 0.3) * sc,
                        size1: self.range(0.14, 0.3) * sc * 0.6,
                        curve: SizeCurve::Shrink,
                        c0: [c[0] * k, c[1] * k, c[2] * k, 1.0],
                        c1: [c[0] * k, c[1] * k, c[2] * k, 1.0],
                        drag: 0.3,
                        gravity: 20.0,
                        shape: if shard { shapes::SHARD } else { shapes::CUBE },
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-12.0, 12.0),
                        floor: Some(pos.y),
                        bounce: 0.35,
                        ..P::default()
                    });
                }
            }
            "shockwave" => {
                let c = tint.unwrap_or([1.0, 0.95, 0.85]);
                self.push(P { pos: pos + Vec3::Y * 0.1, life: 0.35, size0: 0.4 * sc, size1: 4.5 * sc, curve: SizeCurve::Grow, c0: rgba(c, 0.9), c1: rgba(c, 0.0), em0: 2.0, em1: 0.0, shape: shapes::RING, ..P::default() });
            }
            "dust" => {
                let c = tint.unwrap_or(hex(0xcdb391));
                for _ in 0..cnt(10) {
                    let d = self.sphere();
                    let v = Vec3::new(d.x, d.y.abs() * 0.35, d.z) * self.range(0.6, 2.2) * sc;
                    self.push(P {
                        pos: pos + Vec3::new(d.x, 0.05, d.z) * 0.25 * sc,
                        vel: v,
                        life: self.range(0.6, 1.2),
                        size0: self.range(0.2, 0.35) * sc,
                        size1: self.range(0.6, 0.9) * sc,
                        curve: SizeCurve::Grow,
                        c0: rgba(c, 0.55),
                        c1: rgba(c, 0.0),
                        drag: 3.0,
                        gravity: -0.3,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-1.0, 1.0),
                        ..P::default()
                    });
                }
            }
            "jump" => self.spawn("dust", pos, &EmitOpts { color: tint, scale: sc * 0.7, count: Some(cnt(6)), dir: None }, cnt(6)),
            "land" => {
                self.spawn("dust", pos, &EmitOpts { color: tint, scale: sc, count: Some(cnt(12)), dir: None }, cnt(12));
                self.spawn("shockwave", pos, &EmitOpts { color: Some(tint.unwrap_or([0.95, 0.9, 0.8])), scale: sc * 0.35, count: None, dir: None }, 1);
            }
            "puff" => {
                let c = tint.unwrap_or([0.95, 0.95, 0.97]);
                for _ in 0..cnt(12) {
                    let v = self.sphere() * self.range(1.0, 2.6) * sc;
                    self.push(P {
                        pos: pos + self.sphere() * 0.2 * sc,
                        vel: v,
                        life: self.range(0.45, 0.8),
                        size0: self.range(0.3, 0.5) * sc,
                        size1: self.range(0.7, 1.0) * sc,
                        curve: SizeCurve::Pop,
                        c0: rgba(c, 0.95),
                        c1: rgba(c, 0.0),
                        drag: 4.0,
                        gravity: -0.6,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        ..P::default()
                    });
                }
            }
            "death" => {
                self.spawn("puff", pos, &EmitOpts { color: None, scale: sc * 1.2, count: None, dir: None }, 0);
                self.spawn("debris", pos, &EmitOpts { color: tint, scale: sc * 0.8, count: None, dir: None }, 0);
                self.spawn("sparkle", pos, &EmitOpts { color: Some([1.0, 1.0, 0.9]), scale: sc, count: Some(cnt(10)), dir: None }, cnt(10));
            }
            "sparkle" => {
                let c = tint.unwrap_or(hex(0xfff1a8));
                for _ in 0..cnt(14) {
                    let v = self.sphere() * self.range(0.8, 3.0) * sc + Vec3::Y * 0.8;
                    self.push(P {
                        pos: pos + self.sphere() * 0.25 * sc,
                        vel: v,
                        life: self.range(0.5, 1.0),
                        size0: self.range(0.12, 0.22) * sc,
                        size1: 0.0,
                        curve: SizeCurve::Pop,
                        c0: rgba(c, 1.0),
                        c1: rgba(c, 0.6),
                        em0: 5.0,
                        em1: 2.0,
                        drag: 2.5,
                        gravity: 1.5,
                        shape: shapes::SOFT,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-4.0, 4.0),
                        ..P::default()
                    });
                }
            }
            "pickup" | "coin_burst" => {
                let c = tint.unwrap_or(hex(0xffd23f));
                self.spawn("sparkle", pos, &EmitOpts { color: Some(c), scale: sc, count: Some(cnt(16)), dir: None }, cnt(16));
                self.spawn("shockwave", pos, &EmitOpts { color: Some(c), scale: sc * 0.4, count: None, dir: None }, 1);
                if preset == "coin_burst" {
                    for _ in 0..cnt(8) {
                        let v = self.hemi(Vec3::Y, 0.7) * self.range(3.0, 6.0) * sc;
                        self.push(P {
                            pos,
                            vel: v,
                            life: self.range(0.9, 1.4),
                            size0: 0.22 * sc,
                            size1: 0.18 * sc,
                            c0: rgba(c, 1.0),
                            c1: rgba(c, 1.0),
                            em0: 0.6,
                            em1: 0.2,
                            gravity: 16.0,
                            shape: shapes::CUBE,
                            rot: self.range(0.0, 6.28),
                            spin: self.range(6.0, 12.0),
                            floor: Some(pos.y - 0.5),
                            bounce: 0.45,
                            ..P::default()
                        });
                    }
                }
            }
            "confetti" => {
                let pal = [hex(0xff4f6d), hex(0xffc93c), hex(0x35d0ba), hex(0x4f8cff), hex(0xb46cff), hex(0xffffff)];
                for i in 0..cnt(60) {
                    let v = self.hemi(dir.unwrap_or(Vec3::Y), 0.55) * self.range(6.0, 12.0) * sc;
                    let c = tint.unwrap_or(pal[i as usize % pal.len()]);
                    self.push(P {
                        pos,
                        vel: v,
                        life: self.range(2.0, 3.5),
                        size0: self.range(0.09, 0.14) * sc,
                        size1: self.range(0.09, 0.14) * sc,
                        c0: rgba(c, 1.0),
                        c1: rgba(c, 1.0),
                        em0: 0.3,
                        em1: 0.1,
                        drag: 2.2,
                        gravity: 5.0,
                        shape: shapes::CUBE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-14.0, 14.0),
                        wobble: 1.4,
                        ..P::default()
                    });
                }
            }
            "splash" => {
                let c = tint.unwrap_or(hex(0xcfefff));
                for _ in 0..cnt(26) {
                    let v = self.hemi(Vec3::Y, 0.55) * self.range(3.0, 7.0) * sc;
                    self.push(P {
                        pos: pos + self.sphere() * 0.2 * sc,
                        vel: v,
                        life: self.range(0.5, 0.9),
                        size0: self.range(0.08, 0.16) * sc,
                        size1: 0.04 * sc,
                        c0: rgba(c, 0.95),
                        c1: rgba(c, 0.0),
                        em0: 0.4,
                        drag: 0.8,
                        gravity: 16.0,
                        shape: shapes::STREAK,
                        ..P::default()
                    });
                }
                self.spawn("shockwave", pos, &EmitOpts { color: Some(c), scale: sc * 0.5, count: None, dir: None }, 1);
                for _ in 0..cnt(8) {
                    let d = self.sphere();
                    self.push(P {
                        pos: pos + Vec3::new(d.x, 0.1, d.z) * 0.4 * sc,
                        vel: Vec3::new(d.x, 0.6, d.z) * 1.2 * sc,
                        life: self.range(0.6, 1.0),
                        size0: 0.3 * sc,
                        size1: 0.7 * sc,
                        curve: SizeCurve::Grow,
                        c0: rgba([0.95, 0.98, 1.0], 0.7),
                        c1: rgba([0.95, 0.98, 1.0], 0.0),
                        drag: 3.0,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        ..P::default()
                    });
                }
            }
            "fire" => {
                let c = tint.unwrap_or(hex(0xff7a1a));
                for _ in 0..n.max(1) {
                    let d = self.sphere();
                    self.push(P {
                        pos: pos + Vec3::new(d.x, 0.0, d.z) * 0.25 * sc,
                        vel: Vec3::new(d.x * 0.3, self.range(1.6, 2.8), d.z * 0.3) * sc,
                        life: self.range(0.45, 0.8),
                        size0: self.range(0.35, 0.5) * sc,
                        size1: 0.05 * sc,
                        curve: SizeCurve::Shrink,
                        c0: rgba([1.0, 0.9, 0.55], 0.9),
                        c1: rgba(c, 0.0),
                        em0: 4.5,
                        em1: 1.5,
                        drag: 1.0,
                        gravity: -1.0,
                        shape: shapes::SOFT,
                        wobble: 0.8,
                        ..P::default()
                    });
                }
                if self.rnd() < 0.25 {
                    self.spawn("embers", pos, o, 1);
                }
                if self.rnd() < 0.12 {
                    self.spawn("smoke", pos + Vec3::Y * 0.9 * sc, &EmitOpts { color: Some([0.25, 0.23, 0.22]), scale: sc * 0.7, count: None, dir: None }, 1);
                }
            }
            "embers" => {
                let c = tint.unwrap_or(hex(0xff8a2a));
                for _ in 0..n.max(1) {
                    let d = self.sphere();
                    self.push(P {
                        pos: pos + d * 0.3 * sc,
                        vel: Vec3::new(d.x * 0.6, self.range(1.0, 2.5), d.z * 0.6) * sc,
                        life: self.range(1.0, 2.2),
                        size0: self.range(0.03, 0.06) * sc,
                        size1: 0.0,
                        c0: rgba([1.0, 0.85, 0.5], 1.0),
                        c1: rgba(c, 0.0),
                        em0: 8.0,
                        em1: 3.0,
                        drag: 0.6,
                        gravity: -0.4,
                        shape: shapes::SOFT,
                        wobble: 2.0,
                        ..P::default()
                    });
                }
            }
            "smoke" => {
                let c = tint.unwrap_or([0.55, 0.55, 0.57]);
                for _ in 0..n.max(1) {
                    let d = self.sphere();
                    self.push(P {
                        pos: pos + d * 0.2 * sc,
                        vel: Vec3::new(d.x * 0.3, self.range(0.8, 1.4), d.z * 0.3) * sc,
                        life: self.range(2.0, 3.2),
                        size0: self.range(0.35, 0.5) * sc,
                        size1: self.range(1.4, 2.0) * sc,
                        curve: SizeCurve::Grow,
                        c0: rgba(c, 0.6),
                        c1: rgba(c, 0.0),
                        drag: 0.8,
                        gravity: -0.15,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-0.5, 0.5),
                        ..P::default()
                    });
                }
            }
            "magic" => {
                let c = tint.unwrap_or(hex(0xb57cff));
                for _ in 0..n.max(1) {
                    let a = self.range(0.0, 6.28);
                    let r = self.range(0.3, 0.8) * sc;
                    self.push(P {
                        pos: pos + Vec3::new(a.cos() * r, self.range(0.0, 0.3), a.sin() * r),
                        vel: Vec3::new(-a.sin() * 1.2, self.range(0.6, 1.4), a.cos() * 1.2) * sc,
                        life: self.range(0.8, 1.4),
                        size0: self.range(0.1, 0.18) * sc,
                        size1: 0.0,
                        curve: SizeCurve::Pop,
                        c0: rgba([1.0, 0.95, 1.0], 1.0),
                        c1: rgba(c, 0.0),
                        em0: 5.0,
                        em1: 2.0,
                        drag: 1.5,
                        gravity: -0.5,
                        shape: shapes::SOFT,
                        wobble: 1.0,
                        ..P::default()
                    });
                }
            }
            "portal" => {
                let c = tint.unwrap_or(hex(0x5ad1ff));
                for _ in 0..n.max(1) {
                    let a = self.range(0.0, 6.28);
                    let r = 1.0 * sc;
                    self.push(P {
                        pos: pos + Vec3::new(a.cos() * r, a.sin() * r + r, 0.0),
                        vel: Vec3::new(-a.cos(), -a.sin(), 0.0) * 0.8 * sc,
                        life: 0.9,
                        size0: 0.12 * sc,
                        size1: 0.0,
                        c0: rgba(c, 1.0),
                        c1: rgba([1.0, 1.0, 1.0], 0.0),
                        em0: 4.0,
                        em1: 2.0,
                        shape: shapes::SOFT,
                        ..P::default()
                    });
                }
            }
            "heal" => {
                let c = tint.unwrap_or(hex(0x6dff8a));
                for _ in 0..n.max(cnt(12)) {
                    let a = self.range(0.0, 6.28);
                    let r = self.range(0.2, 0.7) * sc;
                    self.push(P {
                        pos: pos + Vec3::new(a.cos() * r, self.range(0.0, 1.0) * sc, a.sin() * r),
                        vel: Vec3::new(0.0, self.range(1.0, 2.0), 0.0) * sc,
                        life: self.range(0.8, 1.3),
                        size0: self.range(0.1, 0.18) * sc,
                        size1: 0.0,
                        curve: SizeCurve::Pop,
                        c0: rgba([0.9, 1.0, 0.9], 1.0),
                        c1: rgba(c, 0.0),
                        em0: 4.0,
                        em1: 1.5,
                        drag: 1.0,
                        shape: shapes::SOFT,
                        ..P::default()
                    });
                }
                if self.rnd() < 0.3 {
                    self.spawn("shockwave", pos + Vec3::Y * 0.05, &EmitOpts { color: Some(c), scale: sc * 0.35, count: None, dir: None }, 1);
                }
            }
            "hit" => {
                let c = tint.unwrap_or([1.0, 1.0, 1.0]);
                let d = dir.unwrap_or(Vec3::Y);
                for _ in 0..cnt(10) {
                    let v = self.hemi(d, 0.9) * self.range(5.0, 10.0) * sc;
                    self.push(P {
                        pos,
                        vel: v,
                        life: self.range(0.15, 0.3),
                        size0: 0.1 * sc,
                        size1: 0.02 * sc,
                        c0: rgba(c, 1.0),
                        c1: rgba([1.0, 0.8, 0.4], 0.0),
                        em0: 6.0,
                        em1: 2.0,
                        drag: 6.0,
                        shape: shapes::STREAK,
                        ..P::default()
                    });
                }
                self.push(P { pos, life: 0.12, size0: 0.6 * sc, size1: 1.0 * sc, curve: SizeCurve::Grow, c0: rgba(c, 1.0), c1: rgba(c, 0.0), em0: 6.0, em1: 0.0, shape: shapes::SOFT, ..P::default() });
                self.spawn("shockwave", pos, &EmitOpts { color: Some(c), scale: sc * 0.25, count: None, dir: None }, 1);
            }
            "trail" => {
                let c = tint.unwrap_or([1.0, 1.0, 1.0]);
                for _ in 0..n.max(1) {
                    self.push(P {
                        pos: pos + self.sphere() * 0.05 * sc,
                        vel: self.sphere() * 0.1,
                        life: 0.45,
                        size0: 0.22 * sc,
                        size1: 0.0,
                        c0: rgba(c, 0.8),
                        c1: rgba(c, 0.0),
                        em0: 1.5,
                        em1: 0.5,
                        shape: shapes::SOFT,
                        ..P::default()
                    });
                }
            }
            "skid" => {
                let c = tint.unwrap_or([0.82, 0.8, 0.78]);
                for _ in 0..n.max(1) {
                    let d = self.sphere();
                    self.push(P {
                        pos: pos + Vec3::new(d.x * 0.15, 0.08, d.z * 0.15) * sc,
                        vel: Vec3::new(d.x * 0.5, self.range(0.3, 0.8), d.z * 0.5) * sc,
                        life: self.range(0.7, 1.2),
                        size0: self.range(0.18, 0.28) * sc,
                        size1: self.range(0.7, 1.0) * sc,
                        curve: SizeCurve::Grow,
                        c0: rgba(c, 0.55),
                        c1: rgba(c, 0.0),
                        drag: 2.0,
                        gravity: -0.2,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-1.0, 1.0),
                        ..P::default()
                    });
                }
            }
            "boost" => {
                let c = tint.unwrap_or(hex(0x4fd2ff));
                let back = dir.unwrap_or(Vec3::NEG_Z);
                for _ in 0..n.max(1) {
                    let v = (back + self.sphere() * 0.15).normalize_or(back) * self.range(4.0, 7.0) * sc;
                    self.push(P {
                        pos: pos + self.sphere() * 0.06 * sc,
                        vel: v,
                        life: self.range(0.18, 0.3),
                        size0: 0.16 * sc,
                        size1: 0.04 * sc,
                        c0: rgba([1.0, 1.0, 1.0], 1.0),
                        c1: rgba(c, 0.0),
                        em0: 6.0,
                        em1: 3.0,
                        drag: 3.0,
                        shape: shapes::STREAK,
                        ..P::default()
                    });
                }
            }
            "spark" => {
                let c = tint.unwrap_or([1.0, 0.75, 0.35]);
                let d = dir.unwrap_or(Vec3::Y);
                for _ in 0..cnt(8) {
                    let v = self.hemi(d, 1.0) * self.range(3.0, 7.0) * sc;
                    self.push(P {
                        pos,
                        vel: v,
                        life: self.range(0.2, 0.4),
                        size0: 0.06 * sc,
                        size1: 0.015 * sc,
                        c0: rgba([1.0, 0.95, 0.8], 1.0),
                        c1: rgba(c, 0.0),
                        em0: 7.0,
                        em1: 2.5,
                        drag: 1.5,
                        gravity: 9.0,
                        shape: shapes::STREAK,
                        floor: Some(pos.y - 0.6),
                        bounce: 0.35,
                        ..P::default()
                    });
                }
                self.push(P { pos, life: 0.08, size0: 0.35 * sc, size1: 0.5 * sc, curve: SizeCurve::Grow, c0: rgba(c, 0.9), c1: rgba(c, 0.0), em0: 4.0, em1: 0.0, shape: shapes::SOFT, ..P::default() });
            }
            "drift_sparks" => {
                let c = tint.unwrap_or([1.0, 0.6, 0.15]);
                let d = dir.unwrap_or(Vec3::new(0.0, 0.5, -1.0)).normalize_or(Vec3::Y);
                let hot = [0.75 * c[0] + 0.25, 0.75 * c[1] + 0.25, 0.75 * c[2] + 0.25];
                for _ in 0..n.max(1) {
                    let v = (d + self.sphere() * 0.6).normalize_or(d) * self.range(2.0, 4.5) * sc;
                    self.push(P {
                        pos: pos + self.sphere() * 0.06 * sc,
                        vel: v,
                        life: self.range(0.1, 0.22),
                        size0: self.range(0.03, 0.045) * sc,
                        size1: 0.01 * sc,
                        c0: rgba(hot, 1.0),
                        c1: rgba(c, 0.0),
                        em0: 3.5,
                        em1: 1.5,
                        drag: 2.5,
                        gravity: 9.0,
                        shape: shapes::STREAK,
                        floor: Some(pos.y - 0.12),
                        bounce: 0.45,
                        ..P::default()
                    });
                }
                self.push(P { pos: pos + Vec3::Y * 0.05, life: 0.05, size0: 0.3 * sc, size1: 0.36 * sc, curve: SizeCurve::Grow, c0: rgba(c, 0.8), c1: rgba(c, 0.0), em0: 3.0, em1: 1.0, shape: shapes::SOFT, ..P::default() });
            }
            "boost_flame" => {
                let c = tint.unwrap_or([1.0, 0.42, 0.1]);
                let back = dir.unwrap_or(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
                for _ in 0..n.max(1) + 3 {
                    let core = self.rnd() < 0.5;
                    let v = (back + self.sphere() * 0.1).normalize_or(back) * self.range(3.0, 6.0) * sc;
                    self.push(P {
                        pos: pos + back * self.range(0.0, 0.45) + self.sphere() * 0.03 * sc,
                        vel: v,
                        life: self.range(0.05, 0.09),
                        size0: if core { 0.2 } else { 0.32 } * sc,
                        size1: 0.04 * sc,
                        curve: SizeCurve::Shrink,
                        c0: if core { [1.0, 0.92, 0.7, 1.0] } else { rgba([1.0, 0.5 + c[1] * 0.5, 0.15 + c[2] * 0.5], 0.95) },
                        c1: rgba(c, 0.0),
                        em0: if core { 4.0 } else { 3.0 },
                        em1: 1.2,
                        drag: 3.0,
                        shape: shapes::SOFT,
                        ..P::default()
                    });
                }
                self.push(P { pos, life: 0.03, size0: 0.34 * sc, size1: 0.4 * sc, c0: [1.0, 0.95, 0.85, 1.0], c1: rgba(c, 0.6), em0: 6.0, em1: 3.5, shape: shapes::SOFT, ..P::default() });
                if self.rnd() < 0.3 {
                    let v = (back + self.sphere() * 0.25).normalize_or(back) * self.range(5.0, 8.0) * sc;
                    self.push(P { pos, vel: v, life: 0.1, size0: 0.035 * sc, size1: 0.01, c0: [1.0, 0.9, 0.7, 1.0], c1: rgba(c, 0.0), em0: 5.0, em1: 2.0, drag: 2.0, gravity: 4.0, shape: shapes::STREAK, ..P::default() });
                }
            }
            "speed_lines" => {
                let c = tint.unwrap_or([1.0, 1.0, 1.0]);
                let f = dir.unwrap_or(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
                let side = f.cross(Vec3::Y).normalize_or(Vec3::X);
                let up = side.cross(f).normalize_or(Vec3::Y);
                let horizon = -f.y / Vec3::new(f.x, 0.0, f.z).length().max(0.2) / LINES_TAN;
                let top = (horizon - 0.25).min(-0.12);
                for _ in 0..n.max(1) {
                    let hand = if self.rnd() < 0.5 { -1.0 } else { 1.0 };
                    let x = hand * self.range(0.68, 1.05) * LINES_ASPECT;
                    let y = self.range(top - 0.28, top);
                    let depth = self.range(2.2, 3.8);
                    let off = (side * x + up * y) * (depth * LINES_TAN) + f * depth;
                    self.push(P {
                        pos: pos + off * sc,
                        vel: -f * self.range(9.0, 13.0),
                        drift: self.carry,
                        life: self.range(0.2, 0.3),
                        size0: 0.012,
                        size1: 0.012,
                        c0: rgba(c, 0.5),
                        c1: rgba(c, 0.0),
                        em0: 0.8,
                        em1: 0.4,
                        shape: shapes::STREAK,
                        ..P::default()
                    });
                }
            }
            "exhaust" => {
                let c = tint.unwrap_or([0.55, 0.55, 0.58]);
                let back = dir.unwrap_or(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
                for _ in 0..n.max(1) {
                    self.push(P {
                        pos: pos + self.sphere() * 0.03,
                        vel: back * self.range(0.6, 1.4) * sc + Vec3::Y * 0.4,
                        life: self.range(0.5, 0.8),
                        size0: 0.08 * sc,
                        size1: 0.32 * sc,
                        curve: SizeCurve::Grow,
                        c0: rgba(c, 0.35),
                        c1: rgba(c, 0.0),
                        drag: 1.5,
                        gravity: -0.4,
                        shape: shapes::SMOKE,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-1.0, 1.0),
                        ..P::default()
                    });
                }
            }
            "dirt" => {
                let c = tint.unwrap_or(hex(0x7a6a4a));
                let back = dir.unwrap_or(Vec3::new(0.0, 0.6, -1.0)).normalize_or(Vec3::Y);
                for _ in 0..n.max(1) {
                    let k = self.range(0.75, 1.2);
                    if self.rnd() < 0.6 {
                        let v = (back + self.sphere() * 0.5).normalize_or(back) * self.range(2.0, 5.0) * sc;
                        self.push(P {
                            pos: pos + self.sphere() * 0.1,
                            vel: v,
                            life: self.range(0.4, 0.7),
                            size0: self.range(0.05, 0.1) * sc,
                            size1: 0.03 * sc,
                            curve: SizeCurve::Shrink,
                            c0: [c[0] * k, c[1] * k, c[2] * k, 1.0],
                            c1: [c[0] * k, c[1] * k, c[2] * k, 1.0],
                            gravity: 12.0,
                            shape: shapes::CUBE,
                            rot: self.range(0.0, 6.28),
                            spin: self.range(-10.0, 10.0),
                            floor: Some(pos.y - 0.1),
                            bounce: 0.2,
                            ..P::default()
                        });
                    } else {
                        let d = self.sphere();
                        self.push(P {
                            pos: pos + Vec3::new(d.x * 0.2, 0.1, d.z * 0.2),
                            vel: Vec3::new(d.x * 0.6, self.range(0.4, 1.0), d.z * 0.6) * sc + back * 0.8,
                            life: self.range(0.6, 1.0),
                            size0: self.range(0.2, 0.3) * sc,
                            size1: self.range(0.7, 1.0) * sc,
                            curve: SizeCurve::Grow,
                            c0: [c[0] * 1.3, c[1] * 1.3, c[2] * 1.3, 0.45],
                            c1: [c[0] * 1.4, c[1] * 1.4, c[2] * 1.4, 0.0],
                            drag: 2.0,
                            gravity: -0.2,
                            shape: shapes::SMOKE,
                            rot: self.range(0.0, 6.28),
                            ..P::default()
                        });
                    }
                }
            }
            "snow" => {
                for _ in 0..n.max(1) {
                    let off = Vec3::new(self.range(-25.0, 25.0), self.range(8.0, 14.0), self.range(-25.0, 25.0)) * sc;
                    self.push(P {
                        pos: pos + off,
                        vel: Vec3::new(0.0, -self.range(0.8, 1.4), 0.0),
                        life: 12.0,
                        size0: self.range(0.04, 0.08),
                        size1: self.range(0.04, 0.08),
                        c0: [1.0, 1.0, 1.0, 0.95],
                        c1: [1.0, 1.0, 1.0, 0.9],
                        em0: 0.3,
                        em1: 0.3,
                        wobble: 0.8,
                        shape: shapes::SOFT,
                        floor: Some(pos.y - 0.2),
                        bounce: 0.0,
                        ..P::default()
                    });
                }
            }
            "rain" => {
                let c = tint.unwrap_or([0.75, 0.82, 0.95]);
                for _ in 0..n.max(1) {
                    let off = Vec3::new(self.range(-20.0, 20.0), self.range(8.0, 16.0), self.range(-20.0, 20.0)) * sc;
                    self.push(P {
                        pos: pos + off,
                        vel: Vec3::new(1.0, -self.range(14.0, 18.0), 0.4),
                        life: 1.4,
                        size0: 0.025,
                        size1: 0.025,
                        c0: rgba(c, 0.45),
                        c1: rgba(c, 0.45),
                        shape: shapes::STREAK,
                        floor: Some(pos.y),
                        bounce: 0.0,
                        ..P::default()
                    });
                }
            }
            "leaves" => {
                let pal = [hex(0xe8862e), hex(0xd9532b), hex(0xf2c14e), hex(0x8fb339)];
                for i in 0..n.max(1) {
                    let off = Vec3::new(self.range(-12.0, 12.0), self.range(4.0, 9.0), self.range(-12.0, 12.0)) * sc;
                    let c = tint.unwrap_or(pal[(i as usize + (self.rnd() * 4.0) as usize) % 4]);
                    self.push(P {
                        pos: pos + off,
                        vel: Vec3::new(0.4, -self.range(0.6, 1.0), 0.2),
                        life: 9.0,
                        size0: 0.14,
                        size1: 0.14,
                        c0: rgba(c, 1.0),
                        c1: rgba(c, 1.0),
                        shape: shapes::SHARD,
                        rot: self.range(0.0, 6.28),
                        spin: self.range(-3.0, 3.0),
                        wobble: 1.6,
                        floor: Some(pos.y),
                        bounce: 0.0,
                        ..P::default()
                    });
                }
            }
            _ => {}
        }
    }

    pub fn update(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mut ems = std::mem::take(&mut self.emitters);
        for e in ems.iter_mut() {
            let rate = RATE_PRESETS.iter().find(|(n, _)| *n == e.preset).map(|x| x.1).unwrap_or(20.0);
            let sc = if e.opts.scale > 0.0 { e.opts.scale } else { 1.0 };
            e.acc += rate * sc.sqrt() * dt;
            let n = e.acc.floor() as u32;
            if n > 0 {
                e.acc -= n as f32;
                let mut o = e.opts.clone();
                o.count = None;
                self.spawn(&e.preset.clone(), e.pos, &o, n);
            }
            e.remaining -= dt;
        }
        ems.retain(|e| e.remaining > 0.0);
        ems.append(&mut self.emitters);
        self.emitters = ems;

        let wind = self.wind;
        for p in self.parts.iter_mut() {
            p.age += dt;
            let k = (-p.drag * dt).exp();
            p.vel *= k;
            p.vel.y -= p.gravity * dt;
            if p.wobble > 0.0 {
                let t = p.age * 2.3 + p.seed;
                p.vel += Vec3::new(t.sin(), 0.0, (t * 1.3).cos()) * p.wobble * dt + wind * p.wobble * 0.3 * dt;
            }
            p.pos += (p.vel + p.drift) * dt;
            p.rot += p.spin * dt;
            if let Some(f) = p.floor {
                let half = p.size0 * 0.5;
                if p.pos.y < f + half && p.vel.y < 0.0 {
                    p.pos.y = f + half;
                    if p.bounce > 0.0 && p.vel.y < -1.0 {
                        p.vel.y = -p.vel.y * p.bounce;
                        p.vel.x *= 0.6;
                        p.vel.z *= 0.6;
                        p.spin *= 0.5;
                    } else {
                        p.vel = Vec3::ZERO;
                        p.spin = 0.0;
                        if p.shape == shapes::SOFT || p.shape == shapes::STREAK {
                            p.age = p.age.max(p.life - 0.15);
                        }
                    }
                }
            }
        }
        self.parts.retain(|p| p.age < p.life);
    }

    pub fn particles(&self, out: &mut Vec<Particle>) {
        for p in self.parts.iter() {
            let t = (p.age / p.life).clamp(0.0, 1.0);
            let s = match p.curve {
                SizeCurve::Linear => t,
                SizeCurve::Grow => 1.0 - (1.0 - t) * (1.0 - t),
                SizeCurve::Shrink => t * t,
                SizeCurve::Pop => {
                    let k = (t / 0.2).min(1.0);
                    let grow = 1.0 - (1.0 - k) * (1.0 - k);
                    let shrink = if t > 0.5 { ((t - 0.5) / 0.5).powi(2) } else { 0.0 };
                    let size = p.size0 * grow * (1.0 - shrink) + p.size1 * shrink;
                    let mut c = lerp4(p.c0, p.c1, t);
                    if p.shape == shapes::SMOKE {
                        c[3] *= 1.0 - t * t;
                    }
                    out.push(Particle { pos: p.pos.to_array(), vel: p.vel.to_array(), size, rot: p.rot, color: c, emissive: p.em0 + (p.em1 - p.em0) * t, shape: p.shape });
                    continue;
                }
                SizeCurve::Puff => {
                    let k = (t / 0.15).min(1.0);
                    (1.0 - (1.0 - k) * (1.0 - k)) * 0.35 + (1.0 - (1.0 - t).powi(3)) * 0.65
                }
            };
            let size = p.size0 + (p.size1 - p.size0) * s;
            let mut c = lerp4(p.c0, p.c1, t);
            let fade_in = (p.age / 0.06).min(1.0);
            if p.shape == shapes::SMOKE {
                let fi = (t / 0.15).min(1.0);
                let peak = if p.c0[3] > 0.0 { p.c0[3] } else { 0.6 };
                c[3] = peak * fi * (1.0 - t).powf(1.4);
            } else if p.shape == shapes::CUBE || p.shape == shapes::SHARD {
                c[3] = 1.0;
            } else {
                c[3] *= fade_in;
            }
            let size = if (p.shape == shapes::CUBE || p.shape == shapes::SHARD) && t > 0.8 { size * (1.0 - (t - 0.8) / 0.2) } else { size };
            out.push(Particle { pos: p.pos.to_array(), vel: p.vel.to_array(), size: size.max(0.0), rot: p.rot, color: c, emissive: p.em0 + (p.em1 - p.em0) * t, shape: p.shape });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_emits() {
        let mut fx = Fx::new(1);
        for name in Fx::preset_names() {
            assert!(fx.emit(name, Vec3::ZERO, &EmitOpts::default()), "{name}");
        }
        assert!(fx.count() > 100);
        for _ in 0..30 {
            fx.update(1.0 / 60.0);
        }
        let mut out = Vec::new();
        fx.particles(&mut out);
        assert!(!out.is_empty());
        assert!(out.iter().all(|p| p.size.is_finite() && p.color.iter().all(|c| c.is_finite())));
    }

    #[test]
    fn speed_lines_stay_below_the_horizon_and_out_of_the_middle() {
        let mut fx = Fx::new(3);
        let f = Vec3::new(0.0, -0.1, 1.0).normalize();
        let right = f.cross(Vec3::Y).normalize();
        let up = right.cross(f);
        for _ in 0..50 {
            fx.emit("speed_lines", Vec3::ZERO, &EmitOpts { dir: Some(f), ..Default::default() });
        }
        let mut out = Vec::new();
        fx.particles(&mut out);
        assert!(!out.is_empty());
        for p in &out {
            let pos = Vec3::from(p.pos);
            let half = p.size + Vec3::from(p.vel).length() * 0.045;
            for end in [pos, pos + f * half] {
                let z = end.dot(f) * LINES_TAN;
                assert!(end.y < 0.0 && end.dot(up) < 0.0, "above the horizon: {end}");
                assert!((end.dot(right) / z / LINES_ASPECT).abs() > 0.45, "in the middle: {end}");
            }
        }
    }

    #[test]
    fn emitters_run_and_stop() {
        let mut fx = Fx::new(2);
        let id = fx.start("fire", Vec3::ZERO, &EmitOpts::default(), 0.5).unwrap();
        for _ in 0..20 {
            fx.update(1.0 / 60.0);
        }
        assert!(fx.count() > 5);
        fx.stop(id);
        for _ in 0..200 {
            fx.update(1.0 / 60.0);
        }
        assert_eq!(fx.count(), 0);
    }
}
