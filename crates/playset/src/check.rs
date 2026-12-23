use crate::drive::{Args, DriveOpts, Driver, View};
use playset_playtest::media::{self, diff_fraction, frame_stats, Image};
use playset_playtest::report::{Finding, Report};
use playset_playtest::sim::GameLoader;
use playset_scene::Camera;

pub const SPACE_OBJECT_LUMA: f32 = 0.14;

pub struct CheckOut {
    pub report: Report,
    pub image: Option<Image>,
}

pub fn project(cam: &Camera, p: glam::Vec3, aspect: f32) -> Option<(f32, f32)> {
    let eye = glam::Vec3::from(cam.eye);
    let f = (glam::Vec3::from(cam.target) - eye).normalize_or_zero();
    let r = f.cross(glam::Vec3::from(cam.up)).normalize_or_zero();
    let u = r.cross(f);
    let d = p - eye;
    let z = d.dot(f);
    if z <= cam.near.max(0.01) {
        return None;
    }
    let (sx, sy) = if cam.ortho_height > 0.0 {
        let hh = cam.ortho_height * 0.5;
        (d.dot(r) / (hh * aspect), d.dot(u) / hh)
    } else {
        let t = (cam.fov_y * 0.5).tan();
        (d.dot(r) / (z * t * aspect), d.dot(u) / (z * t))
    };
    Some(((sx + 1.0) * 0.5, (1.0 - sy) * 0.5))
}

pub fn render_findings(path: &str, at: f32, w: u32, h: u32) -> Result<(Vec<Finding>, Image), String> {
    let mut d = Driver::new(path, &DriveOpts::default())?;
    d.run_to(at);
    let mut view = View::new(w, h)?;
    view.sync(&mut d);
    let frame = d.frame();
    let full = view.shoot(&frame);
    let mut empty_frame = frame.clone();
    empty_frame.instances.clear();
    empty_frame.particles.clear();
    empty_frame.hud.clear();
    let mut hudless = frame.clone();
    hudless.hud.clear();
    let bare = view.shoot(&hudless);
    let sky = view.shoot(&empty_frame);
    let mut out = Vec::new();
    let s = frame_stats(&full);
    let t = d.time();
    let space = frame.env.deep_space;
    if space {
        if let Some(l) = media::masked_mean_luma(&full, &bare, &sky, 12).filter(|l| *l < SPACE_OBJECT_LUMA) {
            out.push(
                Finding::warning("frame_dark", format!("the frame at {t:.1} s shows dark things on a dark sky: in space the background is meant to be dark, but the ships, rocks and pickups in view average brightness {l:.2}, so they are hard to see"))
                    .fix("give them lighter colours or glow (color: \"lightgray\", glow: 0.4), or put g.light(...) along the route"),
            );
        }
    } else if s.mean_luma < 0.06 || s.dark_fraction > 0.85 {
        out.push(
            Finding::warning("frame_dark", format!("the frame at {t:.1} s is nearly black: mean brightness {:.2}, {:.0} % of pixels dark", s.mean_luma, s.dark_fraction * 100.0))
                .fix("use a brighter sky (g.world({ sky: \"day\" })), add g.light(...) near the player, or move the camera out of the geometry"),
        );
    }
    if s.clipped_fraction > 0.25 || s.mean_luma > 0.9 {
        out.push(
            Finding::warning("frame_blown", format!("the frame at {t:.1} s is blown out: {:.0} % of pixels clip to white, mean brightness {:.2}", s.clipped_fraction * 100.0, s.mean_luma))
                .fix("use darker or more saturated colours, a sky other than snow, or fewer emissive and light entities"),
        );
    }
    let covered = diff_fraction(&bare, &sky, 12);
    if covered < 0.15 && !frame.env.deep_space {
        out.push(
            Finding::warning("mostly_sky", format!("only {:.0} % of the frame at {t:.1} s shows anything but sky", covered * 100.0))
                .why(format!("camera at {} looking at {}", fmt3(frame.camera.eye), fmt3(frame.camera.target)))
                .fix("follow the player with g.camera.follow(player, { distance: 8, height: 4 }) or point the camera at the level"),
        );
    }
    let aspect = w as f32 / h as f32;
    let looks_down = (glam::Vec3::from(frame.camera.target) - glam::Vec3::from(frame.camera.eye)).normalize_or_zero().y < -0.2;
    if let Some(p) = d.sim.game.player().filter(|_| looks_down && d.sim.game.status().state.name() == "playing" && !out.iter().any(|f| f.code == "frame_dark")) {
        let feet = glam::Vec3::new(p.center[0], p.center[1] - p.half_extents[1], p.center[2]);
        let points: Vec<(f32, f32)> = [1.2f32, 2.0, 2.8, 3.6]
            .iter()
            .flat_map(|r| (0..16).map(move |i| (*r, i as f32 * std::f32::consts::TAU / 16.0)))
            .filter_map(|(r, a)| project(&frame.camera, feet + glam::Vec3::new(a.cos() * r, 0.0, a.sin() * r), aspect))
            .collect();
        out.extend(playset_playtest::check::playfield_finding(&bare, &points, t));
    }
    let mut misses = Vec::new();
    let mut samples = 0;
    for st in [at, at + 1.0, at + 2.0] {
        d.run_to(st);
        let cam = d.frame().camera;
        let Some(p) = d.sim.game.player() else { break };
        samples += 1;
        let c = glam::Vec3::from(p.center);
        let he = glam::Vec3::from(p.half_extents);
        let seen = (0..8).any(|i| {
            let k = glam::Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 });
            matches!(project(&cam, c + k * he, aspect), Some((x, y)) if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y))
        });
        if !seen {
            misses.push((d.time(), p.center, cam, p.line));
        }
    }
    if misses.len() >= 2 {
        let (t, pc, cam, line) = misses[0];
        out.push(
            Finding::warning("player_offscreen", format!("the player is out of view in {} of {samples} frames (first at {t:.1} s, player at {})", misses.len(), fmt3(pc)))
                .why(format!("camera at {} looking at {}", fmt3(cam.eye), fmt3(cam.target)))
                .line(line)
                .fix("make the camera follow the player: g.camera.follow(player, { distance: 9, height: 4 })"),
        );
    }
    Ok((out, full))
}

