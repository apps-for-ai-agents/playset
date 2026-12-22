use super::image::{linear_to_srgb, srgb_to_linear_lut};
use super::Image;
use std::collections::HashSet;
use std::sync::Mutex;

const BAYER8: [u8; 64] = [
    0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17,
    57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21,
];

const CACHE_BITS: u32 = 6;
const CACHE_EMPTY: u16 = u16::MAX;
const SAMPLE_TARGET: usize = 1 << 20;
const KMEANS_PASSES: usize = 4;
const WEIGHT_POWER: f64 = 0.65;

pub(crate) fn oklab_from_linear(r: f32, g: f32, b: f32) -> [f32; 3] {
    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l, m, s) = (l.max(0.0).cbrt(), m.max(0.0).cbrt(), s.max(0.0).cbrt());
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

pub(crate) fn oklab_from_srgb8(c: [u8; 3]) -> [f32; 3] {
    let t = srgb_to_linear_lut();
    oklab_from_linear(t[c[0] as usize], t[c[1] as usize], t[c[2] as usize])
}

pub(crate) fn srgb8_from_oklab(lab: [f32; 3]) -> [u8; 3] {
    let l = lab[0] + 0.396_337_78 * lab[1] + 0.215_803_76 * lab[2];
    let m = lab[0] - 0.105_561_346 * lab[1] - 0.063_854_17 * lab[2];
    let s = lab[0] - 0.089_484_18 * lab[1] - 1.291_485_5 * lab[2];
    let (l, m, s) = (l * l * l, m * m * m, s * s * s);
    let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
    let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;
    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b)]
}

fn dist2(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let d0 = a[0] - b[0];
    let d1 = a[1] - b[1];
    let d2 = a[2] - b[2];
    d0 * d0 + d1 * d1 + d2 * d2
}

struct Search {
    lab: Vec<[f32; 3]>,
    order: Vec<usize>,
    keys: Vec<f32>,
}

impl Search {
    fn new(lab: &[[f32; 3]]) -> Search {
        let mut order: Vec<usize> = (0..lab.len()).collect();
        order.sort_by(|&a, &b| lab[a][0].total_cmp(&lab[b][0]).then(a.cmp(&b)));
        let keys = order.iter().map(|&i| lab[i][0]).collect();
        Search { lab: lab.to_vec(), order, keys }
    }

    fn nearest(&self, q: &[f32; 3]) -> usize {
        let n = self.order.len();
        if n == 0 {
            return 0;
        }
        let pos = self.keys.partition_point(|&k| k < q[0]);
        let mut best = f32::MAX;
        let mut bi = self.order[pos.min(n - 1)];
        let mut hi = pos;
        let mut lo = pos as isize - 1;
        loop {
            let mut moved = false;
            if hi < n {
                let dl = self.keys[hi] - q[0];
                if dl * dl < best {
                    let i = self.order[hi];
                    let d = dist2(q, &self.lab[i]);
                    if d < best {
                        best = d;
                        bi = i;
                    }
                    hi += 1;
                    moved = true;
                } else {
                    hi = n;
                }
            }
            if lo >= 0 {
                let dl = q[0] - self.keys[lo as usize];
                if dl * dl < best {
                    let i = self.order[lo as usize];
                    let d = dist2(q, &self.lab[i]);
                    if d < best {
                        best = d;
                        bi = i;
                    }
                    lo -= 1;
                    moved = true;
                } else {
                    lo = -1;
                }
            }
            if !moved {
                break;
            }
        }
        bi
    }
}

pub struct Palette {
    pub colors: Vec<[u8; 3]>,
    search: Search,
    dither: f32,
    cache: Mutex<Vec<u16>>,
}

impl std::fmt::Debug for Palette {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Palette").field("colors", &self.colors.len()).field("dither", &self.dither).finish()
    }
}

