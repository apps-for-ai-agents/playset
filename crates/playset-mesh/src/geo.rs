use glam::{Affine3A, EulerRot, Quat, Vec2, Vec3};

#[derive(Clone, Debug, Default)]
pub struct Geo {
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
    pub face: Vec<u32>,
    faces: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Xf(pub Affine3A);

impl Default for Xf {
    fn default() -> Self {
        Xf(Affine3A::IDENTITY)
    }
}

impl Xf {
    pub fn id() -> Xf {
        Xf(Affine3A::IDENTITY)
    }
    pub fn at(x: f32, y: f32, z: f32) -> Xf {
        Xf(Affine3A::from_translation(Vec3::new(x, y, z)))
    }
    pub fn atv(p: Vec3) -> Xf {
        Xf(Affine3A::from_translation(p))
    }
    pub fn s(self, x: f32, y: f32, z: f32) -> Xf {
        Xf(self.0 * Affine3A::from_scale(Vec3::new(x, y, z)))
    }
    pub fn su(self, k: f32) -> Xf {
        self.s(k, k, k)
    }
    pub fn sv(self, v: Vec3) -> Xf {
        Xf(self.0 * Affine3A::from_scale(v))
    }
    pub fn r(self, x: f32, y: f32, z: f32) -> Xf {
        let q = Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians());
        Xf(self.0 * Affine3A::from_quat(q))
    }
    pub fn rq(self, q: Quat) -> Xf {
        Xf(self.0 * Affine3A::from_quat(q))
    }
    pub fn rx(self, d: f32) -> Xf {
        Xf(self.0 * Affine3A::from_rotation_x(d.to_radians()))
    }
    pub fn ry(self, d: f32) -> Xf {
        Xf(self.0 * Affine3A::from_rotation_y(d.to_radians()))
    }
    pub fn rz(self, d: f32) -> Xf {
        Xf(self.0 * Affine3A::from_rotation_z(d.to_radians()))
    }
    pub fn t(self, x: f32, y: f32, z: f32) -> Xf {
        Xf(Affine3A::from_translation(Vec3::new(x, y, z)) * self.0)
    }
    pub fn tl(self, x: f32, y: f32, z: f32) -> Xf {
        Xf(self.0 * Affine3A::from_translation(Vec3::new(x, y, z)))
    }
    pub fn then(self, outer: Xf) -> Xf {
        Xf(outer.0 * self.0)
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.0.transform_point3(p)
    }
}

pub fn newell(pts: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        n.x += (a.y - b.y) * (a.z + b.z);
        n.y += (a.z - b.z) * (a.x + b.x);
        n.z += (a.x - b.x) * (a.y + b.y);
    }
    n.normalize_or_zero()
}

impl Geo {
    pub fn new() -> Geo {
        Geo::default()
    }
    pub fn v(&mut self, p: Vec3, n: Vec3) -> u32 {
        self.pos.push(p);
        self.nrm.push(n);
        (self.pos.len() - 1) as u32
    }
    pub fn new_face(&mut self) -> u32 {
        self.faces += 1;
        self.faces - 1
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32, f: u32) {
        self.tris.push([a, b, c]);
        self.face.push(f);
    }
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        let f = self.new_face();
        self.tri(a, b, c, f);
        self.tri(a, c, d, f);
    }
    pub fn poly(&mut self, pts: &[Vec3], outward: Vec3) {
        let mut n = newell(pts);
        let mut p = pts.to_vec();
        if n.dot(outward) < 0.0 {
            p.reverse();
            n = -n;
        }
        let f = self.new_face();
        let ids: Vec<u32> = p.iter().map(|&q| self.v(q, n)).collect();
        for i in 1..ids.len() - 1 {
            self.tri(ids[0], ids[i], ids[i + 1], f);
        }
    }
    pub fn cpoly(&mut self, pts: &[Vec3], center: Vec3) {
        let c = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
        self.poly(pts, c - center);
    }
    pub fn fix_winding(&mut self) {
        for t in self.tris.iter_mut() {
            let a = self.pos[t[0] as usize];
            let b = self.pos[t[1] as usize];
            let c = self.pos[t[2] as usize];
            let w = (b - a).cross(c - a);
            let n = self.nrm[t[0] as usize] + self.nrm[t[1] as usize] + self.nrm[t[2] as usize];
            if w.dot(n) < 0.0 {
                t.swap(1, 2);
            }
        }
    }
    pub fn append(&mut self, o: &Geo) {
        let base = self.pos.len() as u32;
        let fb = self.faces;
        self.pos.extend_from_slice(&o.pos);
        self.nrm.extend_from_slice(&o.nrm);
        for (t, f) in o.tris.iter().zip(o.face.iter()) {
            self.tris.push([t[0] + base, t[1] + base, t[2] + base]);
            self.face.push(f + fb);
        }
        self.faces += o.faces;
    }
    pub fn merged(mut self, o: Geo) -> Geo {
        self.append(&o);
        self
    }
    pub fn xf(mut self, x: Xf) -> Geo {
        let m = x.0;
        let nm = m.matrix3.inverse().transpose();
        for p in self.pos.iter_mut() {
            *p = m.transform_point3(*p);
        }
        for n in self.nrm.iter_mut() {
            *n = (nm * *n).normalize_or_zero();
        }
        if m.matrix3.determinant() < 0.0 {
            for t in self.tris.iter_mut() {
                t.swap(1, 2);
            }
        }
        self
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for &p in &self.pos {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        (lo, hi)
    }
    pub fn tri_count(&self) -> usize {
        self.tris.len()
    }
    pub fn map(mut self, f: impl Fn(Vec3) -> Vec3) -> Geo {
        for p in self.pos.iter_mut() {
            *p = f(*p);
        }
        self
    }
    pub fn signed_volume(&self) -> f32 {
        let mut v = 0.0;
        for t in &self.tris {
            let a = self.pos[t[0] as usize];
            let b = self.pos[t[1] as usize];
            let c = self.pos[t[2] as usize];
            v += a.dot(b.cross(c)) / 6.0;
        }
        v
    }
}

