use glam::{Vec2, Vec3};

use crate::val::{Opts, Val};
use crate::world::{BodyMode, EntityId};
use crate::Core;

pub const SCATTER_OPTS: &[&str] = &["count", "area", "radius", "center", "at", "avoid", "clear", "gap", "scale", "seed", "tag", "tags", "color", "shadow", "y", "spread", "inner"];

enum Zone {
    Circle(Vec2, f32),
    Rect(Vec2, Vec2),
    Path(Vec<Vec2>, f32),
}

impl Zone {
    fn hits(&self, p: Vec2, r: f32) -> bool {
        match self {
            Zone::Circle(c, rad) => p.distance(*c) < rad + r,
            Zone::Rect(lo, hi) => p.x > lo.x - r && p.x < hi.x + r && p.y > lo.y - r && p.y < hi.y + r,
            Zone::Path(pts, half) => {
                for w in pts.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    let ab = b - a;
                    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    if p.distance(a + ab * t) < half + r {
                        return true;
                    }
                }
                false
            }
        }
    }
}

impl Core {
    fn zone_of_entity(&self, id: EntityId, clear: f32) -> Option<Zone> {
        let e = self.store.get(id)?;
        if self.ground == Some(id) || e.is_scenery() {
            return None;
        }
        let c = e.world_center();
        let h = e.world_half();
        if h.x > 6.0 || h.z > 6.0 {
            Some(Zone::Rect(Vec2::new(c.x - h.x - clear, c.z - h.z - clear), Vec2::new(c.x + h.x + clear, c.z + h.z + clear)))
        } else {
            Some(Zone::Circle(Vec2::new(c.x, c.z), Vec2::new(h.x, h.z).length() + clear))
        }
    }

    fn track_zone(&self, clear: f32) -> Option<Zone> {
        let t = self.track.as_ref()?;
        let mut pts: Vec<Vec2> = t.centreline.iter().map(|p| Vec2::new(p[0], p[2])).collect();
        if t.closed && !pts.is_empty() {
            pts.push(pts[0]);
        }
        Some(Zone::Path(pts, t.width * 0.5 + 2.5 + clear))
    }

    fn avoid_zones(&mut self, avoid: Option<&Val>, clear: f32) -> Result<Vec<Zone>, String> {
        let mut zones = Vec::new();
        let items: Vec<Val> = match avoid {
            None => {
                let ids: Vec<EntityId> = self.store.ids().into_iter().filter(|id| self.store.get(*id).is_some_and(|e| e.body != BodyMode::None || e.ctrl.is_some() || e.ai.is_some())).collect();
                for id in ids {
                    zones.extend(self.zone_of_entity(id, clear));
                }
                zones.extend(self.track_zone(clear));
                if let Some(sp) = self.spawn_point {
                    zones.push(Zone::Circle(Vec2::new(sp.x, sp.z), 3.0 + clear));
                }
                return Ok(zones);
            }
            Some(Val::Bool(false)) | Some(Val::Nil) => return Ok(zones),
            Some(Val::List(l)) => l.clone(),
            Some(v) => vec![v.clone()],
        };
        for it in items {
            match &it {
                Val::Str(s) if s == "track" || s == "road" => zones.extend(self.track_zone(clear)),
                Val::Str(s) if s == "solid" || s == "solids" || s == "bodies" => {
                    let ids: Vec<EntityId> = self.store.ids().into_iter().filter(|id| self.store.get(*id).is_some_and(|e| e.body != BodyMode::None)).collect();
                    for id in ids {
                        zones.extend(self.zone_of_entity(id, clear));
                    }
                }
                Val::Str(s) => {
                    let ids: Vec<EntityId> = self.store.ids().into_iter().filter(|id| self.store.get(*id).is_some_and(|e| self.has_tag_name(e, s))).collect();
                    for id in ids {
                        zones.extend(self.zone_of_entity(id, clear));
                    }
                }
                Val::Num(n) => {
                    zones.extend(self.zone_of_entity(EntityId(*n as u32), clear));
                }
                Val::List(l) if l.len() == 4 => {
                    let f = |i: usize| l[i].f32().unwrap_or(0.0);
                    zones.push(Zone::Rect(Vec2::new(f(0).min(f(2)), f(1).min(f(3))), Vec2::new(f(0).max(f(2)), f(1).max(f(3)))));
                }
                Val::List(l) if l.iter().all(|v| v.list().is_some() || v.get("x").is_some()) => {
                    let pts: Vec<Vec2> = l.iter().filter_map(Val::vec3).map(|p| Vec2::new(p.x, p.z)).collect();
                    zones.push(Zone::Path(pts, 2.5 + clear));
                }
                Val::Map(_) => {
                    let p = it.vec3().unwrap_or(Vec3::ZERO);
                    let r = it.get("radius").and_then(Val::f32).unwrap_or(3.0);
                    zones.push(Zone::Circle(Vec2::new(p.x, p.z), r + clear));
                }
                other => return Err(format!("g.scatter: 'avoid' items are entities, tags, \"track\", [x0, z0, x1, z1] boxes or {{x, z, radius}} circles, got {}.", other.describe())),
            }
        }
        Ok(zones)
    }

