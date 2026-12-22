use crate::dsp::{coef, pan_gains, sin_turns, soft_clip, Noise, OnePole, Svf};
use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Engine,
    Skid,
    Wind,
    Birds,
    Crickets,
    Waves,
    Fire,
    Rain,
}

pub static LOOPS: &[(&str, Kind)] = &[
    ("engine", Kind::Engine),
    ("skid", Kind::Skid),
    ("wind", Kind::Wind),
    ("birds", Kind::Birds),
    ("crickets", Kind::Crickets),
    ("waves", Kind::Waves),
    ("fire", Kind::Fire),
    ("rain", Kind::Rain),
];

pub static LOOP_ALIASES: &[(&str, &str)] = &[
    ("ocean", "waves"),
    ("sea", "waves"),
    ("ocean_waves", "waves"),
    ("motor", "engine"),
    ("car", "engine"),
    ("tires", "skid"),
    ("drift", "skid"),
    ("night", "crickets"),
    ("day", "birds"),
    ("forest", "birds"),
    ("campfire", "fire"),
    ("fire_crackle", "fire"),
    ("breeze", "wind"),
];

pub fn kind_of(name: &str) -> Option<Kind> {
    let n = name.trim();
    if let Some((_, k)) = LOOPS.iter().find(|(a, _)| a.eq_ignore_ascii_case(n)) {
        return Some(*k);
    }
    let (_, to) = LOOP_ALIASES.iter().find(|(a, _)| a.eq_ignore_ascii_case(n))?;
    LOOPS.iter().find(|(a, _)| a == to).map(|(_, k)| *k)
}

pub fn kind_name(k: Kind) -> &'static str {
    LOOPS.iter().find(|(_, x)| *x == k).map(|(n, _)| *n).unwrap_or("")
}

pub fn target_lufs(k: Kind) -> f32 {
    match k {
        Kind::Engine => -22.0,
        Kind::Skid => -23.0,
        Kind::Wind => -30.0,
        Kind::Birds => -31.0,
        Kind::Crickets => -32.0,
        Kind::Waves => -28.0,
        Kind::Fire => -29.0,
        Kind::Rain => -29.0,
    }
}

#[derive(Clone, Copy, Default)]
struct Chirp {
    t: f32,
    len: f32,
    f0: f32,
    f1: f32,
    ph: f32,
    amp: f32,
    gl: f32,
    gr: f32,
    trill: f32,
    trill_depth: f32,
    on: bool,
}

#[derive(Clone, Copy, Default)]
struct Wander {
    v: f32,
    target: f32,
    t: f32,
    period: f32,
}

impl Wander {
    fn tick(&mut self, rng: &mut Rng, dt: f32, lo: f32, hi: f32, pmin: f32, pmax: f32) -> f32 {
        self.t -= dt;
        if self.t <= 0.0 {
            self.target = rng.range(lo, hi);
            self.period = rng.range(pmin, pmax);
            self.t = self.period;
        }
        let c = (dt / self.period.max(0.01)).min(1.0) * 1.5;
        self.v += (self.target - self.v) * c.min(1.0);
        self.v
    }
}

pub struct Ambient {
    pub kind: Kind,
    pub id: u32,
    pub trim: f32,
    vol: f32,
    vol_t: f32,
    pitch: f32,
    pitch_t: f32,
    fade: f32,
    fade_t: f32,
    fade_c: f32,
    vc: f32,
    fs: f32,
    inv: f32,
    rng: Rng,
    nl: Noise,
    nr: Noise,
    f: [Svf; 6],
    op: [OnePole; 4],
    ph: [f32; 6],
    w: [Wander; 4],
    chirps: [Chirp; 8],
    timer: f32,
    timer2: f32,
    count: u32,
    time: f32,
    ctrl: u32,
}