pub fn cube(s: Vec3) -> Geo {
    bevel_box(s, 0.0)
}

pub fn bevel_box(s: Vec3, bevel: f32) -> Geo {
    let h = s * 0.5;
    let b = bevel.min(h.x * 0.95).min(h.y * 0.95).min(h.z * 0.95).max(0.0);
    let e = h - Vec3::splat(b);
    let mut g = Geo::new();
    let c = Vec3::ZERO;
    for a in 0..3 {
        let u = (a + 1) % 3;
        let w = (a + 2) % 3;
        for &sg in &[-1.0f32, 1.0] {
            let mut pts = Vec::new();
            for &(cu, cw) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut p = Vec3::ZERO;
                p[a] = sg * h[a];
                p[u] = cu * e[u];
                p[w] = cw * e[w];
                pts.push(p);
            }
            g.cpoly(&pts, c);
        }
    }
    if b > 0.0 {
        for a in 0..3 {
            for bb in (a + 1)..3 {
                let cc = 3 - a - bb;
                for &sa in &[-1.0f32, 1.0] {
                    for &sb in &[-1.0f32, 1.0] {
                        let mut pts = Vec::new();
                        for (on_a, sc) in [(true, -1.0f32), (true, 1.0), (false, 1.0), (false, -1.0)] {
                            let mut p = Vec3::ZERO;
                            p[a] = sa * if on_a { h[a] } else { e[a] };
                            p[bb] = sb * if on_a { e[bb] } else { h[bb] };
                            p[cc] = sc * e[cc];
                            pts.push(p);
                        }
                        g.cpoly(&pts, c);
                    }
                }
            }
        }
        for &sx in &[-1.0f32, 1.0] {
            for &sy in &[-1.0f32, 1.0] {
                for &sz in &[-1.0f32, 1.0] {
                    let pts = [
                        Vec3::new(sx * h.x, sy * e.y, sz * e.z),
                        Vec3::new(sx * e.x, sy * h.y, sz * e.z),
                        Vec3::new(sx * e.x, sy * e.y, sz * h.z),
                    ];
                    g.cpoly(&pts, c);
                }
            }
        }
    }
    g
}

