use super::quant::quantize;
use super::Image;
use std::borrow::Cow;

const TRANSPARENT: u8 = 255;
const MIN_BITS: u32 = 8;
const HASH_BITS: u32 = 14;

struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, code: u16, size: u32) {
        self.acc |= (code as u32) << self.n;
        self.n += size;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
}

pub(crate) fn lzw(o: &mut Vec<u8>, px: &[u8]) {
    let clear: u16 = 1 << MIN_BITS;
    let eoi = clear + 1;
    let mask = (1usize << HASH_BITS) - 1;
    let mut keys = vec![u32::MAX; 1 << HASH_BITS];
    let mut vals = vec![0u16; 1 << HASH_BITS];
    let mut b = Bits { out: Vec::with_capacity(px.len() / 2 + 16), acc: 0, n: 0 };
    let mut size = MIN_BITS + 1;
    let mut next = eoi + 1;
    b.put(clear, size);
    if let Some((&first, rest)) = px.split_first() {
        let mut cur = first as u16;
        for &p in rest {
            let key = ((cur as u32) << 8) | p as u32;
            let mut h = (key.wrapping_mul(0x9E37_79B1) >> (32 - HASH_BITS)) as usize;
            let found = loop {
                let k = keys[h];
                if k == key {
                    break Some(vals[h]);
                }
                if k == u32::MAX {
                    break None;
                }
                h = (h + 1) & mask;
            };
            if let Some(code) = found {
                cur = code;
                continue;
            }
            b.put(cur, size);
            if next < 4096 {
                keys[h] = key;
                vals[h] = next;
                if next == 1 << size {
                    size += 1;
                }
                next += 1;
            } else {
                b.put(clear, size);
                keys.fill(u32::MAX);
                size = MIN_BITS + 1;
                next = eoi + 1;
            }
            cur = p as u16;
        }
        b.put(cur, size);
        if next == 1 << size && size < 12 {
            size += 1;
        }
    }
    b.put(eoi, size);
    if b.n > 0 {
        b.out.push(b.acc as u8);
    }
    o.push(MIN_BITS as u8);
    for c in b.out.chunks(255) {
        o.push(c.len() as u8);
        o.extend_from_slice(c);
    }
    o.push(0);
}

fn le16(o: &mut Vec<u8>, v: u32) {
    o.extend_from_slice(&(v.min(65535) as u16).to_le_bytes());
}

pub const GIF_CAP: usize = 3 << 20;
pub const KEEP: [u8; 3] = [3, 8, 14];
pub const LIGHT_DITHER: f32 = 0.5;
const REFRESH: usize = 15;

#[derive(Clone, Debug, PartialEq)]
pub struct GifOut {
    pub bytes: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub frames: usize,
    pub keep: u8,
    pub note: String,
}

pub fn encode_gif(frames: &[Image], delay_cs: u16) -> Vec<u8> {
    encode_gif_delays(frames, &vec![delay_cs; frames.len()])
}

fn delays_for(n: usize, fps: f32) -> Vec<u16> {
    let fps = if fps.is_finite() && fps > 0.0 { fps as f64 } else { 10.0 };
    let mut delays = Vec::with_capacity(n);
    let mut prev = 0i64;
    for i in 0..n {
        let t = ((i + 1) as f64 * 100.0 / fps).round() as i64;
        delays.push((t - prev).clamp(2, 65535) as u16);
        prev = t;
    }
    delays
}

pub fn encode_gif_fps(frames: &[Image], fps: f32) -> Vec<u8> {
    encode_gif_delays(frames, &delays_for(frames.len(), fps))
}

pub fn encode_gif_delays(frames: &[Image], delays: &[u16]) -> Vec<u8> {
    encode(frames, delays, KEEP[0], LIGHT_DITHER)
}

