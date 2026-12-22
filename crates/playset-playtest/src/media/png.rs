use super::Image;
use std::sync::OnceLock;

fn crc_table() -> &'static [u32; 256] {
    static T: OnceLock<[u32; 256]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0u32; 256];
        for (n, v) in t.iter_mut().enumerate() {
            let mut c = n as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            *v = c;
        }
        t
    })
}

pub(crate) fn crc32(data: &[u8]) -> u32 {
    let t = crc_table();
    let mut c = !0u32;
    for &b in data {
        c = t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let c = crc32(&out[start..]);
    out.extend_from_slice(&c.to_be_bytes());
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let pa = (p - a as i16).abs();
    let pb = (p - b as i16).abs();
    let pc = (p - c as i16).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn filter_row(kind: u8, cur: &[u8], prev: &[u8], bpp: usize, out: &mut [u8]) {
    for i in 0..cur.len() {
        let a = if i >= bpp { cur[i - bpp] } else { 0 };
        let b = prev[i];
        let c = if i >= bpp { prev[i - bpp] } else { 0 };
        let pred = match kind {
            0 => 0,
            1 => a,
            2 => b,
            3 => ((a as u16 + b as u16) / 2) as u8,
            _ => paeth(a, b, c),
        };
        out[i] = cur[i].wrapping_sub(pred);
    }
}

fn unfilter_row(kind: u8, cur: &mut [u8], prev: &[u8], bpp: usize) -> bool {
    for i in 0..cur.len() {
        let a = if i >= bpp { cur[i - bpp] } else { 0 };
        let b = prev[i];
        let c = if i >= bpp { prev[i - bpp] } else { 0 };
        let pred = match kind {
            0 => 0,
            1 => a,
            2 => b,
            3 => ((a as u16 + b as u16) / 2) as u8,
            4 => paeth(a, b, c),
            _ => return false,
        };
        cur[i] = cur[i].wrapping_add(pred);
    }
    true
}

pub fn encode_png(img: &Image) -> Vec<u8> {
    if img.w == 0 || img.h == 0 || img.rgba.len() < img.w as usize * img.h as usize * 4 {
        return encode_png(&Image::new(1, 1));
    }
    let (w, h) = (img.w as usize, img.h as usize);
    let opaque = img.rgba.chunks_exact(4).all(|p| p[3] == 255);
    let bpp = if opaque { 3 } else { 4 };
    let stride = w * bpp;
    let mut prev = vec![0u8; stride];
    let mut cur = vec![0u8; stride];
    let mut cand: Vec<Vec<u8>> = (0..5).map(|_| vec![0u8; stride]).collect();
    let mut raw = Vec::with_capacity((stride + 1) * h);
    for y in 0..h {
        let row = &img.rgba[y * w * 4..(y + 1) * w * 4];
        if opaque {
            for (d, s) in cur.chunks_exact_mut(3).zip(row.chunks_exact(4)) {
                d.copy_from_slice(&s[..3]);
            }
        } else {
            cur.copy_from_slice(row);
        }
        let mut best = 0usize;
        let mut best_cost = u64::MAX;
        for (k, c) in cand.iter_mut().enumerate() {
            filter_row(k as u8, &cur, &prev, bpp, c);
            let cost: u64 = c.iter().map(|&b| (b as i8).unsigned_abs() as u64).sum();
            if cost < best_cost {
                best_cost = cost;
                best = k;
            }
        }
        raw.push(best as u8);
        raw.extend_from_slice(&cand[best]);
        std::mem::swap(&mut prev, &mut cur);
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, if opaque { 2 } else { 6 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 7));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

pub fn decode_png(bytes: &[u8]) -> Option<Image> {
    if bytes.len() < 8 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut p = 8;
    let (mut w, mut h, mut depth, mut ctype, mut interlace) = (0usize, 0usize, 0u8, 0u8, 0u8);
    let mut plte: &[u8] = &[];
    let mut trns: &[u8] = &[];
    let mut idat = Vec::new();
    while p + 8 <= bytes.len() {
        let len = be32(&bytes[p..]) as usize;
        let kind = &bytes[p + 4..p + 8];
        let data = bytes.get(p + 8..p + 8 + len)?;
        match kind {
            b"IHDR" if len >= 13 => {
                w = be32(data) as usize;
                h = be32(&data[4..]) as usize;
                depth = data[8];
                ctype = data[9];
                interlace = data[12];
            }
            b"PLTE" => plte = data,
            b"tRNS" => trns = data,
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        p += 12 + len;
    }
    if w == 0 || h == 0 || depth != 8 || interlace != 0 {
        return None;
    }
    let ch = match ctype {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).ok()?;
    let stride = w * ch;
    if raw.len() < (stride + 1) * h {
        return None;
    }
    let mut out = Image::new(w as u32, h as u32);
    let mut prev = vec![0u8; stride];
    let mut cur = vec![0u8; stride];
    for y in 0..h {
        let r = &raw[y * (stride + 1)..(y + 1) * (stride + 1)];
        cur.copy_from_slice(&r[1..]);
        if !unfilter_row(r[0], &mut cur, &prev, ch) {
            return None;
        }
        let drow = &mut out.rgba[y * w * 4..(y + 1) * w * 4];
        for (x, d) in drow.chunks_exact_mut(4).enumerate() {
            let s = &cur[x * ch..x * ch + ch];
            let px = match ctype {
                0 => [s[0], s[0], s[0], 255],
                2 => [s[0], s[1], s[2], 255],
                3 => {
                    let i = s[0] as usize;
                    let c = plte.get(i * 3..i * 3 + 3)?;
                    [c[0], c[1], c[2], trns.get(i).copied().unwrap_or(255)]
                }
                4 => [s[0], s[0], s[0], s[1]],
                _ => [s[0], s[1], s[2], s[3]],
            };
            d.copy_from_slice(&px);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(w: u32, h: u32, alpha: bool, seed: u32) -> Image {
        let mut s = seed;
        let mut im = Image::new(w, h);
        for (i, px) in im.rgba.chunks_exact_mut(4).enumerate() {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let g = (i as u32 % w) * 255 / w;
            px[0] = (s >> 24) as u8;
            px[1] = g as u8;
            px[2] = (g as u8).wrapping_add((s >> 16) as u8 & 7);
            px[3] = if alpha { (s >> 8) as u8 } else { 255 };
        }
        im
    }

    #[test]
    fn crc_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn roundtrip_rgb_and_rgba() {
        for (alpha, seed) in [(false, 1), (true, 2)] {
            let im = noise(73, 41, alpha, seed);
            let png = encode_png(&im);
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(png[25], if alpha { 6 } else { 2 });
            let back = decode_png(&png).expect("decodes");
            assert_eq!(back, im);
        }
        let empty = encode_png(&Image::new(0, 0));
        assert_eq!(decode_png(&empty).unwrap().w, 1);
        assert!(decode_png(b"not a png").is_none());
    }
}