pub fn lathe(profile: &[(f32, f32)], seg: usize, cap_bottom: bool, cap_top: bool) -> Geo {
    let n = profile.len();
    let mut g = Geo::new();
    let seg = seg.max(3);
    let mut norms2: Vec<Vec2> = Vec::with_capacity(n);
    for j in 0..n {
        let p0 = if j > 0 { profile[j - 1] } else { profile[j] };
        let p1 = if j + 1 < n { profile[j + 1] } else { profile[j] };
        let t = Vec2::new(p1.0 - p0.0, p1.1 - p0.1);
        let mut nn = Vec2::new(t.y, -t.x).normalize_or_zero();
        if profile[j].0 < 1e-5 {
            nn = Vec2::new(0.0, if j == 0 { -1.0 } else { 1.0 });
        }
        norms2.push(nn);
    }
    let mut rows: Vec<Vec<u32>> = Vec::with_capacity(n);
    for j in 0..n {
        let (r, y) = profile[j];
        let nn = norms2[j];
        if r < 1e-5 {
            let id = g.v(Vec3::new(0.0, y, 0.0), Vec3::new(0.0, nn.y.signum(), 0.0));
            rows.push(vec![id; seg + 1]);
        } else {
            let mut row = Vec::with_capacity(seg + 1);
            for i in 0..=seg {
                let th = (i % seg) as f32 / seg as f32 * std::f32::consts::TAU;
                let (s, c) = th.sin_cos();
                let p = Vec3::new(r * c, y, -r * s);
                let nv = Vec3::new(nn.x * c, nn.y, -nn.x * s);
                if i < seg {
                    row.push(g.v(p, nv));
                } else {
                    row.push(row[0]);
                }
            }
            rows.push(row);
        }
    }
    for j in 0..n - 1 {
        let r0 = profile[j].0 < 1e-5;
        let r1 = profile[j + 1].0 < 1e-5;
        for i in 0..seg {
            let a = rows[j][i];
            let b = rows[j][i + 1];
            let c = rows[j + 1][i + 1];
            let d = rows[j + 1][i];
            if r0 && r1 {
                continue;
            } else if r0 {
                let f = g.new_face();
                g.tri(a, c, d, f);
            } else if r1 {
                let f = g.new_face();
                g.tri(a, b, c, f);
            } else {
                g.quad(a, b, c, d);
            }
        }
    }
    let cap = |g: &mut Geo, j: usize, up: bool| {
        let (r, y) = profile[j];
        if r < 1e-5 {
            return;
        }
        let nv = Vec3::new(0.0, if up { 1.0 } else { -1.0 }, 0.0);
        let f = g.new_face();
        let mut ring = Vec::new();
        for i in 0..seg {
            let th = i as f32 / seg as f32 * std::f32::consts::TAU;
            ring.push(g.v(Vec3::new(r * th.cos(), y, -r * th.sin()), nv));
        }
        for i in 1..seg - 1 {
            if up {
                g.tri(ring[0], ring[i], ring[i + 1], f);
            } else {
                g.tri(ring[0], ring[i + 1], ring[i], f);
            }
        }
    };
    if cap_bottom {
        cap(&mut g, 0, false);
    }
    if cap_top {
        cap(&mut g, n - 1, true);
    }
    g
}

pub fn cylinder(r: f32, h: f32, seg: usize) -> Geo {
    lathe(&[(r, 0.0), (r, h)], seg, true, true)
}

pub fn frustum(r0: f32, r1: f32, h: f32, seg: usize) -> Geo {
    if r1 < 1e-5 {
        return cone(r0, h, seg);
    }
    lathe(&[(r0, 0.0), (r1, h)], seg, true, true)
}

pub fn cone(r: f32, h: f32, seg: usize) -> Geo {
    lathe(&[(r, 0.0), (0.0, h)], seg, true, false)
}

pub fn prism(sides: usize, r: f32, h: f32) -> Geo {
    cylinder(r, h, sides)
}

pub fn uv_sphere(r: f32, seg: usize, rings: usize) -> Geo {
    let rings = rings.max(2);
    let prof: Vec<(f32, f32)> = (0..=rings)
        .map(|j| {
            let phi = std::f32::consts::PI * (1.0 - j as f32 / rings as f32);
            let s = phi.sin();
            (if j == 0 || j == rings { 0.0 } else { r * s }, r * phi.cos())
        })
        .collect();
    let mut g = lathe(&prof, seg, false, false);
    for (p, n) in g.pos.iter().zip(g.nrm.iter_mut()) {
        *n = p.normalize_or_zero();
    }
    g
}

pub fn hemisphere(r: f32, seg: usize, rings: usize) -> Geo {
    let rings = rings.max(1);
    let prof: Vec<(f32, f32)> = (0..=rings)
        .map(|j| {
            let a = std::f32::consts::FRAC_PI_2 * j as f32 / rings as f32;
            (if j == rings { 0.0 } else { r * a.cos() }, r * a.sin())
        })
        .collect();
    let mut g = lathe(&prof, seg, true, false);
    let nb = g.pos.len() - seg;
    for (i, (p, n)) in g.pos.iter().zip(g.nrm.iter_mut()).enumerate() {
        if i < nb {
            *n = p.normalize_or_zero();
        }
    }
    g
}

