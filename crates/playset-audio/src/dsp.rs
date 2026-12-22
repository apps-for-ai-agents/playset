use std::f32::consts::{FRAC_PI_2, PI};

pub const TAU: f32 = PI * 2.0;

#[inline]
pub fn sin_turns(p: f32) -> f32 {
    let mut x = (p - (p + 0.5).floor()) * TAU;
    if x > FRAC_PI_2 {
        x = PI - x;
    } else if x < -FRAC_PI_2 {
        x = -PI - x;
    }
    let x2 = x * x;
    x * (1.0 + x2 * (-0.166_666_67 + x2 * (0.008_333_331 + x2 * (-0.000_198_409 + x2 * 2.752_556e-6))))
}

#[inline]
pub fn semis(s: f32) -> f32 {
    (s * (1.0 / 12.0)).exp2()
}

#[inline]
pub fn db(d: f32) -> f32 {
    (d * (std::f32::consts::LOG2_10 / 20.0)).exp2()
}

pub fn to_db(x: f32) -> f32 {
    20.0 * x.max(1e-12).log10()
}

#[inline]
pub fn midi_hz(m: f32) -> f32 {
    440.0 * ((m - 69.0) / 12.0).exp2()
}

#[inline]
pub fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[inline]
pub fn soft_clip(x: f32) -> f32 {
    if x > 3.0 {
        1.0
    } else if x < -3.0 {
        -1.0
    } else {
        x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
    }
}

#[inline]
pub fn pan_gains(p: f32) -> (f32, f32) {
    let a = (p.clamp(-1.0, 1.0) + 1.0) * 0.125;
    (sin_turns(a + 0.25), sin_turns(a))
}

