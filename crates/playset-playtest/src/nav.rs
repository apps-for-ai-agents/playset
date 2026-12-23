use crate::world::Caps;
use glam::{Vec2, Vec3};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const STEP: f32 = 0.4;
pub const MAX_SLOPE: f32 = 1.0;
const MARGIN: f32 = 0.9;

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub lo: Vec2,
    pub hi: Vec2,
    pub top: f32,
    pub bottom: f32,
    pub ent: u32,
    pub slope: f32,
    pub up: Vec2,
    pub round: bool,
    pub mover: Option<usize>,
}

impl Surface {
    fn c2(&self) -> Vec2 {
        (self.lo + self.hi) * 0.5
    }
    fn half2(&self) -> Vec2 {
        ((self.hi - self.lo) * 0.5).max(Vec2::splat(0.01))
    }
    pub fn contains(&self, p: Vec2, pad: f32) -> bool {
        if self.round {
            let a = (self.half2() + Vec2::splat(pad)).max(Vec2::splat(0.01));
            let d = (p - self.c2()) / a;
            return d.length_squared() <= 1.0;
        }
        p.x >= self.lo.x - pad && p.x <= self.hi.x + pad && p.y >= self.lo.y - pad && p.y <= self.hi.y + pad
    }
    pub fn clamp(&self, p: Vec2) -> Vec2 {
        if self.round {
            let c = self.c2();
            let n = ((p - c) / self.half2()).length();
            return if n <= 1.0 { p } else { c + (p - c) / n };
        }
        p.clamp(self.lo, self.hi)
    }
    fn reach_along(&self, u: Vec2) -> f32 {
        let h = self.half2();
        if self.round {
            1.0 / ((u.x / h.x).powi(2) + (u.y / h.y).powi(2)).sqrt().max(1e-4)
        } else {
            (h.x / u.x.abs().max(1e-4)).min(h.y / u.y.abs().max(1e-4))
        }
    }
    pub fn centre(&self) -> Vec3 {
        let c = (self.lo + self.hi) * 0.5;
        Vec3::new(c.x, self.top, c.y)
    }
    pub fn gap_to(&self, o: &Surface) -> f32 {
        if self.round || o.round {
            let d = o.c2() - self.c2();
            let l = d.length();
            if l < 1e-4 {
                return 0.0;
            }
            let u = d / l;
            return (l - self.reach_along(u) - o.reach_along(-u)).max(0.0);
        }
        let dx = (o.lo.x - self.hi.x).max(self.lo.x - o.hi.x).max(0.0);
        let dz = (o.lo.y - self.hi.y).max(self.lo.y - o.hi.y).max(0.0);
        (dx * dx + dz * dz).sqrt()
    }
    pub fn dist_xz(&self, p: Vec2) -> f32 {
        (self.clamp(p) - p).length()
    }
    pub fn area(&self) -> f32 {
        (self.hi.x - self.lo.x) * (self.hi.y - self.lo.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Walk,
    Jump,
    Drop,
    Ride,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub kind: Link,
    pub from_pt: Vec3,
    pub to_pt: Vec3,
    pub cost: f32,
    pub gap: f32,
    pub rise: f32,
    pub hop: bool,
    pub station: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct Nav {
    pub surfaces: Vec<Surface>,
    pub edges: Vec<Vec<Edge>>,
    pub body_height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    TooHigh { floor: Vec3, above: f32, need_jump: f32 },
    TooFar { from: Vec3, to: Vec3, gap: f32, rise: f32, need_jump: f32 },
    NoFloor { nearest: Vec3, dist: f32, above: f32 },
}

fn closest_pair(a: &Surface, b: &Surface) -> (Vec2, Vec2) {
    if a.round || b.round {
        let mut pa = a.clamp(b.c2());
        let mut pb = b.clamp(pa);
        pa = a.clamp(pb);
        pb = b.clamp(pa);
        return (pa, pb);
    }
    let bx = |lo: f32, hi: f32, olo: f32, ohi: f32| -> (f32, f32) {
        if hi < olo {
            (hi, olo)
        } else if ohi < lo {
            (lo, ohi)
        } else {
            let m = (lo.max(olo) + hi.min(ohi)) * 0.5;
            (m, m)
        }
    };
    let (ax, bxv) = bx(a.lo.x, a.hi.x, b.lo.x, b.hi.x);
    let (az, bz) = bx(a.lo.y, a.hi.y, b.lo.y, b.hi.y);
    (Vec2::new(ax, az), Vec2::new(bxv, bz))
}

fn kick_reach(a: &Surface, b: &Surface, rise: f32, c: &Caps) -> Option<f32> {
    if a.slope < 0.05 {
        return None;
    }
    let dir = ((b.lo + b.hi) * 0.5 - (a.lo + a.hi) * 0.5).normalize_or_zero();
    if dir.dot(a.up) < 0.7 {
        return None;
    }
    let g = c.gravity.max(0.1);
    let s = a.slope.min(MAX_SLOPE);
    let k = (1.0 + s * s).sqrt();
    let v = c.run_speed;
    let vy = v * s / k + (2.0 * g * c.jump_height.max(0.0)).sqrt();
    let vx = v / k;
    let disc = vy * vy - 2.0 * g * rise;
    if disc < 0.0 {
        return None;
    }
    Some(vx * (vy + disc.sqrt()) / g)
}

fn inset(s: &Surface, p: Vec2, toward: Vec2, d: f32) -> Vec2 {
    let dir = (toward - p).normalize_or_zero();
    let q = p + dir * d;
    s.clamp(q)
}

fn reach_max(caps: Option<&Caps>) -> f32 {
    caps.map(|c| (c.run_speed * (100.0 / c.gravity.max(1.0)).sqrt()).max(c.reach(0.0))).unwrap_or(4.0) + 1.0
}

fn link(a: &Surface, b: &Surface, caps: Option<&Caps>, player_half: Vec3, reach_max: f32) -> Option<Edge> {
    let gap = a.gap_to(b);
    if gap > reach_max {
        return None;
    }
    let rise = b.top - a.top;
    let (pa, pb) = closest_pair(a, b);
    let overlap = gap == 0.0;
    let mut kind = None;
    let lean = |s: &Surface| if s.slope > 0.02 { s.slope.min(MAX_SLOPE) * (s.hi - s.lo).length() * 0.5 } else { 0.0 };
    let allow = STEP + lean(a) + lean(b);
    let sloped = a.slope > 0.02 || b.slope > 0.02;
    if gap <= 0.15 && (rise.abs() <= allow || (sloped && rise < 0.0 && rise >= -(allow + 0.6))) {
        kind = Some(Link::Walk);
    } else if a.ent == b.ent {
        return None;
    } else if let Some(c) = caps {
        let gap = if a.round || b.round { (gap - player_half.x.max(player_half.z)).max(0.0) } else { gap };
        if rise <= -STEP {
            let fall_reach = c.run_speed * (2.0 * (-rise) / c.gravity).sqrt();
            if gap <= fall_reach.max(c.reach(rise) * MARGIN) {
                kind = Some(Link::Drop);
            }
        } else if b.slope > 0.05 {
        } else if c.jump_height > 0.0 && rise <= c.jump_height * 0.97 && gap <= c.reach(rise) * MARGIN {
            kind = Some(Link::Jump);
        } else if let Some(r) = kick_reach(a, b, rise, c) {
            if gap <= r * MARGIN {
                kind = Some(Link::Jump);
            }
        }
    } else if rise <= -STEP && gap <= 1.0 {
        kind = Some(Link::Drop);
    }
    let kind = kind?;
    let (from2, to2) = if overlap && rise > STEP {
        let bc = (b.lo + b.hi) * 0.5;
        let cands = [Vec2::new(b.lo.x - 0.6, bc.y), Vec2::new(b.hi.x + 0.6, bc.y), Vec2::new(bc.x, b.lo.y - 0.6), Vec2::new(bc.x, b.hi.y + 0.6)];
        let ac = (a.lo + a.hi) * 0.5;
        let best = cands.iter().filter(|c| a.contains(**c, 0.0)).min_by(|x, y| (**x - ac).length().partial_cmp(&(**y - ac).length()).unwrap_or(Ordering::Equal)).copied();
        let p = best?;
        (p, b.clamp(p))
    } else if overlap && rise < -STEP {
        let bc = (b.lo + b.hi) * 0.5;
        let edge_pt = a.clamp(bc + (bc - (a.lo + a.hi) * 0.5).normalize_or_zero() * 1000.0);
        (edge_pt, b.clamp(edge_pt + (edge_pt - (a.lo + a.hi) * 0.5).normalize_or_zero() * 0.8))
    } else {
        (pa, pb)
    };
    let to2 = inset(b, to2, (b.lo + b.hi) * 0.5, 0.6_f32.min((b.hi - b.lo).min_element() * 0.5));
    let from_pt = Vec3::new(from2.x, a.top, from2.y);
    let to_pt = Vec3::new(to2.x, b.top, to2.y);
    let cost = (to_pt - from_pt).length() + if kind == Link::Jump { 1.5 } else { 0.0 };
    Some(Edge { from: 0, to: 0, kind, from_pt, to_pt, cost, gap, rise, hop: kind == Link::Jump, station: Vec3::ZERO })
}

impl Nav {
    pub fn build(statics: &[(Vec3, Vec3, u32)], tiles: &[crate::world::Tile], round: &[u32], caps: Option<&Caps>, player_half: Vec3) -> Nav {
        let body = player_half.y * 2.0;
        let mut surfaces: Vec<Surface> = Vec::new();
        for t in tiles {
            surfaces.push(Surface { lo: t.lo, hi: t.hi, top: t.top, bottom: t.top - 0.3, ent: t.ent, slope: t.slope, up: t.up, round: false, mover: None });
        }
        for (lo, hi, id) in statics {
            if (hi.x - lo.x) < 0.25 || (hi.z - lo.z) < 0.25 {
                continue;
            }
            let s = Surface { lo: Vec2::new(lo.x, lo.z), hi: Vec2::new(hi.x, hi.z), top: hi.y, bottom: lo.y, ent: *id, slope: 0.0, up: Vec2::ZERO, round: round.contains(id), mover: None };
            let covered = statics.iter().any(|(l2, h2, id2)| {
                id2 != id && l2.y <= hi.y + 0.05 && h2.y > hi.y + 0.05 && l2.y < hi.y + body && l2.x <= lo.x && h2.x >= hi.x && l2.z <= lo.z && h2.z >= hi.z
            });
            if !covered {
                surfaces.push(s);
            }
        }
        let n = surfaces.len();
        let mut edges: Vec<Vec<Edge>> = vec![Vec::new(); n];
        let reach_max = reach_max(caps);
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                if let Some(e) = link(&surfaces[i], &surfaces[j], caps, player_half, reach_max) {
                    edges[i].push(Edge { from: i, to: j, ..e });
                }
            }
        }
        let ntiles = tiles.len();
        let mut ring: Vec<u32> = vec![u32::MAX; n];
        let mut queue: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
        for (i, r) in ring.iter_mut().enumerate().take(ntiles) {
            if edges[i].iter().filter(|e| e.kind == Link::Walk).count() < 8 {
                *r = 0;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            for e in &edges[i] {
                if e.kind == Link::Walk && e.to < ntiles && ring[e.to] == u32::MAX {
                    ring[e.to] = ring[i] + 1;
                    queue.push_back(e.to);
                }
            }
        }
        let mut centre: std::collections::HashMap<u32, (Vec2, f32)> = std::collections::HashMap::new();
        for t in tiles {
            let c = centre.entry(t.ent).or_insert((Vec2::ZERO, 0.0));
            c.0 += (t.lo + t.hi) * 0.5;
            c.1 += 1.0;
        }
        for list in edges.iter_mut() {
            for e in list.iter_mut() {
                if e.kind == Link::Walk && e.to < ntiles && ring[e.to] < 3 {
                    e.cost *= [4.0, 2.0, 1.3][ring[e.to] as usize];
                }
                if e.kind != Link::Walk && (e.from < ntiles || e.to < ntiles) {
                    e.cost += 2.0;
                }
                if e.kind != Link::Walk {
                    let dir = Vec2::new(e.to_pt.x - e.from_pt.x, e.to_pt.z - e.from_pt.z).normalize_or_zero();
                    for (idx, pt) in [(e.from, e.from_pt), (e.to, e.to_pt)] {
                        if idx >= ntiles {
                            continue;
                        }
                        if let Some((sum, k)) = centre.get(&surfaces[idx].ent) {
                            let off = Vec2::new(pt.x, pt.z) - *sum / *k;
                            e.cost += (off - dir * off.dot(dir)).length() * 2.0;
                        }
                    }
                }
            }
        }
        for list in edges.iter_mut() {
            let (mut walk, mut other): (Vec<Edge>, Vec<Edge>) = list.drain(..).partition(|e| e.kind == Link::Walk);
            if other.len() > 48 {
                other.sort_by(|a, b| a.cost.total_cmp(&b.cost));
                other.truncate(48);
            }
            walk.extend(other);
            *list = walk;
        }
        Nav { surfaces, edges, body_height: body }
    }

    pub fn walk_dist(&self, from: usize, to: usize, max: f32) -> Option<f32> {
        let mut dist = vec![f32::MAX; self.surfaces.len()];
        let mut heap = BinaryHeap::new();
        dist[from] = 0.0;
        heap.push(Node(0.0, from));
        while let Some(Node(d, i)) = heap.pop() {
            if i == to {
                return Some(d);
            }
            if d > dist[i] || d > max {
                continue;
            }
            for e in self.edges[i].iter().filter(|e| e.kind == Link::Walk) {
                let nd = d + (e.to_pt - e.from_pt).length().max(0.1);
                if nd < dist[e.to] {
                    dist[e.to] = nd;
                    heap.push(Node(nd, e.to));
                }
            }
        }
        None
    }

    pub fn add_movers(&mut self, movers: &[crate::world::Mover], caps: Option<&Caps>, player_half: Vec3) {
        let fixed: Vec<usize> = (0..self.surfaces.len()).filter(|&i| self.surfaces[i].mover.is_none()).collect();
        let reach_max = reach_max(caps);
        let run = caps.map(|c| c.run_speed).unwrap_or(6.0).max(1.0);
        for (m, mv) in movers.iter().enumerate() {
            let node = self.surfaces.len();
            let top_of = |c: Vec3| Surface {
                lo: Vec2::new(c.x - mv.half.x, c.z - mv.half.z),
                hi: Vec2::new(c.x + mv.half.x, c.z + mv.half.z),
                top: c.y + mv.half.y,
                bottom: c.y - mv.half.y,
                ent: mv.ent,
                slope: 0.0,
                up: Vec2::ZERO,
                round: false,
                mover: None,
            };
            self.surfaces.push(Surface { mover: Some(m), ..top_of(mv.track[0]) });
            self.edges.push(Vec::new());
            let cycle = mv.cycle();
            let wait = cycle * 0.5 * run;
            let samples = ((cycle / mv.dt).round() as usize + 1).min(mv.track.len());
            let mut board: std::collections::HashMap<usize, Edge> = std::collections::HashMap::new();
            let mut alight: std::collections::HashMap<usize, Edge> = std::collections::HashMap::new();
            let rank = |e: &Edge| e.cost + if e.kind == Link::Walk { 0.0 } else { 1.0 };
            for c in mv.track.iter().take(samples) {
                let top = top_of(*c);
                let station = *c + Vec3::Y * mv.half.y;
                for &j in &fixed {
                    let sj = &self.surfaces[j];
                    if sj.ent == mv.ent || sj.gap_to(&top) > reach_max {
                        continue;
                    }
                    if let Some(e) = link(sj, &top, caps, player_half, reach_max).map(|e| Edge { station, ..e }) {
                        if board.get(&j).is_none_or(|b| rank(&e) < rank(b)) {
                            board.insert(j, e);
                        }
                    }
                    if let Some(e) = link(&top, sj, caps, player_half, reach_max).map(|e| Edge { station, ..e }) {
                        if alight.get(&j).is_none_or(|b| rank(&e) < rank(b)) {
                            alight.insert(j, e);
                        }
                    }
                }
            }
            for (j, e) in board {
                self.edges[j].push(Edge { from: j, to: node, kind: Link::Ride, cost: e.cost + wait, ..e });
            }
            let mut out: Vec<Edge> = alight.into_iter().map(|(j, e)| Edge { from: node, to: j, kind: Link::Ride, cost: e.cost + wait, ..e }).collect();
            out.sort_by(|a, b| a.cost.total_cmp(&b.cost));
            out.truncate(64);
            self.edges[node] = out;
        }
    }

    pub fn mover_at(&self, feet: Vec3, below: f32, above: f32, top_now: &dyn Fn(usize) -> Option<Vec3>) -> Option<usize> {
        let p = Vec2::new(feet.x, feet.z);
        self.surfaces.iter().enumerate().find_map(|(i, s)| {
            let m = s.mover?;
            let c = top_now(m)?;
            let half = (s.hi - s.lo) * 0.5;
            let d = (p - Vec2::new(c.x, c.z)).abs();
            (d.x <= half.x + 0.2 && d.y <= half.y + 0.2 && feet.y - c.y > -below && feet.y - c.y < above).then_some(i)
        })
    }

    pub fn surface_at(&self, feet: Vec3) -> Option<usize> {
        let p = Vec2::new(feet.x, feet.z);
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, s) in self.surfaces.iter().enumerate() {
            if s.mover.is_none() && s.contains(p, 0.45) && s.top <= feet.y + 0.35 && s.top >= feet.y - 1.5 {
                let d = (feet.y - s.top).abs();
                let off = s.dist_xz(p);
                let better = match best {
                    None => true,
                    Some((_, bd, bo)) if (d - bd).abs() < 0.05 => off < bo,
                    Some((_, bd, _)) => d < bd,
                };
                if better {
                    best = Some((i, d, off));
                }
            }
        }
        best.map(|b| b.0)
    }

    pub fn nearest_surface(&self, p: Vec3) -> Option<usize> {
        if let Some(s) = self.surface_at(p) {
            return Some(s);
        }
        let q = Vec2::new(p.x, p.z);
        self.surfaces
            .iter()
            .enumerate()
            .filter(|(_, s)| s.mover.is_none() && s.top <= p.y + 0.5)
            .min_by(|(_, a), (_, b)| {
                let da = a.dist_xz(q) + (p.y - a.top).abs() * 0.5;
                let db = b.dist_xz(q) + (p.y - b.top).abs() * 0.5;
                da.partial_cmp(&db).unwrap_or(Ordering::Equal)
            })
            .map(|(i, _)| i)
    }

    pub fn reachable(&self, from: usize) -> Vec<bool> {
        let mut seen = vec![false; self.surfaces.len()];
        if from >= seen.len() {
            return seen;
        }
        let mut stack = vec![from];
        seen[from] = true;
        while let Some(i) = stack.pop() {
            for e in &self.edges[i] {
                if !seen[e.to] {
                    seen[e.to] = true;
                    stack.push(e.to);
                }
            }
        }
        seen
    }

    pub fn touchable_from(&self, s: usize, target: Vec3, half: Vec3, player_half: Vec3, caps: &Caps) -> bool {
        let sf = &self.surfaces[s];
        if sf.mover.is_some() {
            return false;
        }
        let pad = player_half.x.max(player_half.z) + half.x.max(half.z);
        if !sf.contains(Vec2::new(target.x, target.z), pad) {
            return false;
        }
        let bottom = target.y - half.y;
        let top = target.y + half.y;
        if !(top >= sf.top - 0.05 && bottom <= sf.top + caps.touch_height() + 0.05) {
            return false;
        }
        let xz = Vec2::new(target.x, target.z);
        !self.surfaces.iter().any(|o| o.mover.is_none() && o.contains(xz, -0.05) && ((o.bottom >= sf.top + 0.1 && bottom >= o.bottom - 0.05) || (o.top >= sf.top + STEP && target.y >= o.top - 0.1)))
    }

    pub fn touch_set(&self, target: Vec3, half: Vec3, player_half: Vec3, caps: &Caps) -> Vec<usize> {
        (0..self.surfaces.len()).filter(|&s| self.touchable_from(s, target, half, player_half, caps)).collect()
    }

    pub fn path(&self, from: usize, goals: &[usize]) -> Option<Vec<Edge>> {
        let n = self.surfaces.len();
        if from >= n || goals.is_empty() {
            return None;
        }
        if goals.contains(&from) {
            return Some(Vec::new());
        }
        let mut dist = vec![f32::MAX; n];
        let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        dist[from] = 0.0;
        heap.push(Node(0.0, from));
        while let Some(Node(d, i)) = heap.pop() {
            if d > dist[i] {
                continue;
            }
            if goals.contains(&i) {
                let mut out = Vec::new();
                let mut cur = i;
                while let Some((p, k)) = prev[cur] {
                    out.push(self.edges[p][k].clone());
                    cur = p;
                }
                out.reverse();
                return Some(out);
            }
            for (k, e) in self.edges[i].iter().enumerate() {
                let nd = d + e.cost;
                if nd < dist[e.to] {
                    dist[e.to] = nd;
                    prev[e.to] = Some((i, k));
                    heap.push(Node(nd, e.to));
                }
            }
        }
        None
    }

    pub fn explain(&self, start: usize, target: Vec3, half: Vec3, player_half: Vec3, caps: &Caps) -> Option<Why> {
        let reach = self.reachable(start);
        let tp = Vec2::new(target.x, target.z);
        let bottom = target.y - half.y;
        let under: Vec<usize> = (0..self.surfaces.len())
            .filter(|&s| reach[s] && self.surfaces[s].mover.is_none() && self.surfaces[s].contains(tp, player_half.x + half.x) && self.surfaces[s].top <= bottom + 0.05)
            .collect();
        if let Some(&s) = under.iter().max_by(|a, b| self.surfaces[**a].top.partial_cmp(&self.surfaces[**b].top).unwrap_or(Ordering::Equal)) {
            let sf = &self.surfaces[s];
            let above = bottom - sf.top;
            if above > caps.touch_height() {
                let fp = sf.clamp(tp);
                return Some(Why::TooHigh { floor: Vec3::new(fp.x, sf.top, fp.y), above, need_jump: above - caps.body_height });
            }
        }
        let touch = self.touch_set(target, half, player_half, caps);
        let mut best: Option<(f32, Why)> = None;
        for &t in &touch {
            for s in 0..self.surfaces.len() {
                if !reach[s] || self.surfaces[s].mover.is_some() {
                    continue;
                }
                let (a, b) = (&self.surfaces[s], &self.surfaces[t]);
                let gap = a.gap_to(b);
                let rise = b.top - a.top;
                let need = needed_jump(caps, gap, rise);
                let score = need;
                if best.as_ref().is_none_or(|(bs, _)| score < *bs) {
                    let (pa, pb) = closest_pair(a, b);
                    best = Some((
                        score,
                        Why::TooFar { from: Vec3::new(pa.x, a.top, pa.y), to: Vec3::new(pb.x, b.top, pb.y), gap, rise, need_jump: need },
                    ));
                }
            }
        }
        if let Some((_, w)) = best {
            return Some(w);
        }
        let mut near: Option<(f32, Vec3, f32)> = None;
        for s in 0..self.surfaces.len() {
            if !reach[s] || self.surfaces[s].mover.is_some() {
                continue;
            }
            let sf = &self.surfaces[s];
            let p = sf.clamp(tp);
            let d = (p - tp).length();
            if near.is_none_or(|(nd, _, _)| d < nd) {
                near = Some((d, Vec3::new(p.x, sf.top, p.y), bottom - sf.top));
            }
        }
        near.map(|(dist, nearest, above)| Why::NoFloor { nearest, dist, above })
    }
}

pub fn needed_jump(caps: &Caps, gap: f32, rise: f32) -> f32 {
    let mut lo = caps.jump_height.max(0.05);
    let probe = |h: f32| {
        let mut c = caps.clone();
        c.jump_height = h;
        h >= rise.max(0.0) / 0.97 && gap <= c.reach(rise) * MARGIN
    };
    if probe(lo) {
        return lo;
    }
    let mut hi = lo * 2.0 + 1.0;
    let mut guard = 0;
    while !probe(hi) && guard < 20 {
        lo = hi;
        hi *= 2.0;
        guard += 1;
    }
    for _ in 0..30 {
        let m = (lo + hi) * 0.5;
        if probe(m) {
            hi = m;
        } else {
            lo = m;
        }
    }
    hi
}

#[derive(PartialEq)]
struct Node(f32, usize);
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal).then(o.1.cmp(&self.1))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Grid {
    pub origin: Vec2,
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub blocked: Vec<bool>,
    pub owners: Vec<(u32, Vec3, Vec<usize>)>,
}

