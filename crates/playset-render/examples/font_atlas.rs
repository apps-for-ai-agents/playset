use std::io::Write;
use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

const EM_PX: f32 = 40.0;
const SPREAD: f32 = 6.0;
const ATLAS_W: usize = 1024;

#[derive(Default)]
struct Outline {
    contours: Vec<Vec<[f32; 2]>>,
    cur: Vec<[f32; 2]>,
}

impl Outline {
    fn flush(&mut self) {
        if self.cur.len() > 1 {
            let c = std::mem::take(&mut self.cur);
            self.contours.push(c);
        } else {
            self.cur.clear();
        }
    }
    fn last(&self) -> [f32; 2] {
        *self.cur.last().unwrap_or(&[0.0, 0.0])
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.flush();
        self.cur.push([x, y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.cur.push([x, y]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = self.last();
        let n = 10;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            self.cur.push([u * u * p0[0] + 2.0 * u * t * x1 + t * t * x, u * u * p0[1] + 2.0 * u * t * y1 + t * t * y]);
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = self.last();
        let n = 14;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let a = u * u * u;
            let b = 3.0 * u * u * t;
            let c = 3.0 * u * t * t;
            let d = t * t * t;
            self.cur.push([a * p0[0] + b * x1 + c * x2 + d * x, a * p0[1] + b * y1 + c * y2 + d * y]);
        }
    }
    fn close(&mut self) {
        self.flush();
    }
}

struct Glyph {
    ch: char,
    advance: f32,
    plane: [f32; 4],
    w: usize,
    h: usize,
    pixels: Vec<u8>,
    x: usize,
    y: usize,
}

fn seg_dist2(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let apx = p[0] - a[0];
    let apy = p[1] - a[1];
    let l = abx * abx + aby * aby;
    let t = if l > 0.0 { ((apx * abx + apy * aby) / l).clamp(0.0, 1.0) } else { 0.0 };
    let dx = apx - abx * t;
    let dy = apy - aby * t;
    dx * dx + dy * dy
}

fn winding(p: [f32; 2], contours: &[Vec<[f32; 2]>]) -> i32 {
    let mut w = 0;
    for c in contours {
        let n = c.len();
        for i in 0..n {
            let a = c[i];
            let b = c[(i + 1) % n];
            if a[1] <= p[1] {
                if b[1] > p[1] && (b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1]) > 0.0 {
                    w += 1;
                }
            } else if b[1] <= p[1] && (b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1]) < 0.0 {
                w -= 1;
            }
        }
    }
    w
}

fn ring(cx: f32, cy: f32, r: f32, n: usize, ccw: bool) -> Vec<[f32; 2]> {
    let mut v: Vec<[f32; 2]> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect();
    if !ccw {
        v.reverse();
    }
    v
}

