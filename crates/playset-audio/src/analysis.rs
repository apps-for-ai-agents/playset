use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 3],
    z: [f64; 2],
}

impl Biquad {
    fn tick(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[1] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[2] * y;
        y
    }
}

fn k_weighting(fs: f64) -> [Biquad; 2] {
    let f0 = 1681.974450955533;
    let g = 3.999843853973347;
    let q = 0.7071752369554196;
    let k = (PI * f0 / fs).tan();
    let vh = 10f64.powf(g / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let pre = Biquad {
        b: [(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
        a: [1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    let f0 = 38.13547087602444;
    let q = 0.5003270373238773;
    let k = (PI * f0 / fs).tan();
    let d = 1.0 + k / q + k * k;
    let rlb = Biquad { b: [1.0, -2.0, 1.0], a: [1.0, 2.0 * (k * k - 1.0) / d, (1.0 - k / q + k * k) / d], z: [0.0; 2] };
    [pre, rlb]
}

fn block_powers(st: &[f32], fs: u32, win: f64, hop: f64) -> Vec<f64> {
    let n = st.len() / 2;
    let mut fl = k_weighting(fs as f64);
    let mut fr = k_weighting(fs as f64);
    let mut sq = Vec::with_capacity(n + 1);
    sq.push(0.0f64);
    let mut acc = 0.0f64;
    for i in 0..n {
        let l0 = fl[0].tick(st[i * 2] as f64);
        let l = fl[1].tick(l0);
        let r0 = fr[0].tick(st[i * 2 + 1] as f64);
        let r = fr[1].tick(r0);
        acc += l * l + r * r;
        sq.push(acc);
    }
    let w = (win * fs as f64) as usize;
    let h = ((hop * fs as f64) as usize).max(1);
    let mut out = Vec::new();
    if n == 0 {
        return out;
    }
    let mut s = 0usize;
    loop {
        let e = (s + w).min(n);
        let p = (sq[e] - sq[s]) / w as f64;
        out.push(p);
        if s + w >= n {
            break;
        }
        s += h;
    }
    out
}

fn lufs(p: f64) -> f64 {
    -0.691 + 10.0 * p.max(1e-20).log10()
}

pub fn momentary_max(st: &[f32], fs: u32) -> f32 {
    block_powers(st, fs, 0.4, 0.1).into_iter().map(lufs).fold(-200.0, f64::max) as f32
}

pub fn short_term_max(st: &[f32], fs: u32) -> f32 {
    block_powers(st, fs, 3.0, 0.1).into_iter().map(lufs).fold(-200.0, f64::max) as f32
}

pub fn integrated(st: &[f32], fs: u32) -> f32 {
    let b = block_powers(st, fs, 0.4, 0.1);
    let abs: Vec<f64> = b.into_iter().filter(|&p| lufs(p) > -70.0).collect();
    if abs.is_empty() {
        return -70.0;
    }
    let m = abs.iter().sum::<f64>() / abs.len() as f64;
    let gate = lufs(m) - 10.0;
    let rel: Vec<f64> = abs.into_iter().filter(|&p| lufs(p) > gate).collect();
    if rel.is_empty() {
        return -70.0;
    }
    lufs(rel.iter().sum::<f64>() / rel.len() as f64) as f32
}

pub fn peak(st: &[f32]) -> f32 {
    st.iter().fold(0.0f32, |a, &x| a.max(x.abs()))
}

pub fn dc(st: &[f32]) -> f32 {
    if st.is_empty() {
        return 0.0;
    }
    let s: f64 = st.iter().map(|&x| x as f64).sum();
    (s / st.len() as f64) as f32
}

pub fn active_dc(st: &[f32]) -> f32 {
    let n = st.len() / 2;
    let mut s = 0.0f64;
    let mut c = 0usize;
    for i in 0..n {
        let m = (st[i * 2] + st[i * 2 + 1]) * 0.5;
        if m.abs() > 1e-4 {
            s += m as f64;
            c += 1;
        }
    }
    if c == 0 {
        0.0
    } else {
        (s / c as f64) as f32
    }
}

pub fn duration_above(st: &[f32], fs: u32, db: f32) -> f32 {
    let th = 10f32.powf(db / 20.0) * peak(st);
    let n = st.len() / 2;
    let mut first = None;
    let mut last = 0;
    for i in 0..n {
        let a = st[i * 2].abs().max(st[i * 2 + 1].abs());
        if a > th {
            if first.is_none() {
                first = Some(i);
            }
            last = i;
        }
    }
    match first {
        Some(f) => (last - f) as f32 / fs as f32,
        None => 0.0,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Clicks {
    pub count: usize,
    pub worst: f32,
    pub worst_at: f32,
}

pub fn silence_clicks(st: &[f32], fs: u32) -> Clicks {
    let n = st.len() / 2;
    let quiet = (0.002 * fs as f32) as usize;
    let mut c = Clicks::default();
    for ch in 0..2 {
        let mut run = quiet;
        let mut prev = 0.0f32;
        for i in 0..n {
            let x = st[i * 2 + ch];
            let jump = (x - prev).abs();
            if run >= quiet && jump > 0.02 {
                c.count += 1;
                if jump > c.worst {
                    c.worst = jump;
                    c.worst_at = i as f32 / fs as f32;
                }
            }
            if prev.abs() > 0.02 && x.abs() < 1e-5 {
                let silent = (1..quiet.min(n - i)).all(|k| st[(i + k) * 2 + ch].abs() <= 1e-5);
                if silent {
                    c.count += 1;
                    if prev.abs() > c.worst {
                        c.worst = prev.abs();
                        c.worst_at = i as f32 / fs as f32;
                    }
                }
            }
            run = if x.abs() < 1e-4 { run + 1 } else { 0 };
            prev = x;
        }
    }
    c
}

pub fn max_step(st: &[f32]) -> f32 {
    let n = st.len() / 2;
    let mut m = 0.0f32;
    for ch in 0..2 {
        for i in 1..n {
            m = m.max((st[i * 2 + ch] - st[(i - 1) * 2 + ch]).abs());
        }
    }
    m
}

pub fn step_quantile(st: &[f32], q: f32) -> f32 {
    let n = st.len() / 2;
    let mut v: Vec<f32> = (1..n).map(|i| (st[i * 2] - st[(i - 1) * 2]).abs()).collect();
    if v.is_empty() {
        return 0.0;
    }
    let k = ((v.len() - 1) as f32 * q) as usize;
    v.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap());
    v[k]
}

pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let a = i + k;
                let b = a + len / 2;
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
            i += len;
        }
        len <<= 1;
    }
}

pub fn mono(st: &[f32]) -> Vec<f32> {
    st.chunks(2).map(|c| (c[0] + c.get(1).copied().unwrap_or(0.0)) * 0.5).collect()
}

pub struct Spectrum {
    pub frames: Vec<Vec<f32>>,
    pub nfft: usize,
    pub hop: usize,
    pub fs: u32,
}

pub fn stft(m: &[f32], fs: u32, nfft: usize, hop: usize) -> Spectrum {
    let win: Vec<f32> = (0..nfft).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / nfft as f32).cos()).collect();
    let mut frames = Vec::new();
    let mut s: isize = -(nfft as isize / 2);
    let mut re = vec![0f32; nfft];
    let mut im = vec![0f32; nfft];
    while (s as isize) < m.len() as isize {
        for i in 0..nfft {
            let k = s + i as isize;
            re[i] = if k >= 0 && (k as usize) < m.len() { m[k as usize] * win[i] } else { 0.0 };
            im[i] = 0.0;
        }
        fft(&mut re, &mut im);
        let mag: Vec<f32> = (0..nfft / 2).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() * (2.0 / nfft as f32 * 2.0)).collect();
        frames.push(mag);
        s += hop as isize;
    }
    Spectrum { frames, nfft, hop, fs }
}