fn fmt3(v: [f32; 3]) -> String {
    format!("({:.1}, {:.1}, {:.1})", v[0], v[1], v[2])
}

pub fn check_game(path: &str, seconds: f32, render: bool) -> Result<CheckOut, String> {
    let loader = GameLoader::from_path(path)?;
    let run = playset_playtest::check::check(&loader, seconds);
    let mut report = run.report;
    let mut image = None;
    if render && report.loaded {
        match render_findings(path, 1.0, 640, 360) {
            Ok((f, img)) => {
                report.findings.extend(f);
                image = Some(img);
            }
            Err(e) => report.findings.push(Finding::info("no_render", format!("could not render a frame to check the picture: {e}"))),
        }
        report.sort();
        report.verdict = playset_playtest::check::check_verdict(&report);
    }
    Ok(CheckOut { report, image })
}

pub fn main(args: &[String]) -> i32 {
    let a = Args::parse(args, &["json", "no-render"]);
    let Some(path) = a.pos.first() else {
        eprintln!("usage: playset check game.js [--seconds 5] [--json] [--no-render] [--shot frame.png]");
        return 2;
    };
    let seconds = match a.num("seconds", 5.0) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    match check_game(path, seconds, !a.has("no-render")) {
        Ok(c) => {
            if let (Some(p), Some(img)) = (a.get("shot"), &c.image) {
                let _ = std::fs::write(p, media::encode_png(img));
            }
            if a.has("json") {
                println!("{}", c.report.to_json());
            } else {
                print!("{}", c.report.to_text());
            }
            if c.report.errors() > 0 {
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
