use glam::{Mat4, Quat, Vec3};
use playset_physics::{BodyDesc, BodyKind, Shape};
use playset_scene::{flags, MeshData};

use crate::meshgen::Builder;
use crate::val::{did_you_mean, Opts, Val};
use crate::world::{BodyMode, Entity, EntityId, VisualPart};
use crate::{Core, TrackInfo};

fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

pub fn sample_spline(pts: &[Vec3], closed: bool, spacing: f32) -> Vec<Vec3> {
    let n = pts.len();
    if n < 2 {
        return pts.to_vec();
    }
    let get = |i: i32| -> Vec3 {
        if closed {
            pts[i.rem_euclid(n as i32) as usize]
        } else {
            pts[i.clamp(0, n as i32 - 1) as usize]
        }
    };
    let segs = if closed { n } else { n - 1 };
    let mut out = Vec::new();
    for s in 0..segs {
        let (p0, p1, p2, p3) = (get(s as i32 - 1), get(s as i32), get(s as i32 + 1), get(s as i32 + 2));
        let len = p1.distance(p2);
        let steps = ((len / spacing).ceil() as usize).max(2);
        for k in 0..steps {
            out.push(catmull(p0, p1, p2, p3, k as f32 / steps as f32));
        }
    }
    if !closed {
        out.push(pts[n - 1]);
    }
    out
}

pub const TRACK_SHAPES: &[&str] = &["oval", "circle", "figure8", "bean", "square", "island"];

fn shape_points(name: &str, size: f32) -> Option<Vec<Vec3>> {
    let mut v = Vec::new();
    match name {
        "oval" => {
            for i in 0..16 {
                let a = std::f32::consts::TAU * i as f32 / 16.0;
                v.push(Vec3::new(a.cos() * size * 1.6, 0.0, a.sin() * size));
            }
        }
        "circle" => {
            for i in 0..16 {
                let a = std::f32::consts::TAU * i as f32 / 16.0;
                v.push(Vec3::new(a.cos() * size, 0.0, a.sin() * size));
            }
        }
        "bean" => {
            for i in 0..20 {
                let a = std::f32::consts::TAU * i as f32 / 20.0;
                let r = size * (1.0 + 0.28 * (2.0 * a).cos() - 0.18 * a.sin());
                v.push(Vec3::new(a.cos() * r * 1.5, 0.0, a.sin() * r));
            }
        }
        "square" => {
            let s = size;
            for (x, z) in [(-1.0, -1.0), (0.0, -1.1), (1.0, -1.0), (1.1, 0.0), (1.0, 1.0), (0.0, 1.1), (-1.0, 1.0), (-1.1, 0.0)] {
                v.push(Vec3::new(x * s * 1.3, 0.0, z * s));
            }
        }
        "figure8" => {
            for i in 0..24 {
                let a = std::f32::consts::TAU * i as f32 / 24.0;
                v.push(Vec3::new(a.sin() * size * 1.6, 0.0, (2.0 * a).sin() * size * 0.75));
            }
        }
        _ => return None,
    }
    Some(v)
}