impl Ambient {
    pub fn new(kind: Kind, id: u32, vol: f32, pitch: f32, fs: f32, seed: u64, trim: f32) -> Ambient {
        let mut a = Ambient {
            kind,
            id,
            trim,
            vol,
            vol_t: vol,
            pitch: pitch.max(0.05),
            pitch_t: pitch.max(0.05),
            fade: 0.0,
            fade_t: 1.0,
            fade_c: coef(0.08, fs),
            vc: coef(0.04, fs),
            fs,
            inv: 1.0 / fs,
            rng: Rng::new(seed),
            nl: Noise::new(seed ^ 0x11),
            nr: Noise::new(seed ^ 0x2222),
            f: [Svf::default(); 6],
            op: [OnePole::default(); 4],
            ph: [0.0, 0.25, 0.5, 0.125, 0.375, 0.625],
            w: [Wander::default(); 4],
            chirps: [Chirp::default(); 8],
            timer: 0.3,
            timer2: 0.1,
            count: 0,
            time: 0.0,
            ctrl: 0,
        };
        for w in a.w.iter_mut() {
            w.v = 0.5;
            w.target = 0.5;
        }
        a
    }

    pub fn set(&mut self, vol: f32, pitch: f32) {
        self.vol_t = vol.max(0.0);
        self.pitch_t = pitch.clamp(0.05, 8.0);
    }

    pub fn stop(&mut self) {
        self.fade_t = 0.0;
        self.fade_c = coef(0.12, self.fs);
    }

    pub fn finished(&self) -> bool {
        self.fade_t == 0.0 && self.fade < 1e-4
    }

    pub fn render(&mut self, l: &mut [f32], r: &mut [f32], rev: &mut [f32]) {
        let n = l.len();
        for i in 0..n {
            self.vol += (self.vol_t - self.vol) * self.vc;
            self.pitch += (self.pitch_t - self.pitch) * self.vc;
            self.fade += (self.fade_t - self.fade) * self.fade_c;
            let control = self.ctrl % 16 == 0;
            self.ctrl = self.ctrl.wrapping_add(1);
            let (a, b, s) = match self.kind {
                Kind::Engine => self.engine(control),
                Kind::Skid => self.skid(control),
                Kind::Wind => self.wind(control),
                Kind::Birds => self.birds(),
                Kind::Crickets => self.crickets(),
                Kind::Waves => self.waves(control),
                Kind::Fire => self.fire(control),
                Kind::Rain => self.rain(control),
            };
            let g = self.vol * self.fade * self.trim;
            l[i] += a * g;
            r[i] += b * g;
            rev[i] += (a + b) * 0.5 * g * s;
            self.time += self.inv;
        }
    }

    fn engine(&mut self, control: bool) -> (f32, f32, f32) {
        let p = self.pitch;
        let rpm_hz = 34.0 * p;
        let thr = self.vol.clamp(0.0, 1.5);
        if control {
            let jitter = 1.0 + 0.012 * self.w[0].tick(&mut self.rng, 16.0 * self.inv, -1.0, 1.0, 0.05, 0.15);
            self.ph[5] = jitter;
            let cut = 280.0 + 900.0 * p + 1400.0 * thr;
            self.f[0].set(cut, 1.1, self.fs);
            self.f[1].set(cut * 1.03, 1.1, self.fs);
            self.f[2].set(2200.0 + 600.0 * p, 0.9, self.fs);
        }
        let inc = rpm_hz * self.ph[5] * self.inv;
        self.ph[0] = (self.ph[0] + inc) % 1.0;
        self.ph[1] = (self.ph[1] + inc * 0.5) % 1.0;
        self.ph[2] = (self.ph[2] + inc * 2.0 * 1.003) % 1.0;
        let saw = 2.0 * self.ph[0] - 1.0 - crate::dsp::blep(self.ph[0], inc);
        let pulse = if self.ph[2] < 0.3 { 1.0 } else { -0.43 };
        let sub = sin_turns(self.ph[1]);
        let putt = 0.75 + 0.25 * sin_turns(self.ph[1] + 0.1);
        let noise = self.f[2].bp(self.nl.white()) * (0.15 + 0.25 * thr);
        let raw = (saw * 0.6 + pulse * 0.35) * putt + noise;
        let x = soft_clip(raw * 1.6);
        let a = self.f[0].lp(x) + sub * 0.45;
        let b = self.f[1].lp(x) + sub * 0.45;
        (a * 0.8, b * 0.8, 0.03)
    }