pub fn capsule(r: f32, h: f32, seg: usize, rings: usize) -> Geo {
    let half = ((h - 2.0 * r) * 0.5).max(0.0);
    let rings = rings.max(1);
    let mut prof = Vec::new();
    for j in 0..=rings {
        let a = std::f32::consts::FRAC_PI_2 * j as f32 / rings as f32;
        prof.push((if j == 0 { 0.0 } else { r * a.sin() }, -half - r * a.cos()));
    }
    for j in (if half < 1e-4 { 1 } else { 0 })..=rings {
        let a = std::f32::consts::FRAC_PI_2 * j as f32 / rings as f32;
        prof.push((if j == rings { 0.0 } else { r * a.cos() }, half + r * a.sin()));
    }
    let mut g = lathe(&prof, seg, false, false);
    for (p, n) in g.pos.iter().zip(g.nrm.iter_mut()) {
        let c = Vec3::new(0.0, p.y.clamp(-half, half), 0.0);
        *n = (*p - c).normalize_or_zero();
    }
    g
}

pub fn ico(r: f32, subdiv: u32) -> Geo {
    let t = (1.0 + 5f32.sqrt()) * 0.5;
    let mut v: Vec<Vec3> = [
        (-1.0, t, 0.0),
        (1.0, t, 0.0),
        (-1.0, -t, 0.0),
        (1.0, -t, 0.0),
        (0.0, -1.0, t),
        (0.0, 1.0, t),
        (0.0, -1.0, -t),
        (0.0, 1.0, -t),
        (t, 0.0, -1.0),
        (t, 0.0, 1.0),
        (-t, 0.0, -1.0),
        (-t, 0.0, 1.0),
    ]
    .iter()
    .map(|&(x, y, z)| Vec3::new(x, y, z).normalize())
    .collect();
    let mut f: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..subdiv {
        let mut cache = std::collections::HashMap::new();
        let mut mid = |a: u32, b: u32, v: &mut Vec<Vec3>| -> u32 {
            let k = if a < b { (a, b) } else { (b, a) };
            *cache.entry(k).or_insert_with(|| {
                v.push(((v[a as usize] + v[b as usize]) * 0.5).normalize());
                (v.len() - 1) as u32
            })
        };
        let mut nf = Vec::with_capacity(f.len() * 4);
        for t in &f {
            let ab = mid(t[0], t[1], &mut v);
            let bc = mid(t[1], t[2], &mut v);
            let ca = mid(t[2], t[0], &mut v);
            nf.push([t[0], ab, ca]);
            nf.push([t[1], bc, ab]);
            nf.push([t[2], ca, bc]);
            nf.push([ab, bc, ca]);
        }
        f = nf;
    }
    let mut g = Geo::new();
    for p in &v {
        g.v(*p * r, *p);
    }
    for t in &f {
        let fid = g.new_face();
        g.tri(t[0], t[1], t[2], fid);
    }
    g.fix_winding();
    g
}

pub fn torus(big_r: f32, r: f32, seg: usize, sides: usize) -> Geo {
    let mut g = Geo::new();
    let mut grid = vec![vec![0u32; sides + 1]; seg + 1];
    for i in 0..=seg {
        let th = (i % seg) as f32 / seg as f32 * std::f32::consts::TAU;
        for j in 0..=sides {
            if i == seg || j == sides {
                continue;
            }
            let ph = j as f32 / sides as f32 * std::f32::consts::TAU;
            let n = Vec3::new(ph.cos() * th.cos(), ph.sin(), -ph.cos() * th.sin());
            let p = Vec3::new((big_r + r * ph.cos()) * th.cos(), r * ph.sin(), -(big_r + r * ph.cos()) * th.sin());
            grid[i][j] = g.v(p, n);
        }
    }
    for i in 0..=seg {
        for j in 0..=sides {
            let ii = if i == seg { 0 } else { i };
            let jj = if j == sides { 0 } else { j };
            grid[i][j] = grid[ii][jj];
        }
    }
    for i in 0..seg {
        for j in 0..sides {
            g.quad(grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]);
        }
    }
    g.fix_winding();
    g
}

pub fn wedge(s: Vec3) -> Geo {
    let (x, y, z) = (s.x * 0.5, s.y, s.z * 0.5);
    let a = Vec3::new(-x, 0.0, -z);
    let b = Vec3::new(x, 0.0, -z);
    let c = Vec3::new(x, 0.0, z);
    let d = Vec3::new(-x, 0.0, z);
    let e = Vec3::new(-x, y, -z);
    let f = Vec3::new(x, y, -z);
    let ctr = Vec3::new(0.0, y / 3.0, -z / 3.0);
    let mut g = Geo::new();
    g.cpoly(&[a, b, c, d], ctr);
    g.cpoly(&[a, b, f, e], ctr);
    g.cpoly(&[d, c, f, e], ctr);
    g.cpoly(&[a, d, e], ctr);
    g.cpoly(&[b, c, f], ctr);
    g
}

