use crate::ambient::{self, Ambient};
use crate::dsp::{coef, db, Compressor, DcBlock, Delay, Limiter, Reverb};
use crate::music::{self, MusicPlayer};
use crate::rng::{mix, Rng};
use crate::sfx::{self, SFX};
use crate::synth::Voice;
use crate::trims;
use playset_scene::AudioCmd;

pub const BLOCK: usize = 64;
pub const SFX_POOL: usize = 64;
pub const SFX_ACTIVE: usize = 32;
pub const MAX_LOOPS: usize = 16;

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub frames: u64,
    pub sfx_started: u64,
    pub sfx_stolen: u64,
    pub max_sfx_voices: usize,
    pub max_music_voices: usize,
    pub peak: f32,
    pub clipped: u64,
    pub limiter_min_gain: f32,
    pub unknown: u64,
    pub max_voice_start: f32,
    pub max_voice_end: f32,
    pub pre_limiter_peak: f32,
}

pub struct Mixer {
    pub sample_rate: u32,
    fs: f32,
    seed: u64,
    count: u64,
    voices: Vec<Voice>,
    sfx_trim: Vec<f32>,
    last_trigger: Vec<f64>,
    loops: Vec<Ambient>,
    music: Vec<MusicPlayer>,
    current_music: Option<(usize, i32, f32, u64)>,
    intensity: f32,
    rev: Reverb,
    dly: Delay,
    comp: Compressor,
    lim: Limiter,
    dc: [DcBlock; 2],
    master: f32,
    master_target: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    duck: f32,
    duck_depth: f32,
    duck_until: f64,
    duck_att: f32,
    duck_rel: f32,
    time: f64,
    pub stats: Stats,
    bus: Box<[[f32; BLOCK]; 6]>,
    pub dry_only: bool,
    overrides: Vec<(u8, String, f32)>,
    mix_overrides: Vec<(String, [f32; music::NT])>,
}

impl Mixer {
    pub fn new(sample_rate: u32) -> Self {
        let fs = sample_rate.max(8000) as f32;
        let sfx_trim = SFX.iter().map(|d| db(trims::sfx(d.name))).collect();
        let mut s = Mixer {
            sample_rate,
            fs,
            seed: 0x9A7_5E7,
            count: 0,
            voices: vec![Voice::idle(fs); SFX_POOL],
            sfx_trim,
            last_trigger: vec![-1.0; SFX.len()],
            loops: Vec::with_capacity(MAX_LOOPS),
            music: Vec::with_capacity(4),
            current_music: None,
            intensity: 0.8,
            rev: Reverb::new(fs),
            dly: Delay::new(fs),
            comp: Compressor::new(fs),
            lim: Limiter::new(fs),
            dc: [DcBlock::new(fs, 12.0); 2],
            master: 1.0,
            master_target: 1.0,
            sfx_volume: 1.0,
            music_volume: 0.85,
            duck: 1.0,
            duck_depth: 0.0,
            duck_until: -1.0,
            duck_att: coef(0.02, fs),
            duck_rel: coef(0.45, fs),
            time: 0.0,
            stats: Stats { limiter_min_gain: 1.0, ..Stats::default() },
            bus: Box::new([[0.0; BLOCK]; 6]),
            dry_only: false,
            overrides: Vec::new(),
            mix_overrides: Vec::new(),
        };
        s.dly.feedback = 0.32;
        s
    }

