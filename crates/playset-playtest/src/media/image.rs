use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

pub(crate) fn srgb_to_linear_lut() -> &'static [f32; 256] {
    static LUT: OnceLock<[f32; 256]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut t = [0f32; 256];
        for (i, v) in t.iter_mut().enumerate() {
            let c = i as f32 / 255.0;
            *v = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        }
        t
    })
}

const ENC_BITS: usize = 16;

fn linear_to_srgb_lut() -> &'static [u8] {
    static LUT: OnceLock<Vec<u8>> = OnceLock::new();
    LUT.get_or_init(|| {
        let n = 1usize << ENC_BITS;
        (0..n)
            .map(|i| {
                let l = i as f32 / (n - 1) as f32;
                let c = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
                (c * 255.0 + 0.5).clamp(0.0, 255.0) as u8
            })
            .collect()
    })
}

pub(crate) fn linear_to_srgb(l: f32) -> u8 {
    let n = (1usize << ENC_BITS) - 1;
    let i = (l.clamp(0.0, 1.0) * n as f32 + 0.5) as usize;
    linear_to_srgb_lut()[i.min(n)]
}

fn axis_taps(src: u32, dst: u32) -> Vec<(usize, Vec<f32>)> {
    let mut out = Vec::with_capacity(dst as usize);
    let s = src as f64 / dst as f64;
    if dst < src {
        for i in 0..dst {
            let a = i as f64 * s;
            let b = a + s;
            let j0 = a.floor() as usize;
            let j1 = (b.ceil() as usize).min(src as usize);
            let mut ws = Vec::with_capacity(j1 - j0);
            for j in j0..j1 {
                let lo = (j as f64).max(a);
                let hi = ((j + 1) as f64).min(b);
                ws.push(((hi - lo).max(0.0) / s) as f32);
            }
            out.push((j0, ws));
        }
    } else {
        let last = src as usize - 1;
        for i in 0..dst {
            let u = ((i as f64 + 0.5) * s - 0.5).max(0.0);
            let j0 = (u.floor() as usize).min(last);
            let j1 = (j0 + 1).min(last);
            let f = (u - j0 as f64).clamp(0.0, 1.0) as f32;
            if j1 == j0 {
                out.push((j0, vec![1.0]));
            } else {
                out.push((j0, vec![1.0 - f, f]));
            }
        }
    }
    out
}

impl Image {
    pub fn new(w: u32, h: u32) -> Image {
        Image { w, h, rgba: vec![0; w as usize * h as usize * 4] }
    }

    pub fn filled(w: u32, h: u32, c: [u8; 4]) -> Image {
        let n = w as usize * h as usize;
        let mut rgba = Vec::with_capacity(n * 4);
        for _ in 0..n {
            rgba.extend_from_slice(&c);
        }
        Image { w, h, rgba }
    }

    pub fn from_rgba(w: u32, h: u32, rgba: Vec<u8>) -> Image {
        assert_eq!(rgba.len(), w as usize * h as usize * 4, "rgba length does not match {w}x{h}");
        Image { w, h, rgba }
    }

    fn at(&self, x: u32, y: u32) -> usize {
        (y as usize * self.w as usize + x as usize) * 4
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.w && (y as u32) < self.h
    }

    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.w || y >= self.h {
            return [0; 4];
        }
        let i = self.at(x, y);
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    pub fn put(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if !self.inside(x, y) {
            return;
        }
        let i = self.at(x as u32, y as u32);
        self.rgba[i..i + 4].copy_from_slice(&c);
    }

