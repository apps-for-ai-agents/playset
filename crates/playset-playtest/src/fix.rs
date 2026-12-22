use crate::bots::BotKind;
use crate::report::{Sweep, SweepPoint};
use crate::run::{run_many, RunResult, RunSpec};
use crate::sim::{Loader, Tunable};
use crate::skill::Skill;
use crate::world::World;
use std::collections::BTreeMap;

pub struct Budget {
    pub seeds: usize,
    pub max_time: f32,
    pub threads: usize,
    pub base_seed: u64,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
}

fn specs(bot: BotKind, skills: &[Skill], b: &Budget, tun: &BTreeMap<String, f64>, ovr: &BTreeMap<String, f64>) -> Vec<RunSpec> {
    let mut v = Vec::new();
    for &sk in skills {
        for i in 0..b.seeds {
            v.push(RunSpec { index: v.len(), bot, skill: sk, seed: b.base_seed + 1000 + i as u64, max_time: b.max_time, tunables: tun.clone(), overrides: ovr.clone() });
        }
    }
    v
}

fn rate(rs: &[RunResult], sk: Skill) -> f32 {
    let n = rs.iter().filter(|r| r.spec.skill == sk).count();
    if n == 0 {
        return 0.0;
    }
    rs.iter().filter(|r| r.spec.skill == sk && r.won()).count() as f32 / n as f32
}

pub const NOVICE_BAND: (f32, f32) = (0.4, 0.8);
pub const EXPERT_MIN: f32 = 0.9;

fn in_band(n: f32, e: f32) -> bool {
    n >= NOVICE_BAND.0 && n <= NOVICE_BAND.1 && e >= EXPERT_MIN
}

pub fn sweep_tunable(loader: &dyn Loader, world: &World, bot: BotKind, t: &Tunable, b: &Budget) -> Sweep {
    let mut values: Vec<f64> = (0..5).map(|i| t.min + (t.max - t.min) * i as f64 / 4.0).collect();
    values.push(t.value);
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let mut all = Vec::new();
    let mut groups = Vec::new();
    for v in &values {
        let mut tun = b.tunables.clone();
        tun.insert(t.name.clone(), *v);
        let s = specs(bot, &[Skill::Novice, Skill::Expert], b, &tun, &b.overrides);
        groups.push((*v, all.len(), s.len()));
        all.extend(s);
    }
    for (i, s) in all.iter_mut().enumerate() {
        s.index = i;
    }
    let mut res = Vec::new();
    for (v, start, n) in &groups {
        let mut tun = b.tunables.clone();
        tun.insert(t.name.clone(), *v);
        let w = crate::world_for(loader, b.base_seed, &tun, &b.overrides);
        res.extend(run_many(loader, w.as_ref().unwrap_or(world), &all[*start..*start + *n], b.threads));
    }
    let mut points = Vec::new();
    for (v, start, n) in groups {
        let rs = &res[start..start + n];
        points.push(SweepPoint { value: v, novice: rate(rs, Skill::Novice), expert: rate(rs, Skill::Expert), runs: n });
    }
    let current = points.iter().find(|p| (p.value - t.value).abs() < 1e-9).cloned();
    let mut rec = None;
    let mut note = String::new();
    if let Some(c) = &current {
        if in_band(c.novice, c.expert) {
            note = "the current value already puts novice in 40-80 % and expert at 90 % or more".into();
        }
    }
    if note.is_empty() {
        let good: Vec<&SweepPoint> = points.iter().filter(|p| in_band(p.novice, p.expert)).collect();
        if let Some(p) = good.iter().min_by(|a, b| (a.value - t.value).abs().partial_cmp(&(b.value - t.value).abs()).unwrap()) {
            let (v, n, e) = refine(loader, world, bot, t, b, &points, p.value, p.novice, p.expert);
            rec = Some(v);
            note = format!("measured novice {:.0} %, expert {:.0} % at that value", n * 100.0, e * 100.0);
        } else {
            let score = |p: &SweepPoint| -((p.novice - 0.6).abs()) - 2.0 * (EXPERT_MIN - p.expert).max(0.0);
            if let Some(p) = points.iter().max_by(|a, b| score(a).partial_cmp(&score(b)).unwrap()) {
                if current.as_ref().map(|c| score(p) > score(c) + 0.05).unwrap_or(true) {
                    rec = Some(p.value);
                    note = format!("no value in {}..{} hits the band; {} comes closest (novice {:.0} %, expert {:.0} %)", crate::report::num(t.min), crate::report::num(t.max), crate::report::num(p.value), p.novice * 100.0, p.expert * 100.0);
                } else {
                    note = format!("no value in {}..{} improves on the current one", crate::report::num(t.min), crate::report::num(t.max));
                }
            }
        }
    }
    Sweep { name: t.name.clone(), kind: "tune".into(), current: t.value, points, recommended: rec, note }
}