    pub fn sfx_names() -> &'static [&'static str] {
        static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        NAMES.get_or_init(|| SFX.iter().map(|d| d.name).collect())
    }

    pub fn loop_names() -> &'static [&'static str] {
        static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        NAMES.get_or_init(|| ambient::LOOPS.iter().map(|(n, _)| *n).collect())
    }

    pub fn music_styles() -> &'static [&'static str] {
        static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        NAMES.get_or_init(|| music::STYLES.iter().map(|s| s.name).chain(music::STINGERS.iter().copied()).collect())
    }

    pub fn set_trim(&mut self, kind: u8, name: &str, db_value: f32) {
        if kind == 0 {
            if let Some(i) = SFX.iter().position(|d| d.name == name) {
                self.sfx_trim[i] = db(db_value);
            }
        }
        self.overrides.retain(|(k, n, _)| !(*k == kind && n == name));
        self.overrides.push((kind, name.to_string(), db_value));
    }

    pub fn set_mix(&mut self, style: &str, mix: [f32; music::NT]) {
        self.mix_overrides.retain(|(n, _)| n != style);
        self.mix_overrides.push((style.to_string(), mix));
    }

    fn trim_for(&self, kind: u8, name: &str, default: f32) -> f32 {
        self.overrides.iter().find(|(k, n, _)| *k == kind && n == name).map(|(_, _, d)| *d).unwrap_or(default)
    }

    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn active_sfx(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    pub fn music_loop_secs(&self) -> Option<f32> {
        self.music.last().map(|m| m.loop_secs())
    }

    pub fn music_solo(&mut self, mask: u32) {
        for m in self.music.iter_mut() {
            m.solo = mask;
        }
    }

    pub fn handle(&mut self, cmd: &AudioCmd) {
        match cmd {
            AudioCmd::Sfx { name, volume, pitch, pan } => match sfx::index(name) {
                Some(i) => self.play_sfx(i, *volume, *pitch, *pan),
                None => {
                    if let Some(k) = ambient::kind_of(name) {
                        let id = 0xFFFF_0000 + self.count as u32 % 1000;
                        self.start_loop(id, k, *volume, if *pitch > 0.0 { *pitch } else { 1.0 });
                    } else {
                        self.stats.unknown += 1;
                    }
                }
            },
            AudioCmd::Music { style, bpm, key, seed } => self.play_music(style, *bpm, key, *seed),
            AudioCmd::MusicIntensity(x) => {
                self.intensity = x.clamp(0.0, 1.0);
                for m in self.music.iter_mut() {
                    m.set_intensity(self.intensity);
                }
            }
            AudioCmd::StopMusic => {
                for m in self.music.iter_mut() {
                    m.fade_out(1.5);
                }
                self.current_music = None;
            }
            AudioCmd::LoopStart { id, name, volume, pitch } => {
                if let Some(k) = ambient::kind_of(name) {
                    let p = if *pitch > 0.0 { *pitch } else { 1.0 };
                    if let Some(l) = self.loops.iter_mut().find(|l| l.id == *id && !l.finished()) {
                        if l.kind == k {
                            l.set(*volume, p);
                            return;
                        }
                        l.stop();
                        l.id = u32::MAX;
                    }
                    self.start_loop(*id, k, *volume, p);
                } else {
                    self.stats.unknown += 1;
                }
            }
            AudioCmd::LoopSet { id, volume, pitch } => {
                for l in self.loops.iter_mut().filter(|l| l.id == *id) {
                    l.set(*volume, if *pitch > 0.0 { *pitch } else { 1.0 });
                }
            }
            AudioCmd::LoopStop { id } => {
                for l in self.loops.iter_mut().filter(|l| l.id == *id) {
                    l.stop();
                }
            }
            AudioCmd::Master(v) => self.master_target = v.clamp(0.0, 2.0),
        }
    }

    fn start_loop(&mut self, id: u32, k: ambient::Kind, vol: f32, pitch: f32) {
        self.loops.retain(|l| !l.finished());
        if self.loops.len() >= MAX_LOOPS {
            if let Some(l) = self.loops.iter_mut().find(|l| l.id >= 0xFFFF_0000) {
                l.stop();
            }
            if self.loops.len() >= MAX_LOOPS + 4 {
                return;
            }
        }
        self.count += 1;
        let seed = mix(self.seed, self.count ^ 0xA1B2);
        let nm = ambient::kind_name(k);
        let trim = db(self.trim_for(1, nm, trims::ambient(nm)));
        let mut a = Ambient::new(k, id, vol, pitch, self.fs, seed, trim);
        if id >= 0xFFFF_0000 {
            a.set(vol, pitch);
        }
        self.loops.push(a);
    }

    pub fn play_sfx(&mut self, idx: usize, volume: f32, pitch: f32, pan: f32) {
        let def = &SFX[idx];
        self.count += 1;
        let mut r = Rng::new(mix(self.seed, self.count.wrapping_mul(0x9E37) ^ idx as u64));
        let patch = (def.build)(&mut r);
        let mut vol = volume.max(0.0) * self.sfx_trim[idx];
        let since = self.time - self.last_trigger[idx];
        if since >= 0.0 && since < 0.06 {
            vol *= 0.75;
        }
        self.last_trigger[idx] = self.time;
        let pitch = if pitch > 0.0 { pitch.clamp(0.25, 4.0) } else { 1.0 };
        let same: Vec<usize> = (0..SFX_POOL).filter(|&i| self.voices[i].active && !self.voices[i].stopping() && self.voices[i].tag == idx as u32).collect();
        if same.len() >= def.max as usize {
            if let Some(&o) = same.iter().min_by_key(|&&i| self.voices[i].age) {
                self.voices[o].stop(0.01);
                self.stats.sfx_stolen += 1;
            }
        }
        let live = self.voices.iter().filter(|v| v.active && !v.stopping()).count();
        if live >= SFX_ACTIVE {
            let mut best = None;
            let mut bs = f32::MAX;
            for (i, v) in self.voices.iter().enumerate() {
                if v.active && !v.stopping() {
                    let p = SFX[v.tag as usize].prio as f32;
                    let s = p * 10.0 + v.level_hint() * 4.0 - v.time() * 0.5;
                    if s < bs {
                        bs = s;
                        best = Some(i);
                    }
                }
            }
            if let Some(i) = best {
                self.voices[i].stop(0.008);
                self.stats.sfx_stolen += 1;
            }
        }
        let slot = match self.voices.iter().position(|v| !v.active) {
            Some(i) => i,
            None => {
                let mut best = 0;
                let mut bk = f32::MAX;
                for (i, v) in self.voices.iter().enumerate() {
                    let k = if v.stopping() { v.kill } else { 10.0 + v.level_hint() };
                    if k < bk {
                        bk = k;
                        best = i;
                    }
                }
                self.stats.sfx_stolen += 1;
                best
            }
        };
        let seed = r.next_u64();
        let len = patch.length();
        let v = &mut self.voices[slot];
        v.start(patch, pitch, pitch, -1.0, vol, pan.clamp(-1.0, 1.0), seed);
        v.tag = idx as u32;
        v.age = self.count;
        self.stats.sfx_started += 1;
        if def.duck > 0.0 {
            self.duck_depth = self.duck_depth.max(def.duck * volume.clamp(0.0, 1.0));
            self.duck_until = self.duck_until.max(self.time + (len * 0.7) as f64);
        }
    }

    pub fn play_music(&mut self, style: &str, bpm: f32, key: &str, seed: u64) {
        let Some(si) = music::style_index(style) else {
            self.stats.unknown += 1;
            return;
        };
        let k = music::parse_key(key);
        let id = (si, k.unwrap_or(-1), bpm, seed);
        if self.current_music == Some(id) && self.music.iter().any(|m| !m.fading_out()) {
            return;
        }
        let stinger = si >= music::STYLES.len();
        for m in self.music.iter_mut() {
            m.fade_out(if stinger { 0.35 } else { 1.6 });
        }
        self.music.retain(|m| !m.done);
        if self.music.len() >= 3 {
            self.music.remove(0);
        }
        let nm = music::style_name(si);
        let trim = db(self.trim_for(2, nm, trims::music(nm)));
        let mix = self.mix_overrides.iter().find(|(n, _)| n == nm).map(|(_, m)| *m).unwrap_or_else(|| trims::mix(nm));
        let mut p = MusicPlayer::with_mix(si, k, bpm, seed, self.fs, if stinger { 1.0 } else { self.intensity }, trim, mix);
        p.fade_in(if stinger { 0.01 } else if self.music.is_empty() { 0.05 } else { 0.8 });
        self.dly.set_time(p.delay_secs());
        self.music.push(p);
        self.current_music = Some(id);
    }

    pub fn render(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(BLOCK);
            self.render_block(&mut out[done * 2..(done + n) * 2]);
            done += n;
        }
        if out.len() % 2 == 1 {
            let last = out.len() - 1;
            out[last] = 0.0;
        }
    }

    pub fn render_planar(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        let mut tmp = [0f32; BLOCK * 2];
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(BLOCK);
            self.render_block(&mut tmp[..n * 2]);
            for i in 0..n {
                left[done + i] = tmp[i * 2];
                right[done + i] = tmp[i * 2 + 1];
            }
            done += n;
        }
    }

    fn render_block(&mut self, out: &mut [f32]) {
        let n = out.len() / 2;
        let [sl, sr, ml, mr, rv, dl] = &mut *self.bus;
        for b in [&mut *sl, &mut *sr, &mut *ml, &mut *mr, &mut *rv, &mut *dl] {
            b[..n].fill(0.0);
        }
        let mut live = 0;
        for v in self.voices.iter_mut() {
            if v.active {
                let fresh = v.t == 0;
                v.render(&mut sl[..n], &mut sr[..n], &mut rv[..n], &mut dl[..n], 1.0);
                live += 1;
                if fresh {
                    self.stats.max_voice_start = self.stats.max_voice_start.max(v.first_abs);
                }
                if !v.active {
                    self.stats.max_voice_end = self.stats.max_voice_end.max(v.last_abs);
                }
            }
        }
        if live > self.stats.max_sfx_voices {
            self.stats.max_sfx_voices = live;
        }
        for l in self.loops.iter_mut() {
            l.render(&mut sl[..n], &mut sr[..n], &mut rv[..n]);
        }
        self.loops.retain(|l| !l.finished());
        let dur = n as f64 / self.fs as f64;
        let target = if self.time < self.duck_until { db(-self.duck_depth) } else { 1.0 };
        if self.time >= self.duck_until {
            self.duck_depth = 0.0;
        }
        let mut mv = 0;
        for m in self.music.iter_mut() {
            let g0 = self.music_volume;
            m.render(&mut ml[..n], &mut mr[..n], &mut rv[..n], &mut dl[..n], g0);
            mv += m.active_voices();
            self.stats.max_voice_start = self.stats.max_voice_start.max(m.max_start);
            self.stats.max_voice_end = self.stats.max_voice_end.max(m.max_end);
        }
        if mv > self.stats.max_music_voices {
            self.stats.max_music_voices = mv;
        }
        self.music.retain(|m| !m.done);
        let mc = coef(0.03, self.fs);
        let sv = self.sfx_volume;
        for i in 0..n {
            let c = if target < self.duck { self.duck_att } else { self.duck_rel };
            self.duck += (target - self.duck) * c;
            self.master += (self.master_target - self.master) * mc;
            let (wl, wr) = if self.dry_only { (0.0, 0.0) } else { self.rev.tick(rv[i]) };
            let (el, er) = if self.dry_only { (0.0, 0.0) } else { self.dly.tick(dl[i], dl[i]) };
            let l = sl[i] * sv + ml[i] * self.duck + wl + el * 0.5;
            let r = sr[i] * sv + mr[i] * self.duck + wr + er * 0.5;
            let l = self.dc[0].tick(l);
            let r = self.dc[1].tick(r);
            let g = self.comp.gain(l, r) * self.master;
            let pre = (l * g).abs().max((r * g).abs());
            if pre > self.stats.pre_limiter_peak {
                self.stats.pre_limiter_peak = pre;
            }
            let (l, r) = self.lim.tick(l * g, r * g);
            let lc = l.clamp(-0.999, 0.999);
            let rc = r.clamp(-0.999, 0.999);
            if lc != l || rc != r || !l.is_finite() || !r.is_finite() {
                self.stats.clipped += 1;
            }
            let a = lc.abs().max(rc.abs());
            if a > self.stats.peak {
                self.stats.peak = a;
            }
            out[i * 2] = if lc.is_finite() { lc } else { 0.0 };
            out[i * 2 + 1] = if rc.is_finite() { rc } else { 0.0 };
        }
        if self.lim.min_gain < self.stats.limiter_min_gain {
            self.stats.limiter_min_gain = self.lim.min_gain;
        }
        self.time += dur;
        self.stats.frames += n as u64;
    }
}
