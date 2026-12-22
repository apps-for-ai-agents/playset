use crate::sim::Tunable;
use crate::world::Caps;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub why: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub fix: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub at: Option<Vec3>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub needs: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub max: Option<f32>,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub evidence: String,
}

impl Finding {
    pub fn new(severity: Severity, code: &str, message: impl Into<String>) -> Finding {
        Finding { severity, code: code.into(), message: message.into(), why: Vec::new(), fix: String::new(), at: None, line: None, needs: None, max: None, evidence: String::new() }
    }
    pub fn error(code: &str, message: impl Into<String>) -> Finding {
        Finding::new(Severity::Error, code, message)
    }
    pub fn warning(code: &str, message: impl Into<String>) -> Finding {
        Finding::new(Severity::Warning, code, message)
    }
    pub fn info(code: &str, message: impl Into<String>) -> Finding {
        Finding::new(Severity::Info, code, message)
    }
    pub fn fix(mut self, f: impl Into<String>) -> Finding {
        self.fix = f.into();
        self
    }
    pub fn why(mut self, w: impl Into<String>) -> Finding {
        self.why.push(w.into());
        self
    }
    pub fn at(mut self, p: Vec3) -> Finding {
        self.at = Some(p);
        self
    }
    pub fn line(mut self, l: Option<u32>) -> Finding {
        self.line = l;
        self
    }
    pub fn evidence(mut self, e: impl Into<String>) -> Finding {
        self.evidence = e.into();
        self
    }
    pub fn needs(mut self, need: f32, max: f32) -> Finding {
        self.needs = Some(need);
        self.max = Some(max);
        self
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillStat {
    pub skill: String,
    pub runs: usize,
    pub wins: usize,
    pub median_win_s: Option<f32>,
    pub mean_progress: f32,
    pub best_progress: f32,
    pub losses: Vec<(String, usize)>,
    pub timeouts: usize,
    pub errors: usize,
    pub mean_score: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SweepPoint {
    pub value: f64,
    pub novice: f32,
    pub expert: f32,
    pub runs: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sweep {
    pub name: String,
    pub kind: String,
    pub current: f64,
    pub points: Vec<SweepPoint>,
    pub recommended: Option<f64>,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Report {
    pub game: String,
    pub genre: String,
    pub bot: String,
    pub goal: Option<String>,
    pub runs: usize,
    pub sim_seconds: f32,
    pub wall_ms: f32,
    pub speedup: f32,
    pub step_us: f32,
    pub caps: Option<Caps>,
    pub skills: Vec<SkillStat>,
    pub findings: Vec<Finding>,
    pub sweeps: Vec<Sweep>,
    pub tunables: Vec<Tunable>,
    pub beatable: bool,
    pub loaded: bool,
    pub verdict: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run_list: Vec<RunLine>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RunLine {
    pub bot: String,
    pub skill: String,
    pub seed: u64,
    pub outcome: String,
    pub time: f32,
    pub progress: f32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    #[serde(default)]
    pub score: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub laps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub falls: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub fell_at: Vec<[f32; 3]>,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.findings.iter().filter(|f| f.severity == Severity::Error).count()
    }
    pub fn warnings(&self) -> usize {
        self.findings.iter().filter(|f| f.severity == Severity::Warning).count()
    }

    pub fn sort(&mut self) {
        self.findings.sort_by_key(|f| f.severity);
    }

    pub fn to_text(&self) -> String {
        self.to_text_limit(8, 3)
    }

    pub fn to_text_full(&self) -> String {
        self.to_text_limit(usize::MAX, usize::MAX)
    }

    pub fn to_text_limit(&self, max_findings: usize, max_why: usize) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "{}: {}", self.game, self.verdict);
        if self.loaded && self.runs > 0 {
            let _ = write!(s, "  ran      {} runs ({} bot) in {:.1} s, {:.0} s of play", self.runs, self.bot, self.wall_ms / 1000.0, self.sim_seconds);
            if self.speedup > 0.0 {
                let _ = write!(s, ", {}x real time", group(self.speedup.round() as u64));
            }
            s.push('\n');
        }
        if let Some(g) = &self.goal {
            let _ = writeln!(s, "  goal     {g}");
        }
        if let Some(c) = &self.caps {
            let _ = writeln!(s, "  player   {}", caps_line(c, &self.genre));
        }
        if !self.skills.is_empty() {
            let mut parts = Vec::new();
            for k in &self.skills {
                let mut p = format!("{} {}/{}", k.skill, k.wins, k.runs);
                if let Some(t) = k.median_win_s {
                    let _ = write!(p, " ({:.0} s)", t);
                } else if k.runs > 0 {
                    let _ = write!(p, " (best {:.0} %)", k.best_progress * 100.0);
                }
                parts.push(p);
            }
            let _ = writeln!(s, "  wins     {}", parts.join(", "));
        }
        let serious: Vec<&Finding> = self.findings.iter().filter(|f| f.severity != Severity::Info).collect();
        let infos: Vec<&Finding> = self.findings.iter().filter(|f| f.severity == Severity::Info).collect();
        let room_info = max_findings.saturating_sub(serious.len()).min(if max_findings == usize::MAX { usize::MAX } else { 2 });
        let shown: Vec<&Finding> = serious.iter().take(max_findings).chain(infos.iter().take(room_info)).copied().collect();
        for f in &shown {
            let _ = writeln!(s, "  {:<8} {}: {}", f.severity.name(), f.code, f.message);
            for w in f.why.iter().take(max_why) {
                let _ = writeln!(s, "           why: {w}");
            }
            if f.why.len() > max_why {
                let _ = writeln!(s, "           why: ({} more in the JSON report)", f.why.len() - max_why);
            }
            if !f.fix.is_empty() {
                let _ = writeln!(s, "           fix: {}", f.fix);
            }
        }
        let hidden = self.findings.len() - shown.len();
        if hidden > 0 {
            let codes: Vec<String> = self.findings.iter().filter(|f| !shown.iter().any(|x| std::ptr::eq(*x, *f))).map(|f| f.code.clone()).collect();
            let _ = writeln!(s, "  more     {hidden} more findings ({}) in the JSON report", codes.join(", "));
        }
        for sw in &self.sweeps {
            if sw.points.is_empty() {
                continue;
            }
            let pts: Vec<String> = sw.points.iter().map(|p| format!("{} -> {:.0}/{:.0} %", if p.label.is_empty() { num(p.value) } else { p.label.clone() }, p.novice * 100.0, p.expert * 100.0)).collect();
            let _ = writeln!(s, "  sweep    {} {} (novice/expert wins): {}", sw.kind, sw.name, pts.join(", "));
        }
        s
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

pub fn caps_line(c: &Caps, genre: &str) -> String {
    match genre {
        "kart" => format!("top speed {:.1} m/s, accel {:.1} m/s2, turn radius {:.1} m{}", c.top_speed, c.accel, c.min_turn_radius, if c.measured { "" } else { " (from controller settings)" }),
        "twinstick" | "topdown" => format!("speed {:.1} m/s", c.run_speed),
        _ if c.jump_height > 0.0 => format!(
            "jump {:.1} m, gap {:.1} m, run {:.1} m/s, reach {:.1} m above a floor{}",
            c.jump_height,
            c.jump_gap,
            c.run_speed,
            c.touch_height(),
            if c.measured { "" } else { " (from controller settings)" }
        ),
        _ => format!("speed {:.1} m/s", c.run_speed),
    }
}

pub fn num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else if v.abs() >= 10.0 {
        format!("{:.1}", v)
    } else {
        format!("{:.2}", v).trim_end_matches('0').to_string()
    }
}

pub fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
