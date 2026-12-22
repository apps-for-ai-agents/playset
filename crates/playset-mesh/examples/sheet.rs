use glam::{Mat4, Vec3};
use playset_mesh::{prefab, prefab_info, AnimState, Params, Prefab, Rig};
use playset_render::{RenderOptions, Renderer};
use playset_scene::{presets, Camera, Frame, Instance, MeshData, Vertex};
use std::io::Write;

fn save_png(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}

fn ground(size: f32) -> MeshData {
    let mut m = MeshData::default();
    let n = 24;
    let col = playset_scene::parse_color("#a9c98a").unwrap();
    for k in 0..n {
        for i in 0..n {
            let x0 = -size * 0.5 + size * i as f32 / n as f32;
            let z0 = -size * 0.5 + size * k as f32 / n as f32;
            let x1 = x0 + size / n as f32;
            let z1 = z0 + size / n as f32;
            let base = m.vertices.len() as u32;
            let shade = if (i + k) % 2 == 0 { 1.0 } else { 0.96 };
            for (x, z) in [(x0, z0), (x0, z1), (x1, z1), (x1, z0)] {
                m.vertices.push(Vertex { pos: [x, 0.0, z], normal: [0.0, 1.0, 0.0], color: [col[0] * shade, col[1] * shade, col[2] * shade, 1.0], mat: [0.95, 0.0, 0.0, 1.0] });
            }
            m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    m
}

struct Shot {
    az: f32,
    el: f32,
    env: String,
    zoom: f32,
    frac: f32,
    ground: Option<[f32; 3]>,
}

fn render(r: &mut Renderer, p: &Prefab, poses: &[Mat4], shot: &Shot) -> (Vec<u8>, f32) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for (part, m) in p.parts.iter().zip(poses.iter()) {
        for v in &part.mesh.vertices {
            let q = m.transform_point3(Vec3::from(v.pos));
            lo = lo.min(q);
            hi = hi.max(q);
        }
    }
    let c = (lo + hi) * 0.5;
    let rad = ((hi - lo).length() * 0.5).max(0.2);
    let fov = 30f32.to_radians();
    let ext = (hi.y - lo.y).max((hi.x - lo.x).max(hi.z - lo.z) * 0.5).max(0.05);
    let dist = if shot.frac > 0.0 { ext / (shot.frac * 2.0 * (fov * 0.5).tan()) } else { rad / (fov * 0.5).sin() * 1.02 / shot.zoom };
    let az = shot.az.to_radians();
    let el = shot.el.to_radians();
    let dir = Vec3::new(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
    let eye = c + dir * dist;
    let gsize = (rad * 8.0).max(30.0).max(dist * 4.0);
    r.upload_mesh(0, &ground(gsize));
    let mut fr = Frame::default();
    fr.env = presets::environment(&shot.env).unwrap_or_default();
    fr.env.fog_density = 0.0;
    fr.env.shadow_distance = (dist + rad) * 2.0;
    fr.camera = Camera { eye: eye.to_array(), target: c.to_array(), up: [0.0, 1.0, 0.0], fov_y: fov, near: (dist - rad * 2.0).max(0.05).min(dist * 0.05).max(0.05), far: dist + gsize, ortho_height: 0.0 };
    let floor = if p.flags & playset_scene::flags::WATER != 0 { -0.8 } else if matches!(p.collider, playset_mesh::ColliderHint::Convex) && lo.y < -0.5 { lo.y - 2.5 } else { lo.y.min(0.0) - 0.001 };
    if let Some(g) = shot.ground {
        fr.instances.push(Instance { mesh: 0, model: Mat4::from_translation(Vec3::new(0.0, floor, 0.0)).to_cols_array_2d(), tint: [g[0], g[1], g[2], 1.0], emissive: 0.0, flags: playset_scene::flags::RECEIVE_SHADOW });
    }
    for (i, (part, m)) in p.parts.iter().zip(poses.iter()).enumerate() {
        let id = 1000 + i as u32;
        r.upload_mesh(id, &part.mesh);
        fr.instances.push(Instance { mesh: id, model: m.to_cols_array_2d(), tint: [1.0; 4], emissive: 0.0, flags: p.flags });
    }
    let fw = (c - eye).normalize();
    let right = fw.cross(Vec3::Y).normalize();
    let upv = right.cross(fw);
    let th = (fov * 0.5).tan();
    let (mut ylo, mut yhi) = (f32::MAX, f32::MIN);
    for (part, m) in p.parts.iter().zip(poses.iter()) {
        for v in &part.mesh.vertices {
            let d = m.transform_point3(Vec3::from(v.pos)) - eye;
            let y = d.dot(upv) / (d.dot(fw).max(1e-3) * th);
            ylo = ylo.min(y);
            yhi = yhi.max(y);
        }
    }
    r.render(&fr);
    let img = r.capture();
    for i in 0..p.parts.len() {
        r.remove_mesh(1000 + i as u32);
    }
    (img, (yhi - ylo) * 0.5)
}

fn demo_params(name: &str, params: &Params) -> Option<Params> {
    if name != "composite" || !params.is_empty() {
        return None;
    }
    let v = serde_json::json!({"parts": [
        {"shape": "sphere", "radius": 0.6, "at": [0, 0.6, 0], "color": "white"},
        {"shape": "sphere", "radius": 0.42, "at": [0, 1.45, 0], "color": "white"},
        {"shape": "sphere", "radius": 0.3, "at": [0, 2.05, 0], "color": "white"},
        {"shape": "cone", "radius": 0.06, "height": 0.3, "at": [0, 2.05, 0.38], "rot": [90, 0, 0], "color": "orange"},
        {"shape": "sphere", "radius": 0.045, "at": [0.11, 2.15, 0.26], "color": "black", "mirror": "x"},
        {"shape": "sphere", "radius": 0.04, "at": [0, 1.5, 0.4], "color": "black", "repeat": 3, "step": [0, -0.17, 0.02]},
        {"shape": "cylinder", "radius": 0.22, "height": 0.32, "at": [0, 2.46, 0], "color": "#333"},
        {"shape": "cylinder", "radius": 0.34, "height": 0.04, "at": [0, 2.31, 0], "color": "#333"},
        {"shape": "torus", "radius": 0.3, "thickness": 0.07, "at": [0, 1.8, 0], "color": "red"},
        {"shape": "capsule", "radius": 0.03, "height": 0.8, "at": [0.62, 1.6, 0], "rot": [0, 0, -55], "color": "brown", "mirror": "x"}
    ]});
    Some(v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn poses_for(rig: Rig, q: f32) -> Vec<(&'static str, AnimState)> {
    let st = |time: f32, speed: f32, vy: f32, grounded: bool, turn: f32, action: f32, distance: f32| AnimState { time, speed, vertical_speed: vy, grounded, turn, action, distance };
    match rig {
        Rig::Biped => vec![
            ("idle", st(0.3, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("walk_a", st(1.0, 2.0, 0.0, true, 0.0, 0.0, q * 0.25)),
            ("walk_b", st(1.0, 2.0, 0.0, true, 0.0, 0.0, q * 0.75)),
            ("run_a", st(1.0, 6.0, 0.0, true, 0.0, 0.0, q * 0.25)),
            ("run_b", st(1.0, 6.0, 0.0, true, 0.0, 0.0, q * 0.75)),
            ("jump", st(1.0, 2.0, 5.0, false, 0.0, 0.0, 0.0)),
            ("fall", st(1.0, 2.0, -5.0, false, 0.0, 0.0, 0.0)),
            ("attack", st(1.0, 0.0, 0.0, true, 0.0, 0.4, 0.0)),
        ],
        Rig::Quadruped => vec![
            ("idle", st(0.3, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("graze", st(4.4, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("walk_a", st(1.0, 1.5, 0.0, true, 0.0, 0.0, 0.22)),
            ("walk_b", st(1.0, 1.5, 0.0, true, 0.0, 0.0, 0.67)),
            ("run", st(1.0, 6.0, 0.0, true, 0.0, 0.0, 0.22)),
            ("jump", st(1.0, 2.0, 4.0, false, 0.0, 0.0, 0.0)),
        ],
        Rig::Vehicle => vec![
            ("rest", st(0.0, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("left", st(1.0, 8.0, 0.0, true, 1.0, 0.0, 3.0)),
            ("right", st(1.0, 8.0, 0.0, true, -1.0, 0.0, 3.5)),
            ("air", st(1.0, 8.0, 4.0, false, 0.0, 0.0, 4.0)),
        ],
        Rig::Flyer => vec![
            ("up", st(0.12, 0.0, 0.0, false, 0.0, 0.0, 0.0)),
            ("down", st(0.4, 0.0, 0.0, false, 0.0, 0.0, 0.0)),
            ("fly", st(0.2, 8.0, 0.0, false, 0.6, 0.0, 0.0)),
        ],
        Rig::Bobber => vec![
            ("idle", st(0.4, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("squash", st(0.0, 0.0, 0.0, true, 0.0, 0.8, 0.0)),
            ("stretch", st(0.0, 0.0, 6.0, false, 0.0, 0.0, 0.0)),
        ],
        Rig::Spinner | Rig::Swayer => vec![("t0", st(0.0, 0.0, 0.0, true, 0.0, 0.0, 0.0)), ("t1", st(0.6, 0.0, 0.0, true, 0.0, 0.0, 0.0))],
        Rig::Swimmer => vec![
            ("idle", st(0.3, 0.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("swim_a", st(0.9, 2.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("swim_b", st(1.2, 2.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("fast", st(1.0, 6.0, 0.0, true, 0.0, 0.0, 0.0)),
            ("turn", st(1.0, 2.0, 0.0, true, 1.0, 0.0, 0.0)),
            ("dive", st(1.0, 2.0, -3.0, true, 0.0, 0.0, 0.0)),
        ],
        Rig::None => vec![("rest", st(0.0, 0.0, 0.0, true, 0.0, 0.0, 0.0)), ("action", st(0.0, 0.0, 0.0, true, 0.0, 1.0, 0.0))],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = "box-out/sheet".to_string();
    let mut mode = "prefabs".to_string();
    let mut only: Vec<String> = Vec::new();
    let mut size = 384u32;
    let mut shot = Shot { az: 35.0, el: 22.0, env: "day".into(), zoom: 1.0, frac: 0.0, ground: Some([1.0; 3]) };
    let mut params: Params = Params::new();
    let mut i = 1;
    while i < args.len() {
        let a = args[i].as_str();
        let next = args.get(i + 1).cloned().unwrap_or_default();
        match a {
            "--out" => out = next,
            "--mode" => mode = next,
            "--only" => only = next.split(',').map(|s| s.to_string()).collect(),
            "--size" => size = next.parse().unwrap(),
            "--az" => shot.az = next.parse().unwrap(),
            "--el" => shot.el = next.parse().unwrap(),
            "--env" => shot.env = next,
            "--zoom" => shot.zoom = next.parse().unwrap(),
            "--frac" => shot.frac = next.parse().unwrap(),
            "--ground" => {
                shot.ground = match next.as_str() {
                    "none" => None,
                    "grass" => Some([1.0; 3]),
                    hex => {
                        let b = playset_scene::parse_color("#a9c98a").unwrap();
                        playset_scene::parse_color(hex).map(|c| [c[0] / b[0], c[1] / b[1], c[2] / b[2]])
                    }
                }
            }
            "--params" => params = serde_json::from_str(&next).unwrap(),
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut r = Renderer::new_offscreen_blocking(size, size, RenderOptions::default()).expect("renderer");
    let infos = prefab_info();
    let mut stats = std::fs::File::create(format!("{out}/stats.tsv")).unwrap();
    for (idx, info) in infos.iter().enumerate() {
        if !only.is_empty() && !only.iter().any(|o| o == info.name || o == info.category) {
            continue;
        }
        match mode.as_str() {
            "prefabs" => {
                let t0 = std::time::Instant::now();
                let demo = demo_params(info.name, &params);
                let p = prefab(info.name, demo.as_ref().unwrap_or(&params)).unwrap();
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                let poses = p.pose(&AnimState { time: 0.3, grounded: true, ..Default::default() });
                let (img, fr) = render(&mut r, &p, &poses, &shot);
                save_png(&format!("{out}/{idx:03}_{}.png", info.name), size, size, &img);
                let (lo, hi) = p.bounds();
                writeln!(stats, "{}\t{}\t{}\t{}\t{:.2}x{:.2}x{:.2}\t{:.2}ms\t{:?}\t1/{:.1}", info.name, info.category, p.tri_count(), p.parts.len(), hi.x - lo.x, hi.y - lo.y, hi.z - lo.z, ms, p.rig, 1.0 / fr.max(1e-4)).unwrap();
            }
            "seeds" => {
                for s in 0..6 {
                    let mut pp = params.clone();
                    pp.insert("seed".into(), serde_json::json!(s));
                    let p = prefab(info.name, &pp).unwrap();
                    let poses = p.pose(&AnimState { time: 0.3, grounded: true, ..Default::default() });
                    let (img, _) = render(&mut r, &p, &poses, &shot);
                    save_png(&format!("{out}/{}_{s}.png", info.name), size, size, &img);
                    writeln!(stats, "{}\t{}\t{}", info.name, s, p.tri_count()).unwrap();
                }
            }
            "poses" => {
                let p = prefab(info.name, &params).unwrap();
                for (k, (label, st)) in poses_for(p.rig, p.anim.stride * p.anim.scale).into_iter().enumerate() {
                    let poses = p.pose(&st);
                    let (img, _) = render(&mut r, &p, &poses, &shot);
                    save_png(&format!("{out}/{}_{k}_{label}.png", info.name), size, size, &img);
                }
            }
            _ => {}
        }
    }
}