fn star(cx: f32, cy: f32, ro: f32, ri: f32, ccw: bool) -> Vec<[f32; 2]> {
    let mut v: Vec<[f32; 2]> = (0..10).map(|i| {
        let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { ro } else { ri };
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect();
    if !ccw {
        v.reverse();
    }
    v
}

fn rot(poly: &[[f32; 2]], c: [f32; 2], a: f32) -> Vec<[f32; 2]> {
    let (sn, cs) = a.sin_cos();
    poly.iter().map(|p| {
        let x = p[0] - c[0];
        let y = p[1] - c[1];
        [c[0] + x * cs - y * sn, c[1] + x * sn + y * cs]
    }).collect()
}

fn rect_poly(x0: f32, y0: f32, x1: f32, y1: f32, ccw: bool) -> Vec<[f32; 2]> {
    let mut v = vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    if !ccw {
        v.reverse();
    }
    v
}

fn synth(ch: char) -> Option<(Vec<Vec<[f32; 2]>>, f32)> {
    let c = [0.46f32, 0.34f32];
    let pi = std::f32::consts::PI;
    let arrow = vec![[0.1, 0.27], [0.5, 0.27], [0.5, 0.1], [0.84, 0.34], [0.5, 0.58], [0.5, 0.41], [0.1, 0.41]];
    let tri = vec![[0.46, 0.74], [0.06, 0.02], [0.86, 0.02]];
    let tri: Vec<[f32; 2]> = tri.iter().rev().copied().collect();
    let bar = rect_poly(0.4, -0.05, 0.52, 0.73, true);
    let v: Vec<Vec<[f32; 2]>> = match ch {
        '★' => vec![star(c[0], c[1] + 0.02, 0.44, 0.2, true)],
        '☆' => vec![star(c[0], c[1] + 0.02, 0.44, 0.2, true), star(c[0], c[1] + 0.02, 0.29, 0.12, false)],
        '♥' => {
            let n = 64;
            let mut v = Vec::new();
            for i in 0..n {
                let t = i as f32 / n as f32 * std::f32::consts::TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                v.push([c[0] + x * 0.026, c[1] + 0.04 + y * 0.026]);
            }
            v.reverse();
            vec![v]
        }
        '♦' => vec![vec![[c[0], c[1] - 0.42], [c[0] + 0.32, c[1]], [c[0], c[1] + 0.42], [c[0] - 0.32, c[1]]]],
        '●' => vec![ring(c[0], c[1], 0.36, 48, true)],
        '○' => vec![ring(c[0], c[1], 0.36, 48, true), ring(c[0], c[1], 0.25, 48, false)],
        '■' => vec![rect_poly(0.12, 0.0, 0.8, 0.68, true)],
        '□' => vec![rect_poly(0.12, 0.0, 0.8, 0.68, true), rect_poly(0.22, 0.1, 0.7, 0.58, false)],
        '▲' => vec![tri.clone()],
        '▼' => vec![rot(&tri, [0.46, 0.38], pi)],
        '▶' => vec![rot(&tri, [0.46, 0.34], -pi * 0.5)],
        '◀' => vec![rot(&tri, [0.46, 0.34], pi * 0.5)],
        '→' => vec![arrow.clone()],
        '←' => vec![rot(&arrow, c, pi)],
        '↑' => vec![rot(&arrow, c, pi * 0.5)],
        '↓' => vec![rot(&arrow, c, -pi * 0.5)],
        '✓' | '✔' => vec![vec![[0.06, 0.36], [0.17, 0.47], [0.34, 0.27], [0.76, 0.72], [0.87, 0.61], [0.34, 0.04]]],
        '✕' | '✖' | '✗' => vec![rot(&bar, [0.46, 0.34], pi * 0.25), rot(&bar, [0.46, 0.34], -pi * 0.25)],
        _ => return None,
    };
    Some((v, 0.92))
}

fn charset() -> Vec<char> {
    let mut v: Vec<char> = (32u32..127).filter_map(char::from_u32).collect();
    v.extend((0xC0u32..=0xFF).filter_map(char::from_u32));
    v.extend("¡¿©®°±×÷•…–—‘’“”€£¥¢«»←↑→↓★☆♥♦✓✔✕✖✗▶◀▲▼●○■□·¼½¾²³".chars());
    v
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src = args.get(1).cloned().unwrap_or_else(|| "crates/playset-render/assets/fonts/Fredoka-Variable.ttf".into());
    let out = args.get(2).cloned().unwrap_or_else(|| "crates/playset-render/assets/fonts/fredoka.sdf".into());
    let weight: f32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(600.0);
    let data = std::fs::read(&src).expect("font file");
    let mut face = Face::parse(&data, 0).expect("parse font");
    face.set_variation(Tag::from_bytes(b"wght"), weight);
    let upem = face.units_per_em() as f32;
    let s = EM_PX / upem;
    let pad = SPREAD.ceil() as i32 + 1;
    let mut glyphs: Vec<Glyph> = Vec::new();
    let mut missing = Vec::new();
    let mut ids: Vec<(char, GlyphId)> = Vec::new();
    for ch in charset() {
        let (contours, advance) = if let Some(gid) = face.glyph_index(ch) {
            ids.push((ch, gid));
            let advance = face.glyph_hor_advance(gid).unwrap_or(0) as f32 / upem;
            let mut ol = Outline::default();
            let bb = face.outline_glyph(gid, &mut ol);
            ol.flush();
            if bb.is_none() {
                glyphs.push(Glyph { ch, advance, plane: [0.0; 4], w: 0, h: 0, pixels: Vec::new(), x: 0, y: 0 });
                continue;
            }
            let c: Vec<Vec<[f32; 2]>> = ol.contours.iter().map(|c| c.iter().map(|p| [p[0] * s, p[1] * s]).collect()).collect();
            (c, advance)
        } else if let Some((c, adv)) = synth(ch) {
            (c.iter().map(|c| c.iter().map(|p| [p[0] * EM_PX, p[1] * EM_PX]).collect()).collect::<Vec<Vec<[f32; 2]>>>(), adv)
        } else {
            missing.push(ch);
            continue;
        };
        let (mut bx0, mut by0, mut bx1, mut by1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for c in &contours {
            for p in c {
                bx0 = bx0.min(p[0]);
                by0 = by0.min(p[1]);
                bx1 = bx1.max(p[0]);
                by1 = by1.max(p[1]);
            }
        }
        let x0 = bx0.floor() as i32 - pad;
        let x1 = bx1.ceil() as i32 + pad;
        let y0 = by0.floor() as i32 - pad;
        let y1 = by1.ceil() as i32 + pad;
        let w = (x1 - x0) as usize;
        let h = (y1 - y0) as usize;
        let mut pixels = vec![0u8; w * h];
        for j in 0..h {
            for i in 0..w {
                let p = [x0 as f32 + i as f32 + 0.5, y1 as f32 - j as f32 - 0.5];
                let mut d2 = f32::MAX;
                for c in &contours {
                    let n = c.len();
                    for k in 0..n {
                        d2 = d2.min(seg_dist2(p, c[k], c[(k + 1) % n]));
                    }
                }
                let mut d = d2.sqrt();
                if winding(p, &contours) != 0 {
                    d = -d;
                }
                let v = (0.5 - d / (2.0 * SPREAD)).clamp(0.0, 1.0);
                pixels[j * w + i] = (v * 255.0 + 0.5) as u8;
            }
        }
        let plane = [x0 as f32 / EM_PX, y0 as f32 / EM_PX, x1 as f32 / EM_PX, y1 as f32 / EM_PX];
        glyphs.push(Glyph { ch, advance, plane, w, h, pixels, x: 0, y: 0 });
    }
    let mut order: Vec<usize> = (0..glyphs.len()).collect();
    order.sort_by(|a, b| glyphs[*b].h.cmp(&glyphs[*a].h));
    let (mut cx, mut cy, mut row_h) = (1usize, 1usize, 0usize);
    for &k in &order {
        let g = &mut glyphs[k];
        if g.w == 0 {
            continue;
        }
        if cx + g.w + 1 > ATLAS_W {
            cx = 1;
            cy += row_h + 1;
            row_h = 0;
        }
        g.x = cx;
        g.y = cy;
        cx += g.w + 1;
        row_h = row_h.max(g.h);
    }
    let atlas_h = (cy + row_h + 1).div_ceil(4) * 4;
    let mut atlas = vec![0u8; ATLAS_W * atlas_h];
    for g in &glyphs {
        for j in 0..g.h {
            atlas[(g.y + j) * ATLAS_W + g.x..(g.y + j) * ATLAS_W + g.x + g.w].copy_from_slice(&g.pixels[j * g.w..(j + 1) * g.w]);
        }
    }
    let mut kerns: Vec<(u32, u32, f32)> = Vec::new();
    if let Some(gpos) = face.tables().gpos {
        use ttf_parser::gpos::{PairAdjustment, PositioningSubtable};
        let mut lookups: Vec<u16> = Vec::new();
        for f in gpos.features {
            if f.tag == Tag::from_bytes(b"kern") {
                for li in f.lookup_indices {
                    if !lookups.contains(&li) {
                        lookups.push(li);
                    }
                }
            }
        }
        for &(a, ga) in &ids {
            if !(a.is_ascii_graphic() || ('\u{C0}'..='\u{FF}').contains(&a)) {
                continue;
            }
            for &(b, gb) in &ids {
                if !(b.is_ascii_graphic() || ('\u{C0}'..='\u{FF}').contains(&b)) {
                    continue;
                }
                let mut adj = 0i32;
                'look: for &li in &lookups {
                    let Some(lookup) = gpos.lookups.get(li) else { continue };
                    for st in lookup.subtables.into_iter::<PositioningSubtable>() {
                        if let PositioningSubtable::Pair(pa) = st {
                            match pa {
                                PairAdjustment::Format1 { coverage, sets } => {
                                    if let Some(ci) = coverage.get(ga) {
                                        if let Some(set) = sets.get(ci) {
                                            if let Some((v1, _)) = set.get(gb) {
                                                adj += v1.x_advance as i32;
                                                break 'look;
                                            }
                                        }
                                    }
                                }
                                PairAdjustment::Format2 { coverage, classes, matrix } => {
                                    if coverage.get(ga).is_some() {
                                        let c1 = classes.0.get(ga);
                                        let c2 = classes.1.get(gb);
                                        if let Some((v1, _)) = matrix.get((c1, c2)) {
                                            if v1.x_advance != 0 {
                                                adj += v1.x_advance as i32;
                                                break 'look;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if adj != 0 {
                    kerns.push((a as u32, b as u32, adj as f32 / upem));
                }
            }
        }
    }
    let mut rle: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < atlas.len() {
        let v = atlas[i];
        if v == 0 || v == 255 {
            let mut n = 1;
            while i + n < atlas.len() && atlas[i + n] == v && n < 255 {
                n += 1;
            }
            rle.push(v);
            rle.push(n as u8);
            i += n;
        } else {
            rle.push(v);
            i += 1;
        }
    }
    let mut f = Vec::new();
    f.extend_from_slice(b"PSDF");
    for v in [1u32, ATLAS_W as u32, atlas_h as u32, glyphs.len() as u32, kerns.len() as u32] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    let asc = face.ascender() as f32 / upem;
    let desc = face.descender() as f32 / upem;
    let gap = face.line_gap() as f32 / upem;
    let cap = face.capital_height().unwrap_or((0.7 * upem) as i16) as f32 / upem;
    for v in [EM_PX, SPREAD, asc, desc, gap, cap] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    for g in &glyphs {
        f.extend_from_slice(&(g.ch as u32).to_le_bytes());
        f.extend_from_slice(&g.advance.to_le_bytes());
        for v in g.plane {
            f.extend_from_slice(&v.to_le_bytes());
        }
        for v in [g.x, g.y, g.w, g.h] {
            f.extend_from_slice(&(v as u16).to_le_bytes());
        }
    }
    for (a, b, k) in &kerns {
        f.extend_from_slice(&a.to_le_bytes());
        f.extend_from_slice(&b.to_le_bytes());
        f.extend_from_slice(&k.to_le_bytes());
    }
    f.extend_from_slice(&(rle.len() as u32).to_le_bytes());
    f.extend_from_slice(&rle);
    std::fs::File::create(&out).expect("create").write_all(&f).expect("write");
    if let Some(png_out) = args.get(4) {
        let file = std::fs::File::create(png_out).expect("png");
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), ATLAS_W as u32, atlas_h as u32);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().expect("hdr").write_image_data(&atlas).expect("data");
    }
    println!(
        "glyphs {} missing {:?} atlas {}x{} raw {} rle {} kerns {} asc {asc} desc {desc} gap {gap} cap {cap}",
        glyphs.len(),
        missing.iter().collect::<String>(),
        ATLAS_W,
        atlas_h,
        atlas.len(),
        rle.len(),
        kerns.len()
    );
}
