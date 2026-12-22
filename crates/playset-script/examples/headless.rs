use std::time::Instant;

use playset_scene::Input;
use playset_script::{Game, LoadOptions};

fn input_at(script: &str, frame: u64) -> Input {
    let mut i = Input::default();
    let mut t = 0u64;
    for tok in script.split_whitespace() {
        let (keys, n) = tok.split_at(tok.find(|c: char| c.is_ascii_digit()).unwrap_or(tok.len()));
        let n: u64 = n.parse().unwrap_or(1);
        if frame >= t && frame < t + n {
            for k in keys.chars() {
                match k {
                    'W' => i.move_dir[1] = 1.0,
                    'S' => i.move_dir[1] = -1.0,
                    'A' => i.move_dir[0] = -1.0,
                    'D' => i.move_dir[0] = 1.0,
                    'J' => i.jump = true,
                    'F' => i.fire = true,
                    'E' => i.action = true,
                    'H' => i.alt = true,
                    _ => {}
                }
            }
            return i;
        }
        t += n;
    }
    i
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("usage: headless game.js [steps] [inputs]");
    let steps: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
    let script = args.get(3).cloned().unwrap_or_default();
    let t0 = Instant::now();
    let mut game = match Game::load_path(std::path::Path::new(path), &LoadOptions { skip_title: true, ..LoadOptions::default() }) {
        Ok(g) => g,
        Err(e) => {
            println!("LOAD ERROR {e}");
            std::process::exit(1);
        }
    };
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let meshes = game.take_new_meshes().len();
    let t1 = Instant::now();
    let mut last_err = None;
    let mut events = std::collections::BTreeMap::<String, u32>::new();
    let (mut cam_min, mut cam_close, mut cam_inside) = (f32::MAX, 0u32, 0u32);
    for f in 0..steps {
        let inp = if script == "BOT" { game.bot_input().and_then(|r| r.ok()).unwrap_or_default() } else { input_at(&script, f) };
        if let Err(e) = game.step(&inp) {
            last_err = Some(e);
            break;
        }
        for ev in game.events() {
            *events.entry(ev.kind.clone()).or_default() += 1;
        }
        if std::env::var("CAMCHECK").is_ok() {
            if let Some((d, inside)) = game.with_core(|c| c.camera_clearance()) {
                cam_min = cam_min.min(d);
                if d < 1.6 {
                    cam_close += 1;
                }
                if !inside.is_empty() {
                    cam_inside += 1;
                    if cam_inside <= 5 {
                        println!("inside t={:.2} {:?} head {:.2}", (f + 1) as f32 / 60.0, inside, d);
                    }
                }
            }
        }
        if f % std::env::var("EVERY").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(60) == 0 && std::env::var("TRACE").is_ok() {
            let p = game.player();
            println!("t={:.1} place={:?} player={:?}", (f + 1) as f32 / 60.0, game.status().place, p.as_ref().map(|p| (p.pos, p.vel, p.grounded)));
            if std::env::var("CAM").is_ok() {
                let c = game.frame().camera;
                println!("   cam eye {:?} target {:?} fov {:.1}", c.eye, c.target, c.fov_y.to_degrees());
            }
            if std::env::var("TRACE").as_deref() == Ok("2") {
                if let Some(p) = &p {
                    for e in game.observe().entities {
                        let d = ((e.center[0] - p.center[0]).powi(2) + (e.center[1] - p.center[1]).powi(2) + (e.center[2] - p.center[2]).powi(2)).sqrt();
                        if d < 4.0 && e.id != p.id {
                            println!("   near {} {} {:?} center {:?} half {:?} body {}", e.id, e.prefab, e.tags, e.center, e.half_extents, e.body);
                        }
                    }
                }
            }
        }
    }
    let secs = t1.elapsed().as_secs_f64();
    let st = game.status();
    let obs = game.observe();
    let frame = game.frame();
    println!("load {:.1} ms, meshes {}, entities {}, instances {}", load_ms, meshes, obs.entities.len(), frame.instances.len());
    println!("{} steps in {:.3} s = {:.0} steps/s", st.frame, secs, st.frame as f64 / secs.max(1e-9));
    println!("status {:?} score {} lives {} health {:?} time {:.2} msg {:?}", st.state, st.score, st.lives, st.health, st.time, st.message);
    println!("events {:?}", events);
    if std::env::var("CAMCHECK").is_ok() {
        println!("camcheck inside {} frames, closer than 1.6 m to the head {} frames, closest {:.2} m", cam_inside, cam_close, cam_min);
    }
    if let Some(p) = game.player() {
        println!("player pos {:?} vel {:?} grounded {}", p.pos, p.vel, p.grounded);
    }
    println!("camera {:?} -> {:?}", frame.camera.eye, frame.camera.target);
    for l in game.logs() {
        println!("log: {l}");
    }
    for w in game.warnings() {
        println!("warn: {:?}", w);
    }
    if let Some(e) = last_err {
        println!("STEP ERROR {e}");
    }
}
