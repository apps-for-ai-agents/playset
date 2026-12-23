use std::collections::HashMap;

use glam::{Vec3, Vec4};
use playset_scene::{Anchor, Camera, HudItem};

const FONT_SDF: &[u8] = include_bytes!("../assets/fonts/fredoka.sdf");

#[derive(Clone, Copy, Debug)]
pub struct GlyphInfo {
    pub advance: f32,
    pub plane: [f32; 4],
    pub rect: [u16; 4],
}

pub struct Font {
    pub em_px: f32,
    pub spread: f32,
    pub ascender: f32,
    pub descender: f32,
    pub cap: f32,
    pub atlas_w: u32,
    pub atlas_h: u32,
    pub pixels: Vec<u8>,
    glyphs: HashMap<char, GlyphInfo>,
    kern: HashMap<(char, char), f32>,
    fallback: Option<GlyphInfo>,
}

struct Rd<'a> {
    b: &'a [u8],
    i: usize,
}

impl Rd<'_> {
    fn u32(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.b[self.i..self.i + 4].try_into().unwrap());
        self.i += 4;
        v
    }
    fn f32(&mut self) -> f32 {
        f32::from_bits(self.u32())
    }
    fn u16(&mut self) -> u16 {
        let v = u16::from_le_bytes(self.b[self.i..self.i + 2].try_into().unwrap());
        self.i += 2;
        v
    }
}

impl Font {
    pub fn builtin() -> Font {
        Font::parse(FONT_SDF)
    }

    pub fn parse(b: &[u8]) -> Font {
        let mut r = Rd { b, i: 4 };
        let _version = r.u32();
        let atlas_w = r.u32();
        let atlas_h = r.u32();
        let n = r.u32() as usize;
        let nk = r.u32() as usize;
        let em_px = r.f32();
        let spread = r.f32();
        let ascender = r.f32();
        let descender = r.f32();
        let _gap = r.f32();
        let cap = r.f32();
        let mut glyphs = HashMap::with_capacity(n);
        for _ in 0..n {
            let ch = char::from_u32(r.u32()).unwrap_or('?');
            let advance = r.f32();
            let plane = [r.f32(), r.f32(), r.f32(), r.f32()];
            let rect = [r.u16(), r.u16(), r.u16(), r.u16()];
            glyphs.insert(ch, GlyphInfo { advance, plane, rect });
        }
        let mut kern = HashMap::with_capacity(nk);
        for _ in 0..nk {
            let a = char::from_u32(r.u32()).unwrap_or('?');
            let c = char::from_u32(r.u32()).unwrap_or('?');
            kern.insert((a, c), r.f32());
        }
        let len = r.u32() as usize;
        let data = &b[r.i..r.i + len];
        let mut pixels = Vec::with_capacity((atlas_w * atlas_h) as usize);
        let mut i = 0;
        while i < data.len() {
            let v = data[i];
            if v == 0 || v == 255 {
                let k = data.get(i + 1).copied().unwrap_or(1) as usize;
                pixels.extend(std::iter::repeat_n(v, k));
                i += 2;
            } else {
                pixels.push(v);
                i += 1;
            }
        }
        pixels.resize((atlas_w * atlas_h) as usize, 0);
        let fallback = glyphs.get(&'?').copied();
        Font { em_px, spread, ascender, descender, cap, atlas_w, atlas_h, pixels, glyphs, kern, fallback }
    }

    fn glyph(&self, c: char) -> Option<GlyphInfo> {
        self.glyphs.get(&c).copied().or(self.fallback)
    }

    pub fn line_width(&self, line: &str, size: f32) -> f32 {
        let mut w = 0.0;
        let mut prev: Option<char> = None;
        for c in line.chars() {
            if let Some(p) = prev {
                w += self.kern.get(&(p, c)).copied().unwrap_or(0.0);
            }
            if let Some(g) = self.glyph(c) {
                w += g.advance;
            }
            prev = Some(c);
        }
        w * size
    }