    pub fn blend(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if !self.inside(x, y) || c[3] == 0 {
            return;
        }
        let i = self.at(x as u32, y as u32);
        if c[3] == 255 {
            self.rgba[i..i + 4].copy_from_slice(&c);
            return;
        }
        let a = c[3] as u32;
        for k in 0..3 {
            let d = self.rgba[i + k] as u32;
            self.rgba[i + k] = ((c[k] as u32 * a + d * (255 - a) + 127) / 255) as u8;
        }
        let da = self.rgba[i + 3] as u32;
        self.rgba[i + 3] = (a + (da * (255 - a) + 127) / 255).min(255) as u8;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, c: [u8; 4]) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x as i64 + w as i64).min(self.w as i64) as i32;
        let y1 = (y as i64 + h as i64).min(self.h as i64) as i32;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            if c[3] == 255 {
                let a = self.at(x0 as u32, yy as u32);
                let b = self.at(x1 as u32 - 1, yy as u32) + 4;
                for px in self.rgba[a..b].chunks_exact_mut(4) {
                    px.copy_from_slice(&c);
                }
            } else {
                for xx in x0..x1 {
                    self.blend(xx, yy, c);
                }
            }
        }
    }

    pub fn blit(&mut self, src: &Image, x: i32, y: i32) {
        for sy in 0..src.h {
            let dy = y + sy as i32;
            if dy < 0 || dy as u32 >= self.h {
                continue;
            }
            for sx in 0..src.w {
                let dx = x + sx as i32;
                if dx < 0 || dx as u32 >= self.w {
                    continue;
                }
                self.blend(dx, dy, src.get(sx, sy));
            }
        }
    }

    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Image {
        let x0 = x.min(self.w);
        let y0 = y.min(self.h);
        let x1 = x.saturating_add(w).min(self.w);
        let y1 = y.saturating_add(h).min(self.h);
        let mut out = Image::new(x1 - x0, y1 - y0);
        let row = (x1 - x0) as usize * 4;
        for yy in y0..y1 {
            let s = self.at(x0, yy);
            let d = ((yy - y0) as usize) * row;
            out.rgba[d..d + row].copy_from_slice(&self.rgba[s..s + row]);
        }
        out
    }

    pub fn resize(&self, w: u32, h: u32) -> Image {
        if w == 0 || h == 0 || self.w == 0 || self.h == 0 {
            return Image::new(w, h);
        }
        if w == self.w && h == self.h {
            return self.clone();
        }
        let lut = srgb_to_linear_lut();
        let (sw, sh) = (self.w as usize, self.h as usize);
        let mut lin = vec![0f32; sw * sh * 4];
        for (d, s) in lin.chunks_exact_mut(4).zip(self.rgba.chunks_exact(4)) {
            let a = s[3] as f32 / 255.0;
            d[0] = lut[s[0] as usize] * a;
            d[1] = lut[s[1] as usize] * a;
            d[2] = lut[s[2] as usize] * a;
            d[3] = a;
        }
        let tx = axis_taps(self.w, w);
        let ty = axis_taps(self.h, h);
        let dw = w as usize;
        let mut tmp = vec![0f32; dw * sh * 4];
        for y in 0..sh {
            let srow = &lin[y * sw * 4..(y + 1) * sw * 4];
            let drow = &mut tmp[y * dw * 4..(y + 1) * dw * 4];
            for (x, (j0, ws)) in tx.iter().enumerate() {
                let mut acc = [0f32; 4];
                for (k, wgt) in ws.iter().enumerate() {
                    let p = &srow[(j0 + k) * 4..(j0 + k) * 4 + 4];
                    for c in 0..4 {
                        acc[c] += p[c] * wgt;
                    }
                }
                drow[x * 4..x * 4 + 4].copy_from_slice(&acc);
            }
        }
        let mut out = Image::new(w, h);
        let mut acc = vec![0f32; dw * 4];
        for (y, (j0, ws)) in ty.iter().enumerate() {
            acc.fill(0.0);
            for (k, wgt) in ws.iter().enumerate() {
                let srow = &tmp[(j0 + k) * dw * 4..(j0 + k + 1) * dw * 4];
                for (a, s) in acc.iter_mut().zip(srow) {
                    *a += s * wgt;
                }
            }
            let drow = &mut out.rgba[y * dw * 4..(y + 1) * dw * 4];
            for (d, s) in drow.chunks_exact_mut(4).zip(acc.chunks_exact(4)) {
                let a = s[3].clamp(0.0, 1.0);
                if a <= 1e-6 {
                    d.copy_from_slice(&[0, 0, 0, 0]);
                    continue;
                }
                d[0] = linear_to_srgb(s[0] / a);
                d[1] = linear_to_srgb(s[1] / a);
                d[2] = linear_to_srgb(s[2] / a);
                d[3] = (a * 255.0 + 0.5) as u8;
            }
        }
        out
    }

    pub fn fit(&self, max_w: u32, max_h: u32) -> Image {
        if self.w == 0 || self.h == 0 {
            return Image::new(max_w.min(1), max_h.min(1));
        }
        let s = (max_w as f64 / self.w as f64).min(max_h as f64 / self.h as f64);
        let w = ((self.w as f64 * s).round() as u32).clamp(1, max_w.max(1));
        let h = ((self.h as f64 * s).round() as u32).clamp(1, max_h.max(1));
        self.resize(w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_put_blend_fill() {
        let mut im = Image::filled(4, 3, [10, 20, 30, 255]);
        assert_eq!(im.get(3, 2), [10, 20, 30, 255]);
        assert_eq!(im.get(9, 9), [0, 0, 0, 0]);
        im.put(1, 1, [200, 0, 0, 255]);
        assert_eq!(im.get(1, 1), [200, 0, 0, 255]);
        im.put(-1, 0, [1, 1, 1, 1]);
        im.blend(0, 0, [255, 255, 255, 128]);
        let p = im.get(0, 0);
        assert!((132..=134).contains(&p[0]), "{p:?}");
        im.fill_rect(-2, -2, 4, 4, [0, 255, 0, 255]);
        assert_eq!(im.get(1, 1), [0, 255, 0, 255]);
        assert_eq!(im.get(2, 2), [10, 20, 30, 255]);
        im.fill_rect(3, 0, 10, 1, [0, 0, 0, 0]);
        assert_eq!(im.get(3, 0), [10, 20, 30, 255]);
    }

    #[test]
    fn crop_and_blit() {
        let mut im = Image::new(5, 5);
        for y in 0..5 {
            for x in 0..5 {
                im.put(x, y, [x as u8 * 10, y as u8 * 10, 0, 255]);
            }
        }
        let c = im.crop(1, 2, 10, 2);
        assert_eq!((c.w, c.h), (4, 2));
        assert_eq!(c.get(0, 0), [10, 20, 0, 255]);
        let mut d = Image::filled(3, 3, [0, 0, 0, 255]);
        d.blit(&c, -1, 1);
        assert_eq!(d.get(0, 1), [20, 20, 0, 255]);
    }

    #[test]
    fn resize_constant_and_checker() {
        let im = Image::filled(37, 21, [90, 140, 200, 255]);
        for (w, h) in [(10, 6), (37, 21), (80, 50)] {
            let r = im.resize(w, h);
            assert_eq!((r.w, r.h), (w, h));
            for p in r.rgba.chunks_exact(4) {
                assert!((p[0] as i32 - 90).abs() <= 1 && (p[1] as i32 - 140).abs() <= 1 && (p[2] as i32 - 200).abs() <= 1, "{p:?}");
                assert_eq!(p[3], 255);
            }
        }
        let mut ch = Image::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                let v = if (x + y) % 2 == 0 { 255 } else { 0 };
                ch.put(x, y, [v, v, v, 255]);
            }
        }
        let r = ch.resize(16, 16);
        let p = r.get(7, 7);
        assert!((186..=189).contains(&p[0]), "linear-light average of black and white is sRGB 188, got {p:?}");
        let f = ch.fit(20, 100);
        assert_eq!((f.w, f.h), (20, 20));
    }
}
