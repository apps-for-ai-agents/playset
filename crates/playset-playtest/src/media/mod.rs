mod font;
mod gif;
mod image;
mod mp4;
mod png;
mod quant;
mod stats;
mod wav;

pub use font::{draw_text, label, label_size, label_with, text_height, text_width};
pub use gif::{encode_gif, encode_gif_capped, encode_gif_delays, encode_gif_fps, GifOut, GIF_CAP};
pub use image::Image;
pub use mp4::{ffmpeg_available, Mp4Writer};
pub use png::{decode_png, encode_png};
pub use quant::{quantize, Palette};
pub use stats::{diff_bbox, diff_fraction, frame_stats, masked_mean_luma, patch_median, FrameStats};
pub use wav::encode_wav;

const SHEET_BG: [u8; 4] = [20, 22, 28, 255];
const TITLE_FG: [u8; 4] = [236, 238, 242, 255];
const GAP: u32 = 6;

fn label_scale(cell_w: u32) -> u32 {
    if cell_w >= 360 {
        2
    } else {
        1
    }
}

fn sheet(cells: &[(&Image, String)], cols: u32, cell_w: u32, title: Option<&str>) -> Image {
    let cols = cols.max(1);
    let cell_w = cell_w.max(16);
    let first = cells.iter().map(|c| c.0).find(|i| i.w > 0 && i.h > 0);
    let cell_h = first.map_or(cell_w * 9 / 16, |i| ((cell_w as f64 * i.h as f64 / i.w as f64).round() as u32).max(1));
    let n = cells.len().max(1) as u32;
    let rows = n.div_ceil(cols);
    let used_cols = n.min(cols);
    let width = used_cols * cell_w + (used_cols + 1) * GAP;
    let ts = if width >= 700 { 2 } else { 1 };
    let title_h = title.map_or(0, |t| text_height(t, ts) + 2 * GAP + 2);
    let height = title_h + rows * cell_h + (rows + 1) * GAP;
    let mut out = Image::filled(width, height, SHEET_BG);
    if let Some(t) = title {
        draw_text(&mut out, (GAP + 2) as i32, (GAP + 2) as i32, t, ts, TITLE_FG);
    }
    let ls = label_scale(cell_w);
    for (k, (img, text)) in cells.iter().enumerate() {
        let (c, r) = (k as u32 % cols, k as u32 / cols);
        let x = GAP + c * (cell_w + GAP);
        let y = title_h + GAP + r * (cell_h + GAP);
        out.fill_rect(x as i32, y as i32, cell_w, cell_h, [8, 9, 12, 255]);
        if img.w > 0 && img.h > 0 {
            let fitted = img.fit(cell_w, cell_h);
            let ox = x + (cell_w - fitted.w) / 2;
            let oy = y + (cell_h - fitted.h) / 2;
            out.blit(&fitted, ox as i32, oy as i32);
        }
        if !text.is_empty() {
            let (_, lh) = font::label_size(text, ls);
            label(&mut out, (x + 4 * ls) as i32, (y + cell_h).saturating_sub(lh + 4 * ls) as i32, text, ls);
        }
    }
    out
}

pub fn pick_evenly(len: usize, n: usize) -> Vec<usize> {
    if len == 0 || n == 0 {
        return Vec::new();
    }
    if len <= n {
        return (0..len).collect();
    }
    if n == 1 {
        return vec![0];
    }
    let mut v: Vec<usize> = (0..n).map(|i| ((i as f64 * (len - 1) as f64 / (n - 1) as f64).round() as usize).min(len - 1)).collect();
    v.dedup();
    v
}

pub fn format_time(t: f32) -> String {
    format!("t {:.1} s", t)
}

pub fn contact_sheet(frames: &[(Image, f32)], cols: u32, rows: u32, cell_w: u32, title: Option<&str>) -> Image {
    let picks = pick_evenly(frames.len(), (cols.max(1) * rows.max(1)) as usize);
    let cells: Vec<(&Image, String)> = picks.iter().map(|&i| (&frames[i].0, format_time(frames[i].1))).collect();
    sheet(&cells, cols, cell_w, title)
}