pub fn encode_gif_capped(frames: &[Image], fps: f32, cap: usize) -> GifOut {
    let delays = delays_for(frames.len(), fps);
    let (w, h) = frames.first().map(|f| (f.w, f.h)).unwrap_or((1, 1));
    let mut last = None;
    for &keep in &KEEP {
        let bytes = encode(frames, &delays, keep, LIGHT_DITHER);
        let fits = bytes.len() <= cap;
        last = Some(GifOut { bytes, w, h, frames: frames.len(), keep, note: String::new() });
        if fits {
            break;
        }
    }
    let mut out = last.unwrap_or(GifOut { bytes: encode(&[], &[], KEEP[0], LIGHT_DITHER), w: 1, h: 1, frames: 1, keep: KEEP[0], note: String::new() });
    if out.bytes.len() <= cap || frames.len() < 2 {
        return out;
    }
    let keep = KEEP[KEEP.len() - 1];
    let half: Vec<Image> = frames.iter().step_by(2).cloned().collect();
    let hd: Vec<u16> = delays.chunks(2).map(|c| c.iter().sum()).collect();
    let mut note = format!("every second frame kept ({:.1} fps)", fps / 2.0);
    let mut bytes = encode(&half, &hd, keep, LIGHT_DITHER);
    let (mut sw, mut sh) = (w, h);
    for _ in 0..3 {
        if bytes.len() <= cap {
            break;
        }
        let k = ((cap as f64 / bytes.len() as f64).sqrt() * 0.95).clamp(0.4, 0.95);
        sw = ((sw as f64 * k).round() as u32).max(16);
        sh = ((sh as f64 * k).round() as u32).max(16);
        let small: Vec<Image> = half.iter().map(|f| f.resize(sw, sh)).collect();
        bytes = encode(&small, &hd, keep, LIGHT_DITHER);
        note = format!("every second frame kept ({:.1} fps), scaled to {sw}x{sh}", fps / 2.0);
    }
    out = GifOut { bytes, w: sw, h: sh, frames: half.len(), keep, note };
    out
}

