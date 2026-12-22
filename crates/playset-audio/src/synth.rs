use crate::dsp::{blep, pan_gains, sin_turns, soft_clip, Noise, Svf};

pub const MAX_LAYERS: usize = 6;
pub const CTRL: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Sine,
    Tri,
    Saw,
    Square,
    White,
    Pink,
    Brown,
    Hold,
    Lfsr,
    LfsrShort,
    Metal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filt {
    Off,
    Lp,
    Hp,
    Bp,
}

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub wave: Wave,
    pub freq: f32,
    pub amp: f32,
    pub pan: f32,
    pub delay: f32,
    pub a: f32,
    pub h: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
    pub gate: f32,
    pub curve: u8,
    pub p_from: f32,
    pub p_to: f32,
    pub p_time: f32,
    pub p_curve: f32,
    pub steps: [(f32, f32); 6],
    pub nsteps: u8,
    pub retrig: f32,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vib_delay: f32,
    pub duty_from: f32,
    pub duty_to: f32,
    pub duty_time: f32,
    pub fm_ratio: f32,
    pub fm_from: f32,
    pub fm_to: f32,
    pub fm_time: f32,
    pub filt: Filt,
    pub cut_from: f32,
    pub cut_to: f32,
    pub cut_time: f32,
    pub cut_curve: f32,
    pub q: f32,
    pub key_track: bool,
    pub drive: f32,
    pub bits: f32,
    pub hold_rate: f32,
    pub trem_rate: f32,
    pub trem_depth: f32,
    pub unison: u8,
    pub detune: f32,
    pub width: f32,
}