pub fn centroid(sp: &Spectrum) -> f32 {
    let bin = sp.fs as f32 / sp.nfft as f32;
    let mut num = 0.0f64;
    let mut den = 0.0f64;
    for f in &sp.frames {
        for (i, &m) in f.iter().enumerate().skip(1) {
            let p = (m * m) as f64;
            num += p * (i as f32 * bin) as f64;
            den += p;
        }
    }
    if den <= 0.0 {
        0.0
    } else {
        (num / den) as f32
    }
}

pub fn band_fraction(sp: &Spectrum, lo: f32, hi: f32) -> f32 {
    let bin = sp.fs as f32 / sp.nfft as f32;
    let mut inb = 0.0f64;
    let mut all = 0.0f64;
    for f in &sp.frames {
        for (i, &m) in f.iter().enumerate().skip(1) {
            let p = (m * m) as f64;
            let fr = i as f32 * bin;
            if fr >= lo && fr < hi {
                inb += p;
            }
            all += p;
        }
    }
    if all <= 0.0 {
        0.0
    } else {
        (inb / all) as f32
    }
}

pub fn flatness(sp: &Spectrum, lo: f32, hi: f32) -> f32 {
    let bin = sp.fs as f32 / sp.nfft as f32;
    let b0 = ((lo / bin) as usize).max(1);
    let b1 = ((hi / bin) as usize).min(sp.nfft / 2);
    let mut best = (0.0f64, 0.0f32);
    for f in &sp.frames {
        let mut lg = 0.0f64;
        let mut ar = 0.0f64;
        let mut e = 0.0f64;
        for &m in &f[b0..b1] {
            let p = (m as f64 * m as f64).max(1e-20);
            lg += p.ln();
            ar += p;
            e += p;
        }
        let k = (b1 - b0) as f64;
        let fl = ((lg / k).exp() / (ar / k)) as f32;
        if e > best.0 {
            best = (e, fl);
        }
    }
    best.1
}