fn encode(frames: &[Image], delays: &[u16], keep: u8, dither: f32) -> Vec<u8> {
    if frames.is_empty() {
        return encode(&[Image::filled(1, 1, [0, 0, 0, 255])], &[10], keep, dither);
    }
    let (w, h) = (frames[0].w.max(1), frames[0].h.max(1));
    let frames: Vec<Cow<Image>> = frames.iter().map(|f| if f.w == w && f.h == h { Cow::Borrowed(f) } else { Cow::Owned(f.resize(w, h)) }).collect();
    let mut o = b"GIF89a".to_vec();
    le16(&mut o, w);
    le16(&mut o, h);
    o.extend_from_slice(&[0xF7, 0, 0]);
    o.extend_from_slice(&[0u8; 768]);
    o.extend_from_slice(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00");
    let (wu, hu) = (w as usize, h as usize);
    let mut source: Vec<[u8; 3]> = vec![[0, 0, 0]; wu * hu];
    let mut first = true;
    for (k, f) in frames.iter().enumerate() {
        let delay = delays.get(k).copied().unwrap_or(10);
        let px = |i: usize| [f.rgba[i * 4], f.rgba[i * 4 + 1], f.rgba[i * 4 + 2]];
        let differs = |a: [u8; 3], b: [u8; 3], y: usize| {
            let t = if (y / 8) % REFRESH == k % REFRESH { 0 } else { keep };
            (0..3).any(|c| a[c].abs_diff(b[c]) > t)
        };
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
        let mut changed = vec![first; wu * hu];
        if first {
            (x0, y0, x1, y1) = (0, 0, wu, hu);
        } else {
            for y in 0..hu {
                for x in 0..wu {
                    let i = y * wu + x;
                    if differs(px(i), source[i], y) {
                        changed[i] = true;
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x + 1);
                        y1 = y1.max(y + 1);
                    }
                }
            }
        }
        o.extend_from_slice(&[0x21, 0xF9, 4, (1 << 2) | 1]);
        o.extend_from_slice(&delay.to_le_bytes());
        o.extend_from_slice(&[TRANSPARENT, 0, 0x2C]);
        if x0 == usize::MAX {
            for v in [0, 0, 1, 1] {
                le16(&mut o, v);
            }
            o.push(0);
            lzw(&mut o, &[TRANSPARENT]);
            continue;
        }
        let (x0, y0) = (x0 & !7, y0 & !7);
        let (rw, rh) = (x1 - x0, y1 - y0);
        let mut sample = Vec::new();
        let mut region = Image::new(rw as u32, rh as u32);
        for y in 0..rh {
            for x in 0..rw {
                let i = (y0 + y) * wu + x0 + x;
                let c = px(i);
                let j = (y * rw + x) * 4;
                region.rgba[j..j + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                if changed[i] {
                    sample.extend_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
        let n = sample.len() / 4;
        let pal = quantize(&[&Image::from_rgba(n as u32, 1, sample)], 255);
        let idx = pal.map_scaled(&region, dither);
        let mut out = Vec::with_capacity(rw * rh);
        for y in 0..rh {
            for x in 0..rw {
                let i = (y0 + y) * wu + x0 + x;
                if changed[i] {
                    let v = idx[y * rw + x];
                    out.push(v);
                    source[i] = px(i);
                } else {
                    out.push(TRANSPARENT);
                }
            }
        }
        for v in [x0, y0, rw, rh] {
            le16(&mut o, v as u32);
        }
        o.push(0x87);
        for i in 0..256 {
            o.extend_from_slice(&pal.colors.get(i).copied().unwrap_or([0, 0, 0]));
        }
        lzw(&mut o, &out);
        first = false;
    }
    o.push(0x3B);
    o
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::media::test_scene;

    fn rd16(g: &[u8], i: usize) -> usize {
        g[i] as usize | (g[i + 1] as usize) << 8
    }

    pub(crate) fn unlzw(min: u8, d: &[u8]) -> Vec<u8> {
        let clear = 1usize << min;
        let eoi = clear + 1;
        let mut table: Vec<Vec<u8>> = (0..clear).map(|i| vec![i as u8]).collect();
        table.push(vec![]);
        table.push(vec![]);
        let mut size = min as u32 + 1;
        let mut out = Vec::new();
        let mut prev: Option<usize> = None;
        let (mut acc, mut n, mut pos) = (0u32, 0u32, 0usize);
        loop {
            while n < size {
                if pos >= d.len() {
                    return out;
                }
                acc |= (d[pos] as u32) << n;
                pos += 1;
                n += 8;
            }
            let code = (acc & ((1 << size) - 1)) as usize;
            acc >>= size;
            n -= size;
            if code == clear {
                table.truncate(eoi + 1);
                size = min as u32 + 1;
                prev = None;
                continue;
            }
            if code == eoi {
                return out;
            }
            let entry = if code < table.len() {
                table[code].clone()
            } else {
                let p = &table[prev.expect("first code after clear must be literal")];
                let mut e = p.clone();
                e.push(p[0]);
                e
            };
            if let Some(p) = prev {
                if table.len() < 4096 {
                    let mut e = table[p].clone();
                    e.push(entry[0]);
                    table.push(e);
                }
            }
            if table.len() == (1 << size) && size < 12 {
                size += 1;
            }
            out.extend_from_slice(&entry);
            prev = Some(code);
        }
    }

    pub(crate) struct Decoded {
        pub w: usize,
        pub h: usize,
        pub canvases: Vec<Vec<[u8; 3]>>,
        pub delays: Vec<u16>,
        pub looping: bool,
    }

    fn table(g: &[u8], at: usize, packed: u8) -> (Vec<[u8; 3]>, usize) {
        if packed & 0x80 == 0 {
            return (Vec::new(), at);
        }
        let n = 2usize << (packed & 7);
        ((0..n).map(|i| [g[at + i * 3], g[at + i * 3 + 1], g[at + i * 3 + 2]]).collect(), at + n * 3)
    }

    pub(crate) fn decode(g: &[u8]) -> Decoded {
        assert_eq!(&g[..6], b"GIF89a");
        let (w, h) = (rd16(g, 6), rd16(g, 8));
        let (global, mut p) = table(g, 13, g[10]);
        let mut canvas = vec![[0u8; 3]; w * h];
        let mut canvases = Vec::new();
        let mut delays = Vec::new();
        let mut looping = false;
        let mut transp: Option<u8> = None;
        loop {
            match g[p] {
                0x21 => {
                    let label = g[p + 1];
                    if label == 0xF9 {
                        let packed = g[p + 3];
                        assert_eq!((packed >> 2) & 7, 1);
                        delays.push(rd16(g, p + 4) as u16);
                        transp = if packed & 1 != 0 { Some(g[p + 6]) } else { None };
                    }
                    if label == 0xFF && &g[p + 3..p + 14] == b"NETSCAPE2.0" {
                        looping = true;
                    }
                    p += 2;
                    while g[p] != 0 {
                        p += g[p] as usize + 1;
                    }
                    p += 1;
                }
                0x2C => {
                    let (x0, y0, fw, fh) = (rd16(g, p + 1), rd16(g, p + 3), rd16(g, p + 5), rd16(g, p + 7));
                    let (local, q) = table(g, p + 10, g[p + 9]);
                    let pal = if local.is_empty() { &global } else { &local };
                    let min = g[q];
                    p = q + 1;
                    let mut data = Vec::new();
                    while g[p] != 0 {
                        let l = g[p] as usize;
                        data.extend_from_slice(&g[p + 1..p + 1 + l]);
                        p += l + 1;
                    }
                    p += 1;
                    let px = unlzw(min, &data);
                    assert_eq!(px.len(), fw * fh);
                    for y in 0..fh {
                        for x in 0..fw {
                            let v = px[y * fw + x];
                            if Some(v) != transp {
                                canvas[(y0 + y) * w + x0 + x] = pal[v as usize];
                            }
                        }
                    }
                    canvases.push(canvas.clone());
                }
                0x3B => break,
                b => panic!("unexpected block 0x{b:02x} at {p}"),
            }
        }
        Decoded { w, h, canvases, delays, looping }
    }

    fn mean_err(f: &Image, c: &[[u8; 3]]) -> f64 {
        let s: f64 = f.rgba.chunks_exact(4).zip(c).map(|(p, q)| (0..3).map(|k| (p[k] as f64 - q[k] as f64).abs()).sum::<f64>() / 3.0).sum();
        s / c.len() as f64
    }

    #[test]
    fn lzw_roundtrip_with_table_resets() {
        let mut s = 7u32;
        let px: Vec<u8> = (0..300_000)
            .map(|i| {
                s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                if i % 3000 < 1500 {
                    (i / 97 % 256) as u8
                } else {
                    (s >> 16) as u8
                }
            })
            .collect();
        let mut o = Vec::new();
        lzw(&mut o, &px);
        let mut data = Vec::new();
        let mut p = 1;
        while o[p] != 0 {
            let l = o[p] as usize;
            data.extend_from_slice(&o[p + 1..p + 1 + l]);
            p += l + 1;
        }
        assert_eq!(unlzw(o[0], &data), px);
        let mut o = Vec::new();
        lzw(&mut o, &[]);
        let mut o2 = Vec::new();
        lzw(&mut o2, &[200]);
        assert_eq!(unlzw(8, &o2[2..o2.len() - 1]), vec![200]);
    }

    #[test]
    fn gif_frames_decode_close_to_the_source() {
        let mut frames: Vec<Image> = (0..6).map(|i| test_scene(160, 90, i as f32 * 0.2)).collect();
        frames.push(frames[5].clone());
        let gif = encode_gif_fps(&frames, 15.0);
        let d = decode(&gif);
        assert_eq!((d.w, d.h), (160, 90));
        assert_eq!(d.canvases.len(), 7);
        assert!(d.looping);
        assert_eq!(d.delays.iter().map(|&x| x as u32).sum::<u32>(), 47);
        for (f, c) in frames.iter().zip(&d.canvases) {
            let e = mean_err(f, c);
            assert!(e < 4.0, "mean error {e:.2}");
        }
        assert!(mean_err(&frames[6], &d.canvases[6]) <= mean_err(&frames[5], &d.canvases[5]) + 0.01);
    }

    #[test]
    fn capped_gif_fits() {
        let mut s = 1u32;
        let frames: Vec<Image> = (0..20)
            .map(|_| {
                let mut f = Image::new(120, 80);
                for p in f.rgba.chunks_exact_mut(4) {
                    s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    p.copy_from_slice(&[(s >> 16) as u8, (s >> 8) as u8, (s >> 24) as u8, 255]);
                }
                f
            })
            .collect();
        let full = encode_gif_capped(&frames, 10.0, usize::MAX);
        assert!(full.note.is_empty());
        let cap = full.bytes.len() / 4;
        let g = encode_gif_capped(&frames, 10.0, cap);
        assert!(g.bytes.len() <= cap, "{} > {cap}", g.bytes.len());
        assert!(!g.note.is_empty());
        let d = decode(&g.bytes);
        assert_eq!((d.w as u32, d.h as u32, d.canvases.len()), (g.w, g.h, g.frames));
    }

    #[test]
    fn mixed_sizes_and_empty() {
        let a = Image::filled(20, 10, [255, 0, 0, 255]);
        let b = Image::filled(40, 20, [0, 0, 255, 255]);
        let d = decode(&encode_gif(&[a, b], 10));
        assert_eq!((d.w, d.h, d.canvases.len()), (20, 10, 2));
        assert_eq!(d.canvases[1][0], [0, 0, 255]);
        let e = decode(&encode_gif(&[], 10));
        assert_eq!((e.w, e.h, e.canvases.len()), (1, 1, 1));
    }
}