#[allow(clippy::too_many_arguments)]
fn refine(loader: &dyn Loader, world: &World, bot: BotKind, t: &Tunable, b: &Budget, points: &[SweepPoint], good: f64, gn: f32, ge: f32) -> (f64, f32, f32) {
    let idx = points.iter().position(|p| p.value == good).unwrap_or(0);
    let toward = if t.value < good { idx.checked_sub(1) } else { (idx + 1 < points.len()).then_some(idx + 1) };
    let Some(j) = toward else { return (good, gn, ge) };
    let other = points[j].value;
    if in_band(points[j].novice, points[j].expert) {
        return (good, gn, ge);
    }
    let mid = (good + other) * 0.5;
    let mut tun = b.tunables.clone();
    tun.insert(t.name.clone(), mid);
    let s = specs(bot, &[Skill::Novice, Skill::Expert], b, &tun, &b.overrides);
    let w = crate::world_for(loader, b.base_seed, &tun, &b.overrides);
    let res = run_many(loader, w.as_ref().unwrap_or(world), &s, b.threads);
    let (n, e) = (rate(&res, Skill::Novice), rate(&res, Skill::Expert));
    if in_band(n, e) {
        (mid, n, e)
    } else {
        (good, gn, ge)
    }
}

pub enum Want {
    Win,
    Take(u32),
}

pub fn physics_needed(loader: &dyn Loader, world: &World, bot: BotKind, key: &str, current: f64, want: Want, b: &Budget) -> Option<(f64, usize, usize)> {
    if !loader.supports(key) || current <= 0.0 {
        return None;
    }
    let ok = |v: f64| -> (bool, usize, usize) {
        let mut ovr = b.overrides.clone();
        ovr.insert(key.to_string(), v);
        let s = specs(bot, &[Skill::Expert], &Budget { seeds: b.seeds.min(3), ..clone_budget(b) }, &b.tunables, &ovr);
        let w = crate::world_for(loader, b.base_seed, &b.tunables, &ovr);
        let res = run_many(loader, w.as_ref().unwrap_or(world), &s, b.threads);
        let hits = res
            .iter()
            .filter(|r| match want {
                Want::Win => r.won(),
                Want::Take(id) => r.pickups_taken.contains(&id),
            })
            .count();
        (hits > 0, hits, res.len())
    };
    let mut hi = current * 3.0;
    let top = ok(hi);
    if !top.0 {
        return None;
    }
    let mut best = (hi, top.1, top.2);
    let mut lo = current;
    for _ in 0..6 {
        let mid = (lo + hi) * 0.5;
        let r = ok(mid);
        if r.0 {
            hi = mid;
            best = (mid, r.1, r.2);
        } else {
            lo = mid;
        }
        if hi - lo < current * 0.03 {
            break;
        }
    }
    Some(best)
}

fn clone_budget(b: &Budget) -> Budget {
    Budget { seeds: b.seeds, max_time: b.max_time, threads: b.threads, base_seed: b.base_seed, tunables: b.tunables.clone(), overrides: b.overrides.clone() }
}