impl Palette {
    pub fn from_colors(colors: Vec<[u8; 3]>, exact: bool) -> Palette {
        let mut seen = HashSet::new();
        let mut uniq = Vec::with_capacity(colors.len());
        for c in colors {
            if seen.insert(c) {
                uniq.push(c);
            }
        }
        if uniq.is_empty() {
            uniq.push([0, 0, 0]);
        }
        let lab: Vec<[f32; 3]> = uniq.iter().map(|&c| oklab_from_srgb8(c)).collect();
        let dither = if exact || uniq.len() < 2 { 0.0 } else { dither_strength(&uniq) };
        Palette { colors: uniq, search: Search::new(&lab), dither, cache: Mutex::new(vec![CACHE_EMPTY; 1 << (3 * CACHE_BITS)]) }
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    pub fn dither_strength(&self) -> f32 {
        self.dither
    }

    pub fn nearest(&self, c: [u8; 3]) -> u8 {
        self.search.nearest(&oklab_from_srgb8(c)) as u8
    }

    pub fn map(&self, img: &Image, dither: bool) -> Vec<u8> {
        self.map_scaled(img, if dither { 1.0 } else { 0.0 })
    }

    pub fn map_scaled(&self, img: &Image, strength: f32) -> Vec<u8> {
        let mut out = vec![0u8; img.w as usize * img.h as usize];
        let exact = self.dither == 0.0;
        let mut offs = [0i16; 64];
        if strength > 0.0 && !exact {
            for (o, &b) in offs.iter_mut().zip(BAYER8.iter()) {
                *o = (((b as f32 + 0.5) / 64.0 - 0.5) * self.dither * strength).round() as i16;
            }
        }
        let shift = 8 - CACHE_BITS;
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let mut exact_cache: std::collections::HashMap<[u8; 3], u8> = std::collections::HashMap::new();
        let w = img.w as usize;
        for (y, row) in img.rgba.chunks_exact(w.max(1) * 4).enumerate() {
            let orow = &mut out[y * w..(y + 1) * w];
            let brow = &offs[(y & 7) * 8..(y & 7) * 8 + 8];
            for (x, (o, p)) in orow.iter_mut().zip(row.chunks_exact(4)).enumerate() {
                if exact {
                    let c = [p[0], p[1], p[2]];
                    *o = *exact_cache.entry(c).or_insert_with(|| self.search.nearest(&oklab_from_srgb8(c)) as u8);
                    continue;
                }
                let d = brow[x & 7];
                let r = (p[0] as i16 + d).clamp(0, 255) as usize;
                let g = (p[1] as i16 + d).clamp(0, 255) as usize;
                let b = (p[2] as i16 + d).clamp(0, 255) as usize;
                let key = ((r >> shift) << (2 * CACHE_BITS)) | ((g >> shift) << CACHE_BITS) | (b >> shift);
                let mut v = cache[key];
                if v == CACHE_EMPTY {
                    let half = (1usize << shift) / 2;
                    let c = [((r >> shift) << shift | half).min(255) as u8, ((g >> shift) << shift | half).min(255) as u8, ((b >> shift) << shift | half).min(255) as u8];
                    v = self.search.nearest(&oklab_from_srgb8(c)) as u16;
                    cache[key] = v;
                }
                *o = v as u8;
            }
        }
        out
    }
}

fn dither_strength(colors: &[[u8; 3]]) -> f32 {
    let mut nn: Vec<f32> = colors
        .iter()
        .enumerate()
        .map(|(i, a)| {
            colors
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, b)| {
                    let d: f32 = (0..3).map(|k| (a[k] as f32 - b[k] as f32).powi(2)).sum();
                    d.sqrt()
                })
                .fold(f32::MAX, f32::min)
        })
        .collect();
    nn.sort_by(|a, b| a.total_cmp(b));
    let med = nn[nn.len() / 2];
    (med * 0.9).clamp(3.0, 12.0)
}

struct Entry {
    lab: [f32; 3],
    w: f64,
}

fn exact_colors(frames: &[&Image], max: usize) -> Option<Vec<[u8; 3]>> {
    let mut seen = HashSet::new();
    let mut list = Vec::new();
    for f in frames {
        for p in f.rgba.chunks_exact(4) {
            let c = [p[0], p[1], p[2]];
            if seen.insert(c) {
                list.push(c);
                if list.len() > max {
                    return None;
                }
            }
        }
    }
    Some(list)
}