    fn skid(&mut self, control: bool) -> (f32, f32, f32) {
        let p = self.pitch;
        if control {
            let wob = self.w[0].tick(&mut self.rng, 16.0 * self.inv, -1.0, 1.0, 0.02, 0.07);
            let amp = self.w[1].tick(&mut self.rng, 16.0 * self.inv, 0.55, 1.0, 0.03, 0.1);
            self.ph[5] = amp;
            let c = 1700.0 * p * (1.0 + 0.12 * wob);
            self.f[0].set(c, 7.0, self.fs);
            self.f[1].set(c * 1.5, 5.0, self.fs);
            self.f[2].set(900.0, 0.7, self.fs);
            self.ph[4] = c * 1.25;
        }
        self.ph[0] = (self.ph[0] + self.ph[4] * self.inv) % 1.0;
        let w = self.nl.white();
        let squeal = self.f[0].bp(w) * 2.4 + self.f[1].bp(self.nr.white()) * 1.4;
        let tone = sin_turns(self.ph[0]) * 0.18;
        let rumble = self.f[2].lp(self.nr.pink()) * 0.35;
        let s = (squeal + tone) * self.ph[5] + rumble;
        (s, s * 0.95, 0.05)
    }

    fn wind(&mut self, control: bool) -> (f32, f32, f32) {
        if control {
            let dt = 16.0 * self.inv;
            let c = self.w[0].tick(&mut self.rng, dt, 0.0, 1.0, 1.5, 5.0);
            let c2 = self.w[1].tick(&mut self.rng, dt, 0.0, 1.0, 1.2, 4.0);
            let g = self.w[2].tick(&mut self.rng, dt, 0.35, 1.0, 1.0, 3.5);
            let wh = self.w[3].tick(&mut self.rng, dt, 0.0, 1.0, 2.0, 6.0);
            let p = self.pitch;
            self.f[0].set((260.0 + 700.0 * c) * p, 1.6, self.fs);
            self.f[1].set((300.0 + 650.0 * c2) * p, 1.6, self.fs);
            self.f[2].set((1100.0 + 900.0 * wh) * p, 9.0, self.fs);
            self.ph[5] = g;
            self.ph[4] = (wh - 0.6).max(0.0) * 2.0;
        }
        let g = self.ph[5];
        let a = self.f[0].bp(self.nl.pink()) * 2.2 * g;
        let b = self.f[1].bp(self.nr.pink()) * 2.2 * g;
        let whistle = self.f[2].bp(self.nl.white()) * self.ph[4] * 0.5;
        (a + whistle * 0.7, b + whistle * 0.5, 0.2)
    }

    fn spawn_chirp(&mut self, f0: f32, f1: f32, len: f32, amp: f32, pan: f32, trill: f32, depth: f32) {
        if let Some(c) = self.chirps.iter_mut().find(|c| !c.on) {
            let (gl, gr) = pan_gains(pan);
            *c = Chirp { t: 0.0, len, f0, f1, ph: 0.0, amp, gl, gr, trill, trill_depth: depth, on: true };
        }
    }

    fn render_chirps(&mut self) -> (f32, f32) {
        let mut a = 0.0;
        let mut b = 0.0;
        let inv = self.inv;
        let p = self.pitch;
        for c in self.chirps.iter_mut() {
            if !c.on {
                continue;
            }
            let x = c.t / c.len;
            if x >= 1.0 {
                c.on = false;
                continue;
            }
            let env = sin_turns(x * 0.5).max(0.0);
            let env = env * env;
            let f = (c.f0 + (c.f1 - c.f0) * x) * p * (1.0 + c.trill_depth * sin_turns(c.t * c.trill));
            c.ph = (c.ph + f * inv) % 1.0;
            let s = sin_turns(c.ph) * env * c.amp;
            a += s * c.gl;
            b += s * c.gr;
            c.t += inv;
        }
        (a, b)
    }

