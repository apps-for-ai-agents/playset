use super::Image;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    pub mean_luma: f32,
    pub p05: f32,
    pub p50: f32,
    pub p95: f32,
    pub dark_fraction: f32,
    pub bright_fraction: f32,
    pub clipped_fraction: f32,
    pub mean_saturation: f32,
    pub flat_fraction: f32,
}

pub const DARK_LUMA: f32 = 0.06;
pub const BRIGHT_LUMA: f32 = 0.92;
const FLAT_STD: f32 = 1.5 / 255.0;

fn luma(p: &[u8]) -> f32 {
    (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0
}

pub fn frame_stats(img: &Image) -> FrameStats {
    let n = (img.w as usize * img.h as usize).min(img.rgba.len() / 4);
    if n == 0 {
        return FrameStats::default();
    }
    let mut hist = [0u32; 256];
    let (mut sum, mut sat, mut dark, mut bright, mut clipped) = (0f64, 0f64, 0u32, 0u32, 0u32);
    for p in img.rgba.chunks_exact(4).take(n) {
        let l = luma(p);
        sum += l as f64;
        hist[(l * 255.0 + 0.5).min(255.0) as usize] += 1;
        if l < DARK_LUMA {
            dark += 1;
        }
        if l > BRIGHT_LUMA {
            bright += 1;
        }
        if p[0] >= 254 || p[1] >= 254 || p[2] >= 254 {
            clipped += 1;
        }
        let mx = p[0].max(p[1]).max(p[2]) as f64;
        let mn = p[0].min(p[1]).min(p[2]) as f64;
        if mx > 0.0 {
            sat += (mx - mn) / mx;
        }
    }
    let pct = |q: f32| {
        let target = (q * n as f32).ceil().max(1.0) as u32;
        let mut acc = 0u32;
        for (i, &c) in hist.iter().enumerate() {
            acc += c;
            if acc >= target {
                return i as f32 / 255.0;
            }
        }
        1.0
    };
    let (bw, bh) = (img.w / 8, img.h / 8);
    let mut flat = 0u32;
    for by in 0..bh {
        for bx in 0..bw {
            let (mut s, mut s2) = (0f32, 0f32);
            for y in by * 8..by * 8 + 8 {
                for x in bx * 8..bx * 8 + 8 {
                    let i = (y as usize * img.w as usize + x as usize) * 4;
                    let l = luma(&img.rgba[i..i + 3]);
                    s += l;
                    s2 += l * l;
                }
            }
            let m = s / 64.0;
            let var = (s2 / 64.0 - m * m).max(0.0);
            if var.sqrt() < FLAT_STD {
                flat += 1;
            }
        }
    }
    let blocks = (bw * bh).max(1) as f32;
    FrameStats {
        mean_luma: (sum / n as f64) as f32,
        p05: pct(0.05),
        p50: pct(0.5),
        p95: pct(0.95),
        dark_fraction: dark as f32 / n as f32,
        bright_fraction: bright as f32 / n as f32,
        clipped_fraction: clipped as f32 / n as f32,
        mean_saturation: (sat / n as f64) as f32,
        flat_fraction: if bw * bh == 0 { 0.0 } else { flat as f32 / blocks },
    }
}

pub fn patch_median(img: &Image, points: &[(f32, f32)]) -> Option<f32> {
    let (w, h) = (img.w as i64, img.h as i64);
    let mut v: Vec<f32> = Vec::new();
    for &(fx, fy) in points {
        if !(0.0..1.0).contains(&fx) || !(0.0..1.0).contains(&fy) {
            continue;
        }
        let (cx, cy) = ((fx * w as f32) as i64, (fy * h as f32) as i64);
        let (mut sum, mut n) = (0.0, 0u32);
        for y in (cy - 2).max(0)..(cy + 3).min(h) {
            for x in (cx - 2).max(0)..(cx + 3).min(w) {
                let i = ((y * w + x) * 4) as usize;
                sum += luma(&img.rgba[i..i + 3]);
                n += 1;
            }
        }
        if n > 0 {
            v.push(sum / n as f32);
        }
    }
    if v.len() < 12 {
        return None;
    }
    v.sort_by(f32::total_cmp);
    Some(v[v.len() / 2])
}

fn differs(a: &[u8], b: &[u8], t: u8) -> bool {
    a[0].abs_diff(b[0]) > t || a[1].abs_diff(b[1]) > t || a[2].abs_diff(b[2]) > t
}

pub fn diff_fraction(a: &Image, b: &Image, threshold: u8) -> f32 {
    if a.w != b.w || a.h != b.h {
        return 1.0;
    }
    let n = a.rgba.len() / 4;
    if n == 0 {
        return 0.0;
    }
    let c = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).filter(|(p, q)| differs(p, q, threshold)).count();
    c as f32 / n as f32
}

pub fn masked_mean_luma(img: &Image, a: &Image, b: &Image, threshold: u8) -> Option<f32> {
    if a.w != b.w || a.h != b.h || img.w != a.w || img.h != a.h {
        return None;
    }
    let (mut sum, mut n) = (0f64, 0u32);
    for ((p, q), r) in a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).zip(img.rgba.chunks_exact(4)) {
        if differs(p, q, threshold) {
            sum += luma(r) as f64;
            n += 1;
        }
    }
    (n > 0).then(|| (sum / n as f64) as f32)
}

pub fn diff_bbox(a: &Image, b: &Image, threshold: u8) -> Option<(u32, u32, u32, u32)> {
    if a.w != b.w || a.h != b.h {
        return Some((0, 0, a.w.max(b.w), a.h.max(b.h)));
    }
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for y in 0..a.h {
        for x in 0..a.w {
            let i = (y as usize * a.w as usize + x as usize) * 4;
            if differs(&a.rgba[i..i + 3], &b.rgba[i..i + 3], threshold) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 == u32::MAX {
        None
    } else {
        Some((x0, y0, x1 - x0, y1 - y0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_white_and_split() {
        let k = frame_stats(&Image::filled(16, 16, [0, 0, 0, 255]));
        assert_eq!(k.mean_luma, 0.0);
        assert_eq!(k.dark_fraction, 1.0);
        assert_eq!(k.flat_fraction, 1.0);
        let w = frame_stats(&Image::filled(16, 16, [255, 255, 255, 255]));
        assert_eq!(w.clipped_fraction, 1.0);
        assert_eq!(w.bright_fraction, 1.0);
        assert!((w.p50 - 1.0).abs() < 1e-6);
        let mut im = Image::filled(16, 16, [0, 0, 0, 255]);
        im.fill_rect(0, 0, 16, 4, [255, 0, 0, 255]);
        let s = frame_stats(&im);
        assert!((s.dark_fraction - 0.75).abs() < 1e-6);
        assert!((s.mean_saturation - 0.25).abs() < 1e-6);
        assert!(s.p95 > 0.2 && s.p05 == 0.0);
    }

    #[test]
    fn diffs() {
        let a = Image::filled(10, 10, [50, 50, 50, 255]);
        let mut b = a.clone();
        assert_eq!(diff_fraction(&a, &b, 2), 0.0);
        assert_eq!(diff_bbox(&a, &b, 2), None);
        b.fill_rect(2, 3, 4, 2, [60, 50, 50, 255]);
        b.put(9, 9, [51, 50, 50, 255]);
        assert!((diff_fraction(&a, &b, 2) - 0.08).abs() < 1e-6);
        assert_eq!(diff_bbox(&a, &b, 2), Some((2, 3, 4, 2)));
        assert_eq!(diff_bbox(&a, &b, 0), Some((2, 3, 8, 7)));
    }
}