pub fn plane(w: f32, d: f32, nx: usize, nz: usize) -> Geo {
    let mut g = Geo::new();
    let nx = nx.max(1);
    let nz = nz.max(1);
    let mut ids = vec![vec![0u32; nx + 1]; nz + 1];
    for k in 0..=nz {
        for i in 0..=nx {
            let p = Vec3::new(-w * 0.5 + w * i as f32 / nx as f32, 0.0, -d * 0.5 + d * k as f32 / nz as f32);
            ids[k][i] = g.v(p, Vec3::Y);
        }
    }
    for k in 0..nz {
        for i in 0..nx {
            if (i + k) % 2 == 0 {
                g.quad(ids[k][i], ids[k + 1][i], ids[k + 1][i + 1], ids[k][i + 1]);
            } else {
                g.quad(ids[k][i + 1], ids[k][i], ids[k + 1][i], ids[k + 1][i + 1]);
            }
        }
    }
    g.fix_winding();
    g
}

fn signed_area(p: &[Vec2]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let q = p[i];
        let r = p[(i + 1) % p.len()];
        a += q.x * r.y - r.x * q.y;
    }
    a * 0.5
}

pub fn triangulate(poly: &[Vec2]) -> Vec<[usize; 3]> {
    let n = poly.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if signed_area(poly) < 0.0 {
        idx.reverse();
    }
    let cross = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    let inside = |p: Vec2, a: Vec2, b: Vec2, c: Vec2| cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0;
    let mut guard = 0;
    while idx.len() > 3 && guard < 10000 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let ia = idx[(i + m - 1) % m];
            let ib = idx[i];
            let ic = idx[(i + 1) % m];
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross(a, b, c) <= 1e-9 {
                continue;
            }
            let mut ok = true;
            for &j in &idx {
                if j == ia || j == ib || j == ic {
                    continue;
                }
                if inside(poly[j], a, b, c) {
                    ok = false;
                    break;
                }
            }
            if ok {
                out.push([ia, ib, ic]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            let m = idx.len();
            out.push([idx[m - 1], idx[0], idx[1]]);
            idx.remove(0);
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

pub fn extrude(poly: &[Vec2], depth: f32) -> Geo {
    let mut p: Vec<Vec2> = poly.to_vec();
    if signed_area(&p) < 0.0 {
        p.reverse();
    }
    let n = p.len();
    let mut g = Geo::new();
    let tris = triangulate(&p);
    let hz = depth * 0.5;
    for (z, nz) in [(hz, 1.0f32), (-hz, -1.0)] {
        let f = g.new_face();
        let ids: Vec<u32> = p.iter().map(|q| g.v(Vec3::new(q.x, q.y, z), Vec3::new(0.0, 0.0, nz))).collect();
        for t in &tris {
            if nz > 0.0 {
                g.tri(ids[t[0]], ids[t[1]], ids[t[2]], f);
            } else {
                g.tri(ids[t[0]], ids[t[2]], ids[t[1]], f);
            }
        }
    }
    for i in 0..n {
        let a = p[i];
        let b = p[(i + 1) % n];
        let e = b - a;
        let nn = Vec3::new(e.y, -e.x, 0.0).normalize_or_zero();
        let ia = g.v(Vec3::new(a.x, a.y, hz), nn);
        let ib = g.v(Vec3::new(b.x, b.y, hz), nn);
        let ic = g.v(Vec3::new(b.x, b.y, -hz), nn);
        let id = g.v(Vec3::new(a.x, a.y, -hz), nn);
        g.quad(ia, ib, ic, id);
    }
    g.fix_winding();
    g
}

pub fn bevel_extrude(poly: &[Vec2], depth: f32, bevel: f32) -> Geo {
    let mut p: Vec<Vec2> = poly.to_vec();
    if signed_area(&p) < 0.0 {
        p.reverse();
    }
    let n = p.len();
    let inner: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = p[(i + n - 1) % n];
            let b = p[i];
            let c = p[(i + 1) % n];
            let n0 = Vec2::new((b - a).y, -(b - a).x).normalize_or_zero();
            let n1 = Vec2::new((c - b).y, -(c - b).x).normalize_or_zero();
            let m = (n0 + n1).normalize_or_zero();
            let k = m.dot(n0).max(0.35);
            b - m * (bevel / k)
        })
        .collect();
    let mut g = Geo::new();
    let tris = triangulate(&inner);
    let hz = depth * 0.5;
    let hz0 = (hz - bevel).max(0.0);
    for (z, nz) in [(hz, 1.0f32), (-hz, -1.0)] {
        let f = g.new_face();
        let ids: Vec<u32> = inner.iter().map(|q| g.v(Vec3::new(q.x, q.y, z), Vec3::new(0.0, 0.0, nz))).collect();
        for t in &tris {
            if nz > 0.0 {
                g.tri(ids[t[0]], ids[t[1]], ids[t[2]], f);
            } else {
                g.tri(ids[t[0]], ids[t[2]], ids[t[1]], f);
            }
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let e = p[j] - p[i];
        let nn = Vec3::new(e.y, -e.x, 0.0).normalize_or_zero();
        let rings = [
            (inner[i], inner[j], hz, nn + Vec3::Z),
            (p[i], p[j], hz0, nn),
            (p[i], p[j], -hz0, nn),
            (inner[i], inner[j], -hz, nn - Vec3::Z),
        ];
        for k in 0..3 {
            let (a0, b0, z0, n0) = rings[k];
            let (a1, b1, z1, n1) = rings[k + 1];
            let ia = g.v(Vec3::new(a0.x, a0.y, z0), n0.normalize());
            let ib = g.v(Vec3::new(b0.x, b0.y, z0), n0.normalize());
            let ic = g.v(Vec3::new(b1.x, b1.y, z1), n1.normalize());
            let id = g.v(Vec3::new(a1.x, a1.y, z1), n1.normalize());
            g.quad(ia, ib, ic, id);
        }
    }
    g.fix_winding();
    g
}

pub fn star_poly(points: usize, r_out: f32, r_in: f32) -> Vec<Vec2> {
    (0..points * 2)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 / (points * 2) as f32 * std::f32::consts::TAU;
            let r = if i % 2 == 0 { r_out } else { r_in };
            Vec2::new(a.cos() * r, a.sin() * r)
        })
        .collect()
}