impl Core {
    pub fn spawn_mesh_entity(&mut self, name: &str, mesh: MeshData, body: BodyMode, tags: &[&str], fl: u32) -> EntityId {
        let (lo, hi) = mesh.bounds();
        let (lo, hi) = (Vec3::from(lo), Vec3::from(hi));
        let verts: Vec<Vec3> = mesh.vertices.iter().map(|v| Vec3::from(v.pos)).collect();
        let tris: Vec<[u32; 3]> = mesh.indices.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0], c[1], c[2]]).collect();
        let mid = self.meshes.add(mesh);
        let id = self.store.alloc();
        let mut e = Entity::new(id, name, Vec3::ZERO);
        e.visual.push(VisualPart { mesh: mid, local: Mat4::IDENTITY, skel: None, idx: 0, flags: 0, tint: [1.0; 4] });
        e.flags = fl;
        e.center = (lo + hi) * 0.5;
        e.half = ((hi - lo) * 0.5).max(Vec3::splat(0.05));
        e.body = body;
        for t in tags {
            let tid = self.tag_id(t);
            e.tags.push(tid);
        }
        if body == BodyMode::Static && !tris.is_empty() {
            let mut d = BodyDesc::new(BodyKind::Static, Shape::TriMesh { vertices: verts, indices: tris }, Vec3::ZERO);
            d.user = id.0 as u64;
            d.friction = 0.9;
            let b = self.physics.add(&d);
            self.body_ent.insert(b, id);
            e.body_id = Some(b);
        }
        self.store.insert(e);
        id
    }

    pub fn build_track(&mut self, opts: &Val) -> Result<Val, String> {
        let mut o = Opts::new(opts, "g.track")?;
        let width = o.num_or(&["width"], 9.5)?;
        let size = o.num_or(&["size", "radius"], 40.0)?;
        let closed = o.bool(&["closed", "loop"]).unwrap_or(true);
        let walls = o.bool(&["walls", "wall"]).unwrap_or(true);
        let y0 = o.num_or(&["y", "height"], 0.0)?;
        let road = o.color(&["color", "road"])?.unwrap_or(playset_scene::parse_color("#6b6966").unwrap());
        let decor = match o.take(&["decor", "decoration", "scenery"]) {
            None | Some(Val::Nil) => 1.0,
            Some(Val::Bool(b)) => if *b { 1.0 } else { 0.0 },
            Some(Val::Num(n)) => n.max(0.0) as f32,
            Some(v) => return Err(format!("g.track: 'decor' is true, false or a density like 0.5 or 2, got {}.", v.describe())),
        };
        let verge = o.bool(&["verge"]).unwrap_or(true);
        let boosts = o.take(&["boosts"]).cloned();
        let verge_c = o.color(&["vergeColor"])?.unwrap_or(playset_scene::parse_color("#c7a26c").unwrap());
        let wall_c = o.color(&["wallColor"])?.unwrap_or(playset_scene::parse_color("#f4f4f2").unwrap());
        let _ = &wall_c;
        let curb_a = playset_scene::parse_color("#e5484d").unwrap();
        let curb_b = playset_scene::parse_color("#f4f4f2").unwrap();
        let ctrl: Vec<Vec3> = match o.take(&["points", "path", "shape"]) {
            Some(Val::Str(s)) if s == "island" && self.terrain.is_some() => self.island_ring(14),
            Some(Val::Str(s)) => shape_points(s, size).ok_or_else(|| format!("g.track: unknown shape \"{s}\".{} Shapes: {}, or give points: [[x, z], ...].", did_you_mean(s, TRACK_SHAPES.iter().copied()), TRACK_SHAPES.join(", ")))?,
            Some(Val::List(l)) => {
                let mut v = Vec::new();
                for p in l {
                    v.push(p.vec3().ok_or_else(|| format!("g.track: every point must be [x, z] or [x, y, z], got {}.", p.describe()))?);
                }
                v
            }
            Some(other) => return Err(format!("g.track: 'points' must be a shape name or a list of [x, z] points, got {}.", other.describe())),
            None if self.terrain.as_ref().is_some_and(|t| t.style == "island") => self.island_ring(14),
            None => shape_points("oval", size).unwrap(),
        };
        o.finish(&["width", "size", "closed", "walls", "y", "color", "wallColor", "points", "decor", "verge", "vergeColor", "boosts"])?;
        if ctrl.len() < 3 {
            return Err("g.track: needs at least 3 points.".into());
        }
        let ctrl: Vec<Vec3> = ctrl.iter().map(|p| Vec3::new(p.x, p.y + y0, p.z)).collect();
        let mut c = sample_spline(&ctrl, closed, 2.0);
        let n = c.len();
        if let Some(t) = &self.terrain {
            let raw: Vec<f32> = c.iter().map(|p| t.height(p.x, p.z)).collect();
            let floor = t.water.map(|w| w + 0.9).unwrap_or(f32::NEG_INFINITY);
            let win = 10i32;
            for i in 0..n {
                let mut s = 0.0;
                let mut k = 0.0;
                for d in -win..=win {
                    let j = if closed { (i as i32 + d).rem_euclid(n as i32) as usize } else { (i as i32 + d).clamp(0, n as i32 - 1) as usize };
                    s += raw[j];
                    k += 1.0;
                }
                c[i].y = (s / k).max(floor) + y0 + 0.05;
            }
            let path: Vec<Vec3> = if closed { c.iter().copied().chain(std::iter::once(c[0])).collect() } else { c.clone() };
            if let Some(tm) = self.terrain.as_mut() {
                tm.flatten_path(&path, width * 0.5 + 5.6, 9.0);
            }
            self.build_terrain();
        }
        let tangent = |i: usize| -> Vec3 {
            let a = if closed { c[(i + n - 1) % n] } else { c[i.saturating_sub(1)] };
            let b = if closed { c[(i + 1) % n] } else { c[(i + 1).min(n - 1)] };
            let t = b - a;
            Vec3::new(t.x, 0.0, t.z).normalize_or(Vec3::X)
        };
        let hw = width * 0.5;
        let mut rb = Builder::new(road);
        rb.mat = [0.85, 0.0, 0.0, 1.0];
        let mut kb = Builder::new(curb_a);
        let mut wb = Builder::new(wall_c);
        let mut vb = Builder::new(verge_c);
        let mut cb = Builder::new(wall_c);
        let segs = if closed { n } else { n - 1 };
        let lift = 0.03;
        for i in 0..segs {
            let j = (i + 1) % n;
            let (ti, tj) = (tangent(i), tangent(j));
            let (li, lj) = (Vec3::new(-ti.z, 0.0, ti.x), Vec3::new(-tj.z, 0.0, tj.x));
            let up = Vec3::Y * lift;
            let a = c[i] + up;
            let b = c[j] + up;
            rb.quad_flat(a + li * hw, b + lj * hw, b - lj * hw, a - li * hw);
            kb.color = if i % 2 == 0 { [curb_a[0], curb_a[1], curb_a[2], 1.0] } else { [curb_b[0], curb_b[1], curb_b[2], 1.0] };
            let cw = 0.9;
            let ch = Vec3::Y * 0.06;
            kb.quad_flat(a + li * (hw + cw) + ch, b + lj * (hw + cw) + ch, b + lj * hw + ch, a + li * hw + ch);
            kb.quad_flat(a - li * hw + ch, b - lj * hw + ch, b - lj * (hw + cw) + ch, a - li * (hw + cw) + ch);
            if verge {
                let o1 = if walls { hw + cw + 0.9 } else { hw + cw };
                let o2 = o1 + 3.4;
                let h = ((i as u32).wrapping_mul(2654435761) >> 24) as f32 / 255.0;
                let k = 0.92 + 0.1 * h;
                vb.color = [verge_c[0] * k, verge_c[1] * k, verge_c[2] * k, 1.0];
                let dv = Vec3::Y * (if self.terrain.is_some() { -0.07 } else { 0.015 });
                vb.quad_flat(a + li * o2 + dv, b + lj * o2 + dv, b + lj * o1 + dv, a + li * o1 + dv);
                vb.quad_flat(a - li * o1 + dv, b - lj * o1 + dv, b - lj * o2 + dv, a - li * o2 + dv);
            }
            if walls {
                let wc = if (i / 3) % 2 == 0 { wall_c } else { curb_a };
                wb.color = [wc[0], wc[1], wc[2], 1.0];
                let wh = Vec3::Y * 0.42;
                let off = hw + cw + 0.4;
                for side in [1.0f32, -1.0] {
                    let pa = a + li * off * side;
                    let pb = b + lj * off * side;
                    if side > 0.0 {
                        wb.quad_flat(pb, pa, pa + wh, pb + wh);
                    } else {
                        wb.quad_flat(pa, pb, pb + wh, pa + wh);
                    }
                    let pa2 = a + li * (off + 0.5) * side;
                    let pb2 = b + lj * (off + 0.5) * side;
                    wb.quad_flat(pa + wh, pb + wh, pb2 + wh, pa2 + wh);
                    if side > 0.0 {
                        wb.quad_flat(pa2, pb2, pb2 + wh, pa2 + wh);
                    } else {
                        wb.quad_flat(pb2, pa2, pa2 + wh, pb2 + wh);
                    }
                    let ch2 = Vec3::Y * 1.3;
                    let low = Vec3::Y * -0.3;
                    if side > 0.0 {
                        cb.quad_flat(pb + low, pa + low, pa + ch2, pb + ch2);
                        cb.quad_flat(pa2 + low, pb2 + low, pb2 + ch2, pa2 + ch2);
                    } else {
                        cb.quad_flat(pa + low, pb + low, pb + ch2, pa + ch2);
                        cb.quad_flat(pb2 + low, pa2 + low, pa2 + ch2, pb2 + ch2);
                    }
                    cb.quad_flat(pa + ch2, pb + ch2, pb2 + ch2, pa2 + ch2);
                }
            }
        }
        let t0 = tangent(0);
        let l0 = Vec3::new(-t0.z, 0.0, t0.x);
        let mut sb = Builder::new(curb_b);
        let cells = 10;
        for k in 0..cells {
            for r in 0..2 {
                let col = if (k + r) % 2 == 0 { curb_b } else { playset_scene::parse_color("#141414").unwrap() };
                sb.color = [col[0], col[1], col[2], 1.0];
                let s0 = -hw + width * k as f32 / cells as f32;
                let s1 = -hw + width * (k + 1) as f32 / cells as f32;
                let f0 = r as f32 * 0.8;
                let f1 = f0 + 0.8;
                let p = |s: f32, f: f32| c[0] + l0 * s + t0 * f + Vec3::Y * (lift + 0.01);
                sb.quad_flat(p(s1, f0), p(s1, f1), p(s0, f1), p(s0, f0));
            }
        }
        let road_id = self.spawn_mesh_entity("track", rb.finish(), BodyMode::Static, &["track"], flags::RECEIVE_SHADOW);
        self.spawn_mesh_entity("curb", kb.finish(), BodyMode::None, &[], flags::RECEIVE_SHADOW);
        self.spawn_mesh_entity("start_line", sb.finish(), BodyMode::None, &[], flags::RECEIVE_SHADOW);
        if walls {
            self.spawn_mesh_entity("track_wall", wb.finish(), BodyMode::None, &[], flags::DEFAULT);
            let wid = self.spawn_mesh_entity("track_wall_body", cb.finish(), BodyMode::Static, &["wall"], flags::DEFAULT);
            if let Some(e) = self.store.get_mut(wid) {
                e.visible = false;
            }
        }
        if verge {
            self.spawn_mesh_entity("verge", vb.finish(), BodyMode::None, &[], flags::RECEIVE_SHADOW);
        }
        let ncp = 8.min(n);
        let cps: Vec<Vec3> = (0..ncp).map(|k| c[k * n / ncp]).collect();
        let start_yaw = t0.x.atan2(t0.z);
        self.track_yaw = start_yaw;
        self.track = Some(TrackInfo {
            centreline: c.iter().map(|p| (*p).into()).collect(),
            width,
            checkpoints: cps.iter().map(|p| (*p).into()).collect(),
            closed,
            center: c.clone(),
        });
        self.lap_state = crate::track::LapState::default();
        let mut grid = Vec::new();
        let mut grid_v = Vec::new();
        for k in 0..8 {
            let row = (k / 2) as f32;
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let p = c[0] - t0 * (4.0 + row * 4.5) + l0 * side * hw * 0.42 + Vec3::Y * 0.6;
            grid_v.push(p);
            grid.push(Val::from(p));
        }
        self.track_grid = grid_v;
        if decor > 0.0 {
            let edge = if walls { hw + 1.8 } else { hw + 0.9 };
            self.trackside(decor, edge)?;
        }
        let _ = Quat::IDENTITY;
        if let Some(b) = &boosts {
            self.place_boosts(b, "g.track")?;
        }
        Ok(Val::map(vec![
            ("id", Val::from(road_id.0)),
            ("start", grid.first().cloned().unwrap_or(Val::Nil)),
            ("grid", Val::List(grid)),
            ("yaw", Val::from(start_yaw.to_degrees())),
            ("length", Val::from(c.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>())),
            ("points", Val::List(c.iter().step_by(4).map(|p| Val::from(*p)).collect())),
        ]))
    }

    pub fn step_laps(&mut self) {
        let Some(track) = &self.track else { return };
        if !track.closed || track.center.is_empty() {
            return;
        }
        let Some(pid) = self.player_id() else { return };
        let Some(pos) = self.store.get(pid).map(|e| e.pos) else { return };
        let n = track.center.len();
        let mut best = 0;
        let mut bd = f32::MAX;
        for (i, p) in track.center.iter().enumerate() {
            let d = p.distance_squared(pos);
            if d < bd {
                bd = d;
                best = i;
            }
        }
        let ls = &mut self.lap_state;
        let sector = best * 8 / n;
        let mut lap_done = false;
        if !ls.init {
            ls.init = true;
            ls.sector = sector;
            ls.lap_start = self.time;
        } else if sector != ls.sector {
            ls.mask |= 1 << sector;
            if sector == 0 && ls.sector == 7 && (ls.mask & 0xfe) == 0xfe {
                ls.laps += 1;
                ls.mask = 1;
                lap_done = true;
            }
            ls.sector = sector;
        }
        ls.progress = ls.laps as f32 + best as f32 / n as f32;
        if lap_done {
            let lap = ls.laps;
            let lap_t = self.time - ls.lap_start;
            ls.lap_start = self.time;
            let best_lap = ls.best.map(|b| b.min(lap_t)).unwrap_or(lap_t);
            ls.best = Some(best_lap);
            self.push_game_event("lap", Some(pid), None, lap as f64, &format!("{lap_t:.2}"));
            let hs: Vec<u32> = self.subs.iter().filter(|s| s.kind == crate::events::EvKind::Timer && s.key == "lap").map(|s| s.handler).collect();
            for h in &hs {
                self.emit(*h, lap as f64, lap_t as f64, 0.0);
            }
            self.sfx("checkpoint", 0.8, 1.0, 0.0);
            if let Some(total) = self.laps_to_win {
                if lap >= total {
                    if hs.is_empty() {
                        let place = self.race_place();
                        self.win(&format!("Finished {} in {}", ordinal(place), crate::hud::fmt_time(self.time)));
                    }
                } else if lap + 1 == total {
                    self.banner("Final lap!", 1.6);
                } else {
                    self.banner(&format!("Lap {}/{}", lap + 1, total), 1.4);
                }
            }
        }
    }

    pub fn race_place(&self) -> u32 {
        let me = self.lap_state.progress;
        let mut place = 1;
        for e in self.store.iter() {
            if let Some(ai) = &e.ai {
                if ai.kind == crate::ai::AiKind::Racer && ai.progress > me {
                    place += 1;
                }
            }
        }
        place
    }
}

pub fn ordinal(n: u32) -> String {
    let s = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

#[derive(Clone, Debug, Default)]
pub struct LapState {
    pub sector: usize,
    pub mask: u32,
    pub init: bool,
    pub laps: u32,
    pub progress: f32,
    pub lap_start: f32,
    pub best: Option<f32>,
}
