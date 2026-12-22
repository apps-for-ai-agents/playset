use glam::Vec3;
use playset_scene::srgb_to_linear;

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
        r.next();
        r
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn sym(&mut self, a: f32) -> f32 {
        self.range(-a, a)
    }
    pub fn int(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.int(v.len())]
    }
    pub fn vec(&mut self, a: f32) -> Vec3 {
        Vec3::new(self.sym(a), self.sym(a), self.sym(a))
    }
}

pub fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

pub fn hash3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let h = hash_u32((x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f) ^ seed.wrapping_mul(0x1656_67b1));
    (h >> 8) as f32 / (1u32 << 24) as f32
}

pub fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

pub fn noise3(p: Vec3, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let u = Vec3::new(fade(f.x), fade(f.y), fade(f.z));
    let h = |dx: i32, dy: i32, dz: i32| hash3(x + dx, y + dy, z + dz, seed);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = l(h(0, 0, 0), h(1, 0, 0), u.x);
    let x10 = l(h(0, 1, 0), h(1, 1, 0), u.x);
    let x01 = l(h(0, 0, 1), h(1, 0, 1), u.x);
    let x11 = l(h(0, 1, 1), h(1, 1, 1), u.x);
    l(l(x00, x10, u.y), l(x01, x11, u.y), u.z) * 2.0 - 1.0
}

pub fn noise2(x: f32, z: f32, seed: u32) -> f32 {
    noise3(Vec3::new(x, 0.37, z), seed)
}

pub fn fbm2(x: f32, z: f32, oct: u32, seed: u32) -> f32 {
    let mut a = 0.5;
    let mut f = 1.0;
    let mut s = 0.0;
    let mut n = 0.0;
    for o in 0..oct {
        s += a * noise2(x * f, z * f, seed.wrapping_add(o * 101));
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    s / n
}

pub fn ridged2(x: f32, z: f32, oct: u32, seed: u32) -> f32 {
    let mut a = 0.5;
    let mut f = 1.0;
    let mut s = 0.0;
    let mut n = 0.0;
    for o in 0..oct {
        let v = 1.0 - noise2(x * f, z * f, seed.wrapping_add(o * 131)).abs();
        s += a * v * v;
        n += a;
        a *= 0.5;
        f *= 2.1;
    }
    s / n
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn c(hex: u32) -> Vec3 {
    let r = ((hex >> 16) & 255) as f32 / 255.0;
    let g = ((hex >> 8) & 255) as f32 / 255.0;
    let b = (hex & 255) as f32 / 255.0;
    Vec3::new(srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b))
}

pub fn to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

pub fn shade(a: Vec3, k: f32) -> Vec3 {
    let s = Vec3::new(to_srgb(a.x), to_srgb(a.y), to_srgb(a.z)) * k;
    Vec3::new(srgb_to_linear(s.x.clamp(0.0, 1.0)), srgb_to_linear(s.y.clamp(0.0, 1.0)), srgb_to_linear(s.z.clamp(0.0, 1.0)))
}

fn rgb_to_hsv(c: Vec3) -> Vec3 {
    let mx = c.max_element();
    let mn = c.min_element();
    let d = mx - mn;
    let h = if d < 1e-6 {
        0.0
    } else if mx == c.x {
        60.0 * (((c.y - c.z) / d).rem_euclid(6.0))
    } else if mx == c.y {
        60.0 * ((c.z - c.x) / d + 2.0)
    } else {
        60.0 * ((c.x - c.y) / d + 4.0)
    };
    let s = if mx < 1e-6 { 0.0 } else { d / mx };
    Vec3::new(h, s, mx)
}

fn hsv_to_rgb(h: Vec3) -> Vec3 {
    let (hh, s, v) = (h.x.rem_euclid(360.0), h.y.clamp(0.0, 1.0), h.z.clamp(0.0, 1.0));
    let cc = v * s;
    let x = cc * (1.0 - ((hh / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - cc;
    let (r, g, b) = match (hh / 60.0) as i32 {
        0 => (cc, x, 0.0),
        1 => (x, cc, 0.0),
        2 => (0.0, cc, x),
        3 => (0.0, x, cc),
        4 => (x, 0.0, cc),
        _ => (cc, 0.0, x),
    };
    Vec3::new(r + m, g + m, b + m)
}

pub fn hsv_adjust(a: Vec3, dh: f32, ks: f32, kv: f32) -> Vec3 {
    let s = Vec3::new(to_srgb(a.x), to_srgb(a.y), to_srgb(a.z));
    let mut h = rgb_to_hsv(s);
    h.x += dh;
    h.y *= ks;
    h.z *= kv;
    let r = hsv_to_rgb(h);
    Vec3::new(srgb_to_linear(r.x), srgb_to_linear(r.y), srgb_to_linear(r.z))
}

pub fn vary(a: Vec3, rng: &mut Rng, dh: f32, dv: f32) -> Vec3 {
    let h = rng.sym(dh);
    let s = 1.0 + rng.sym(dv * 0.5);
    let v = 1.0 + rng.sym(dv);
    hsv_adjust(a, h, s, v)
}