pub fn heart_poly(r: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            Vec2::new(x, y) * (r / 16.0)
        })
        .collect()
}

pub fn circle_poly(r: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            Vec2::new(a.cos() * r, a.sin() * r)
        })
        .collect()
}

pub fn tube(path: &[Vec3], radius: &[f32], sides: usize) -> Geo {
    let mut g = Geo::new();
    let n = path.len();
    if n < 2 {
        return g;
    }
    let mut rows = Vec::new();
    let mut prev_side = Vec3::X;
    for i in 0..n {
        let t = if i == 0 {
            path[1] - path[0]
        } else if i == n - 1 {
            path[n - 1] - path[n - 2]
        } else {
            path[i + 1] - path[i - 1]
        }
        .normalize_or_zero();
        let mut side = prev_side - t * prev_side.dot(t);
        if side.length_squared() < 1e-6 {
            side = t.any_orthonormal_vector();
        }
        side = side.normalize();
        prev_side = side;
        let up = t.cross(side).normalize();
        let r = radius[i.min(radius.len() - 1)];
        let mut row = Vec::new();
        for k in 0..sides {
            let a = k as f32 / sides as f32 * std::f32::consts::TAU;
            let d = side * a.cos() + up * a.sin();
            row.push(g.v(path[i] + d * r, d));
        }
        rows.push(row);
    }
    for i in 0..n - 1 {
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            g.quad(rows[i][k], rows[i][k1], rows[i + 1][k1], rows[i + 1][k]);
        }
    }
    for (i, dir) in [(0usize, -1.0f32), (n - 1, 1.0)] {
        let t = if i == 0 { path[1] - path[0] } else { path[n - 1] - path[n - 2] }.normalize_or_zero() * dir;
        let r = radius[i.min(radius.len() - 1)];
        if r < 1e-4 {
            continue;
        }
        let pts: Vec<Vec3> = rows[i].iter().map(|&id| g.pos[id as usize]).collect();
        g.poly(&pts, t);
    }
    g.fix_winding();
    g
}

