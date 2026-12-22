use crate::sim::Obs;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Skill {
    Novice,
    Good,
    Expert,
}

impl Skill {
    pub const ALL: [Skill; 3] = [Skill::Novice, Skill::Good, Skill::Expert];
    pub fn name(self) -> &'static str {
        match self {
            Skill::Novice => "novice",
            Skill::Good => "good",
            Skill::Expert => "expert",
        }
    }
    pub fn parse(s: &str) -> Option<Skill> {
        match s {
            "novice" | "n" => Some(Skill::Novice),
            "good" | "g" => Some(Skill::Good),
            "expert" | "e" => Some(Skill::Expert),
            _ => None,
        }
    }
    pub fn params(self) -> SkillParams {
        match self {
            Skill::Novice => SkillParams { reaction_frames: 15, aim_noise_deg: 10.0, line_noise: 1.2, jump_error: 0.45, hesitate_per_s: 0.35, click_error: 0.035, decide_frames: 20, motor_frames: 8, sees_course: false, brake_late: 1.8, steer_sigma_deg: 9.0, gain: 1.6 },
            Skill::Good => SkillParams { reaction_frames: 8, aim_noise_deg: 4.0, line_noise: 0.5, jump_error: 0.2, hesitate_per_s: 0.08, click_error: 0.015, decide_frames: 10, motor_frames: 5, sees_course: true, brake_late: 1.2, steer_sigma_deg: 3.0, gain: 1.2 },
            Skill::Expert => SkillParams { reaction_frames: 3, aim_noise_deg: 1.0, line_noise: 0.1, jump_error: 0.05, hesitate_per_s: 0.0, click_error: 0.004, decide_frames: 4, motor_frames: 2, sees_course: true, brake_late: 1.0, steer_sigma_deg: 0.5, gain: 1.0 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkillParams {
    pub reaction_frames: usize,
    pub aim_noise_deg: f32,
    pub line_noise: f32,
    pub jump_error: f32,
    pub hesitate_per_s: f32,
    pub click_error: f32,
    pub decide_frames: u32,
    pub motor_frames: usize,
    pub sees_course: bool,
    pub brake_late: f32,
    pub steer_sigma_deg: f32,
    pub gain: f32,
}

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0xD1B5_4A32_D192_ED03))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
    pub fn normal(&mut self) -> f32 {
        let u = self.f32().max(1e-7);
        let v = self.f32();
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }
}

pub struct Wander {
    pub value: f32,
    pub sigma: f32,
    pub tau: f32,
}

impl Wander {
    pub fn new(sigma: f32, tau: f32) -> Wander {
        Wander { value: 0.0, sigma, tau }
    }
    pub fn step(&mut self, rng: &mut Rng, dt: f32) -> f32 {
        let a = (-dt / self.tau).exp();
        self.value = self.value * a + self.sigma * (1.0 - a * a).sqrt() * rng.normal();
        self.value
    }
}

pub struct Eyes {
    buf: VecDeque<Obs>,
    delay: usize,
}

impl Eyes {
    pub fn new(delay: usize) -> Eyes {
        Eyes { buf: VecDeque::with_capacity(delay + 2), delay }
    }
    pub fn see(&mut self, obs: Obs) -> &Obs {
        self.buf.push_back(obs);
        while self.buf.len() > self.delay + 1 {
            self.buf.pop_front();
        }
        self.buf.front().unwrap()
    }
    pub fn latest(&self) -> Option<&Obs> {
        self.buf.back()
    }
}