#[inline]
pub fn coef(time: f32, fs: f32) -> f32 {
    if time <= 0.0 {
        1.0
    } else {
        1.0 - (-1.0 / (time * fs)).exp()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Svf {
    pub fn set(&mut self, fc: f32, q: f32, fs: f32) {
        let f = fc.clamp(8.0, fs * 0.45);
        let g = (PI * f / fs).tan();
        self.k = 1.0 / q.max(0.05);
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    #[inline]
    pub fn tick(&mut self, v0: f32) -> (f32, f32, f32) {
        let v3 = v0 - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1, v0 - self.k * v1 - v2)
    }
    #[inline]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.tick(x).0
    }
    #[inline]
    pub fn bp(&mut self, x: f32) -> f32 {
        self.tick(x).1
    }
    #[inline]
    pub fn hp(&mut self, x: f32) -> f32 {
        self.tick(x).2
    }
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Noise {
    s: u32,
    b: [f32; 7],
    brown: f32,
}

impl Noise {
    pub fn new(seed: u64) -> Noise {
        let s = (crate::rng::mix(seed, 77) as u32) | 1;
        Noise { s, b: [0.0; 7], brown: 0.0 }
    }
    #[inline]
    pub fn white(&mut self) -> f32 {
        let mut x = self.s;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.s = x;
        (x >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }
    #[inline]
    pub fn pink(&mut self) -> f32 {
        let w = self.white();
        let b = &mut self.b;
        b[0] = 0.99886 * b[0] + w * 0.055_517_9;
        b[1] = 0.99332 * b[1] + w * 0.075_075_9;
        b[2] = 0.969 * b[2] + w * 0.153_852;
        b[3] = 0.8665 * b[3] + w * 0.310_485_6;
        b[4] = 0.55 * b[4] + w * 0.532_952_2;
        b[5] = -0.7616 * b[5] - w * 0.016_898;
        let out = b[0] + b[1] + b[2] + b[3] + b[4] + b[5] + b[6] + w * 0.5362;
        b[6] = w * 0.115_926;
        out * 0.2
    }
    #[inline]
    pub fn brown(&mut self) -> f32 {
        let w = self.white();
        self.brown = (self.brown + 0.02 * w) / 1.02;
        self.brown * 3.5
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    pub y: f32,
}

impl OnePole {
    #[inline]
    pub fn lp(&mut self, x: f32, c: f32) -> f32 {
        self.y += (x - self.y) * c;
        self.y
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlock {
    x1: f32,
    y1: f32,
    r: f32,
}

impl DcBlock {
    pub fn new(fs: f32, hz: f32) -> DcBlock {
        DcBlock { x1: 0.0, y1: 0.0, r: 1.0 - TAU * hz / fs }
    }
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

pub struct DelayLine {
    buf: Vec<f32>,
    pos: usize,
}

impl DelayLine {
    pub fn new(len: usize) -> DelayLine {
        DelayLine { buf: vec![0.0; len.max(2)], pos: 0 }
    }
    #[inline]
    pub fn read(&self, d: usize) -> f32 {
        let n = self.buf.len();
        let d = d.min(n - 1);
        self.buf[(self.pos + n - d) % n]
    }
    #[inline]
    pub fn read_frac(&self, d: f32) -> f32 {
        let n = self.buf.len();
        let d = d.clamp(1.0, (n - 2) as f32);
        let i = d as usize;
        let f = d - i as f32;
        let a = self.buf[(self.pos + n - i) % n];
        let b = self.buf[(self.pos + n - i - 1) % n];
        a + (b - a) * f
    }
    #[inline]
    pub fn write(&mut self, x: f32) {
        self.pos += 1;
        if self.pos >= self.buf.len() {
            self.pos = 0;
        }
        self.buf[self.pos] = x;
    }
}

struct Allpass {
    line: DelayLine,
    d: usize,
    g: f32,
}

impl Allpass {
    fn new(d: usize, g: f32) -> Allpass {
        Allpass { line: DelayLine::new(d + 1), d, g }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let z = self.line.read(self.d);
        let w = x + self.g * z;
        self.line.write(w);
        z - self.g * w
    }
}

pub struct Reverb {
    lines: Vec<DelayLine>,
    lens: [usize; 8],
    gains: [f32; 8],
    damp: [OnePole; 8],
    damp_c: f32,
    diff: [Allpass; 4],
    pre: DelayLine,
    pre_d: usize,
    in_hp: Svf,
    fs: f32,
    pub rt60: f32,
}

impl Reverb {
    pub fn new(fs: f32) -> Reverb {
        let ms = [31.7f32, 37.3, 41.9, 47.1, 53.3, 59.9, 67.7, 73.1];
        let mut lens = [0usize; 8];
        for i in 0..8 {
            lens[i] = (ms[i] * 0.001 * fs) as usize;
        }
        let lines = lens.iter().map(|&l| DelayLine::new(l + 2)).collect();
        let ap = |m: f32, g: f32| Allpass::new((m * 0.001 * fs) as usize, g);
        let mut in_hp = Svf::default();
        in_hp.set(180.0, 0.7, fs);
        let mut r = Reverb {
            lines,
            lens,
            gains: [0.0; 8],
            damp: [OnePole::default(); 8],
            damp_c: 0.0,
            diff: [ap(4.77, 0.7), ap(3.59, 0.7), ap(12.73, 0.6), ap(9.31, 0.6)],
            pre: DelayLine::new((0.05 * fs) as usize + 2),
            pre_d: (0.018 * fs) as usize,
            in_hp,
            fs,
            rt60: 0.0,
        };
        r.set(1.8, 6500.0);
        r
    }
    pub fn set(&mut self, rt60: f32, damp_hz: f32) {
        self.rt60 = rt60;
        for i in 0..8 {
            let t = self.lens[i] as f32 / self.fs;
            self.gains[i] = db(-60.0 * t / rt60.max(0.1));
        }
        self.damp_c = 1.0 - (-TAU * damp_hz / self.fs).exp();
    }
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        self.pre.write(self.in_hp.hp(x));
        let mut d = self.pre.read(self.pre_d);
        for a in self.diff.iter_mut() {
            d = a.tick(d);
        }
        let mut v = [0f32; 8];
        for i in 0..8 {
            let y = self.lines[i].read(self.lens[i]);
            v[i] = self.damp[i].lp(y, self.damp_c) * self.gains[i];
        }
        let (l, r) = (
            v[0] - v[1] + v[2] - v[3] + v[4] - v[5] + v[6] - v[7],
            v[0] + v[1] - v[2] - v[3] + v[4] + v[5] - v[6] - v[7],
        );
        let mut h = v;
        let mut s = 1;
        while s < 8 {
            let mut i = 0;
            while i < 8 {
                for j in i..i + s {
                    let a = h[j];
                    let b = h[j + s];
                    h[j] = a + b;
                    h[j + s] = a - b;
                }
                i += s * 2;
            }
            s *= 2;
        }
        let norm = 0.353_553_4;
        for i in 0..8 {
            let inj = if i % 2 == 0 { d } else { -d };
            self.lines[i].write(h[i] * norm + inj * 0.35);
        }
        (l * 0.3, r * 0.3)
    }
}

pub struct Delay {
    l: DelayLine,
    r: DelayLine,
    time: f32,
    target: f32,
    pub feedback: f32,
    lp: [OnePole; 2],
    hp: [Svf; 2],
    fs: f32,
    tc: f32,
}

impl Delay {
    pub fn new(fs: f32) -> Delay {
        let n = (2.1 * fs) as usize;
        let mut hp = [Svf::default(); 2];
        for h in hp.iter_mut() {
            h.set(250.0, 0.7, fs);
        }
        Delay {
            l: DelayLine::new(n),
            r: DelayLine::new(n),
            time: 0.375 * fs,
            target: 0.375 * fs,
            feedback: 0.35,
            lp: [OnePole::default(); 2],
            hp,
            fs,
            tc: coef(0.25, fs),
        }
    }
    pub fn set_time(&mut self, secs: f32) {
        self.target = (secs.clamp(0.02, 2.0)) * self.fs;
    }
    #[inline]
    pub fn tick(&mut self, xl: f32, xr: f32) -> (f32, f32) {
        self.time += (self.target - self.time) * self.tc;
        let yl = self.l.read_frac(self.time);
        let yr = self.r.read_frac(self.time);
        let c = 0.45;
        let fl = self.hp[0].hp(self.lp[0].lp(yr, c));
        let fr = self.hp[1].hp(self.lp[1].lp(yl, c));
        self.l.write((xl + xr) * 0.5 + fl * self.feedback);
        self.r.write(fr * self.feedback);
        (yl, yr)
    }
}

pub struct Compressor {
    env: f32,
    att: f32,
    rel: f32,
    pub threshold_db: f32,
    pub ratio: f32,
    pub knee_db: f32,
    pub makeup_db: f32,
    pub gr_db: f32,
}

impl Compressor {
    pub fn new(fs: f32) -> Compressor {
        Compressor {
            env: 0.0,
            att: coef(0.004, fs),
            rel: coef(0.15, fs),
            threshold_db: -12.0,
            ratio: 2.5,
            knee_db: 8.0,
            makeup_db: 1.5,
            gr_db: 0.0,
        }
    }
    #[inline]
    pub fn gain(&mut self, l: f32, r: f32) -> f32 {
        let p = l.abs().max(r.abs());
        let c = if p > self.env { self.att } else { self.rel };
        self.env += (p - self.env) * c;
        let x = to_db(self.env);
        let over = x - self.threshold_db;
        let k = self.knee_db * 0.5;
        let red = if over <= -k {
            0.0
        } else if over >= k {
            over * (1.0 - 1.0 / self.ratio)
        } else {
            let o = over + k;
            (1.0 - 1.0 / self.ratio) * o * o / (4.0 * k)
        };
        self.gr_db = red;
        db(self.makeup_db - red)
    }
}

pub struct Limiter {
    w: usize,
    dl: Vec<f32>,
    dr: Vec<f32>,
    dq: Vec<(u64, f32)>,
    dq_head: usize,
    dq_len: usize,
    box_buf: Vec<f32>,
    box_sum: f64,
    held: f32,
    rel: f32,
    n: u64,
    pub ceiling: f32,
    pub min_gain: f32,
}

impl Limiter {
    pub fn new(fs: f32) -> Limiter {
        let w = ((0.0015 * fs) as usize).max(8);
        Limiter {
            w,
            dl: vec![0.0; w],
            dr: vec![0.0; w],
            dq: vec![(0, 1.0); w + 1],
            dq_head: 0,
            dq_len: 0,
            box_buf: vec![1.0; w],
            box_sum: w as f64,
            held: 1.0,
            rel: coef(0.08, fs),
            n: 0,
            ceiling: db(-1.0),
            min_gain: 1.0,
        }
    }
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let w = self.w;
        let p = l.abs().max(r.abs());
        let g = if p > self.ceiling { self.ceiling / p } else { 1.0 };
        let cap = self.dq.len();
        while self.dq_len > 0 {
            let back = (self.dq_head + self.dq_len - 1) % cap;
            if self.dq[back].1 >= g {
                self.dq_len -= 1;
            } else {
                break;
            }
        }
        let back = (self.dq_head + self.dq_len) % cap;
        self.dq[back] = (self.n, g);
        self.dq_len += 1;
        while self.dq[self.dq_head].0 + (w as u64) <= self.n {
            self.dq_head = (self.dq_head + 1) % cap;
            self.dq_len -= 1;
        }
        let m = self.dq[self.dq_head].1;
        self.held = if m < self.held { m } else { self.held + (m - self.held) * self.rel };
        let i = (self.n % w as u64) as usize;
        self.box_sum += self.held as f64 - self.box_buf[i] as f64;
        self.box_buf[i] = self.held;
        if i == 0 {
            self.box_sum = self.box_buf.iter().map(|&v| v as f64).sum();
        }
        let gain = ((self.box_sum / w as f64) as f32).min(1.0);
        let j = ((self.n + 1) % w as u64) as usize;
        let ol = self.dl[j];
        let or = self.dr[j];
        self.dl[i] = l;
        self.dr[i] = r;
        self.n += 1;
        if gain < self.min_gain {
            self.min_gain = gain;
        }
        (ol * gain, or * gain)
    }
}