impl Geo {
    pub fn shift(self, d: Vec3) -> Geo {
        self.map(|p| p + d)
    }
    pub fn centered(self) -> Geo {
        let (lo, hi) = self.bounds();
        let c = (lo + hi) * 0.5;
        self.shift(-c)
    }
    pub fn grounded(self) -> Geo {
        let (lo, hi) = self.bounds();
        let c = (lo + hi) * 0.5;
        self.shift(Vec3::new(-c.x, -lo.y, -c.z))
    }
    pub fn split(&self, pred: impl Fn(Vec3, Vec3) -> bool) -> (Geo, Geo) {
        let mut a = Geo::new();
        let mut b = Geo::new();
        let mut fa = std::collections::HashMap::new();
        let mut fb = std::collections::HashMap::new();
        for (t, f) in self.tris.iter().zip(self.face.iter()) {
            let p = [self.pos[t[0] as usize], self.pos[t[1] as usize], self.pos[t[2] as usize]];
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let cen = (p[0] + p[1] + p[2]) / 3.0;
            let (g, fm) = if pred(cen, n) { (&mut a, &mut fa) } else { (&mut b, &mut fb) };
            let fid = *fm.entry(*f).or_insert_with(|| g.new_face());
            let ids: Vec<u32> = (0..3).map(|k| g.v(p[k], self.nrm[t[k] as usize])).collect();
            g.tri(ids[0], ids[1], ids[2], fid);
        }
        (a, b)
    }
    pub fn bucket(&self, n: usize, pick: impl Fn(Vec3, Vec3) -> usize) -> Vec<Geo> {
        let mut out: Vec<Geo> = (0..n.max(1)).map(|_| Geo::new()).collect();
        let mut fm: Vec<std::collections::HashMap<u32, u32>> = (0..n.max(1)).map(|_| std::collections::HashMap::new()).collect();
        for (t, f) in self.tris.iter().zip(self.face.iter()) {
            let p = [self.pos[t[0] as usize], self.pos[t[1] as usize], self.pos[t[2] as usize]];
            let nn = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let cen = (p[0] + p[1] + p[2]) / 3.0;
            let k = pick(cen, nn).min(out.len() - 1);
            let g = &mut out[k];
            let fid = *fm[k].entry(*f).or_insert_with(|| g.new_face());
            let ids: Vec<u32> = (0..3).map(|q| g.v(p[q], self.nrm[t[q] as usize])).collect();
            g.tri(ids[0], ids[1], ids[2], fid);
        }
        out
    }
    pub fn flipped(mut self) -> Geo {
        for t in self.tris.iter_mut() {
            t.swap(1, 2);
        }
        for n in self.nrm.iter_mut() {
            *n = -*n;
        }
        self
    }
    pub fn jag(self, amount: f32, freq: f32, seed: u32) -> Geo {
        let mut g = self;
        for p in g.pos.iter_mut() {
            let d = p.normalize_or_zero();
            let k = 1.0 + amount * crate::util::noise3(*p * freq + Vec3::splat(seed as f32 * 0.137), seed);
            *p = d * p.length() * k;
        }
        g
    }
}

pub fn thick_surface(f: impl Fn(f32, f32) -> Vec3, nu: usize, nv: usize, thick: f32) -> Geo {
    let mut g = Geo::new();
    let e = 1e-3;
    let mut front = vec![vec![0u32; nv + 1]; nu + 1];
    let mut back = vec![vec![0u32; nv + 1]; nu + 1];
    let mut pts = vec![vec![(Vec3::ZERO, Vec3::ZERO); nv + 1]; nu + 1];
    for i in 0..=nu {
        for j in 0..=nv {
            let u = i as f32 / nu as f32;
            let v = j as f32 / nv as f32;
            let p = f(u, v);
            let du = f((u + e).min(1.0), v) - f((u - e).max(0.0), v);
            let dv = f(u, (v + e).min(1.0)) - f(u, (v - e).max(0.0));
            let n = du.cross(dv).normalize_or_zero();
            pts[i][j] = (p, n);
            front[i][j] = g.v(p + n * thick * 0.5, n);
            back[i][j] = g.v(p - n * thick * 0.5, -n);
        }
    }
    for i in 0..nu {
        for j in 0..nv {
            g.quad(front[i][j], front[i + 1][j], front[i + 1][j + 1], front[i][j + 1]);
            g.quad(back[i][j], back[i][j + 1], back[i + 1][j + 1], back[i + 1][j]);
        }
    }
    let edge = |a: (usize, usize), b: (usize, usize), out: Vec3, g: &mut Geo| {
        let pa = pts[a.0][a.1];
        let pb = pts[b.0][b.1];
        let o = out.normalize_or_zero();
        let ids = [
            g.v(pa.0 + pa.1 * thick * 0.5, o),
            g.v(pb.0 + pb.1 * thick * 0.5, o),
            g.v(pb.0 - pb.1 * thick * 0.5, o),
            g.v(pa.0 - pa.1 * thick * 0.5, o),
        ];
        g.quad(ids[0], ids[1], ids[2], ids[3]);
    };
    let center = {
        let mut s = Vec3::ZERO;
        for row in &pts {
            for p in row {
                s += p.0;
            }
        }
        s / ((nu + 1) * (nv + 1)) as f32
    };
    for i in 0..nu {
        for &j in &[0usize, nv] {
            let m = (pts[i][j].0 + pts[i + 1][j].0) * 0.5;
            edge((i, j), (i + 1, j), m - center, &mut g);
        }
    }
    for j in 0..nv {
        for &i in &[0usize, nu] {
            let m = (pts[i][j].0 + pts[i][j + 1].0) * 0.5;
            edge((i, j), (i, j + 1), m - center, &mut g);
        }
    }
    g.fix_winding();
    g
}