    fn birds(&mut self) -> (f32, f32, f32) {
        self.timer -= self.inv;
        if self.timer <= 0.0 {
            if self.count == 0 {
                let species = self.rng.below(3);
                let pan = self.rng.bi() * 0.8;
                let amp = self.rng.range(0.25, 0.6);
                let notes = 2 + self.rng.below(5) as u32;
                self.count = notes;
                self.ph[3] = species as f32;
                self.ph[4] = pan;
                self.ph[5] = amp;
                self.ph[2] = self.rng.range(2600.0, 4200.0);
            }
            let species = self.ph[3] as usize;
            let base = self.ph[2] * self.rng.range(0.92, 1.08);
            let pan = self.ph[4];
            let amp = self.ph[5];
            let len = match species {
                0 => self.rng.range(0.05, 0.08),
                1 => self.rng.range(0.08, 0.12),
                _ => self.rng.range(0.12, 0.2),
            };
            match species {
                0 => self.spawn_chirp(base * 1.25, base * 0.8, len, amp, pan, 0.0, 0.0),
                1 => self.spawn_chirp(base * 0.8, base * 1.3, len, amp, pan, 0.0, 0.0),
                _ => self.spawn_chirp(base, base * 1.05, len, amp * 0.8, pan, 38.0, 0.06),
            }
            self.count -= 1;
            self.timer = if self.count > 0 {
                match species {
                    0 => self.rng.range(0.08, 0.12),
                    1 => self.rng.range(0.13, 0.2),
                    _ => self.rng.range(0.22, 0.3),
                }
            } else {
                self.rng.range(0.6, 3.2)
            };
        }
        let (a, b) = self.render_chirps();
        let air_l = self.f[0].lp(self.nl.pink());
        let air_r = self.f[1].lp(self.nr.pink());
        if self.ctrl < 2 {
            self.f[0].set(500.0, 0.7, self.fs);
            self.f[1].set(500.0, 0.7, self.fs);
        }
        (a + air_l * 0.05, b + air_r * 0.05, 0.25)
    }

    fn crickets(&mut self) -> (f32, f32, f32) {
        if self.ctrl < 2 {
            self.f[0].set(400.0, 0.7, self.fs);
            self.f[1].set(400.0, 0.7, self.fs);
            self.timer = 0.1;
            self.timer2 = 0.35;
            self.op[0].y = 4300.0;
            self.op[1].y = 4700.0;
        }
        let inv = self.inv;
        let mut out = [0f32; 2];
        for k in 0..2 {
            let timer = if k == 0 { &mut self.timer } else { &mut self.timer2 };
            *timer -= inv;
            if *timer <= 0.0 {
                let period = if k == 0 { self.rng.range(0.55, 0.75) } else { self.rng.range(0.7, 1.0) };
                *timer = period;
                self.ph[2 + k] = 0.0;
            }
            let t = self.ph[2 + k];
            self.ph[2 + k] += inv;
            let pulses = 3.0 + k as f32;
            let pulse_len = 0.017;
            let gap = 0.025;
            let idx = (t / gap).floor();
            let within = t - idx * gap;
            let env = if idx < pulses && within < pulse_len {
                let x = within / pulse_len;
                sin_turns(x * 0.5).max(0.0)
            } else {
                0.0
            };
            let f = self.op[k].y * self.pitch;
            self.ph[k] = (self.ph[k] + f * inv) % 1.0;
            let s = sin_turns(self.ph[k]) * env * (0.5 + 0.5 * sin_turns(self.ph[k] * 0.0 + t * 250.0));
            out[k] = s;
        }
        let air = self.f[0].lp(self.nl.pink()) * 0.12;
        let air2 = self.f[1].lp(self.nr.pink()) * 0.12;
        let (gl0, gr0) = (0.85, 0.45);
        let (gl1, gr1) = (0.4, 0.9);
        (out[0] * gl0 * 0.5 + out[1] * gl1 * 0.4 + air, out[0] * gr0 * 0.5 + out[1] * gr1 * 0.4 + air2, 0.3)
    }

    fn waves(&mut self, control: bool) -> (f32, f32, f32) {
        if control {
            let dt = 16.0 * self.inv;
            self.ph[0] += dt / self.ph[1].max(4.0);
            if self.ph[0] >= 1.0 {
                self.ph[0] -= 1.0;
                self.ph[1] = self.rng.range(6.0, 10.0) / self.pitch;
                self.ph[2] = self.rng.range(0.6, 1.0);
            }
            if self.ph[1] < 1.0 {
                self.ph[1] = 8.0;
                self.ph[2] = 0.8;
            }
            let x = self.ph[0];
            let swell = if x < 0.55 {
                let y = x / 0.55;
                y * y
            } else {
                let y = (x - 0.55) / 0.45;
                (1.0 - y) * (1.0 - y * 0.6)
            };
            let s = 0.15 + 0.85 * swell * self.ph[2];
            self.ph[5] = s;
            self.f[0].set(250.0 + 2200.0 * s * s, 0.6, self.fs);
            self.f[1].set(260.0 + 2100.0 * s * s, 0.6, self.fs);
            self.f[2].set(3500.0, 0.7, self.fs);
            self.f[3].set(3600.0, 0.7, self.fs);
        }
        let s = self.ph[5];
        let a = self.f[0].lp(self.nl.pink()) * (0.4 + 1.2 * s);
        let b = self.f[1].lp(self.nr.pink()) * (0.4 + 1.2 * s);
        let foam = (s - 0.6).max(0.0) * 1.6;
        let fa = self.f[2].hp(self.nl.white()) * foam * 0.35;
        let fb = self.f[3].hp(self.nr.white()) * foam * 0.35;
        (a + fa, b + fb, 0.15)
    }