impl Grid {
    pub fn build(statics: &[(Vec3, Vec3, u32)], bounds: (Vec3, Vec3), player_half: Vec3, floor_y: f32, by_centre: bool) -> Grid {
        let (lo, hi) = bounds;
        let size = Vec2::new(hi.x - lo.x, hi.z - lo.z).max(Vec2::splat(1.0));
        let cell = (size.max_element() / 300.0).max(0.5);
        let w = ((size.x / cell).ceil() as usize + 3).min(700);
        let h = ((size.y / cell).ceil() as usize + 3).min(700);
        let origin = Vec2::new(lo.x - cell, lo.z - cell);
        let mut blocked = vec![false; w * h];
        let mut owners: Vec<(u32, Vec3, Vec<usize>)> = Vec::new();
        let r = player_half.x.max(player_half.z) * 0.9;
        for (a, b, id) in statics {
            if b.y <= floor_y + STEP || a.y >= floor_y + player_half.y * 2.0 {
                continue;
            }
            let mut cells = Vec::new();
            let edge = |v: f32| if by_centre { (v / cell - 0.5).ceil() } else { (v / cell).floor() };
            let end = |v: f32| if by_centre { (v / cell - 0.5).floor() + 1.0 } else { (v / cell).ceil() };
            let x0 = edge(a.x - r - origin.x).max(0.0) as usize;
            let x1 = (end(b.x + r - origin.x).max(0.0) as usize).min(w);
            let z0 = edge(a.z - r - origin.y).max(0.0) as usize;
            let z1 = (end(b.z + r - origin.y).max(0.0) as usize).min(h);
            for z in z0..z1 {
                for x in x0..x1 {
                    blocked[z * w + x] = true;
                    cells.push(z * w + x);
                }
            }
            owners.push((*id, (*a + *b) * 0.5, cells));
        }
        Grid { origin, cell, w, h, blocked, owners }
    }