pub fn leaf(path: &[Vec3], widths: &[f32], up: Vec3, thick: f32) -> Geo {
    let mut g = Geo::new();
    let n = path.len();
    let mut rows = Vec::new();
    for i in 0..n {
        let t = if i == 0 { path[1] - path[0] } else if i == n - 1 { path[n - 1] - path[n - 2] } else { path[i + 1] - path[i - 1] }.normalize_or_zero();
        let side = t.cross(up).normalize_or_zero();
        let nup = side.cross(t).normalize_or_zero();
        let w = widths[i.min(widths.len() - 1)];
        let p = path[i];
        let fold = nup * w * 0.25;
        rows.push([
            g.v(p + side * w - fold * 0.2, side),
            g.v(p + nup * thick + fold * 0.0, nup),
            g.v(p - side * w - fold * 0.2, -side),
            g.v(p - nup * thick, -nup),
        ]);
    }
    for i in 0..n - 1 {
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            g.quad(rows[i][k], rows[i][k1], rows[i + 1][k1], rows[i + 1][k]);
        }
    }
    g.fix_winding();
    g
}

pub fn loft(sections: &[(f32, Vec<Vec2>)], cap_back: bool, cap_front: bool) -> Geo {
    let mut g = Geo::new();
    let n = sections[0].1.len();
    let mut rows = Vec::new();
    for (z, pts) in sections {
        let cen = pts.iter().copied().sum::<Vec2>() / pts.len() as f32;
        let row: Vec<u32> = pts
            .iter()
            .map(|p| {
                let d = (*p - cen).normalize_or_zero();
                g.v(Vec3::new(p.x, p.y, *z), Vec3::new(d.x, d.y, 0.0))
            })
            .collect();
        rows.push(row);
    }
    for i in 0..sections.len() - 1 {
        for k in 0..n {
            let k1 = (k + 1) % n;
            g.quad(rows[i][k], rows[i][k1], rows[i + 1][k1], rows[i + 1][k]);
        }
    }
    let ends = [(0usize, -1.0f32, cap_back), (sections.len() - 1, 1.0, cap_front)];
    for (i, dir, on) in ends {
        if !on {
            continue;
        }
        let pts: Vec<Vec3> = rows[i].iter().map(|&id| g.pos[id as usize]).collect();
        let tri = triangulate(&sections[i].1);
        let f = g.new_face();
        let nn = Vec3::new(0.0, 0.0, dir);
        let ids: Vec<u32> = pts.iter().map(|p| g.v(*p, nn)).collect();
        for t in tri {
            g.tri(ids[t[0]], ids[t[1]], ids[t[2]], f);
        }
    }
    g.fix_winding();
    g
}

pub fn round_box(s: Vec3, r: f32) -> Geo {
    round_box_n(s, r, 2)
}

pub fn round_box_n(s: Vec3, r: f32, n: usize) -> Geo {
    let h = s * 0.5;
    let r = r.min(h.min_element() * 0.999).max(0.001);
    let e = h - Vec3::splat(r);
    let n = n.max(1);
    let mut grid: Vec<(f32, f32)> = (0..=n).map(|k| (-(std::f32::consts::FRAC_PI_4 * (1.0 - k as f32 / n as f32)).tan(), -1.0)).collect();
    let back: Vec<(f32, f32)> = grid.iter().rev().map(|&(u, _)| (-u, 1.0)).collect();
    grid.extend(back);
    let m = grid.len();
    let mut g = Geo::new();
    for a in 0..3 {
        let ua = (a + 1) % 3;
        let va = (a + 2) % 3;
        for &sg in &[-1.0f32, 1.0] {
            let mut ids = vec![vec![0u32; m]; m];
            for (i, &(u, su)) in grid.iter().enumerate() {
                for (j, &(v, sv)) in grid.iter().enumerate() {
                    let mut d = Vec3::ZERO;
                    d[a] = sg;
                    d[ua] = u;
                    d[va] = v;
                    let d = d.normalize();
                    let mut off = Vec3::ZERO;
                    off[a] = sg * e[a];
                    off[ua] = su * e[ua];
                    off[va] = sv * e[va];
                    ids[i][j] = g.v(off + d * r, d);
                }
            }
            for i in 0..m - 1 {
                for j in 0..m - 1 {
                    g.quad(ids[i][j], ids[i + 1][j], ids[i + 1][j + 1], ids[i][j + 1]);
                }
            }
        }
    }
    g.fix_winding();
    g
}