    fn fire(&mut self, control: bool) -> (f32, f32, f32) {
        if control {
            let dt = 16.0 * self.inv;
            let m = self.w[0].tick(&mut self.rng, dt, 0.5, 1.0, 0.2, 0.8);
            self.ph[5] = m;
            self.f[0].set(380.0 * self.pitch, 0.8, self.fs);
            self.f[1].set(420.0 * self.pitch, 0.8, self.fs);
            self.f[2].set(2500.0, 0.7, self.fs);
            self.f[3].set(1200.0, 0.7, self.fs);
        }
        let roar_l = self.f[0].lp(self.nl.brown()) * 0.9 * self.ph[5];
        let roar_r = self.f[1].lp(self.nr.brown()) * 0.9 * self.ph[5];
        self.timer -= self.inv;
        if self.timer <= 0.0 {
            self.timer = -(self.rng.f32().max(1e-4)).ln() / 14.0;
            let big = self.rng.chance(0.12);
            self.ph[2] = if big { self.rng.range(0.6, 1.0) } else { self.rng.range(0.15, 0.5) };
            self.ph[3] = if big { 0.012 } else { self.rng.range(0.001, 0.004) };
            self.ph[4] = self.rng.bi() * 0.7;
            self.timer2 = 0.0;
            self.count = if big { 1 } else { 0 };
        }
        let mut c = 0.0;
        if self.ph[2] > 0.0 {
            self.timer2 += self.inv;
            let x = self.timer2 / self.ph[3];
            if x < 1.0 {
                let w = self.nl.white();
                let src = if self.count == 1 { self.f[3].bp(w) * 2.5 } else { self.f[2].hp(w) };
                c = src * self.ph[2] * (1.0 - x) * (1.0 - x);
            } else {
                self.ph[2] = 0.0;
            }
        }
        let (gl, gr) = pan_gains(self.ph[4]);
        (roar_l + c * gl * 1.4, roar_r + c * gr * 1.4, 0.1)
    }

    fn rain(&mut self, control: bool) -> (f32, f32, f32) {
        if control {
            self.f[0].set(900.0, 0.7, self.fs);
            self.f[1].set(950.0, 0.7, self.fs);
            self.f[2].set(7000.0 * self.pitch.min(1.5), 0.7, self.fs);
            self.f[3].set(7200.0 * self.pitch.min(1.5), 0.7, self.fs);
            self.f[4].set(3000.0, 2.0, self.fs);
        }
        let ha = self.f[0].hp(self.nl.white());
        let hb = self.f[1].hp(self.nr.white());
        let a = self.f[2].lp(ha) * 0.5;
        let b = self.f[3].lp(hb) * 0.5;
        self.timer -= self.inv;
        if self.timer <= 0.0 {
            self.timer = -(self.rng.f32().max(1e-4)).ln() / 40.0;
            self.ph[2] = self.rng.range(0.1, 0.5);
            self.ph[4] = self.rng.bi();
            self.timer2 = 0.0;
        }
        let mut d = 0.0;
        if self.ph[2] > 0.0 {
            self.timer2 += self.inv;
            let x = self.timer2 / 0.003;
            if x < 1.0 {
                d = self.f[4].bp(self.nl.white()) * self.ph[2] * (1.0 - x);
            } else {
                self.ph[2] = 0.0;
            }
        }
        let (gl, gr) = pan_gains(self.ph[4]);
        (a + d * gl, b + d * gr, 0.15)
    }
}