fn histogram(frames: &[&Image]) -> Vec<Entry> {
    let total: usize = frames.iter().map(|f| f.rgba.len() / 4).sum();
    let stride = (total / SAMPLE_TARGET).max(1);
    let bins = 1usize << 18;
    let mut count = vec![0u32; bins];
    let mut sum = vec![[0u32; 3]; bins];
    let mut k = 0usize;
    for (fi, f) in frames.iter().enumerate() {
        let n = f.rgba.len() / 4;
        let mut i = (fi * 7919 + k) % stride;
        while i < n {
            let p = &f.rgba[i * 4..i * 4 + 3];
            let key = ((p[0] as usize >> 2) << 12) | ((p[1] as usize >> 2) << 6) | (p[2] as usize >> 2);
            count[key] += 1;
            sum[key][0] += p[0] as u32;
            sum[key][1] += p[1] as u32;
            sum[key][2] += p[2] as u32;
            i += stride;
        }
        k = k.wrapping_add(n);
    }
    let mut out = Vec::new();
    for key in 0..bins {
        let c = count[key];
        if c == 0 {
            continue;
        }
        let mean = |s: u32| s as f32 / c as f32 / 255.0;
        let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let lab = oklab_from_linear(lin(mean(sum[key][0])), lin(mean(sum[key][1])), lin(mean(sum[key][2])));
        out.push(Entry { lab, w: (c as f64).powf(WEIGHT_POWER) });
    }
    out
}

struct Cut {
    lo: usize,
    hi: usize,
    err: f64,
    mean: [f64; 3],
    axis: usize,
}

fn cut_stats(e: &[Entry], idx: &[usize], lo: usize, hi: usize) -> Cut {
    let mut wsum = 0f64;
    let mut m = [0f64; 3];
    for &i in &idx[lo..hi] {
        let w = e[i].w;
        wsum += w;
        for k in 0..3 {
            m[k] += w * e[i].lab[k] as f64;
        }
    }
    let wsum = wsum.max(1e-12);
    for v in &mut m {
        *v /= wsum;
    }
    let mut var = [0f64; 3];
    for &i in &idx[lo..hi] {
        let w = e[i].w;
        for k in 0..3 {
            let d = e[i].lab[k] as f64 - m[k];
            var[k] += w * d * d;
        }
    }
    let axis = if var[0] >= var[1] && var[0] >= var[2] {
        0
    } else if var[1] >= var[2] {
        1
    } else {
        2
    };
    Cut { lo, hi, err: var[0] + var[1] + var[2], mean: m, axis }
}

fn median_cut(e: &[Entry], k: usize) -> Vec<[f32; 3]> {
    let mut idx: Vec<usize> = (0..e.len()).collect();
    let mut cuts = vec![cut_stats(e, &idx, 0, e.len())];
    while cuts.len() < k {
        let Some((ci, _)) = cuts.iter().enumerate().filter(|(_, c)| c.hi - c.lo >= 2 && c.err > 0.0).max_by(|a, b| a.1.err.total_cmp(&b.1.err)) else {
            break;
        };
        let c = cuts.swap_remove(ci);
        let ax = c.axis;
        idx[c.lo..c.hi].sort_by(|&a, &b| e[a].lab[ax].total_cmp(&e[b].lab[ax]).then(a.cmp(&b)));
        let total: f64 = idx[c.lo..c.hi].iter().map(|&i| e[i].w).sum();
        let mut acc = 0f64;
        let mut split = c.lo + 1;
        for j in c.lo..c.hi {
            acc += e[idx[j]].w;
            if acc >= total / 2.0 {
                split = j + 1;
                break;
            }
        }
        let split = split.clamp(c.lo + 1, c.hi - 1);
        cuts.push(cut_stats(e, &idx, c.lo, split));
        cuts.push(cut_stats(e, &idx, split, c.hi));
    }
    cuts.sort_by_key(|c| c.lo);
    cuts.iter().map(|c| [c.mean[0] as f32, c.mean[1] as f32, c.mean[2] as f32]).collect()
}

fn kmeans(e: &[Entry], mut cent: Vec<[f32; 3]>, passes: usize) -> Vec<[f32; 3]> {
    for _ in 0..passes {
        let s = Search::new(&cent);
        let mut acc = vec![[0f64; 4]; cent.len()];
        for en in e {
            let j = s.nearest(&en.lab);
            for k in 0..3 {
                acc[j][k] += en.w * en.lab[k] as f64;
            }
            acc[j][3] += en.w;
        }
        for (c, a) in cent.iter_mut().zip(&acc) {
            if a[3] > 0.0 {
                *c = [(a[0] / a[3]) as f32, (a[1] / a[3]) as f32, (a[2] / a[3]) as f32];
            }
        }
    }
    cent
}