pub fn peak_track(sp: &Spectrum, lo: f32, hi: f32) -> Vec<(f32, f32)> {
    let bin = sp.fs as f32 / sp.nfft as f32;
    let b0 = ((lo / bin) as usize).max(1);
    let b1 = ((hi / bin) as usize).min(sp.nfft / 2 - 1);
    sp.frames
        .iter()
        .map(|f| {
            let mut bi = b0;
            let mut bm = 0.0f32;
            for (i, &m) in f.iter().enumerate().take(b1).skip(b0) {
                if m > bm {
                    bm = m;
                    bi = i;
                }
            }
            let (a, b, c) = (f[bi - 1].max(1e-12).ln(), f[bi].max(1e-12).ln(), f[bi + 1].max(1e-12).ln());
            let d = a - 2.0 * b + c;
            let off = if d.abs() > 1e-9 { 0.5 * (a - c) / d } else { 0.0 };
            ((bi as f32 + off.clamp(-0.5, 0.5)) * bin, bm)
        })
        .collect()
}

pub fn centroid_track(sp: &Spectrum) -> Vec<(f32, f32)> {
    let bin = sp.fs as f32 / sp.nfft as f32;
    sp.frames
        .iter()
        .map(|f| {
            let mut num = 0.0f64;
            let mut den = 0.0f64;
            for (i, &m) in f.iter().enumerate().skip(1) {
                let p = (m * m) as f64;
                num += p * (i as f32 * bin) as f64;
                den += p;
            }
            let c = if den > 0.0 { (num / den) as f32 } else { 0.0 };
            (c, (den.sqrt()) as f32)
        })
        .collect()
}

