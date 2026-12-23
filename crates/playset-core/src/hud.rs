use glam::Vec3;
use playset_scene::{Anchor, HudItem};

use crate::val::{did_you_mean, Opts, Val};
use crate::world::CtrlKind;
use crate::{Core, GameState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlHint {
    pub input: &'static str,
    pub keys: &'static str,
    pub label: &'static str,
}

impl ControlHint {
    pub fn text(&self) -> String {
        format!("{} {}", self.keys, self.label)
    }
}

const fn hint(input: &'static str, keys: &'static str, label: &'static str) -> ControlHint {
    ControlHint { input, keys, label }
}

pub const WEB_INPUTS: [&str; 6] = ["move", "jump", "fire", "action", "alt", "pointer"];

pub const POINTER_HINT: ControlHint = hint("pointer", "Mouse", "point and click");

pub fn control_hints(ctrl: Option<CtrlKind>, armed: bool) -> Vec<ControlHint> {
    match ctrl {
        Some(CtrlKind::Platformer) => vec![hint("move", "WASD", "move"), hint("jump", "Space", "jump")],
        Some(CtrlKind::Marble) => vec![hint("move", "WASD", "roll"), hint("jump", "Space", "jump")],
        Some(CtrlKind::Kart) => vec![hint("move", "W/S", "gas and brake"), hint("move", "A/D", "steer"), hint("alt", "Shift", "drift"), hint("jump", "Space", "hop")],
        Some(CtrlKind::TwinStick) => vec![hint("move", "WASD", "move"), hint("aim", "Mouse", "aim"), hint("fire", "Click", "fire"), hint("alt", "Shift", "dash")],
        Some(CtrlKind::TopDown) if armed => vec![hint("move", "WASD", "move"), hint("jump", "Space", "swing"), hint("action", "E", "use")],
        Some(CtrlKind::TopDown) => vec![hint("move", "WASD", "move"), hint("action", "E", "use")],
        Some(CtrlKind::Flyer) => vec![hint("move", "W/S", "climb and dive"), hint("move", "A/D", "steer"), hint("jump", "Space", "boost"), hint("alt", "Shift", "slow")],
        None => Vec::new(),
    }
}

pub fn custom_control_parts(text: &str) -> Vec<(String, String)> {
    text.split([',', ';', '\u{b7}', '|'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once(char::is_whitespace) {
            Some((k, l)) => (k.trim().to_string(), l.trim().to_string()),
            None => (p.to_string(), String::new()),
        })
        .collect()
}

pub fn control_labels(ctrl: Option<CtrlKind>, hints: &[ControlHint]) -> Vec<(&'static str, String)> {
    if hints.is_empty() {
        return Vec::new();
    }
    let mut out = vec![("kind", ctrl.map(|k| k.name()).unwrap_or("pointer").to_string())];
    for input in WEB_INPUTS {
        let labels: Vec<&str> = hints.iter().filter(|h| h.input == input).map(|h| h.label).collect();
        if !labels.is_empty() {
            out.push((input, labels.join(", ")));
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Popup {
    pub pos: Vec3,
    pub text: String,
    pub age: f32,
    pub life: f32,
    pub color: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct HudToggles {
    pub score: Option<bool>,
    pub timer: Option<bool>,
    pub health: Option<bool>,
    pub lives: Option<bool>,
    pub label_score: String,
}

impl Default for HudToggles {
    fn default() -> Self {
        HudToggles { score: None, timer: None, health: None, lives: None, label_score: "SCORE".into() }
    }
}

pub const ANCHORS: &[&str] = &["top-left", "top", "top-right", "left", "center", "right", "bottom-left", "bottom", "bottom-right"];

pub fn parse_anchor(s: &str) -> Option<Anchor> {
    Some(match s.to_lowercase().replace(['_', ' '], "-").as_str() {
        "top-left" | "topleft" | "tl" => Anchor::TopLeft,
        "top" | "top-center" | "topcenter" | "top-middle" => Anchor::Top,
        "top-right" | "topright" | "tr" => Anchor::TopRight,
        "left" | "center-left" | "middle-left" => Anchor::Left,
        "center" | "centre" | "middle" => Anchor::Center,
        "right" | "center-right" | "middle-right" => Anchor::Right,
        "bottom-left" | "bottomleft" | "bl" => Anchor::BottomLeft,
        "bottom" | "bottom-center" | "bottomcenter" => Anchor::Bottom,
        "bottom-right" | "bottomright" | "br" => Anchor::BottomRight,
        _ => return None,
    })
}

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const GOLD: [f32; 4] = [1.0, 0.78, 0.25, 1.0];

fn text(t: &str, anchor: Anchor, offset: [f32; 2], size: f32, color: [f32; 4]) -> HudItem {
    HudItem::Text { text: t.to_string(), anchor, offset, size, color, shadow: true, align: anchor }
}

pub const BUILTIN_TOP: f32 = 22.0;
pub const BUILTIN_GAP: f32 = 8.0;

fn item_anchor_top(i: &HudItem) -> Option<(Anchor, f32)> {
    match i {
        HudItem::Text { anchor, offset, .. } | HudItem::Bar { anchor, offset, .. } | HudItem::Rect { anchor, offset, .. } => Some((*anchor, offset[1])),
        _ => None,
    }
}

pub fn below_builtin(items: &[HudItem], ends: [f32; 3]) -> Vec<HudItem> {
    let slot = |a: Anchor| match a {
        Anchor::TopLeft => Some(0),
        Anchor::Top => Some(1),
        Anchor::TopRight => Some(2),
        _ => None,
    };
    let mut shift = [0.0f32; 3];
    for k in 0..3 {
        if ends[k] <= BUILTIN_TOP {
            continue;
        }
        let top = items.iter().filter_map(item_anchor_top).filter(|(a, _)| slot(*a) == Some(k)).map(|(_, y)| y).fold(f32::MAX, f32::min);
        if top < ends[k] + BUILTIN_GAP {
            shift[k] = ends[k] + BUILTIN_GAP - top;
        }
    }
    items
        .iter()
        .cloned()
        .map(|mut i| {
            if let HudItem::Text { anchor, offset, .. } | HudItem::Bar { anchor, offset, .. } | HudItem::Rect { anchor, offset, .. } = &mut i {
                if let Some(k) = slot(*anchor) {
                    offset[1] += shift[k];
                }
            }
            i
        })
        .collect()
}

pub fn fmt_time(t: f32) -> String {
    let t = t.max(0.0);
    let m = (t / 60.0).floor() as u32;
    let s = t - m as f32 * 60.0;
    if m > 0 {
        format!("{m}:{:04.1}", s)
    } else {
        format!("{:.1}", s)
    }
}

fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.1}", v)
    }
}

impl Core {
    pub fn ui_item(&mut self, kind: &str, a: &Val, opts: &Val) -> Result<(), String> {
        let mut o = Opts::new(opts, "g.ui")?;
        let anchor = match o.str(&["at", "anchor", "pos"])? {
            Some(s) => parse_anchor(s).ok_or_else(|| format!("g.ui.{kind}: unknown place \"{s}\".{} Use one of: {}.", did_you_mean(s, ANCHORS.iter().copied()), ANCHORS.join(", ")))?,
            None => match kind {
                "text" => Anchor::Top,
                _ => Anchor::TopLeft,
            },
        };
        let x = o.num_or(&["x", "dx"], 0.0)?;
        let y = o.num_or(&["y", "dy"], 0.0)?;
        let margin = |a: Anchor| -> [f32; 2] {
            let mx = match a {
                Anchor::TopLeft | Anchor::Left | Anchor::BottomLeft => 28.0,
                Anchor::TopRight | Anchor::Right | Anchor::BottomRight => -28.0,
                _ => 0.0,
            };
            let my = match a {
                Anchor::TopLeft | Anchor::Top | Anchor::TopRight => 24.0,
                Anchor::BottomLeft | Anchor::Bottom | Anchor::BottomRight => -24.0,
                _ => 0.0,
            };
            [mx, my]
        };
        let m = margin(anchor);
        let col = o.color(&["color", "colour"])?.map(|c| [c[0], c[1], c[2], 1.0]);
        let alpha = o.num(&["alpha", "opacity"])?;
        let item = match kind {
            "text" => {
                let s = match a {
                    Val::Str(s) => s.clone(),
                    Val::Num(n) => fmt_num(*n),
                    other => other.describe(),
                };
                let size = o.num_or(&["size"], 30.0)?;
                let mut c = col.unwrap_or(WHITE);
                if let Some(al) = alpha {
                    c[3] = al;
                }
                HudItem::Text { text: s, anchor, offset: [m[0] + x, m[1] + y], size, color: c, shadow: o.bool(&["shadow"]).unwrap_or(true), align: anchor }
            }
            "bar" => {
                let v = a.f32().ok_or_else(|| format!("g.ui.bar(value 0..1, opts): value must be a number, got {}.", a.describe()))?;
                let w = o.num_or(&["width", "w"], 220.0)?;
                let h = o.num_or(&["height", "h"], 18.0)?;
                let back = o.color(&["back", "background"])?.map(|c| [c[0], c[1], c[2], 0.85]).unwrap_or([0.02, 0.02, 0.03, 0.55]);
                HudItem::Bar { anchor, offset: [m[0] + x, m[1] + y], size: [w, h], value: v.clamp(0.0, 1.0), color: col.unwrap_or([0.36, 0.86, 0.45, 1.0]), back, radius: h * 0.5 }
            }
            "rect" | "box" | "panel" => {
                let w = o.num_or(&["width", "w"], 200.0)?;
                let h = o.num_or(&["height", "h"], 80.0)?;
                let mut c = col.unwrap_or([0.0, 0.0, 0.0, 0.45]);
                c[3] = alpha.unwrap_or(c[3]);
                HudItem::Rect { anchor, offset: [m[0] + x, m[1] + y], size: [w, h], color: c, radius: o.num_or(&["radius"], 12.0)? }
            }
            other => return Err(format!("g.ui: unknown item \"{other}\". Use g.ui.text, g.ui.bar or g.ui.rect.")),
        };
        o.finish(&["at", "x", "y", "color", "alpha", "size", "shadow", "width", "height", "back", "radius"])?;
        self.ui_items.push(item);
        Ok(())
    }

    pub fn player_controls(&self) -> (Option<CtrlKind>, Vec<ControlHint>) {
        let player = self.player_id_any().and_then(|p| self.store.get(p));
        let ctrl = player.and_then(|e| e.ctrl);
        let mut hints = control_hints(ctrl, player.is_some_and(|e| e.weapon.is_some()));
        if ctrl.is_none() && self.subs.iter().any(|s| s.kind == crate::events::EvKind::Click) {
            hints.push(POINTER_HINT);
        }
        (ctrl, hints)
    }

    fn controls_hint(&self) -> String {
        if let Some(c) = &self.custom_controls {
            return custom_control_parts(c).iter().map(|(k, l)| format!("{k} {l}")).collect::<Vec<_>>().join("   ");
        }
        let hints = self.player_controls().1;
        if hints.is_empty() {
            return "Space to start".into();
        }
        hints.iter().map(|h| h.text()).collect::<Vec<_>>().join("   ")
    }

    pub fn build_hud(&self, out: &mut Vec<HudItem>, dt: f32) {
        let _ = dt;
        for e in self.store.iter() {
            if !e.visible || e.dead {
                continue;
            }
            let top = e.pos + Vec3::Y * (e.center.y * e.scale.y + e.half.y * e.scale.y.abs() + 0.45);
            if let Some(l) = &e.label {
                out.push(HudItem::WorldText { pos: top.into(), text: l.clone(), size: 22.0, color: WHITE });
            }
            if e.show_bar {
                if let Some(h) = e.health {
                    let v = if e.max_health > 0.0 { h / e.max_health } else { 0.0 };
                    let p = if e.label.is_some() { top + Vec3::Y * 0.4 } else { top };
                    out.push(HudItem::WorldBar { pos: p.into(), width: 1.2, value: v.clamp(0.0, 1.0), color: [0.95, 0.3, 0.3, 1.0] });
                }
            }
        }
        for p in &self.popups {
            let k = p.age / p.life;
            let mut c = p.color;
            c[3] = (1.0 - k * k).clamp(0.0, 1.0);
            out.push(HudItem::WorldText { pos: (p.pos + Vec3::Y * (0.6 + k * 1.2)).into(), text: p.text.clone(), size: 30.0 * (1.0 + (1.0 - k) * 0.25), color: c });
        }
        let playing_like = matches!(self.state, GameState::Playing | GameState::Won | GameState::Lost);
        if playing_like {
            let pickups = self.tag_ix.get("pickup").is_some() || self.tag_ix.get("coin").is_some();
            let show_score = self.hud.score.unwrap_or(pickups || self.status.score != 0.0);
            let mut y = BUILTIN_TOP;
            if show_score {
                out.push(text(&self.hud.label_score, Anchor::TopLeft, [30.0, y], 17.0, [1.0, 1.0, 1.0, 0.8]));
                out.push(text(&fmt_num(self.status.score), Anchor::TopLeft, [28.0, y + 18.0], 46.0, WHITE));
                y += 76.0;
            }
            let has_hazards = ["hazard", "enemy", "bullet"].iter().any(|t| self.tag_ix.contains_key(*t));
            let player = self.player_id_any().and_then(|p| self.store.get(p));
            if let Some(p) = player {
                if let Some(h) = p.health {
                    if self.hud.health.unwrap_or(has_hazards && p.max_health > 1.0) {
                        let v = if p.max_health > 0.0 { (h / p.max_health).clamp(0.0, 1.0) } else { 0.0 };
                        let col = if v > 0.34 { [0.4, 0.9, 0.5, 1.0] } else { [1.0, 0.35, 0.3, 1.0] };
                        out.push(text("HEALTH", Anchor::TopLeft, [30.0, y], 15.0, [1.0, 1.0, 1.0, 0.8]));
                        out.push(HudItem::Bar { anchor: Anchor::TopLeft, offset: [30.0, y + 19.0], size: [210.0, 18.0], value: v, color: col, back: [0.02, 0.02, 0.03, 0.55], radius: 9.0 });
                        y += 49.0;
                    }
                }
            }
            let mut ends = [y, 0.0, 0.0];
            if let Some((lap, laps, place, cur, best, count)) = self.racer_info() {
                ends[0] = ends[0].max(if best.is_some() { 146.0 } else { 124.0 });
                ends[2] = ends[2].max(96.0);
                out.push(text("LAP", Anchor::TopLeft, [30.0, 22.0], 17.0, [1.0, 1.0, 1.0, 0.8]));
                out.push(text(&format!("{lap}/{laps}"), Anchor::TopLeft, [28.0, 40.0], 46.0, WHITE));
                out.push(text(&fmt_time(cur), Anchor::TopLeft, [30.0, 96.0], 24.0, WHITE));
                if let Some(b) = best {
                    out.push(text(&format!("BEST {}", fmt_time(b)), Anchor::TopLeft, [30.0, 124.0], 17.0, [1.0, 0.9, 0.5, 0.9]));
                }
                let pc = if place == 1 { [1.0, 0.85, 0.3, 1.0] } else { WHITE };
                out.push(text("POS", Anchor::TopRight, [-30.0, 22.0], 17.0, [1.0, 1.0, 1.0, 0.8]));
                out.push(text(&crate::track::ordinal(place), Anchor::TopRight, [-58.0, 40.0], 52.0, pc));
                out.push(text(&format!("/{count}"), Anchor::TopRight, [-28.0, 62.0], 24.0, [1.0, 1.0, 1.0, 0.75]));
                if let Some(p) = self.player_id_any().and_then(|p| self.store.get(p)) {
                    let kmh = (p.ctrl_state.speed.abs() * 3.6).round();
                    out.push(text(&format!("{kmh}"), Anchor::BottomRight, [-30.0, -56.0], 44.0, WHITE));
                    out.push(text("KM/H", Anchor::BottomRight, [-30.0, -34.0], 16.0, [1.0, 1.0, 1.0, 0.75]));
                    if p.ctrl_state.drift_level > 0 && p.ctrl_state.drifting {
                        let (t, c) = match p.ctrl_state.drift_level {
                            1 => ("DRIFT", [0.45, 0.75, 1.0, 1.0]),
                            2 => ("DRIFT!", [1.0, 0.65, 0.2, 1.0]),
                            _ => ("DRIFT!!", [0.9, 0.45, 1.0, 1.0]),
                        };
                        out.push(text(t, Anchor::Bottom, [0.0, -60.0], 30.0, c));
                    }
                }
            }
            if self.hud.lives.unwrap_or(self.rules.lives && (has_hazards || self.lives_touched)) {
                out.push(text("LIVES", Anchor::TopRight, [-30.0, 22.0], 17.0, [1.0, 1.0, 1.0, 0.8]));
                out.push(text(&format!("x{}", self.status.lives.max(0)), Anchor::TopRight, [-28.0, 40.0], 40.0, WHITE));
                ends[2] = ends[2].max(84.0);
            }
            if self.hud.timer.unwrap_or(self.timer_shown) {
                let t = match self.countdown {
                    Some(end) => (end - self.time).max(0.0),
                    None => self.time,
                };
                let col = if self.countdown.is_some() && t < 10.0 { [1.0, 0.45, 0.35, 1.0] } else { WHITE };
                out.push(text(&fmt_time(t), Anchor::Top, [0.0, 22.0], 38.0, col));
                ends[1] = ends[1].max(64.0);
            }
            out.extend(below_builtin(&self.ui_items, ends));
        } else {
            out.extend(self.ui_items.iter().cloned());
        }
        if let Some((t, age, life)) = &self.banner_text {
            let k_in = (age / 0.18).min(1.0);
            let k_out = ((life - age) / 0.35).clamp(0.0, 1.0);
            let a = k_in.min(k_out);
            let base = if t.chars().count() <= 3 { 130.0 } else { 58.0 };
            let size = base * (0.85 + 0.15 * crate::tween::Ease::BackOut.apply(k_in));
            out.push(HudItem::Text { text: t.clone(), anchor: Anchor::Center, offset: [0.0, -150.0], size, color: [1.0, 1.0, 1.0, a], shadow: true, align: Anchor::Center });
        }
        match self.state {
            GameState::Title => {
                let pulse = 0.55 + 0.45 * (self.real_time * 3.2).sin().abs();
                out.push(HudItem::Rect { anchor: Anchor::Center, offset: [0.0, 0.0], size: [5000.0, 5000.0], color: [0.02, 0.03, 0.08, 0.38], radius: 0.0 });
                out.push(text(&self.title, Anchor::Center, [0.0, -70.0], 86.0, WHITE));
                if let Some(goal) = &self.goal {
                    out.push(text(goal, Anchor::Center, [0.0, 10.0], 27.0, [1.0, 1.0, 1.0, 0.9]));
                }
                out.push(text("Press Space to start", Anchor::Center, [0.0, 92.0], 28.0, [GOLD[0], GOLD[1], GOLD[2], pulse]));
                out.push(text(&self.controls_hint(), Anchor::Bottom, [0.0, -36.0], 21.0, [1.0, 1.0, 1.0, 0.75]));
            }
            GameState::Won | GameState::Lost => {
                let k = ((self.real_time - self.ended_at - 0.6) / 0.4).clamp(0.0, 1.0);
                if k > 0.0 {
                    let won = self.state == GameState::Won;
                    out.push(HudItem::Rect { anchor: Anchor::Center, offset: [0.0, 0.0], size: [5000.0, 5000.0], color: [0.02, 0.03, 0.08, 0.45 * k], radius: 0.0 });
                    let head = if won { "You win!" } else { "Game over" };
                    let hc = if won { GOLD } else { [1.0, 0.45, 0.4, 1.0] };
                    out.push(text(head, Anchor::Center, [0.0, -80.0], 84.0 * (0.9 + 0.1 * crate::tween::Ease::BackOut.apply(k)), [hc[0], hc[1], hc[2], k]));
                    if !self.status.message.is_empty() {
                        out.push(text(&self.status.message, Anchor::Center, [0.0, 0.0], 30.0, [1.0, 1.0, 1.0, k]));
                    }
                    let mut stats = Vec::new();
                    if self.status.score != 0.0 || self.tag_ix.contains_key("pickup") || self.tag_ix.contains_key("coin") {
                        stats.push(format!("Score {}", fmt_num(self.status.score)));
                    }
                    if !self.race_finished_by_player() {
                        stats.push(format!("Time {}", fmt_time(self.status.time)));
                    }
                    if !stats.is_empty() {
                        out.push(text(&stats.join("     "), Anchor::Center, [0.0, 48.0], 26.0, [1.0, 1.0, 1.0, 0.85 * k]));
                    }
                    if self.real_time - self.ended_at > 1.2 {
                        let pulse = 0.55 + 0.45 * (self.real_time * 3.2).sin().abs();
                        out.push(text("Press Space to play again", Anchor::Center, [0.0, 120.0], 26.0, [GOLD[0], GOLD[1], GOLD[2], pulse * k]));
                    }
                }
            }
            _ => {}
        }
        if let Some(err) = &self.error_text {
            out.push(HudItem::Rect { anchor: Anchor::Bottom, offset: [0.0, -20.0], size: [1180.0, 150.0], color: [0.35, 0.02, 0.04, 0.9], radius: 10.0 });
            for (i, line) in err.lines().take(4).enumerate() {
                out.push(HudItem::Text { text: line.to_string(), anchor: Anchor::BottomLeft, offset: [70.0, -140.0 + i as f32 * 30.0], size: 22.0, color: WHITE, shadow: false, align: Anchor::BottomLeft });
            }
        }
    }

    pub fn step_popups(&mut self, dt: f32) {
        for p in self.popups.iter_mut() {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < p.life);
        if let Some((_, age, life)) = self.banner_text.as_mut() {
            *age += dt;
            if *age >= *life {
                self.banner_text = None;
            }
        }
    }
}

#[cfg(test)]
mod control_hint_tests {
    use super::*;

    #[test]
    fn hint_keys_match_the_input_the_browser_labels() {
        for name in CtrlKind::NAMES {
            let ctrl = CtrlKind::parse(name);
            for armed in [false, true] {
                for h in control_hints(ctrl, armed) {
                    let ok = match h.input {
                        "move" => matches!(h.keys, "WASD" | "W/S" | "A/D"),
                        "jump" => h.keys == "Space",
                        "alt" => h.keys == "Shift",
                        "fire" => h.keys == "Click",
                        "action" => h.keys == "E",
                        "aim" => h.keys == "Mouse",
                        _ => false,
                    };
                    assert!(ok, "{name}: {h:?}");
                }
            }
        }
        let flyer: Vec<String> = control_hints(Some(CtrlKind::Flyer), false).iter().map(|h| h.text()).collect();
        assert_eq!(flyer, ["W/S climb and dive", "A/D steer", "Space boost", "Shift slow"]);
        let labels = control_labels(Some(CtrlKind::TopDown), &control_hints(Some(CtrlKind::TopDown), true));
        assert!(labels.contains(&("jump", "swing".to_string())), "{labels:?}");
        assert!(!control_labels(Some(CtrlKind::TopDown), &control_hints(Some(CtrlKind::TopDown), false)).iter().any(|(k, _)| *k == "jump"));
        assert_eq!(control_labels(Some(CtrlKind::Flyer), &control_hints(Some(CtrlKind::Flyer), false))[1], ("move", "climb and dive, steer".to_string()));
        assert_eq!(control_labels(None, &[POINTER_HINT]), [("kind", "pointer".to_string()), ("pointer", "point and click".to_string())]);
        assert!(control_labels(None, &[]).is_empty());
    }

    #[test]
    fn custom_controls_split_into_keys_and_labels() {
        let parts = custom_control_parts("A/D aim, W/S power \u{b7} Space putt; R");
        assert_eq!(parts, vec![("A/D".to_string(), "aim".to_string()), ("W/S".to_string(), "power".to_string()), ("Space".to_string(), "putt".to_string()), ("R".to_string(), String::new())]);
    }
}