    pub fn ground_at(&self, x: f32, z: f32) -> f32 {
        if let Some(h) = self.terrain_height(x, z) {
            return h;
        }
        self.physics.ground_height(x, z, 400.0).filter(|h| h.is_finite()).unwrap_or(0.0)
    }

    pub fn scatter(&mut self, names: &Val, opts: &Val) -> Result<Vec<EntityId>, String> {
        let mut choices: Vec<(String, f32)> = Vec::new();
        match names {
            Val::Str(s) => choices.push((s.clone(), 1.0)),
            Val::List(l) => {
                for v in l {
                    match v {
                        Val::Str(s) => choices.push((s.clone(), 1.0)),
                        other => return Err(format!("g.scatter: prefab names must be strings, got {}.", other.describe())),
                    }
                }
            }
            Val::Map(m) => {
                for (k, v) in m {
                    choices.push((k.clone(), v.f32().unwrap_or(1.0).max(0.0)));
                }
            }
            other => return Err(format!("g.scatter(names, opts): names is a prefab name, a list of names or {{name: weight}}, got {}.", other.describe())),
        }
        if choices.is_empty() {
            return Err("g.scatter: give at least one prefab name, e.g. g.scatter([\"tree\", \"rock\"], {count: 60}).".into());
        }
        let mut o = Opts::new(opts, "g.scatter")?;
        let count = o.num_or(&["count"], 40.0)?.clamp(0.0, 4000.0) as usize;
        let clear = o.num_or(&["clear", "gap"], 1.0)?;
        let center = o.vec3(&["center", "at"])?.unwrap_or(Vec3::ZERO);
        let radius = o.num(&["radius"])?;
        let inner = o.num_or(&["inner"], 0.0)?;
        let area = o.take(&["area"]).cloned();
        let avoid = o.take(&["avoid"]).cloned();
        let scale = o.take(&["scale"]).cloned();
        let seed = o.num(&["seed"])?;
        let color = o.take(&["color"]).cloned();
        let shadow = o.bool(&["shadow"]);
        let y = o.num(&["y"])?;
        let tags = o.take(&["tag", "tags"]).cloned();
        let _ = o.num(&["spread"])?;
        o.finish(SCATTER_OPTS)?;
        let (lo, hi) = match (&area, radius) {
            (Some(Val::List(l)), _) if l.len() == 4 => {
                let f = |i: usize| l[i].f32().unwrap_or(0.0);
                (Vec2::new(f(0).min(f(2)), f(1).min(f(3))), Vec2::new(f(0).max(f(2)), f(1).max(f(3))))
            }
            (Some(Val::Num(n)), _) => (Vec2::new(center.x - *n as f32 * 0.5, center.z - *n as f32 * 0.5), Vec2::new(center.x + *n as f32 * 0.5, center.z + *n as f32 * 0.5)),
            (Some(v), _) => return Err(format!("g.scatter: 'area' is [x0, z0, x1, z1] or a size, got {}.", v.describe())),
            (None, Some(r)) => (Vec2::new(center.x - r, center.z - r), Vec2::new(center.x + r, center.z + r)),
            (None, None) => {
                let h = self.play_extent();
                (Vec2::new(center.x - h, center.z - h), Vec2::new(center.x + h, center.z + h))
            }
        };
        let (smin, smax) = match &scale {
            None => (0.8, 1.25),
            Some(Val::Num(n)) => (*n as f32, *n as f32),
            Some(Val::List(l)) if l.len() == 2 => (l[0].f32().unwrap_or(1.0), l[1].f32().unwrap_or(1.0)),
            Some(v) => return Err(format!("g.scatter: 'scale' is a number or [min, max], got {}.", v.describe())),
        };
        let zones = self.avoid_zones(avoid.as_ref(), clear)?;
        let mut rng = crate::rng::Rng::new(seed.map(|s| s as u64).unwrap_or_else(|| self.rng.next_u64()));
        let total: f32 = choices.iter().map(|c| c.1).sum::<f32>().max(1e-6);
        let mut foot: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        let mut placed: Vec<(Vec2, f32)> = Vec::new();
        let mut out = Vec::new();
        let mut tries = 0usize;
        while out.len() < count && tries < count * 12 + 50 {
            tries += 1;
            let mut pick = rng.f32() * total;
            let mut name = choices[0].0.clone();
            for (n, w) in &choices {
                if pick < *w {
                    name = n.clone();
                    break;
                }
                pick -= w;
            }
            let p = Vec2::new(rng.range(lo.x, hi.x), rng.range(lo.y, hi.y));
            if radius.is_some() && area.is_none() {
                let d = p.distance(Vec2::new(center.x, center.z));
                if d > radius.unwrap_or(0.0) || d < inner {
                    continue;
                }
            }
            let s = rng.range(smin, smax);
            let fr = foot.get(&name).copied().unwrap_or(0.5) * s;
            if zones.iter().any(|z| z.hits(p, fr)) {
                continue;
            }
            if placed.iter().any(|(q, r)| q.distance(p) < (r + fr) * 0.75) {
                continue;
            }
            let variant = (rng.next_u64() % 3) as f64;
            let gy = y.unwrap_or_else(|| self.ground_at(p.x, p.y));
            if y.is_none() {
                if let Some(w) = self.terrain.as_ref().and_then(|t| t.water) {
                    if gy < w + 0.35 {
                        continue;
                    }
                }
            }
            let mut so = vec![
                ("at".to_string(), Val::List(vec![Val::from(p.x), Val::from(gy), Val::from(p.y)])),
                ("rot".to_string(), Val::from(rng.range(0.0, 360.0))),
                ("scale".to_string(), Val::from(s)),
                ("body".to_string(), Val::Str("none".into())),
                ("seed".to_string(), Val::Num(variant)),
            ];
            if let Some(c) = &color {
                so.push(("color".into(), c.clone()));
            }
            if let Some(sh) = shadow {
                so.push(("shadow".into(), Val::Bool(sh)));
            }
            let mut tl = vec![Val::Str("decor".into())];
            match &tags {
                Some(Val::Str(t)) => tl.push(Val::Str(t.clone())),
                Some(Val::List(l)) => tl.extend(l.iter().cloned()),
                _ => {}
            }
            so.push(("tags".into(), Val::List(tl)));
            let id = self.spawn(&name, &Val::Map(so))?;
            let r = {
                let e = self.store.get(id).unwrap();
                let h = e.world_half();
                Vec2::new(h.x, h.z).length().max(0.2)
            };
            if !foot.contains_key(&name) {
                foot.insert(name.clone(), r / s.max(1e-3));
                if zones.iter().any(|z| z.hits(p, r)) || placed.iter().any(|(q, qr)| q.distance(p) < (qr + r) * 0.75) {
                    self.destroy(id);
                    continue;
                }
            }
            if let Some(e) = self.store.get_mut(id) {
                e.decor = true;
            }
            placed.push((p, r));
            out.push(id);
        }
        Ok(out)
    }

