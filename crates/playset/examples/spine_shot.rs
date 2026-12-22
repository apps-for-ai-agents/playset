use playset_render::{RenderOptions, Renderer};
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

fn save_png(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let f = std::fs::File::create(path).expect("create png");
    let bw = std::io::BufWriter::new(f);
    let mut enc = png::Encoder::new(bw, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().expect("png header");
    wr.write_image_data(rgba).expect("png data");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    let out = &args[2];
    let frames: Vec<u64> = args.get(3).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![90]);
    let script = args.get(4).cloned().unwrap_or_default();
    let title = args.get(5).map(|s| s == "title").unwrap_or(false);
    let (w, h) = std::env::var("SIZE").ok().and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1280u32, 720u32));
    std::fs::create_dir_all(out).ok();
    let mut game = Game::load_path(std::path::Path::new(path), &LoadOptions { skip_title: !title, ..LoadOptions::default() }).unwrap_or_else(|e| panic!("{e}"));
    game.set_viewport(w as f32, h as f32);
    let mut r = Renderer::new_offscreen_blocking(w, h, RenderOptions::default()).expect("renderer");
    let stem = std::path::Path::new(path).parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("game").to_string();
    let max = *frames.iter().max().unwrap_or(&0);
    for f in 0..=max {
        if f > 0 {
            let inp = if script == "BOT" { game.bot_input().and_then(|r| r.ok()).unwrap_or_default() } else { input_at(&script, f) };
            if let Err(e) = game.step(&inp) {
                println!("STEP ERROR {e}");
            }
        }
        if frames.contains(&f) {
            for (id, m) in game.take_new_meshes() {
                r.upload_mesh(id, &m);
            }
            let frame = game.frame();
            r.render(&frame);
            let img = r.capture();
            let p = format!("{out}/{stem}-{f:04}.png");
            save_png(&p, w, h, &img);
            println!("wrote {p} ({} instances, {} particles, {} hud)", frame.instances.len(), frame.particles.len(), frame.hud.len());
        }
    }
    let st = game.status();
    println!("status {:?} score {} time {:.1}", st.state, st.score, st.time);
}