fn inferno(t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0) as f64;
    let c: [[f64; 3]; 7] = [
        [0.000_218_940_369_119_226_5, 0.001_651_004_631_001_012, -0.019_480_898_437_091_84],
        [0.106_513_419_485_611_6, 0.563_956_436_788_409_1, 3.932_712_388_889_277],
        [11.602_493_082_471_87, -3.972_853_965_665_698, -15.942_394_106_291_4],
        [-41.703_996_131_394_59, 17.436_398_882_053_13, 44.354_145_198_728_13],
        [77.162_935_699_427, -33.402_358_942_100_92, -81.807_309_257_389_93],
        [-71.319_428_244_992_14, 32.626_064_263_977_23, 73.209_519_858_032_02],
        [25.131_126_224_773_41, -12.242_668_952_385_67, -23.070_325_002_871_72],
    ];
    let mut out = [0u8; 3];
    for k in 0..3 {
        let mut v = c[6][k];
        for i in (0..6).rev() {
            v = c[i][k] + t * v;
        }
        out[k] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}

impl Image {
    pub fn new(w: usize, h: usize, c: [u8; 3]) -> Image {
        let mut rgb = vec![0u8; w * h * 3];
        for p in rgb.chunks_mut(3) {
            p.copy_from_slice(&c);
        }
        Image { w, h, rgb }
    }
    pub fn set(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < self.w && y < self.h {
            let i = (y * self.w + x) * 3;
            self.rgb[i..i + 3].copy_from_slice(&c);
        }
    }
}

pub fn spectrogram_image(st: &[f32], fs: u32, width: usize, spec_h: usize, wave_h: usize) -> Image {
    let m = mono(st);
    let nfft = 2048;
    let hop = (m.len() / width.max(1)).max(1);
    let sp = stft(&m, fs, nfft, hop);
    let w = sp.frames.len().min(width).max(1);
    let h = spec_h + wave_h + 2;
    let mut img = Image::new(w, h, [8, 8, 14]);
    let fmin = 30.0f32;
    let fmax = (fs as f32 * 0.5).min(20000.0);
    let bin = fs as f32 / nfft as f32;
    let mut maxm = 1e-9f32;
    for f in &sp.frames {
        for &v in f {
            maxm = maxm.max(v);
        }
    }
    let ref_db = 20.0 * maxm.max(1e-6).log10();
    let range = 90.0;
    for x in 0..w {
        let f = &sp.frames[x];
        for y in 0..spec_h {
            let r0 = (spec_h - 1 - y) as f32 / spec_h as f32;
            let r1 = (spec_h - y) as f32 / spec_h as f32;
            let f0 = fmin * (fmax / fmin).powf(r0);
            let f1 = fmin * (fmax / fmin).powf(r1);
            let b0 = ((f0 / bin) as usize).min(f.len() - 1);
            let b1 = ((f1 / bin).ceil() as usize).clamp(b0 + 1, f.len());
            let mut v = 0.0f32;
            for &q in &f[b0..b1] {
                v = v.max(q);
            }
            let d = 20.0 * v.max(1e-9).log10() - ref_db;
            let t = (d + range) / range;
            img.set(x, wave_h + 2 + y, inferno(t));
        }
    }
    let per = (m.len() as f32 / w as f32).max(1.0);
    let pk = peak(st).max(1e-6);
    for x in 0..w {
        let a = (x as f32 * per) as usize;
        let b = (((x + 1) as f32 * per) as usize).min(m.len());
        let mut hi = 0.0f32;
        for &s in &m[a.min(m.len())..b] {
            hi = hi.max(s.abs());
        }
        let hpx = ((hi / pk) * (wave_h as f32 - 1.0)) as usize;
        let mid = wave_h - 1;
        for y in 0..=hpx {
            img.set(x, mid - y, [120, 200, 255]);
        }
    }
    for (k, fr) in [100.0f32, 1000.0, 10000.0].iter().enumerate() {
        let r = (fr / fmin).ln() / (fmax / fmin).ln();
        let y = wave_h + 2 + spec_h - 1 - (r * spec_h as f32) as usize;
        for x in (0..w).step_by(4 + k) {
            img.set(x, y, [70, 70, 90]);
        }
    }
    img
}