    pub fn trackside(&mut self, density: f32, edge: f32) -> Result<usize, String> {
        let Some(t) = self.track.as_ref() else { return Ok(0) };
        let mut c: Vec<Vec2> = t.centreline.iter().map(|p| Vec2::new(p[0], p[2])).collect();
        if t.closed && !c.is_empty() {
            c.push(c[0]);
        }
        let island = self.terrain.as_ref().is_some_and(|t| t.style == "island");
        let small: Vec<(&str, f32)> = vec![("bush", 4.0), ("grass", 5.0), ("flowers", 3.0), ("rock", 1.6), ("rock_flat", 1.0), ("tyres", 0.7), ("traffic_cone", 0.25), ("sign", 0.15)];
        let tall: Vec<(&str, f32)> = if island {
            vec![("palm", 3.0), ("tree", 1.2), ("bush", 1.0), ("house", 0.18), ("hut", 0.22)]
        } else {
            vec![("tree", 2.0), ("pine", 1.5), ("birch", 0.8), ("bush", 1.0), ("house", 0.18), ("barn", 0.1)]
        };
        let seg_len: Vec<f32> = c.windows(2).map(|w| w[0].distance(w[1])).collect();
        let total: f32 = seg_len.iter().sum();
        let dist_to_track = |p: Vec2| -> f32 {
            let mut best = f32::MAX;
            for w in c.windows(2) {
                let ab = w[1] - w[0];
                let k = ((p - w[0]).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                best = best.min(p.distance(w[0] + ab * k));
            }
            best
        };
        let mut rng = crate::rng::Rng::new(self.seed ^ 0x7ac5_51de);
        let pick = |rng: &mut crate::rng::Rng, list: &[(&str, f32)]| -> String {
            let tot: f32 = list.iter().map(|x| x.1).sum();
            let mut r = rng.f32() * tot;
            for (n, w) in list {
                if r < *w {
                    return n.to_string();
                }
                r -= w;
            }
            list[0].0.to_string()
        };
        let water = self.terrain.as_ref().and_then(|t| t.water);
        let mut placed: Vec<(Vec2, f32)> = Vec::new();
        let step = (2.4 / density.max(0.05)).max(0.4);
        let mut s = 0.0;
        let mut seg = 0usize;
        let mut acc = 0.0;
        let mut n = 0usize;
        while s < total {
            while seg + 1 < seg_len.len() && acc + seg_len[seg] < s {
                acc += seg_len[seg];
                seg += 1;
            }
            let k = ((s - acc) / seg_len[seg].max(1e-6)).clamp(0.0, 1.0);
            let base = c[seg].lerp(c[seg + 1], k);
            let dir = (c[seg + 1] - c[seg]).normalize_or(Vec2::X);
            let left = Vec2::new(-dir.y, dir.x);
            for side in [1.0f32, -1.0] {
                if rng.f32() > 0.85 {
                    continue;
                }
                let is_tall = rng.f32() < 0.22;
                let name = if is_tall { pick(&mut rng, &tall) } else { pick(&mut rng, &small) };
                let big = matches!(name.as_str(), "house" | "hut" | "barn");
                let near = edge + if big { 7.0 } else if is_tall { 2.6 } else { 0.4 };
                let u = rng.f32();
                let d = near + u * u * if is_tall { 14.0 } else { 9.0 };
                let along = (rng.f32() - 0.5) * step;
                let p = base + left * side * d + dir * along;
                let r = if big { 4.5 } else if is_tall { 1.2 } else { 0.5 };
                if dist_to_track(p) < near - 0.3 {
                    continue;
                }
                if placed.iter().any(|(q, qr)| q.distance(p) < (qr + r) * 0.8) {
                    continue;
                }
                let gy = self.ground_at(p.x, p.y);
                if let Some(w) = water {
                    if gy < w + 0.35 {
                        continue;
                    }
                }
                let yaw = if big { (-(left * side)).x.atan2((-(left * side)).y).to_degrees() } else { rng.range(0.0, 360.0) };
                let sc = rng.range(0.85, 1.25);
                let so = vec![
                    ("at".to_string(), Val::List(vec![Val::from(p.x), Val::from(gy), Val::from(p.y)])),
                    ("rot".to_string(), Val::from(yaw)),
                    ("scale".to_string(), Val::from(sc)),
                    ("body".to_string(), Val::Str("none".into())),
                    ("seed".to_string(), Val::Num((rng.next_u64() % 3) as f64)),
                    ("tags".to_string(), Val::List(vec![Val::Str("decor".into())])),
                ];
                let id = self.spawn(&name, &Val::Map(so))?;
                if let Some(e) = self.store.get_mut(id) {
                    e.decor = true;
                }
                placed.push((p, r));
                n += 1;
            }
            s += step;
        }
        Ok(n)
    }

    pub fn dress_play_space(&mut self) -> Result<usize, String> {
        if self.terrain.is_some() || self.store.iter().any(|e| e.decor && !self.backdrop_ids.contains(&e.id)) {
            return Ok(0);
        }
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        let mut low_y = f32::MAX;
        for e in self.store.iter() {
            if e.dead || e.decor || self.ground == Some(e.id) || self.backdrop_ids.contains(&e.id) || e.is_scenery() {
                continue;
            }
            if e.body == BodyMode::None && e.ctrl.is_none() && e.ai.is_none() && e.tags.is_empty() {
                continue;
            }
            let c = e.world_center();
            let h = e.world_half();
            lo = lo.min(Vec2::new(c.x - h.x, c.z - h.z));
            hi = hi.max(Vec2::new(c.x + h.x, c.z + h.z));
            if e.body == BodyMode::Static {
                low_y = low_y.min(c.y - h.y);
            }
        }
        if lo.x > hi.x {
            lo = Vec2::splat(-10.0);
            hi = Vec2::splat(10.0);
        }
        if self.ground.is_none() {
            if self.env.deep_space {
                return Ok(0);
            }
            let base = if low_y == f32::MAX { -12.0 } else { low_y - 11.0 };
            let mut rng = crate::rng::Rng::new(self.seed ^ 0xc10d);
            let (a, b) = (lo - Vec2::splat(90.0), hi + Vec2::splat(90.0));
            let mut n = 0;
            for _ in 0..70 {
                let p = Vec2::new(rng.range(a.x, b.x), rng.range(a.y, b.y));
                let so = vec![
                    ("at".to_string(), Val::List(vec![Val::from(p.x), Val::from(base + rng.range(-2.5, 1.5)), Val::from(p.y)])),
                    ("scale".to_string(), Val::from(rng.range(3.5, 8.0))),
                    ("rot".to_string(), Val::from(rng.range(0.0, 360.0))),
                    ("body".to_string(), Val::Str("none".into())),
                    ("shadow".to_string(), Val::Bool(false)),
                    ("seed".to_string(), Val::Num((rng.next_u64() % 3) as f64)),
                    ("tags".to_string(), Val::List(vec![Val::Str("decor".into())])),
                ];
                let id = self.spawn("cloud", &Val::Map(so))?;
                if let Some(e) = self.store.get_mut(id) {
                    e.decor = true;
                }
                n += 1;
            }
            return Ok(n);
        }
        let g = self.env.ground;
        let snow = g[0] > 0.6 && g[1] > 0.6 && g[2] > 0.6;
        let sandy = !snow && g[0] > g[1] * 0.95 && g[0] > g[2] * 1.4;
        let (cover, low, tall): (Vec<(&str, f32)>, Vec<(&str, f32)>, Vec<(&str, f32)>) = if snow {
            (vec![("grass", 1.0)], vec![("rock", 2.0), ("bush", 1.0)], vec![("pine", 4.0), ("rock_tall", 1.0)])
        } else if sandy {
            (vec![("grass", 1.0)], vec![("rock", 2.0), ("cactus", 1.5), ("bush", 0.6)], vec![("palm", 3.0), ("cactus", 1.0), ("rock_tall", 1.0)])
        } else {
            (vec![("grass", 5.0), ("flowers", 3.0)], vec![("bush", 4.0), ("rock", 2.0), ("flowers", 2.0), ("grass", 3.0), ("stump", 0.4), ("mushroom", 0.4)], vec![("tree", 3.0), ("pine", 2.0), ("birch", 1.0), ("rock_tall", 0.4)])
        };
        let half_size = self.ground_size * 0.5 - 4.0;
        let clampv = |v: Vec2| v.clamp(Vec2::splat(-half_size), Vec2::splat(half_size));
        let weights = |l: &[(&str, f32)]| Val::Map(l.iter().map(|(n, w)| (n.to_string(), Val::from(*w))).collect());
        let rect = |a: Vec2, b: Vec2| Val::List(vec![Val::from(a.x), Val::from(a.y), Val::from(b.x), Val::from(b.y)]);
        let seed = (self.seed % 100000) as f64;
        let mut n = 0;
        let (i0, i1) = (clampv(lo - Vec2::splat(1.5)), clampv(hi + Vec2::splat(1.5)));
        let area = (i1 - i0).x * (i1 - i0).y;
        let opts = Val::map(vec![("area", rect(i0, i1)), ("count", Val::from((area / 7.0).clamp(10.0, 320.0))), ("clear", Val::from(0.5)), ("seed", Val::Num(seed + 1.0)), ("scale", Val::List(vec![Val::from(0.7), Val::from(1.1)]))]);
        n += self.scatter(&weights(&cover), &opts)?.len();
        let ring = |a: f32, b: f32| -> Vec<(Vec2, Vec2)> {
            let (o0, o1) = (clampv(lo - Vec2::splat(b)), clampv(hi + Vec2::splat(b)));
            let (n0, n1) = (clampv(lo - Vec2::splat(a)), clampv(hi + Vec2::splat(a)));
            vec![(o0, Vec2::new(o1.x, n0.y)), (Vec2::new(o0.x, n1.y), o1), (Vec2::new(o0.x, n0.y), Vec2::new(n0.x, n1.y)), (Vec2::new(n1.x, n0.y), Vec2::new(o1.x, n1.y))]
        };
        for (k, (list, a, b, dens)) in [(&low, 2.5f32, 11.0f32, 7.0f32), (&tall, 11.0, 34.0, 26.0)].into_iter().enumerate() {
            for (j, (p0, p1)) in ring(a, b).into_iter().enumerate() {
                let d = p1 - p0;
                if d.x < 1.0 || d.y < 1.0 {
                    continue;
                }
                let opts = Val::map(vec![
                    ("area", rect(p0, p1)),
                    ("count", Val::from((d.x * d.y / dens).clamp(2.0, 160.0))),
                    ("clear", Val::from(1.0)),
                    ("seed", Val::Num(seed + 10.0 + (k * 4 + j) as f64)),
                ]);
                n += self.scatter(&weights(list), &opts)?.len();
            }
        }
        Ok(n)
    }

    pub fn play_extent(&self) -> f32 {
        let mut m: f32 = 20.0;
        for e in self.store.iter() {
            if e.decor || self.ground == Some(e.id) {
                continue;
            }
            let p = e.world_center();
            m = m.max(p.x.abs() + 8.0).max(p.z.abs() + 8.0);
        }
        if let Some(t) = &self.track {
            for p in &t.centreline {
                m = m.max(p[0].abs() + t.width + 12.0).max(p[2].abs() + t.width + 12.0);
            }
        }
        m.min(self.ground_size * 0.5 - 2.0).max(10.0)
    }

    pub fn backdrop(&mut self, style: &str) -> Result<(), String> {
        for id in std::mem::take(&mut self.backdrop_ids) {
            self.destroy(id);
        }
        if style == "none" {
            return Ok(());
        }
        let mut rng = crate::rng::Rng::new(self.seed ^ 0x6d6f756e);
        let r0 = self.ground_size * 0.5 + 25.0;
        let (n, scale, color) = match style {
            "hills" => (16, (2.2, 3.4), Some("forest")),
            "desert" | "dunes" => (14, (2.6, 4.0), Some("sand")),
            "snow" => (14, (3.0, 4.6), Some("snow")),
            _ => (14, (3.0, 4.8), None),
        };
        let mut ids = Vec::new();
        for i in 0..n {
            let a = (i as f32 + rng.range(-0.3, 0.3)) / n as f32 * std::f32::consts::TAU;
            let r = r0 + rng.range(10.0, 70.0);
            let p = Vec3::new(a.sin() * r, -2.0, a.cos() * r);
            let mut so = vec![
                ("at".to_string(), Val::from(p)),
                ("rot".to_string(), Val::from(rng.range(0.0, 360.0))),
                ("scale".to_string(), Val::from(rng.range(scale.0, scale.1))),
                ("body".to_string(), Val::Str("none".into())),
                ("seed".to_string(), Val::Num((i % 4) as f64)),
                ("shadow".to_string(), Val::Bool(false)),
                ("tags".to_string(), Val::List(vec![Val::Str("backdrop".into())])),
            ];
            if style == "hills" {
                so.push(("params".into(), Val::Map(vec![("snow".into(), Val::Bool(false))])));
            }
            if let Some(c) = color {
                so.push(("color".into(), Val::Str(c.into())));
            }
            ids.push(self.spawn("mountain", &Val::Map(so))?);
        }
        for i in 0..10 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let r = rng.range(r0 * 0.4, r0 * 1.1);
            let p = Vec3::new(a.sin() * r, rng.range(38.0, 60.0), a.cos() * r);
            let so = vec![
                ("at".to_string(), Val::from(p)),
                ("rot".to_string(), Val::from(rng.range(0.0, 360.0))),
                ("scale".to_string(), Val::from(rng.range(4.0, 7.5))),
                ("body".to_string(), Val::Str("none".into())),
                ("seed".to_string(), Val::Num((i % 3) as f64)),
                ("tags".to_string(), Val::List(vec![Val::Str("backdrop".into())])),
                ("spin".to_string(), Val::from(0.0)),
            ];
            ids.push(self.spawn("cloud", &Val::Map(so))?);
        }
        for id in &ids {
            if let Some(e) = self.store.get_mut(*id) {
                e.decor = true;
            }
        }
        self.backdrop_ids = ids;
        Ok(())
    }

}