impl Layer {
    pub fn new(wave: Wave, freq: f32) -> Layer {
        Layer {
            wave,
            freq,
            amp: 1.0,
            pan: 0.0,
            delay: 0.0,
            a: 0.002,
            h: 0.0,
            d: 0.1,
            s: 0.0,
            r: 0.05,
            gate: 0.1,
            curve: 2,
            p_from: 0.0,
            p_to: 0.0,
            p_time: 0.0,
            p_curve: 1.0,
            steps: [(0.0, 0.0); 6],
            nsteps: 0,
            retrig: 0.0,
            vib_rate: 0.0,
            vib_depth: 0.0,
            vib_delay: 0.0,
            duty_from: 0.5,
            duty_to: 0.5,
            duty_time: 0.0,
            fm_ratio: 0.0,
            fm_from: 0.0,
            fm_to: 0.0,
            fm_time: 0.0,
            filt: Filt::Off,
            cut_from: 20000.0,
            cut_to: 20000.0,
            cut_time: 0.0,
            cut_curve: 1.0,
            q: 0.707,
            key_track: false,
            drive: 0.0,
            bits: 0.0,
            hold_rate: 0.0,
            trem_rate: 0.0,
            trem_depth: 0.0,
            unison: 1,
            detune: 0.0,
            width: 0.0,
        }
    }
    pub fn sine(f: f32) -> Layer {
        Layer::new(Wave::Sine, f)
    }
    pub fn tri(f: f32) -> Layer {
        Layer::new(Wave::Tri, f)
    }
    pub fn saw(f: f32) -> Layer {
        Layer::new(Wave::Saw, f)
    }
    pub fn sq(f: f32) -> Layer {
        Layer::new(Wave::Square, f)
    }
    pub fn noise(w: Wave) -> Layer {
        Layer::new(w, 1000.0)
    }
    pub fn env(mut self, a: f32, d: f32, s: f32, r: f32) -> Layer {
        self.a = a;
        self.d = d;
        self.s = s;
        self.r = r;
        self.gate = a + self.h + d;
        self
    }
    pub fn hold(mut self, h: f32) -> Layer {
        self.h = h;
        self.gate = self.a + h + self.d;
        self
    }
    pub fn gate(mut self, g: f32) -> Layer {
        self.gate = g;
        self
    }
    pub fn perc(self, a: f32, d: f32) -> Layer {
        self.env(a, d, 0.0, 0.01)
    }
    pub fn curve(mut self, c: u8) -> Layer {
        self.curve = c;
        self
    }
    pub fn amp(mut self, a: f32) -> Layer {
        self.amp = a;
        self
    }
    pub fn pan(mut self, p: f32) -> Layer {
        self.pan = p;
        self
    }
    pub fn at(mut self, t: f32) -> Layer {
        self.delay = t;
        self
    }
    pub fn slide(mut self, from: f32, to: f32, time: f32, curve: f32) -> Layer {
        self.p_from = from;
        self.p_to = to;
        self.p_time = time;
        self.p_curve = curve;
        self
    }
    pub fn step(mut self, t: f32, semis: f32) -> Layer {
        if (self.nsteps as usize) < self.steps.len() {
            self.steps[self.nsteps as usize] = (t, semis);
            self.nsteps += 1;
        }
        self
    }
    pub fn retrig(mut self, period: f32) -> Layer {
        self.retrig = period;
        self
    }
    pub fn vib(mut self, rate: f32, depth: f32, delay: f32) -> Layer {
        self.vib_rate = rate;
        self.vib_depth = depth;
        self.vib_delay = delay;
        self
    }
    pub fn duty(mut self, from: f32, to: f32, time: f32) -> Layer {
        self.duty_from = from;
        self.duty_to = to;
        self.duty_time = time;
        self
    }
    pub fn fm(mut self, ratio: f32, from: f32, to: f32, time: f32) -> Layer {
        self.fm_ratio = ratio;
        self.fm_from = from;
        self.fm_to = to;
        self.fm_time = time;
        self
    }
    fn filter(mut self, f: Filt, from: f32, to: f32, time: f32, q: f32) -> Layer {
        self.filt = f;
        self.cut_from = from;
        self.cut_to = to;
        self.cut_time = time;
        self.q = q;
        self
    }
    pub fn lp(self, from: f32, to: f32, time: f32, q: f32) -> Layer {
        self.filter(Filt::Lp, from, to, time, q)
    }
    pub fn hp(self, from: f32, to: f32, time: f32, q: f32) -> Layer {
        self.filter(Filt::Hp, from, to, time, q)
    }
    pub fn bp(self, from: f32, to: f32, time: f32, q: f32) -> Layer {
        self.filter(Filt::Bp, from, to, time, q)
    }
    pub fn cut_curve(mut self, c: f32) -> Layer {
        self.cut_curve = c;
        self
    }
    pub fn track(mut self) -> Layer {
        self.key_track = true;
        self
    }
    pub fn drive(mut self, d: f32) -> Layer {
        self.drive = d;
        self
    }
    pub fn crush(mut self, bits: f32, rate: f32) -> Layer {
        self.bits = bits;
        self.hold_rate = rate;
        self
    }
    pub fn trem(mut self, rate: f32, depth: f32) -> Layer {
        self.trem_rate = rate;
        self.trem_depth = depth;
        self
    }
    pub fn unison(mut self, n: u8, cents: f32, width: f32) -> Layer {
        self.unison = n.clamp(1, 3);
        self.detune = cents;
        self.width = width;
        self
    }
    pub fn end_time(&self, gate: f32) -> f32 {
        self.delay + gate + self.r
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub layers: [Layer; MAX_LAYERS],
    pub n: u8,
    pub gain: f32,
    pub rev: f32,
    pub dly: f32,
    pub pan: f32,
}

impl Default for Patch {
    fn default() -> Self {
        Patch::new()
    }
}

impl Patch {
    pub fn new() -> Patch {
        Patch { layers: [Layer::sine(440.0); MAX_LAYERS], n: 0, gain: 1.0, rev: 0.0, dly: 0.0, pan: 0.0 }
    }
    pub fn with(mut self, l: Layer) -> Patch {
        if (self.n as usize) < MAX_LAYERS {
            self.layers[self.n as usize] = l;
            self.n += 1;
        }
        self
    }
    pub fn rev(mut self, r: f32) -> Patch {
        self.rev = r;
        self
    }
    pub fn dly(mut self, d: f32) -> Patch {
        self.dly = d;
        self
    }
    pub fn gain(mut self, g: f32) -> Patch {
        self.gain = g;
        self
    }
    pub fn length(&self) -> f32 {
        let mut t: f32 = 0.0;
        for l in &self.layers[..self.n as usize] {
            t = t.max(l.end_time(l.gate));
        }
        t
    }
    pub fn length_with_gate(&self, gate: f32) -> f32 {
        let mut t: f32 = 0.0;
        for l in &self.layers[..self.n as usize] {
            t = t.max(l.end_time(gate));
        }
        t
    }
}

#[derive(Clone, Copy, Debug)]
struct LayerState {
    ph: [f32; 3],
    inc: [f32; 3],
    mph: f32,
    minc: f32,
    fm_idx: f32,
    duty: f32,
    svf: [Svf; 2],
    noise: Noise,
    hold_v: f32,
    lfsr: u16,
    metal: [f32; 6],
    crush_ph: f32,
    crush_v: [f32; 2],
    crush_inc: f32,
    dc: [f32; 4],
    done: bool,
}

impl LayerState {
    fn new(seed: u64) -> LayerState {
        LayerState {
            ph: [0.0, 0.31, 0.67],
            inc: [0.0; 3],
            mph: 0.0,
            minc: 0.0,
            fm_idx: 0.0,
            duty: 0.5,
            svf: [Svf::default(); 2],
            noise: Noise::new(seed),
            hold_v: 0.0,
            lfsr: 1,
            metal: [0.0, 0.13, 0.29, 0.41, 0.57, 0.83],
            crush_ph: 0.0,
            crush_v: [0.0; 2],
            crush_inc: 0.0,
            dc: [0.0; 4],
            done: false,
        }
    }
}

const METAL: [f32; 6] = [1.0, 1.4827, 1.8003, 2.546, 2.6303, 3.8967];

#[inline]
fn pw(x: f32, c: u8) -> f32 {
    match c {
        0 | 1 => x,
        2 => x * x,
        3 => x * x * x,
        _ => {
            let y = x * x;
            y * y
        }
    }
}

#[inline]
fn shape(x: f32, c: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if c == 1.0 {
        x
    } else if c > 1.0 {
        1.0 - (1.0 - x).powf(c)
    } else {
        x.powf(1.0 / c.max(0.05))
    }
}

#[inline]
fn held_level(l: &Layer, t: f32) -> f32 {
    let a = l.a.max(0.0003);
    if t < a {
        t / a
    } else if t < a + l.h {
        1.0
    } else if l.d <= 0.0 {
        l.s
    } else {
        let x = (t - a - l.h) / l.d;
        if x < 1.0 {
            l.s + (1.0 - l.s) * pw(1.0 - x, l.curve)
        } else {
            l.s
        }
    }
}

#[inline]
fn env_level(l: &Layer, t: f32, gate: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    if t < gate {
        held_level(l, t)
    } else {
        let r = l.r.max(0.002);
        let x = (t - gate) / r;
        if x >= 1.0 {
            0.0
        } else {
            held_level(l, gate) * pw(1.0 - x, l.curve.max(1).min(2))
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub patch: Patch,
    st: [LayerState; MAX_LAYERS],
    pub t: u32,
    fs: f32,
    inv_fs: f32,
    pub fmul: f32,
    pub cmul: f32,
    pub gate: f32,
    pub vol: f32,
    gl: f32,
    gr: f32,
    pub kill: f32,
    kill_step: f32,
    pub active: bool,
    pub tag: u32,
    pub track: u8,
    pub age: u64,
    pub len: f32,
    pub drift: f32,
    pub peak: f32,
    pub first_abs: f32,
    pub last_abs: f32,
}

impl Voice {
    pub fn idle(fs: f32) -> Voice {
        Voice {
            patch: Patch::new(),
            st: [LayerState::new(0); MAX_LAYERS],
            t: 0,
            fs,
            inv_fs: 1.0 / fs,
            fmul: 1.0,
            cmul: 1.0,
            gate: -1.0,
            vol: 1.0,
            gl: 0.7,
            gr: 0.7,
            kill: 1.0,
            kill_step: 0.0,
            active: false,
            tag: 0,
            track: 0,
            age: 0,
            len: 0.0,
            drift: 1.0,
            peak: 0.0,
            first_abs: 0.0,
            last_abs: 0.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start(&mut self, patch: Patch, fmul: f32, cmul: f32, gate: f32, vol: f32, pan: f32, seed: u64) {
        self.patch = patch;
        for i in 0..MAX_LAYERS {
            self.st[i] = LayerState::new(crate::rng::mix(seed, i as u64));
        }
        self.t = 0;
        self.fmul = fmul;
        self.cmul = cmul;
        self.gate = gate;
        self.vol = vol * patch.gain;
        let (gl, gr) = pan_gains((pan + patch.pan).clamp(-1.0, 1.0));
        self.gl = gl;
        self.gr = gr;
        self.kill = 1.0;
        self.kill_step = 0.0;
        self.active = true;
        self.drift = 1.0;
        self.peak = 0.0;
        self.first_abs = 0.0;
        self.last_abs = 0.0;
        self.len = if gate >= 0.0 { patch.length_with_gate(gate) } else { patch.length() };
    }

    pub fn release(&mut self) {
        if self.active {
            let now = self.t as f32 * self.inv_fs;
            if self.gate < 0.0 || self.gate > now {
                self.gate = now;
                self.len = self.patch.length_with_gate(now);
            }
        }
    }

    pub fn stop(&mut self, secs: f32) {
        if self.active && self.kill_step == 0.0 {
            self.kill_step = 1.0 / (secs.max(0.001) * self.fs);
        }
    }

    pub fn stopping(&self) -> bool {
        self.kill_step > 0.0
    }

    pub fn time(&self) -> f32 {
        self.t as f32 * self.inv_fs
    }

    pub fn level_hint(&self) -> f32 {
        let t = self.time();
        let mut m: f32 = 0.0;
        for l in &self.patch.layers[..self.patch.n as usize] {
            let g = if self.gate >= 0.0 { self.gate } else { l.gate };
            m = m.max(env_level(l, t - l.delay, g) * l.amp);
        }
        m * self.vol * self.kill
    }

    pub fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32], rev: &mut [f32], dly: &mut [f32], gain: f32) {
        if !self.active {
            return;
        }
        let n = out_l.len();
        let mut bl = [0f32; 128];
        let mut br = [0f32; 128];
        let n = n.min(128);
        let mut any = false;
        for li in 0..self.patch.n as usize {
            if !self.st[li].done {
                self.render_layer(li, n, &mut bl, &mut br);
                any = true;
            }
        }
        let vol = self.vol * gain;
        let (gl, gr) = (self.gl * vol, self.gr * vol);
        let rs = self.patch.rev;
        let ds = self.patch.dly;
        let mut peak = self.peak;
        let mut a = 0.0f32;
        for i in 0..n {
            if self.kill_step > 0.0 {
                self.kill = (self.kill - self.kill_step).max(0.0);
            }
            let k = self.kill;
            let l = bl[i] * gl * k;
            let r = br[i] * gr * k;
            out_l[i] += l;
            out_r[i] += r;
            let m = (l + r) * 0.5;
            rev[i] += m * rs;
            dly[i] += m * ds;
            a = l.abs().max(r.abs());
            if a > peak {
                peak = a;
            }
            if self.t == 0 && i == 0 {
                self.first_abs = a / gain.max(1e-6);
            }
        }
        self.last_abs = a / gain.max(1e-6);
        self.peak = peak;
        self.t += n as u32;
        let now = self.t as f32 * self.inv_fs;
        if !any || now >= self.len + 0.002 || (self.kill_step > 0.0 && self.kill <= 0.0) {
            self.active = false;
        }
    }

    fn render_layer(&mut self, li: usize, n: usize, bl: &mut [f32; 128], br: &mut [f32; 128]) {
        let l = self.patch.layers[li];
        let fs = self.fs;
        let inv = self.inv_fs;
        let gate = if self.gate >= 0.0 { self.gate } else { l.gate };
        let t0 = self.t as f32 * inv - l.delay;
        let end = gate + l.r.max(0.002);
        if t0 >= end {
            self.st[li].done = true;
            return;
        }
        if t0 + n as f32 * inv < 0.0 {
            return;
        }
        let fmul = self.fmul * self.drift;
        let cm = if l.key_track { self.fmul } else { self.cmul };
        let st = &mut self.st[li];
        let uni = l.unison.max(1) as usize;
        let stereo = uni > 1;
        let (ul, ur) = pan_gains(l.pan);
        let fm_on = l.wave == Wave::Sine && (l.fm_from > 0.0 || l.fm_to > 0.0);
        let dcr = 1.0 - crate::dsp::TAU * 20.0 * inv;
        let mut i0 = 0;
        while i0 < n {
            let i1 = (i0 + CTRL).min(n);
            let tc = t0 + i0 as f32 * inv;
            if tc + (i1 - i0) as f32 * inv < 0.0 {
                i0 = i1;
                continue;
            }
            let tcc = tc.max(0.0);
            let tp = if l.retrig > 0.0 { tcc % l.retrig } else { tcc };
            let mut st_semi = if l.p_time > 0.0 {
                l.p_from + (l.p_to - l.p_from) * shape(tp / l.p_time, l.p_curve)
            } else {
                l.p_to
            };
            for k in 0..l.nsteps as usize {
                if tp >= l.steps[k].0 {
                    st_semi += l.steps[k].1;
                }
            }
            if l.vib_depth != 0.0 && tcc >= l.vib_delay {
                let ramp = ((tcc - l.vib_delay) / 0.15).min(1.0);
                st_semi += l.vib_depth * ramp * sin_turns(tcc * l.vib_rate);
            }
            let f = l.freq * fmul * (st_semi * (1.0 / 12.0)).exp2();
            let base_inc = (f * inv).min(0.49);
            for u in 0..uni {
                let det = match u {
                    0 => 0.0,
                    1 => -l.detune,
                    _ => l.detune,
                };
                st.inc[u] = (base_inc * (det * (1.0 / 1200.0)).exp2()).min(0.49);
            }
            st.minc = base_inc * l.fm_ratio;
            st.fm_idx = if l.fm_time > 0.0 {
                l.fm_from + (l.fm_to - l.fm_from) * shape(tcc / l.fm_time, 2.0)
            } else {
                l.fm_from
            };
            st.duty = if l.duty_time > 0.0 {
                l.duty_from + (l.duty_to - l.duty_from) * (tcc / l.duty_time).min(1.0)
            } else {
                l.duty_from
            }
            .clamp(0.02, 0.98);
            if l.filt != Filt::Off {
                let x = if l.cut_time > 0.0 { shape(tcc / l.cut_time, l.cut_curve) } else { 1.0 };
                let c0 = l.cut_from.max(1.0);
                let c1 = l.cut_to.max(1.0);
                let cut = c0 * (c1 / c0).powf(x) * cm;
                st.svf[0].set(cut, l.q, fs);
                if stereo {
                    st.svf[1].set(cut, l.q, fs);
                }
            }
            if l.hold_rate > 0.0 {
                st.crush_inc = (l.hold_rate * cm * inv).min(1.0);
            }
            for i in i0..i1 {
                let t = t0 + i as f32 * inv;
                if t < 0.0 {
                    continue;
                }
                let e = env_level(&l, t, gate);
                let mut sl;
                let mut sr = 0.0;
                if stereo {
                    let mut acc = [0f32; 3];
                    for (u, a) in acc.iter_mut().enumerate().take(uni) {
                        *a = osc(st, &l, u);
                    }
                    let w = l.width;
                    let c = acc[0];
                    sl = c * 0.7 + acc[1] * (0.5 + 0.5 * w) + acc[2] * (0.5 - 0.5 * w);
                    sr = c * 0.7 + acc[1] * (0.5 - 0.5 * w) + acc[2] * (0.5 + 0.5 * w);
                    sl *= 0.6;
                    sr *= 0.6;
                } else {
                    sl = osc(st, &l, 0);
                }
                if fm_on {
                    let y = sl - st.dc[0] + dcr * st.dc[1];
                    st.dc[0] = sl;
                    st.dc[1] = y;
                    sl = y;
                    if stereo {
                        let y2 = sr - st.dc[2] + dcr * st.dc[3];
                        st.dc[2] = sr;
                        st.dc[3] = y2;
                        sr = y2;
                    }
                }
                match l.filt {
                    Filt::Off => {}
                    Filt::Lp => {
                        sl = st.svf[0].lp(sl);
                        if stereo {
                            sr = st.svf[1].lp(sr);
                        }
                    }
                    Filt::Hp => {
                        sl = st.svf[0].hp(sl);
                        if stereo {
                            sr = st.svf[1].hp(sr);
                        }
                    }
                    Filt::Bp => {
                        sl = st.svf[0].bp(sl);
                        if stereo {
                            sr = st.svf[1].bp(sr);
                        }
                    }
                }
                if l.drive > 0.0 {
                    let g = 1.0 + l.drive;
                    let norm = 1.0 / soft_clip(g).max(0.3);
                    sl = soft_clip(sl * g) * norm;
                    if stereo {
                        sr = soft_clip(sr * g) * norm;
                    }
                }
                let mut a = e * l.amp;
                if l.trem_depth > 0.0 {
                    a *= 1.0 - l.trem_depth * (0.5 + 0.5 * sin_turns(t * l.trem_rate));
                }
                sl *= a;
                sr *= a;
                if l.hold_rate > 0.0 {
                    st.crush_ph += st.crush_inc;
                    if st.crush_ph >= 1.0 {
                        st.crush_ph -= 1.0;
                        st.crush_v = [sl, sr];
                    }
                    sl = st.crush_v[0];
                    sr = st.crush_v[1];
                }
                if l.bits > 0.0 {
                    let q = l.bits.exp2() * 0.5;
                    sl = (sl * q).round() / q;
                    sr = (sr * q).round() / q;
                }
                if stereo {
                    bl[i] += sl;
                    br[i] += sr;
                } else {
                    bl[i] += sl * ul * 1.414;
                    br[i] += sl * ur * 1.414;
                }
            }
            i0 = i1;
        }
    }
}

#[inline]
fn osc(st: &mut LayerState, l: &Layer, u: usize) -> f32 {
    let p = st.ph[u];
    let dt = st.inc[u];
    let mut np = p + dt;
    if np >= 1.0 {
        np -= 1.0;
    }
    st.ph[u] = np;
    match l.wave {
        Wave::Sine => {
            if st.fm_idx > 0.0 {
                if u == 0 {
                    st.mph += st.minc;
                    if st.mph >= 1.0 {
                        st.mph -= st.mph.floor();
                    }
                }
                let m = sin_turns(st.mph) * st.fm_idx * (1.0 / crate::dsp::TAU);
                sin_turns(p + m)
            } else {
                sin_turns(p)
            }
        }
        Wave::Tri => {
            let x = 4.0 * p;
            if p < 0.25 {
                x
            } else if p < 0.75 {
                2.0 - x
            } else {
                x - 4.0
            }
        }
        Wave::Saw => 2.0 * p - 1.0 - blep(p, dt),
        Wave::Square => {
            let d = st.duty;
            let mut v = if p < d { 1.0 } else { -1.0 };
            v += blep(p, dt);
            let q = p + 1.0 - d;
            v -= blep(q - q.floor(), dt);
            v - (2.0 * d - 1.0)
        }
        Wave::White => st.noise.white(),
        Wave::Pink => st.noise.pink(),
        Wave::Brown => st.noise.brown(),
        Wave::Hold => {
            if np < p || p == 0.0 {
                st.hold_v = st.noise.white();
            }
            st.hold_v
        }
        Wave::Lfsr | Wave::LfsrShort => {
            let mut cnt = 0;
            let mut acc = p + dt * 0.0;
            if u == 0 {
                st.mph += dt * 32.0;
                while st.mph >= 1.0 && cnt < 64 {
                    st.mph -= 1.0;
                    let tap = if l.wave == Wave::LfsrShort { 6 } else { 1 };
                    let bit = (st.lfsr ^ (st.lfsr >> tap)) & 1;
                    st.lfsr = (st.lfsr >> 1) | (bit << 14);
                    cnt += 1;
                }
                acc = if st.lfsr & 1 == 1 { 1.0 } else { -1.0 };
            }
            acc
        }
        Wave::Metal => {
            let mut s = 0.0;
            for (k, ph) in st.metal.iter_mut().enumerate() {
                *ph += dt * METAL[k];
                if *ph >= 1.0 {
                    *ph -= ph.floor();
                }
                s += if *ph < 0.5 { 1.0 } else { -1.0 };
            }
            s * (1.0 / 6.0)
        }
    }
}