    pub fn block_solid(&mut self, lo: Vec3, hi: Vec3, id: u32, player_half: Vec3, floor_y: f32, overlaps: &dyn Fn(Vec3, Vec3) -> Vec<u32>) {
        let (low, high) = (floor_y + STEP, floor_y + player_half.y * 2.0);
        if hi.y <= low || lo.y >= high {
            return;
        }
        let r = player_half.x.max(player_half.z) * 0.9;
        let (x0, z0) = self.cell_of(lo - Vec3::splat(r));
        let (x1, z1) = self.cell_of(hi + Vec3::splat(r));
        let half = Vec3::new(r, (high - low) * 0.5, r);
        let mut cells = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                if overlaps(self.centre(x, z, (low + high) * 0.5), half).contains(&id) {
                    self.blocked[z * self.w + x] = true;
                    cells.push(z * self.w + x);
                }
            }
        }
        if !cells.is_empty() {
            self.owners.push((id, (lo + hi) * 0.5, cells));
        }
    }

    pub fn without(&self, gone: &[u32]) -> Grid {
        let mut g = self.clone();
        g.blocked.iter_mut().for_each(|b| *b = false);
        for (_, _, cells) in self.owners.iter().filter(|o| !gone.contains(&o.0)) {
            for &c in cells {
                g.blocked[c] = true;
            }
        }
        g
    }

    pub fn regions(&self) -> Vec<u32> {
        let mut out = vec![0u32; self.w * self.h];
        let mut next = 0;
        let mut stack = Vec::new();
        for start in 0..out.len() {
            if out[start] != 0 || self.blocked[start] {
                continue;
            }
            next += 1;
            out[start] = next;
            stack.push(start);
            while let Some(i) = stack.pop() {
                let (x, z) = (i % self.w, i / self.w);
                for (nx, nz) in [(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)] {
                    if self.free(nx, nz) && out[nz * self.w + nx] == 0 {
                        out[nz * self.w + nx] = next;
                        stack.push(nz * self.w + nx);
                    }
                }
            }
        }
        out
    }

    pub fn region_at(&self, regions: &[u32], p: Vec3) -> u32 {
        self.nearest_free(self.cell_of(p)).map(|(x, z)| regions[z * self.w + x]).unwrap_or(0)
    }

    pub fn closest_in(&self, regions: &[u32], region: u32, p: Vec3, reach: f32) -> Option<Vec3> {
        let (cx, cz) = self.cell_of(p);
        let span = (reach / self.cell).ceil() as usize;
        let (x0, x1) = (cx.saturating_sub(span), (cx + span).min(self.w - 1));
        let (z0, z1) = (cz.saturating_sub(span), (cz + span).min(self.h - 1));
        (z0..=z1)
            .flat_map(|z| (x0..=x1).map(move |x| (x, z)))
            .filter(|&(x, z)| regions[z * self.w + x] == region)
            .map(|(x, z)| self.centre(x, z, p.y))
            .min_by(|a, b| (*a - p).length_squared().total_cmp(&(*b - p).length_squared()))
    }

    pub fn borders(&self, regions: &[u32], region: u32, p: Vec3, pad: f32) -> bool {
        let (x0, z0) = self.cell_of(p - Vec3::splat(pad));
        let (x1, z1) = self.cell_of(p + Vec3::splat(pad));
        (z0..=z1).any(|z| (x0..=x1).any(|x| regions[z * self.w + x] == region))
    }

    pub fn cell_of(&self, p: Vec3) -> (usize, usize) {
        let x = ((p.x - self.origin.x) / self.cell).floor().clamp(0.0, (self.w - 1) as f32) as usize;
        let z = ((p.z - self.origin.y) / self.cell).floor().clamp(0.0, (self.h - 1) as f32) as usize;
        (x, z)
    }

    pub fn centre(&self, x: usize, z: usize, y: f32) -> Vec3 {
        Vec3::new(self.origin.x + (x as f32 + 0.5) * self.cell, y, self.origin.y + (z as f32 + 0.5) * self.cell)
    }

    pub fn free(&self, x: usize, z: usize) -> bool {
        x < self.w && z < self.h && !self.blocked[z * self.w + x]
    }

    pub fn line_free(&self, a: Vec3, b: Vec3) -> bool {
        let d = Vec2::new(b.x - a.x, b.z - a.z);
        let n = (d.length() / (self.cell * 0.5)).ceil().max(1.0) as usize;
        (0..=n).all(|i| {
            let t = i as f32 / n as f32;
            let p = a + (b - a) * t;
            let (x, z) = self.cell_of(p);
            self.free(x, z)
        })
    }

    pub fn path(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        if self.w == 0 || self.line_free(from, to) {
            return Some(vec![to]);
        }
        let start = self.nearest_free(self.cell_of(from))?;
        let goal = self.nearest_free(self.cell_of(to))?;
        let idx = |c: (usize, usize)| c.1 * self.w + c.0;
        let mut g = vec![f32::MAX; self.w * self.h];
        let mut prev = vec![usize::MAX; self.w * self.h];
        let mut heap = BinaryHeap::new();
        let hfn = |c: (usize, usize)| ((c.0 as f32 - goal.0 as f32).powi(2) + (c.1 as f32 - goal.1 as f32).powi(2)).sqrt();
        g[idx(start)] = 0.0;
        heap.push(Node(hfn(start), idx(start)));
        let mut found = false;
        let mut pops = 0usize;
        while let Some(Node(_, i)) = heap.pop() {
            pops += 1;
            if pops > 400_000 {
                break;
            }
            if i == idx(goal) {
                found = true;
                break;
            }
            let (x, z) = (i % self.w, i / self.w);
            for (dx, dz, c) in [(1i32, 0i32, 1.0f32), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (1, -1, 1.414), (-1, 1, 1.414), (-1, -1, 1.414)] {
                let nx = x as i32 + dx;
                let nz = z as i32 + dz;
                if nx < 0 || nz < 0 || !self.free(nx as usize, nz as usize) {
                    continue;
                }
                if dx != 0 && dz != 0 && (!self.free(nx as usize, z) || !self.free(x, nz as usize)) {
                    continue;
                }
                let j = nz as usize * self.w + nx as usize;
                let ng = g[i] + c;
                if ng < g[j] {
                    g[j] = ng;
                    prev[j] = i;
                    heap.push(Node(ng + hfn((nx as usize, nz as usize)), j));
                }
            }
        }
        if !found {
            return None;
        }
        let mut cells = Vec::new();
        let mut cur = idx(goal);
        while cur != usize::MAX {
            cells.push(cur);
            cur = prev[cur];
        }
        cells.reverse();
        let pts: Vec<Vec3> = cells.iter().map(|&i| self.centre(i % self.w, i / self.w, from.y)).collect();
        let mut out = Vec::new();
        let mut anchor = from;
        let mut k = 0;
        while k < pts.len() {
            let mut far = k;
            for j in (k..pts.len()).rev() {
                if self.line_free(anchor, pts[j]) {
                    far = j;
                    break;
                }
            }
            out.push(pts[far]);
            anchor = pts[far];
            k = far + 1;
        }
        out.push(to);
        Some(out)
    }

    fn nearest_free(&self, c: (usize, usize)) -> Option<(usize, usize)> {
        if self.free(c.0, c.1) {
            return Some(c);
        }
        for r in 1..20i32 {
            for dz in -r..=r {
                for dx in -r..=r {
                    let x = c.0 as i32 + dx;
                    let z = c.1 as i32 + dz;
                    if x >= 0 && z >= 0 && self.free(x as usize, z as usize) {
                        return Some((x as usize, z as usize));
                    }
                }
            }
        }
        None
    }
}
