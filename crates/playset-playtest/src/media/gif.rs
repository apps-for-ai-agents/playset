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

fn changed_box(a: &[u8], b: &[u8], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..h {
        let (ra, rb) = (&a[y * w..(y + 1) * w], &b[y * w..(y + 1) * w]);
        if ra == rb {
            continue;
        }
        let l = ra.iter().zip(rb).position(|(p, q)| p != q).unwrap_or(0);
        let r = w - ra.iter().rev().zip(rb.iter().rev()).position(|(p, q)| p != q).unwrap_or(0);
        x0 = x0.min(l);
        x1 = x1.max(r);
        y0 = y0.min(y);
        y1 = y + 1;
    }
    if x0 == usize::MAX {
        None
    } else {
        Some((x0, y0, x1, y1))
    }
}

pub fn encode_gif(frames: &[Image], delay_cs: u16) -> Vec<u8> {
    encode_gif_delays(frames, &vec![delay_cs; frames.len()])
}

pub fn encode_gif_fps(frames: &[Image], fps: f32) -> Vec<u8> {
    let fps = if fps.is_finite() && fps > 0.0 { fps as f64 } else { 10.0 };
    let mut delays = Vec::with_capacity(frames.len());
    let mut prev = 0i64;
    for i in 0..frames.len() {
        let t = ((i + 1) as f64 * 100.0 / fps).round() as i64;
        delays.push((t - prev).clamp(2, 65535) as u16);
        prev = t;
    }
    encode_gif_delays(frames, &delays)
}

pub fn encode_gif_delays(frames: &[Image], delays: &[u16]) -> Vec<u8> {
    if frames.is_empty() {
        return encode_gif_delays(&[Image::filled(1, 1, [0, 0, 0, 255])], &[10]);
    }
    let (w, h) = (frames[0].w.max(1), frames[0].h.max(1));
    let frames: Vec<Cow<Image>> = frames.iter().map(|f| if f.w == w && f.h == h { Cow::Borrowed(f) } else { Cow::Owned(f.resize(w, h)) }).collect();
    let refs: Vec<&Image> = frames.iter().map(|f| f.as_ref()).collect();
    let pal = quantize(&refs, 255);
    let mut o = b"GIF89a".to_vec();
    le16(&mut o, w);
    le16(&mut o, h);
    o.extend_from_slice(&[0xF7, 0, 0]);
    for i in 0..256 {
        let c = pal.colors.get(i).copied().unwrap_or([0, 0, 0]);
        o.extend_from_slice(&c);
    }
    o.extend_from_slice(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00");
    let (wu, hu) = (w as usize, h as usize);
    let mut prev: Option<Vec<u8>> = None;
    for (k, f) in frames.iter().enumerate() {
        let idx = pal.map(f, true);
        let delay = delays.get(k).copied().unwrap_or(10);
        let (rect, px, transparent) = match &prev {
            None => ((0, 0, wu, hu), idx.clone(), false),
            Some(p) => match changed_box(p, &idx, wu, hu) {
                None => ((0, 0, 1, 1), vec![TRANSPARENT], true),
                Some((x0, y0, x1, y1)) => {
                    let mut px = Vec::with_capacity((x1 - x0) * (y1 - y0));
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let i = y * wu + x;
                            px.push(if p[i] == idx[i] { TRANSPARENT } else { idx[i] });
                        }
                    }
                    ((x0, y0, x1, y1), px, true)
                }
            },
        };
        o.extend_from_slice(&[0x21, 0xF9, 4, (1 << 2) | transparent as u8]);
        o.extend_from_slice(&delay.to_le_bytes());
        o.extend_from_slice(&[TRANSPARENT, 0, 0x2C]);
        let (x0, y0, x1, y1) = rect;
        for v in [x0, y0, x1 - x0, y1 - y0] {
            le16(&mut o, v as u32);
        }
        o.push(0);
        lzw(&mut o, &px);
        prev = Some(idx);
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
        pub palette: Vec<[u8; 3]>,
        pub canvases: Vec<Vec<u8>>,
        pub delays: Vec<u16>,
        pub looping: bool,
    }

    pub(crate) fn decode(g: &[u8]) -> Decoded {
        assert_eq!(&g[..6], b"GIF89a");
        let (w, h) = (rd16(g, 6), rd16(g, 8));
        assert_eq!(g[10] & 0x80, 0x80);
        let n = 2usize << (g[10] & 7);
        let palette: Vec<[u8; 3]> = (0..n).map(|i| [g[13 + i * 3], g[14 + i * 3], g[15 + i * 3]]).collect();
        let mut p = 13 + n * 3;
        let mut canvas = vec![0u8; w * h];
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
                    assert_eq!(g[p + 9], 0);
                    let min = g[p + 10];
                    p += 11;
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
                                canvas[(y0 + y) * w + x0 + x] = v;
                            }
                        }
                    }
                    canvases.push(canvas.clone());
                }
                0x3B => break,
                b => panic!("unexpected block 0x{b:02x} at {p}"),
            }
        }
        Decoded { w, h, palette, canvases, delays, looping }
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
    fn gif_frames_decode_to_palette_mapping() {
        let mut frames: Vec<Image> = (0..6).map(|i| test_scene(160, 90, i as f32 * 0.2)).collect();
        frames.push(frames[5].clone());
        let gif = encode_gif_fps(&frames, 15.0);
        let d = decode(&gif);
        assert_eq!((d.w, d.h), (160, 90));
        assert_eq!(d.canvases.len(), 7);
        assert!(d.looping);
        assert_eq!(d.delays.iter().map(|&x| x as u32).sum::<u32>(), 47);
        let refs: Vec<&Image> = frames.iter().collect();
        let pal = quantize(&refs, 255);
        assert_eq!(&d.palette[..pal.len()], &pal.colors[..]);
        for (f, c) in frames.iter().zip(&d.canvases) {
            assert_eq!(&pal.map(f, true), c);
        }
    }

    #[test]
    fn mixed_sizes_and_empty() {
        let a = Image::filled(20, 10, [255, 0, 0, 255]);
        let b = Image::filled(40, 20, [0, 0, 255, 255]);
        let d = decode(&encode_gif(&[a, b], 10));
        assert_eq!((d.w, d.h, d.canvases.len()), (20, 10, 2));
        assert_eq!(d.palette[d.canvases[1][0] as usize], [0, 0, 255]);
        let e = decode(&encode_gif(&[], 10));
        assert_eq!((e.w, e.h, e.canvases.len()), (1, 1, 1));
    }
}