    pub fn measure(&self, text: &str, size: f32) -> [f32; 2] {
        let lines: Vec<&str> = text.split('\n').collect();
        let w = lines.iter().map(|l| self.line_width(l, size)).fold(0.0, f32::max);
        [w, size + (lines.len().saturating_sub(1)) as f32 * size * LINE]
    }
}

const LINE: f32 = 1.18;

pub fn hud_scale(w: f32, h: f32) -> f32 {
    let k = h / 1080.0;
    k.max(0.72_f32.min(w / 1300.0))
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct HudVert {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub color2: [f32; 4],
    pub p: [f32; 4],
    pub q: [f32; 4],
}

fn frac(a: Anchor) -> [f32; 2] {
    match a {
        Anchor::TopLeft => [0.0, 0.0],
        Anchor::Top => [0.5, 0.0],
        Anchor::TopRight => [1.0, 0.0],
        Anchor::Left => [0.0, 0.5],
        Anchor::Center => [0.5, 0.5],
        Anchor::Right => [1.0, 0.5],
        Anchor::BottomLeft => [0.0, 1.0],
        Anchor::Bottom => [0.5, 1.0],
        Anchor::BottomRight => [1.0, 1.0],
    }
}

fn luminance(c: [f32; 4]) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}

pub struct HudBuilder<'a> {
    pub font: &'a Font,
    pub w: f32,
    pub h: f32,
    pub k: f32,
    pub out: Vec<HudVert>,
}

impl<'a> HudBuilder<'a> {
    pub fn new(font: &'a Font, w: f32, h: f32) -> Self {
        HudBuilder { font, w, h, k: hud_scale(w, h), out: Vec::new() }
    }

