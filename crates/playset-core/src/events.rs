use std::collections::HashSet;

use glam::{Mat3, Vec3};
use playset_physics::ContactEvent;

use crate::world::{BodyMode, CtrlKind, EntityId};
use crate::{Core, GameState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvKind {
    Touch,
    Leave,
    Death,
    Hit,
    Timer,
    TweenDone,
    Key,
    KeyUp,
    Click,
    Shoot,
    Win,
    Lose,
    Start,
    Land,
    Jump,
}

impl EvKind {
    pub const NAMES: &'static [&'static str] = &["touch", "leave", "death", "hit", "timer", "tween", "key", "keyup", "click", "shoot", "win", "lose", "start", "land", "jump"];
    pub fn parse(s: &str) -> Option<EvKind> {
        Some(match s {
            "touch" | "enter" | "hit_by" | "collide" => EvKind::Touch,
            "leave" | "exit" => EvKind::Leave,
            "death" | "die" | "dead" => EvKind::Death,
            "hit" | "hurt" | "damage" => EvKind::Hit,
            "timer" => EvKind::Timer,
            "tween" => EvKind::TweenDone,
            "key" | "press" | "keydown" => EvKind::Key,
            "keyup" | "release" => EvKind::KeyUp,
            "click" | "pointer" | "tap" => EvKind::Click,
            "shoot" | "fire" => EvKind::Shoot,
            "win" => EvKind::Win,
            "lose" => EvKind::Lose,
            "start" => EvKind::Start,
            "land" => EvKind::Land,
            "jump" => EvKind::Jump,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Subject {
    Entity(EntityId),
    Tag(u16),
    Any,
}

#[derive(Clone, Debug)]
pub struct Sub {
    pub kind: EvKind,
    pub subject: Subject,
    pub other: Option<u16>,
    pub key: String,
    pub handler: u32,
    pub once: bool,
}

pub const RULE_TAGS: &[&str] = &["pickup", "coin", "goal", "checkpoint", "hazard", "enemy", "bullet"];

pub const SHOT_REACH: f32 = 2.0;

fn obb_overlap(c1: Vec3, r1: Mat3, h1: Vec3, c2: Vec3, r2: Mat3, h2: Vec3) -> bool {
    let a = [r1.x_axis, r1.y_axis, r1.z_axis];
    let b = [r2.x_axis, r2.y_axis, r2.z_axis];
    let ha = [h1.x, h1.y, h1.z];
    let hb = [h2.x, h2.y, h2.z];
    let t = c2 - c1;
    let mut r = [[0.0f32; 3]; 3];
    let mut ar = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[i].dot(b[j]);
            ar[i][j] = r[i][j].abs() + 1e-5;
        }
    }
    let tl = [t.dot(a[0]), t.dot(a[1]), t.dot(a[2])];
    for i in 0..3 {
        let rb = hb[0] * ar[i][0] + hb[1] * ar[i][1] + hb[2] * ar[i][2];
        if tl[i].abs() > ha[i] + rb {
            return false;
        }
    }
    for j in 0..3 {
        let ra = ha[0] * ar[0][j] + ha[1] * ar[1][j] + ha[2] * ar[2][j];
        let tt = (tl[0] * r[0][j] + tl[1] * r[1][j] + tl[2] * r[2][j]).abs();
        if tt > ra + hb[j] {
            return false;
        }
    }
    for i in 0..3 {
        for j in 0..3 {
            let i1 = (i + 1) % 3;
            let i2 = (i + 2) % 3;
            let j1 = (j + 1) % 3;
            let j2 = (j + 2) % 3;
            let ra = ha[i1] * ar[i2][j] + ha[i2] * ar[i1][j];
            let rb = hb[j1] * ar[i][j2] + hb[j2] * ar[i][j1];
            let tt = (tl[i2] * r[i1][j] - tl[i1] * r[i2][j]).abs();
            if tt > ra + rb {
                return false;
            }
        }
    }
    true
}

fn pair(a: EntityId, b: EntityId) -> (EntityId, EntityId) {
    if a.0 < b.0 {
        (a, b)
    } else {
        (b, a)
    }
}

impl Core {
    pub fn subject_matches(&self, s: &Subject, id: EntityId) -> bool {
        match s {
            Subject::Any => true,
            Subject::Entity(e) => *e == id,
            Subject::Tag(t) => self.store.get(id).map(|e| e.tags.contains(t)).unwrap_or(false),
        }
    }

    pub fn other_matches(&self, o: Option<u16>, id: EntityId) -> bool {
        match o {
            None => true,
            Some(t) => self.store.get(id).map(|e| e.tags.contains(&t)).unwrap_or(false),
        }
    }

    pub fn emit(&mut self, h: u32, a: f64, b: f64, x: f64) {
        self.pending.extend_from_slice(&[h as f64, a, b, x]);
    }

    pub fn emit_entity_event(&mut self, kind: EvKind, id: EntityId, x: f64) -> bool {
        let mut hit = Vec::new();
        for s in &self.subs {
            if s.kind == kind && self.subject_matches(&s.subject, id) {
                hit.push(s.handler);
            }
        }
        let any = !hit.is_empty();
        for h in hit {
            self.emit(h, id.0 as f64, 0.0, x);
        }
        any
    }

    pub fn emit_global(&mut self, kind: EvKind, a: f64, b: f64) {
        let hs: Vec<u32> = self.subs.iter().filter(|s| s.kind == kind && s.subject == Subject::Any).map(|s| s.handler).collect();
        for h in hs {
            self.emit(h, a, b, 0.0);
        }
    }

    fn dispatch_pair(&mut self, kind: EvKind, a: EntityId, b: EntityId) -> bool {
        let mut hits = Vec::new();
        for s in &self.subs {
            if s.kind == kind && s.subject != Subject::Any && self.subject_matches(&s.subject, a) && self.other_matches(s.other, b) {
                hits.push(s.handler);
            }
        }
        let any = !hits.is_empty();
        for h in hits {
            self.emit(h, a.0 as f64, b.0 as f64, 0.0);
        }
        any
    }

    pub fn detect_touches(&mut self, contacts: &[ContactEvent]) {
        for c in contacts {
            match c {
                ContactEvent::Started { a, b, .. } => {
                    if let (Some(ea), Some(eb)) = (self.body_ent.get(a).copied(), self.body_ent.get(b).copied()) {
                        self.phys_touch.insert(pair(ea, eb));
                    }
                }
                ContactEvent::Stopped { a, b } => {
                    if let (Some(ea), Some(eb)) = (self.body_ent.get(a).copied(), self.body_ent.get(b).copied()) {
                        self.phys_touch.remove(&pair(ea, eb));
                    }
                }
            }
        }
        struct Box3 {
            id: EntityId,
            c: Vec3,
            r: Mat3,
            h: Vec3,
            mover: bool,
            lo: Vec3,
            hi: Vec3,
            shot: Option<Option<bool>>,
            target: Option<bool>,
            swept: (Vec3, Vec3),
            reach: (f32, f32),
        }
        let dt = self.sim_dt;
        let mut boxes: Vec<Box3> = Vec::new();
        for e in self.store.iter() {
            if e.dead || e.taken || e.parent.is_some() {
                continue;
            }
            let mover = e.ctrl.is_some() || e.ai.is_some() || e.projectile.is_some() || e.body == BodyMode::Dynamic || e.body == BodyMode::Kinematic;
            let sensor = e.body == BodyMode::Sensor;
            let tagged_solid = e.body == BodyMode::Static && !e.tags.is_empty() && !e.is_scenery();
            if !mover && !sensor && !tagged_solid {
                continue;
            }
            let pad = if mover { 0.06 } else if tagged_solid { 0.1 } else { 0.0 };
            let h = e.half * e.scale.abs() + Vec3::splat(pad);
            let c = e.world_center();
            let wh = e.world_half() + Vec3::splat(pad);
            let (lo, hi) = (c - wh, c + wh);
            let shot = e.projectile.as_ref().map(|p| p.owner.map(|o| self.has(o, "player")));
            let target = (e.health.is_some() && shot.is_none()).then(|| self.has(e.id, "player"));
            let back = if shot.is_some() { e.vel * dt } else { Vec3::ZERO };
            let swept = (lo.min(lo - back), hi.max(hi - back));
            let reach = (lo.y.min(hi.y - SHOT_REACH), hi.y.max(lo.y + SHOT_REACH));
            boxes.push(Box3 { id: e.id, c, r: Mat3::from_quat(e.rot), h, mover, lo, hi, shot, target, swept, reach });
        }
        let mut now: HashSet<(EntityId, EntityId)> = self.phys_touch.iter().copied().filter(|(a, b)| self.store.get(*a).is_some() && self.store.get(*b).is_some()).collect();
        for i in 0..boxes.len() {
            if !boxes[i].mover {
                continue;
            }
            for j in 0..boxes.len() {
                if i == j || (boxes[j].mover && j < i) {
                    continue;
                }
                let (p, q) = (&boxes[i], &boxes[j]);
                let aimed = match (p.shot, q.target, q.shot, p.target) {
                    (Some(side), Some(t), _, _) if side != Some(t) => Some((p, q)),
                    (_, _, Some(side), Some(t)) if side != Some(t) => Some((q, p)),
                    _ => None,
                };
                if let Some((s, t)) = aimed {
                    let (lo, hi) = s.swept;
                    if lo.x <= t.hi.x && hi.x >= t.lo.x && lo.z <= t.hi.z && hi.z >= t.lo.z && lo.y <= t.reach.1 && hi.y >= t.reach.0 {
                        now.insert(pair(p.id, q.id));
                    }
                    continue;
                }
                if p.lo.x > q.hi.x || p.hi.x < q.lo.x || p.lo.y > q.hi.y || p.hi.y < q.lo.y || p.lo.z > q.hi.z || p.hi.z < q.lo.z {
                    continue;
                }
                if obb_overlap(p.c, p.r, p.h, q.c, q.r, q.h) {
                    now.insert(pair(p.id, q.id));
                }
            }
        }
        let mut entered: Vec<(EntityId, EntityId)> = now.difference(&self.touching).copied().collect();
        let mut left: Vec<(EntityId, EntityId)> = self.touching.difference(&now).copied().collect();
        entered.sort();
        left.sort();
        self.touching = now;
        for (a, b) in entered {
            let ha = self.dispatch_pair(EvKind::Touch, a, b);
            let hb = self.dispatch_pair(EvKind::Touch, b, a);
            let ta = self.tag_list(a).join(",");
            let tb = self.tag_list(b).join(",");
            self.push_game_event("touch", Some(a), Some(b), 0.0, &format!("{ta}|{tb}"));
            if !ha {
                self.touch_rules(a, b);
            }
            if !hb {
                self.touch_rules(b, a);
            }
        }
        for (a, b) in left {
            self.dispatch_pair(EvKind::Leave, a, b);
            self.dispatch_pair(EvKind::Leave, b, a);
        }
    }

    pub fn tag_list(&self, id: EntityId) -> Vec<String> {
        self.store.get(id).map(|e| e.tags.iter().map(|t| self.tags[*t as usize].clone()).collect()).unwrap_or_default()
    }

    fn has(&self, id: EntityId, tag: &str) -> bool {
        match (self.store.get(id), self.tag_ix.get(tag)) {
            (Some(e), Some(t)) => e.tags.contains(t),
            _ => false,
        }
    }

    fn touch_rules(&mut self, a: EntityId, b: EntityId) {
        if self.state != GameState::Playing {
            return;
        }
        if let Some(p) = self.store.get(a).and_then(|e| e.projectile.clone()) {
            if p.owner == Some(b) {
                return;
            }
            let b_has_health = self.store.get(b).map(|e| e.health.is_some()).unwrap_or(false);
            let same_side = p.owner.map(|o| self.has(o, "player") == self.has(b, "player")).unwrap_or(false);
            if b_has_health && !same_side && p.damage > 0.0 {
                self.damage(b, p.damage, Some(a));
            }
            if self.store.get(b).map(|e| e.body != BodyMode::Sensor && e.projectile.is_none()).unwrap_or(false) {
                let pos = self.store.get(a).map(|e| e.pos).unwrap_or_default();
                self.fx_at("spark", pos, None, 0.6);
                self.kill_soon(a);
            }
            return;
        }
        if !self.rules.enabled || !self.has(a, "player") {
            return;
        }
        let (bpos, taken) = match self.store.get(b) {
            Some(e) => (e.pos, e.taken || e.dead),
            None => return,
        };
        if taken {
            return;
        }
        if self.rules.pickup && (self.has(b, "pickup") || self.has(b, "coin")) {
            let v = self.store.get(b).map(|e| e.pickup_value).unwrap_or(1.0);
            self.status.score += v as f64;
            self.push_game_event("score", Some(a), Some(b), v as f64, "pickup");
            let p = 1.0 + self.rng.range(-0.04, 0.06);
            self.sfx("coin", 0.7, p, 0.0);
            self.fx_at("sparkle", bpos, None, 1.0);
            self.pop_text(bpos, &format!("+{}", v));
            if let Some(e) = self.store.get_mut(b) {
                e.taken = true;
            }
            self.kill_soon(b);
        } else if self.rules.goal && self.has(b, "goal") {
            let remaining = self.count_tag("pickup") + self.count_tag("coin");
            if self.rules.goal_needs_all && remaining > 0 {
                if self.time - self.last_goal_hint > 2.0 {
                    self.last_goal_hint = self.time;
                    self.banner(&format!("{remaining} left to collect"), 1.6);
                    self.sfx("error", 0.6, 1.0, 0.0);
                }
                return;
            }
            self.fx_at("confetti", bpos + Vec3::Y, None, 1.5);
            self.win("You made it!");
        } else if self.rules.checkpoint && self.has(b, "checkpoint") {
            self.spawn_point = Some(bpos + Vec3::Y * 0.5);
            if let Some(e) = self.store.get_mut(b) {
                e.taken = true;
                e.flash = 0.6;
                e.flash_color = [1.0, 1.0, 0.6];
            }
            self.checkpoints += 1;
            self.push_game_event("checkpoint", Some(a), Some(b), self.checkpoints as f64, "");
            self.sfx("checkpoint", 0.7, 1.0, 0.0);
            self.fx_at("confetti", bpos + Vec3::Y, None, 1.0);
            self.banner("Checkpoint", 1.2);
        } else if self.rules.hazard && (self.has(b, "hazard") || self.has(b, "enemy") || self.has(b, "bullet")) {
            let pctrl = self.store.get(a).and_then(|e| e.ctrl);
            let (pv, pp) = self.store.get(a).map(|e| (e.vel, e.pos)).unwrap_or_default();
            let enemy_top = self.store.get(b).map(|e| e.world_center().y + e.world_half().y * 0.3).unwrap_or(0.0);
            if self.has(b, "enemy") && matches!(pctrl, Some(CtrlKind::Platformer) | Some(CtrlKind::Marble)) && pv.y < -0.5 && pp.y > enemy_top {
                self.damage(b, 1000.0, Some(a));
                if let Some(body) = self.store.get(a).and_then(|e| e.body_id) {
                    let v = self.physics.velocity(body).unwrap_or_default();
                    self.physics.knockback(body, Vec3::new(0.0, (10.0 - v.y).max(0.0), 0.0));
                }
                self.squash(a, -0.25);
                self.shake(0.25);
                self.hitstop(0.05);
                self.sfx("boing", 0.8, 1.0, 0.0);
                self.status.score += 1.0;
                self.push_game_event("score", Some(a), Some(b), 1.0, "stomp");
                return;
            }
            self.damage(a, 1.0, Some(b));
            if self.has(b, "bullet") {
                self.kill_soon(b);
            }
        }
    }

    pub fn count_tag(&self, tag: &str) -> usize {
        match self.tag_ix.get(tag) {
            Some(t) => self.store.iter().filter(|e| e.tags.contains(t) && !e.taken && !e.dead).count(),
            None => 0,
        }
    }

    pub fn kill_soon(&mut self, id: EntityId) {
        if let Some(e) = self.store.get_mut(id) {
            e.visible = false;
            e.taken = true;
            if e.life.map(|l| l > 0.05).unwrap_or(true) {
                e.life = Some(0.05);
            }
        }
    }

    pub fn damage(&mut self, id: EntityId, amount: f32, from: Option<EntityId>) {
        let Some(e) = self.store.get(id) else { return };
        if e.dead || e.invuln > 0.0 {
            return;
        }
        let is_player = self.has(id, "player");
        if e.health.is_none() && !is_player {
            return;
        }
        let pos = e.pos;
        let from_pos = from.and_then(|f| self.store.get(f)).map(|f| f.pos);
        let e = self.store.get_mut(id).unwrap();
        let h = e.health.get_or_insert(1.0);
        *h -= amount;
        let dead = *h <= 0.0;
        e.flash = 0.18;
        e.flash_color = if is_player { [1.0, 0.25, 0.2] } else { [1.0, 1.0, 1.0] };
        if is_player {
            e.invuln = self.rules.invuln;
        }
        let body = e.body_id;
        self.emit_entity_event(EvKind::Hit, id, amount as f64);
        self.push_game_event("hit", Some(id), from, amount as f64, "");
        self.squash(id, 0.3);
        if is_player {
            self.shake(0.45);
            self.flash_screen([0.9, 0.1, 0.05], 0.35, 0.2);
            self.hitstop(0.06);
            self.sfx("hurt", 0.8, 1.0, 0.0);
            if let (Some(b), Some(fp)) = (body, from_pos) {
                if !dead {
                    let mut away = pos - fp;
                    away.y = 0.0;
                    let away = away.normalize_or(Vec3::Z) * 7.0 + Vec3::Y * 5.0;
                    self.physics.knockback(b, away);
                }
            }
        } else {
            let p = 1.0 + self.rng.range(-0.1, 0.1);
            self.sfx("hit", 0.6, p, 0.0);
            self.shake(0.12);
            self.hitstop(0.03);
        }
        if dead {
            self.die(id);
        }
    }

    pub fn die(&mut self, id: EntityId) {
        let Some(e) = self.store.get(id) else { return };
        if e.dead {
            return;
        }
        let pos = e.pos;
        let is_player = self.has(id, "player");
        let handled = self.emit_entity_event(EvKind::Death, id, 0.0);
        self.push_game_event("died", Some(id), None, 0.0, "");
        if is_player {
            if let Some(e) = self.store.get_mut(id) {
                e.dead = true;
            }
            if handled || !self.rules.enabled {
                return;
            }
            self.status.lives -= 1;
            self.fx_at("explosion", pos, None, 0.8);
            self.sfx("death", 0.8, 1.0, 0.0);
            self.shake(0.6);
            if self.status.lives > 0 || !self.rules.lives {
                self.respawn_timer = Some(1.0);
                if let Some(e) = self.store.get_mut(id) {
                    e.visible = false;
                }
            } else {
                self.lose("Out of lives");
            }
        } else {
            if let Some(e) = self.store.get_mut(id) {
                e.dead = true;
            }
            if !handled {
                self.fx_at("poof", pos + Vec3::Y * 0.5, None, 1.0);
                self.sfx("pop", 0.7, 1.0, 0.0);
            }
            self.kill_soon(id);
        }
    }

    pub fn respawn_player(&mut self) {
        let Some(pid) = self.player_id_any() else { return };
        let sp = self.spawn_point.unwrap_or(Vec3::new(0.0, 2.0, 0.0));
        let max = self.store.get(pid).map(|e| e.max_health).unwrap_or(1.0);
        if let Some(e) = self.store.get_mut(pid) {
            e.dead = false;
            e.visible = true;
            e.health = Some(max.max(1.0));
            e.invuln = 1.5;
            e.vel = Vec3::ZERO;
        }
        self.move_entity(pid, sp, None);
        if let Some(b) = self.store.get(pid).and_then(|e| e.body_id) {
            self.physics.set_velocity(b, Vec3::ZERO);
        }
        if self.cam.target == Some(pid) || self.cam.target.is_none() {
            self.cam.init = false;
            self.cam.arm = f32::MAX;
        }
        self.fx_at("sparkle", sp, None, 1.0);
        self.sfx("magic", 0.6, 1.0, 0.0);
        self.push_game_event("respawn", Some(pid), None, 0.0, "");
    }

    pub fn input_events(&mut self) {
        let mut out = Vec::new();
        for s in &self.subs {
            match s.kind {
                EvKind::Key => {
                    let now = self.key_down(&s.key, &self.input);
                    let before = self.key_down(&s.key, &self.prev_input);
                    if now && !before {
                        out.push(s.handler);
                    }
                }
                EvKind::KeyUp => {
                    let now = self.key_down(&s.key, &self.input);
                    let before = self.key_down(&s.key, &self.prev_input);
                    if !now && before {
                        out.push(s.handler);
                    }
                }
                _ => {}
            }
        }
        for h in out {
            self.emit(h, 0.0, 0.0, 0.0);
        }
        if self.input.pointer_down && !self.prev_input.pointer_down {
            if let Some(p) = self.input.pointer {
                let (o, d) = self.pointer_ray(p);
                let hit = self.physics.raycast(o, d, 500.0, None);
                let (ent, point) = match hit {
                    Some(h) => (self.body_ent.get(&h.body).map(|e| e.0 as f64).unwrap_or(-1.0), h.point),
                    None => {
                        let t = if d.y < -1e-3 { -o.y / d.y } else { 50.0 };
                        (-1.0, o + d * t)
                    }
                };
                self.click_point = point;
                let hs: Vec<u32> = self.subs.iter().filter(|s| s.kind == EvKind::Click).map(|s| s.handler).collect();
                for h in hs {
                    self.emit(h, ent, 0.0, 0.0);
                }
            }
        }
    }

    pub fn key_down(&self, key: &str, input: &playset_scene::Input) -> bool {
        let k = key.to_lowercase();
        match k.as_str() {
            "space" | "jump" | " " => input.jump,
            "fire" | "mouse" | "click" => input.fire,
            "e" | "f" | "action" | "use" | "interact" => input.action || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            "shift" | "alt" | "dash" | "drift" => input.alt,
            "escape" | "esc" | "pause" | "p" => input.pause || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            "up" | "w" | "arrowup" => input.move_dir[1] > 0.5 || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            "down" | "s" | "arrowdown" => input.move_dir[1] < -0.5 || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            "left" | "a" | "arrowleft" => input.move_dir[0] < -0.5 || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            "right" | "d" | "arrowright" => input.move_dir[0] > 0.5 || input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
            _ => input.keys.iter().any(|x| x.eq_ignore_ascii_case(&k)),
        }
    }
}