pub fn grid(images: &[(Image, String)], cols: u32, cell_w: u32) -> Image {
    let cells: Vec<(&Image, String)> = images.iter().map(|(i, s)| (i, s.clone())).collect();
    sheet(&cells, cols, cell_w, None)
}

#[cfg(test)]
pub(crate) fn test_scene(w: u32, h: u32, t: f32) -> Image {
    let lin = |hex: u32| {
        let t = image::srgb_to_linear_lut();
        [t[(hex >> 16 & 255) as usize], t[(hex >> 8 & 255) as usize], t[(hex & 255) as usize]]
    };
    let mix = |a: [f32; 3], b: [f32; 3], f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f];
    let scale = |a: [f32; 3], s: f32| [a[0] * s, a[1] * s, a[2] * s];
    let (wf, hf) = (w as f32, h as f32);
    let horizon = 0.56 * hf;
    let zenith = lin(0x3d7fd6);
    let hcol = lin(0xbfe3f5);
    let grass = lin(0x5fae4b);
    let sun = lin(0xfff1d6);
    let (sx, sy) = (0.8 * wf, 0.2 * hf);
    let mut buf = vec![[0f32; 3]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut c = if py < horizon {
                let ty = (py / horizon).powf(0.8);
                let mut c = mix(zenith, hcol, ty);
                for (cx, cy, rx, ry) in [(0.22, 0.16, 0.12, 0.035), (0.3, 0.13, 0.08, 0.03), (0.55, 0.26, 0.15, 0.03)] {
                    let dx = (px - (cx + 0.01 * t) * wf) / (rx * wf);
                    let dy = (py - cy * hf) / (ry * hf);
                    let d = dx * dx + dy * dy;
                    if d < 1.0 {
                        c = mix(c, [0.95, 0.96, 1.0], (1.0 - d).powf(0.6) * 0.85);
                    }
                }
                c
            } else {
                let dz = py - horizon + 1.0;
                let z = hf * 0.5 / dz;
                let xw = (px - wf * 0.5) * z / hf * 8.0;
                let tile = ((xw.floor() as i64) + ((z * 3.0 + t * 2.0).floor() as i64)).rem_euclid(2);
                let g = scale(grass, if tile == 0 { 1.0 } else { 0.9 });
                let fog = (-(py - horizon) / (0.22 * hf)).exp() * 0.75;
                mix(g, hcol, fog)
            };
            let d = ((px - sx).powi(2) + (py - sy).powi(2)).sqrt();
            let glow = (-(d / (0.1 * hf)).powi(2)).exp() * 0.9 + (-(d / (0.35 * hf)).powi(2)).exp() * 0.22;
            c = [c[0] + sun[0] * glow, c[1] + sun[1] * glow, c[2] + sun[2] * glow];
            if d < 0.035 * hf {
                c = [3.0, 3.0, 2.8];
            }
            buf[(y * w + x) as usize] = c;
        }
    }
    let mut tri = |buf: &mut Vec<[f32; 3]>, p: [(f32, f32); 3], col: [f32; 3], alpha: f32| {
        let minx = p.iter().map(|q| q.0).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
        let maxx = p.iter().map(|q| q.0).fold(f32::MIN, f32::max).ceil().min(wf - 1.0).max(0.0) as u32;
        let miny = p.iter().map(|q| q.1).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
        let maxy = p.iter().map(|q| q.1).fold(f32::MIN, f32::max).ceil().min(hf - 1.0).max(0.0) as u32;
        let e = |a: (f32, f32), b: (f32, f32), x: f32, y: f32| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        let area = e(p[0], p[1], p[2].0, p[2].1);
        if area.abs() < 1e-6 {
            return;
        }
        for y in miny..=maxy {
            for x in minx..=maxx {
                let mut cov = 0.0;
                for (ox, oy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (qx, qy) = (x as f32 + ox, y as f32 + oy);
                    let a = e(p[1], p[2], qx, qy) / area;
                    let b = e(p[2], p[0], qx, qy) / area;
                    let c = e(p[0], p[1], qx, qy) / area;
                    if a >= 0.0 && b >= 0.0 && c >= 0.0 {
                        cov += 0.25;
                    }
                }
                if cov > 0.0 {
                    let i = (y * w + x) as usize;
                    buf[i] = mix(buf[i], col, cov * alpha);
                }
            }
        }
    };
    let quad = |tri: &mut dyn FnMut(&mut Vec<[f32; 3]>, [(f32, f32); 3], [f32; 3], f32), buf: &mut Vec<[f32; 3]>, q: [(f32, f32); 4], col: [f32; 3]| {
        tri(buf, [q[0], q[1], q[2]], col, 1.0);
        tri(buf, [q[0], q[2], q[3]], col, 1.0);
    };
    for (cx, peak, hw, far) in [(0.15, 0.2, 0.2, 0.6), (0.42, 0.28, 0.22, 0.55), (0.7, 0.16, 0.25, 0.65), (0.95, 0.22, 0.15, 0.6)] {
        let rock = lin(0x6b7a8f);
        let lit = mix(scale(rock, 1.15), hcol, far);
        let dark = mix(scale(rock, 0.6), hcol, far);
        let (c, top) = ((cx * wf, horizon + 1.0), (cx * wf, horizon - peak * hf));
        tri(&mut buf, [(c.0 - hw * wf, horizon + 1.0), top, c], lit, 1.0);
        tri(&mut buf, [top, (c.0 + hw * wf, horizon + 1.0), c], dark, 1.0);
        let snow = mix(lin(0xf4f4f2), hcol, far * 0.6);
        tri(&mut buf, [(top.0 - 0.18 * hw * wf, top.1 + 0.18 * peak * hf), top, (top.0, top.1 + 0.25 * peak * hf)], snow, 1.0);
        tri(&mut buf, [top, (top.0 + 0.18 * hw * wf, top.1 + 0.18 * peak * hf), (top.0, top.1 + 0.25 * peak * hf)], scale(snow, 0.75), 1.0);
    }
    for (tx, ty, s) in [(0.08, 0.78, 1.0), (0.2, 0.7, 0.7), (0.62, 0.74, 0.85), (0.9, 0.86, 1.2)] {
        let (bx, by, s) = (tx * wf, ty * hf, s * hf * 0.12);
        let trunk = lin(0x8d5a36);
        quad(&mut tri, &mut buf, [(bx - 0.08 * s, by), (bx + 0.08 * s, by), (bx + 0.08 * s, by - 0.4 * s), (bx - 0.08 * s, by - 0.4 * s)], trunk);
        let leaf = lin(0x2f6e3b);
        tri(&mut buf, [(bx - 0.45 * s, by - 0.3 * s), (bx, by - 1.4 * s), (bx, by - 0.3 * s)], scale(leaf, 1.25), 1.0);
        tri(&mut buf, [(bx, by - 1.4 * s), (bx + 0.45 * s, by - 0.3 * s), (bx, by - 0.3 * s)], scale(leaf, 0.7), 1.0);
    }
    for (k, (hex, speed, base, yy)) in [(0xc62f3e, 0.22, 0.1, 0.8), (0xf5c242, -0.15, 0.7, 0.9), (0x12a594, 0.31, 0.4, 0.68)].iter().enumerate() {
        let s = hf * (0.07 + 0.02 * k as f32);
        let bx = ((base + speed * t).rem_euclid(1.2) - 0.1) * wf;
        let by = yy * hf - s + (t * 3.0 + k as f32).sin().abs() * -0.03 * hf;
        let col = lin(*hex);
        let shadow_y = yy * hf;
        for i in 0..24 {
            let a0 = i as f32 / 24.0 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / 24.0 * std::f32::consts::TAU;
            let (cx, cy, rx, ry) = (bx + 0.7 * s, shadow_y + 0.05 * s, 0.9 * s, 0.22 * s);
            tri(&mut buf, [(cx, cy), (cx + rx * a0.cos(), cy + ry * a0.sin()), (cx + rx * a1.cos(), cy + ry * a1.sin())], [0.02, 0.05, 0.02], 0.45);
        }
        quad(&mut tri, &mut buf, [(bx, by), (bx + s, by), (bx + s, by + s), (bx, by + s)], scale(col, 0.85));
        quad(&mut tri, &mut buf, [(bx, by), (bx + 0.4 * s, by - 0.3 * s), (bx + 1.4 * s, by - 0.3 * s), (bx + s, by)], scale(col, 1.2));
        quad(&mut tri, &mut buf, [(bx + s, by), (bx + 1.4 * s, by - 0.3 * s), (bx + 1.4 * s, by + 0.7 * s), (bx + s, by + s)], scale(col, 0.5));
    }
    let (cx, cy) = (0.52 * wf, 0.62 * hf + (t * 4.0).sin() * 0.02 * hf);
    let gold = lin(0xffd84a);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let r = 0.028 * hf;
            let i = (y * w + x) as usize;
            let halo = (-(d / (2.2 * r)).powi(2)).exp() * 0.35;
            buf[i] = [buf[i][0] + gold[0] * halo, buf[i][1] + gold[1] * halo, buf[i][2] + gold[2] * halo];
            let cov = (r + 0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                let shade = 1.4 + 0.6 * ((x as f32 - cx) / r);
                buf[i] = mix(buf[i], scale(gold, shade.max(0.6)), cov);
            }
        }
    }
    let mut img = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = (x as f32 / wf - 0.5, y as f32 / hf - 0.5);
            let v = 1.0 - 0.35 * (nx * nx + ny * ny);
            let c = buf[(y * w + x) as usize];
            let px = [image::linear_to_srgb(c[0] * v), image::linear_to_srgb(c[1] * v), image::linear_to_srgb(c[2] * v), 255];
            img.put(x as i32, y as i32, px);
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zoom(img: &Image, k: u32) -> Image {
        let mut o = Image::new(img.w * k, img.h * k);
        for y in 0..o.h {
            for x in 0..o.w {
                o.put(x as i32, y as i32, img.get(x / k, y / k));
            }
        }
        o
    }

    fn from_indices(pal: &Palette, idx: &[u8], w: u32, h: u32) -> Image {
        let mut o = Image::new(w, h);
        for (p, &i) in o.rgba.chunks_exact_mut(4).zip(idx) {
            let c = pal.colors[i as usize];
            p.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
        o
    }

    #[test]
    fn sheet_layout() {
        let frames: Vec<(Image, f32)> = (0..20).map(|i| (Image::filled(64, 36, [i as u8 * 10, 0, 0, 255]), i as f32 * 0.5)).collect();
        let s = contact_sheet(&frames, 3, 2, 120, Some("clip"));
        let cell_h = 68;
        assert_eq!(s.w, 3 * 120 + 4 * GAP);
        assert_eq!(s.h, text_height("clip", 1) + 2 * GAP + 2 + 2 * cell_h + 3 * GAP);
        assert_eq!(pick_evenly(20, 6), vec![0, 4, 8, 11, 15, 19]);
        assert_eq!(pick_evenly(3, 6), vec![0, 1, 2]);
        assert_eq!(format_time(1.5), "t 1.5 s");
        let g = grid(&[(Image::filled(10, 10, [255; 4]), "top".into()), (Image::filled(20, 10, [0, 255, 0, 255]), "side".into())], 2, 100);
        assert_eq!((g.w, g.h), (2 * 100 + 3 * GAP, 100 + 2 * GAP));
    }

    #[test]
    fn samples() {
        let Ok(dir) = std::env::var("MEDIA_OUT") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let t0 = std::time::Instant::now();
        let frames: Vec<Image> = (0..60).map(|i| test_scene(640, 360, i as f32 / 30.0)).collect();
        let tr = t0.elapsed();
        let t0 = std::time::Instant::now();
        let gif = encode_gif_fps(&frames, 30.0);
        let tg = t0.elapsed();
        std::fs::write(dir.join("scene.gif"), &gif).unwrap();
        println!("samples: scene render {:.0} ms; gif 60 frames 640x360: {} bytes in {:.0} ms", tr.as_secs_f64() * 1000.0, gif.len(), tg.as_secs_f64() * 1000.0);
        let still: Vec<Image> = (0..60).map(|_| frames[0].clone()).collect();
        let t0 = std::time::Instant::now();
        let gs = encode_gif_fps(&still, 30.0);
        println!("samples: static 60 frames gif: {} bytes in {:.0} ms", gs.len(), t0.elapsed().as_secs_f64() * 1000.0);
        let refs: Vec<&Image> = frames.iter().collect();
        let pal = quantize(&refs, 255);
        let f = &frames[30];
        std::fs::write(dir.join("orig.png"), encode_png(f)).unwrap();
        let dith = from_indices(&pal, &pal.map(f, true), f.w, f.h);
        let plain = from_indices(&pal, &pal.map(f, false), f.w, f.h);
        std::fs::write(dir.join("gif-frame-dither.png"), encode_png(&dith)).unwrap();
        std::fs::write(dir.join("gif-frame-plain.png"), encode_png(&plain)).unwrap();
        let crop = |i: &Image| zoom(&i.crop(380, 0, 260, 150), 4);
        let mut z = Image::filled(260 * 4 * 3 + 16, 150 * 4, [0, 0, 0, 255]);
        z.blit(&crop(f), 0, 0);
        z.blit(&crop(&plain), 260 * 4 + 8, 0);
        z.blit(&crop(&dith), 2 * (260 * 4 + 8), 0);
        label(&mut z, 8, 8, "original", 2);
        label(&mut z, 260 * 4 + 16, 8, "255 colours, no dither", 2);
        label(&mut z, 2 * (260 * 4 + 8) + 8, 8, "255 colours, ordered dither", 2);
        std::fs::write(dir.join("zoom-sky.png"), encode_png(&z)).unwrap();
        println!("samples: dither strength {:.1}", pal.dither_strength());
        let pairs: Vec<(Image, f32)> = frames.iter().enumerate().map(|(i, im)| (im.clone(), i as f32 / 30.0)).collect();
        let t0 = std::time::Instant::now();
        let sheet = contact_sheet(&pairs, 3, 2, 420, Some("scene.gif  60 frames  2.0 s  640x360"));
        let png = encode_png(&sheet);
        println!("samples: contact sheet {}x{} {} bytes in {:.0} ms", sheet.w, sheet.h, png.len(), t0.elapsed().as_secs_f64() * 1000.0);
        std::fs::write(dir.join("sheet.png"), png).unwrap();
        let named: Vec<(Image, String)> = [(0usize, "game camera"), (20, "top"), (40, "side"), (59, "three quarter")].iter().map(|&(i, n)| (frames[i].clone(), n.to_string())).collect();
        std::fs::write(dir.join("grid.png"), encode_png(&grid(&named, 2, 420))).unwrap();
        let mut lab = Image::new(900, 330);
        let bands: [[u8; 4]; 6] = [[255, 255, 255, 255], [124, 205, 242, 255], [10, 10, 12, 255], [229, 72, 77, 255], [128, 128, 128, 255], [95, 174, 75, 255]];
        for (i, c) in bands.iter().enumerate() {
            lab.fill_rect(i as i32 * 150, 0, 150, 330, *c);
        }
        let all: String = (32u8..127).map(|b| b as char).collect();
        let (a, b) = all.split_at(48);
        let mut y = 6;
        for s in 1..=3u32 {
            let (_, h1) = label(&mut lab, 6, y, a, s);
            y += h1 as i32 + 4;
            let (_, h2) = label(&mut lab, 6, y, b, s);
            y += h2 as i32 + 8;
        }
        label(&mut lab, 6, y, "unbeatable: coin at (12.0, 6.5, -3.0) is 4.1 m above the floor", 2);
        std::fs::write(dir.join("labels.png"), encode_png(&lab)).unwrap();
        let big = test_scene(1280, 720, 0.7);
        let t0 = std::time::Instant::now();
        let bp = encode_png(&big);
        println!("samples: png 1280x720 {} bytes in {:.0} ms", bp.len(), t0.elapsed().as_secs_f64() * 1000.0);
        std::fs::write(dir.join("scene-1280.png"), &bp).unwrap();
        let st = frame_stats(&big);
        println!("samples: stats {st:?}");
    }
}