    fn quad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, uv0: [f32; 2], uv1: [f32; 2], color: [f32; 4], color2: [f32; 4], p: [f32; 4], q: [f32; 4]) {
        let v = |x: f32, y: f32, u: f32, w: f32| HudVert { pos: [x, y], uv: [u, w], color, color2, p, q };
        let a = v(x0, y0, uv0[0], uv0[1]);
        let b = v(x1, y0, uv1[0], uv0[1]);
        let c = v(x1, y1, uv1[0], uv1[1]);
        let d = v(x0, y1, uv0[0], uv1[1]);
        self.out.extend_from_slice(&[a, b, c, a, c, d]);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4], radius: f32, clip: f32, soft: f32, gloss: f32, border: f32, border_col: [f32; 4]) {
        if color[3] <= 0.0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        let x0 = x.max(-4.0);
        let y0 = y.max(-4.0);
        let x1 = (x + w).min(self.w + 4.0);
        let y1 = (y + h).min(self.h + 4.0);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let pad = soft + 1.0;
        let (x0, y0, x1, y1) = (x0 - pad, y0 - pad, x1 + pad, y1 + pad);
        let r = radius.clamp(0.0, w.min(h) * 0.5);
        self.quad(
            x0,
            y0,
            x1,
            y1,
            [x0 - cx, y0 - cy],
            [x1 - cx, y1 - cy],
            color,
            border_col,
            [1.0, r, w * 0.5, h * 0.5],
            [clip - cx, soft, gloss, border],
        );
    }

    fn text_pass(&mut self, lines: &[&str], top: f32, left: f32, box_w: f32, fx: f32, size: f32, color: [f32; 4], color2: [f32; 4], dx: f32, dy: f32, outline: f32, soft: f32) {
        let f = self.font;
        let base0 = top + size * (1.0 + f.cap) * 0.5;
        let em = size;
        let scale_uv = [1.0 / f.atlas_w as f32, 1.0 / f.atlas_h as f32];
        let px_range = f.spread * 2.0 * em / f.em_px;
        for (li, line) in lines.iter().enumerate() {
            let lw = f.line_width(line, size);
            let mut pen = (left + (box_w - lw) * fx).round() + dx;
            let base = (base0 + li as f32 * size * LINE).round() + dy;
            let mut prev: Option<char> = None;
            for c in line.chars() {
                if let Some(p) = prev {
                    pen += f.kern.get(&(p, c)).copied().unwrap_or(0.0) * em;
                }
                prev = Some(c);
                let Some(g) = f.glyph(c) else { continue };
                if g.rect[2] > 0 {
                    let x0 = pen + g.plane[0] * em;
                    let x1 = pen + g.plane[2] * em;
                    let y0 = base - g.plane[3] * em;
                    let y1 = base - g.plane[1] * em;
                    let uv0 = [g.rect[0] as f32 * scale_uv[0], g.rect[1] as f32 * scale_uv[1]];
                    let uv1 = [(g.rect[0] + g.rect[2]) as f32 * scale_uv[0], (g.rect[1] + g.rect[3]) as f32 * scale_uv[1]];
                    self.quad(x0, y0, x1, y1, uv0, uv1, color, color2, [0.0, px_range, outline, soft], [0.0; 4]);
                }
                pen += g.advance * em;
            }
        }
    }

    pub fn text(&mut self, text: &str, x: f32, y: f32, align: Anchor, size_px: f32, color: [f32; 4], shadow: bool) {
        if text.is_empty() || color[3] <= 0.0 || size_px < 1.0 {
            return;
        }
        let lines: Vec<&str> = text.split('\n').collect();
        let [bw, bh] = self.font.measure(text, size_px);
        let fr = frac(align);
        let left = x - bw * fr[0];
        let top = y - bh * fr[1];
        let a = color[3];
        if shadow {
            let light = luminance(color) > 0.18;
            let sh = if light { [0.0, 0.0, 0.02, 0.42 * a] } else { [1.0, 1.0, 1.0, 0.3 * a] };
            let off = (size_px * 0.06).max(1.5);
            let soft_px = (size_px * 0.08).max(1.5);
            self.text_pass(&lines, top, left, bw, fr[0], size_px, sh, sh, off * 0.5, off, 0.0, soft_px);
            let oc = if light { [color[0] * 0.08, color[1] * 0.08, color[2] * 0.12, 0.85 * a] } else { [1.0, 1.0, 1.0, 0.7 * a] };
            let ow = (size_px * 0.055).clamp(1.2, 6.0);
            self.text_pass(&lines, top, left, bw, fr[0], size_px, color, oc, 0.0, 0.0, ow, 0.0);
        } else {
            self.text_pass(&lines, top, left, bw, fr[0], size_px, color, color, 0.0, 0.0, 0.0, 0.0);
        }
    }

    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, value: f32, color: [f32; 4], back: [f32; 4], radius: f32) {
        let r = radius.clamp(0.0, h * 0.5);
        let shadow = [0.0, 0.0, 0.02, 0.25 * back[3].max(color[3])];
        self.rect(x, y + (h * 0.12).max(1.0), w, h, shadow, r, f32::MAX, (h * 0.25).max(1.5), 0.0, 0.0, [0.0; 4]);
        self.rect(x, y, w, h, back, r, f32::MAX, 0.0, 0.0, 0.0, [0.0; 4]);
        let inset = (h * 0.16).clamp(1.0, 4.0);
        let v = value.clamp(0.0, 1.0);
        if v > 0.0 {
            let iw = w - inset * 2.0;
            let ih = h - inset * 2.0;
            let clip = x + inset + iw * v;
            self.rect(x + inset, y + inset, iw, ih, color, (r - inset).max(0.0), clip, 0.0, 0.22, 0.0, [0.0; 4]);
        }
    }

    fn place(&self, anchor: Anchor, offset: [f32; 2]) -> [f32; 2] {
        let f = frac(anchor);
        [self.w * f[0] + offset[0] * self.k, self.h * f[1] + offset[1] * self.k]
    }

    pub fn build(&mut self, items: &[HudItem], cam: &Camera) {
        let aspect = self.w / self.h.max(1.0);
        let (view, proj) = crate::prep::camera_matrices(cam, aspect);
        let vp = proj * view;
        let px_per_unit = proj.col(1).y * self.h * 0.5;
        let eye = Vec3::from(cam.eye);
        let mut world: Vec<(f32, usize, [f32; 2], f32)> = Vec::new();
        for (i, it) in items.iter().enumerate() {
            let pos = match it {
                HudItem::WorldText { pos, .. } | HudItem::WorldBar { pos, .. } => *pos,
                _ => continue,
            };
            let c = vp * Vec4::new(pos[0], pos[1], pos[2], 1.0);
            if c.w <= 0.05 {
                continue;
            }
            let ndc = c.truncate() / c.w;
            if ndc.x.abs() > 1.3 || ndc.y.abs() > 1.3 || ndc.z < 0.0 || ndc.z > 1.0 {
                continue;
            }
            let sx = (ndc.x * 0.5 + 0.5) * self.w;
            let sy = (0.5 - ndc.y * 0.5) * self.h;
            let dist = (Vec3::from(pos) - eye).length();
            let ppu = if cam.ortho_height > 0.0 { px_per_unit } else { px_per_unit / c.w };
            world.push((dist, i, [sx, sy], ppu));
        }
        world.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (dist, i, [sx, sy], ppu) in world {
            match &items[i] {
                HudItem::WorldText { text, size, color, .. } => {
                    let s = (*size * self.k * (16.0 / dist.max(1.0)).clamp(0.6, 1.0)).max(9.0);
                    let mut c = *color;
                    c[3] *= 1.0 - ((dist - 60.0) / 30.0).clamp(0.0, 1.0);
                    self.text(text, sx, sy, Anchor::Bottom, s, c, true);
                }
                HudItem::WorldBar { width, value, color, .. } => {
                    let bw = (width * ppu).clamp(24.0 * self.k, 220.0 * self.k);
                    let bh = (bw * 0.13).clamp(5.0 * self.k, 14.0 * self.k).max(4.0);
                    let a = 1.0 - ((dist - 60.0) / 30.0).clamp(0.0, 1.0);
                    let mut c = *color;
                    c[3] *= a;
                    self.bar(sx - bw * 0.5, sy - bh, bw, bh, *value, c, [0.03, 0.03, 0.05, 0.6 * a], bh * 0.5);
                }
                _ => {}
            }
        }
        for it in items {
            match it {
                HudItem::Text { text, anchor, offset, size, color, shadow, align } => {
                    let [x, y] = self.place(*anchor, *offset);
                    self.text(text, x, y, *align, size * self.k, *color, *shadow);
                }
                HudItem::Rect { anchor, offset, size, color, radius } => {
                    let [x, y] = self.place(*anchor, *offset);
                    let w = size[0] * self.k;
                    let h = size[1] * self.k;
                    let f = frac(*anchor);
                    self.rect(x - w * f[0], y - h * f[1], w, h, *color, radius * self.k, f32::MAX, 0.0, 0.0, 0.0, [0.0; 4]);
                }
                HudItem::Bar { anchor, offset, size, value, color, back, radius } => {
                    let [x, y] = self.place(*anchor, *offset);
                    let w = size[0] * self.k;
                    let h = size[1] * self.k;
                    let f = frac(*anchor);
                    self.bar(x - w * f[0], y - h * f[1], w, h, *value, *color, *back, radius * self.k);
                }
                _ => {}
            }
        }
    }
}

pub fn bottom_band(items: &[HudItem], w: f32, h: f32) -> f32 {
    let k = hud_scale(w, h);
    let mut band = 0.0f32;
    for it in items {
        let top = match it {
            HudItem::Text { text, anchor: Anchor::Bottom, offset, size, align, .. } => {
                let lines = text.split('\n').count().max(1) as f32;
                let bh = size * k * (1.0 + (lines - 1.0) * LINE);
                -offset[1] * k + bh * frac(*align)[1]
            }
            HudItem::Rect { anchor: Anchor::Bottom, offset, size, .. } | HudItem::Bar { anchor: Anchor::Bottom, offset, size, .. } => -offset[1] * k + size[1] * k,
            _ => continue,
        };
        band = band.max(top);
    }
    band.clamp(0.0, h * 0.5)
}

pub fn build_hud(font: &Font, items: &[HudItem], cam: &Camera, w: u32, h: u32) -> Vec<HudVert> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut b = HudBuilder::new(font, w as f32, h as f32);
    b.build(items, cam);
    b.out
}