pub fn quantize(frames: &[&Image], max_colors: usize) -> Palette {
    let max_colors = max_colors.clamp(1, 256);
    if let Some(exact) = exact_colors(frames, max_colors) {
        return Palette::from_colors(exact, true);
    }
    let entries = histogram(frames);
    let cent = median_cut(&entries, max_colors);
    let cent = kmeans(&entries, cent, KMEANS_PASSES);
    Palette::from_colors(cent.into_iter().map(srgb8_from_oklab).collect(), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::test_scene;

    fn err_stats(img: &Image, pal: &Palette, idx: &[u8]) -> (f64, f64) {
        let mut errs: Vec<f64> = img
            .rgba
            .chunks_exact(4)
            .zip(idx)
            .map(|(p, &i)| {
                let c = pal.colors[i as usize];
                (0..3).map(|k| (p[k] as f64 - c[k] as f64).powi(2)).sum::<f64>().sqrt()
            })
            .collect();
        let mean = errs.iter().sum::<f64>() / errs.len() as f64;
        errs.sort_by(|a, b| a.total_cmp(b));
        (mean, errs[errs.len() * 99 / 100])
    }

    fn box_err(img: &Image, pal: &Palette, idx: &[u8], r: u32) -> f64 {
        let (w, h) = (img.w as i64, img.h as i64);
        let mut total = 0f64;
        let mut n = 0f64;
        let mut y = 0;
        while y < h {
            let mut x = 0;
            while x < w {
                let mut so = [0f64; 3];
                let mut sq = [0f64; 3];
                let mut c = 0f64;
                for yy in y..(y + r as i64).min(h) {
                    for xx in x..(x + r as i64).min(w) {
                        let i = (yy * w + xx) as usize;
                        let q = pal.colors[idx[i] as usize];
                        for k in 0..3 {
                            so[k] += img.rgba[i * 4 + k] as f64;
                            sq[k] += q[k] as f64;
                        }
                        c += 1.0;
                    }
                }
                total += (0..3).map(|k| ((so[k] - sq[k]) / c).powi(2)).sum::<f64>().sqrt();
                n += 1.0;
                x += r as i64;
            }
            y += r as i64;
        }
        total / n
    }

    #[test]
    fn exact_palette_for_few_colors() {
        let mut im = Image::filled(10, 10, [1, 2, 3, 255]);
        im.fill_rect(0, 0, 5, 5, [200, 100, 50, 255]);
        let pal = quantize(&[&im], 255);
        assert_eq!(pal.len(), 2);
        assert_eq!(pal.dither_strength(), 0.0);
        let idx = pal.map(&im, true);
        for (p, &i) in im.rgba.chunks_exact(4).zip(&idx) {
            assert_eq!(&p[..3], &pal.colors[i as usize]);
        }
    }

    #[test]
    fn oklab_roundtrip() {
        for c in [[0u8, 0, 0], [255, 255, 255], [12, 200, 90], [255, 0, 0], [3, 4, 250], [128, 128, 128]] {
            let back = srgb8_from_oklab(oklab_from_srgb8(c));
            for k in 0..3 {
                assert!((back[k] as i32 - c[k] as i32).abs() <= 1, "{c:?} -> {back:?}");
            }
        }
    }

    #[test]
    fn scene_quantisation_error_is_low() {
        let frames: Vec<Image> = (0..8).map(|i| test_scene(640, 360, i as f32 * 0.25)).collect();
        let refs: Vec<&Image> = frames.iter().collect();
        let t0 = std::time::Instant::now();
        let pal = quantize(&refs, 255);
        let tq = t0.elapsed();
        let img = &frames[3];
        let plain = pal.map(img, false);
        let dith = pal.map(img, true);
        let (m0, p0) = err_stats(img, &pal, &plain);
        let (m1, p1) = err_stats(img, &pal, &dith);
        let b0 = box_err(img, &pal, &plain, 4);
        let b1 = box_err(img, &pal, &dith, 4);
        println!(
            "quant: {} colors in {:.0} ms, dither {:.1}; per-pixel RGB error plain mean {m0:.2} p99 {p0:.2}, dithered mean {m1:.2} p99 {p1:.2}; 4x4 box-average error plain {b0:.2}, dithered {b1:.2}",
            pal.len(),
            tq.as_secs_f64() * 1000.0,
            pal.dither_strength()
        );
        assert!(pal.len() > 200);
        assert!(m0 < 3.5, "plain mean error {m0}");
        assert!(p0 < 12.0, "plain p99 error {p0}");
        assert!(b1 <= b0 + 0.1, "dithering should not raise the local average error: {b1} vs {b0}");
    }
}
