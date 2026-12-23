use glam::Vec3;
use playset_playtest::sim::{GameLoader, LoadOpts, Loader};

#[test]
fn floating_island_supports_its_whole_grass_top() {
    for (radius, seed) in [(3.0f32, 3u32), (3.6, 4), (3.6, 5), (4.0, 7), (4.5, 3), (4.5, 11)] {
        let src = format!("g.world({{ ground: false }})\ng.spawn(\"floating_island\", {{ at: [0, 0, 0], params: {{ radius: {radius}, depth: {}, seed: {seed}, decor: false }} }})\n", radius * 1.4);
        let path = std::env::temp_dir().join(format!("playset-isle-{}-{seed}-{}.js", std::process::id(), (radius * 10.0) as u32));
        std::fs::write(&path, src).unwrap();
        let sim = GameLoader::from_path(path.to_str().unwrap()).unwrap().load(&LoadOpts { seed: 1, ..LoadOpts::default() }).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut p = playset_mesh::Params::new();
        p.insert("radius".into(), serde_json::json!(radius));
        p.insert("depth".into(), serde_json::json!(radius * 1.4));
        p.insert("seed".into(), serde_json::json!(seed));
        p.insert("decor".into(), serde_json::json!(false));
        let mesh = playset_mesh::prefab("floating_island", &p).unwrap().merged();
        let mut rim: Vec<Vec3> = mesh.vertices.iter().map(|v| Vec3::from(v.pos)).filter(|v| v.y.abs() < 0.001).collect();
        rim.sort_by(|a, b| a.z.atan2(a.x).total_cmp(&b.z.atan2(b.x)));
        rim.dedup_by(|a, b| (*a - *b).length() < 0.001);
        let cross = |a: Vec3, b: Vec3| a.x * b.z - a.z * b.x;
        let (mut worst, mut sum, mut over) = (0.0f32, 0.0f32, 0.0f32);
        for k in 0..360 {
            let a = (k as f32).to_radians();
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let mut seen = 0.0f32;
            for i in 0..rim.len() {
                let (p0, p1) = (rim[i], rim[(i + 1) % rim.len()]);
                let e = p1 - p0;
                let den = cross(d, e);
                if den.abs() > 1e-6 {
                    let t = cross(p0, e) / den;
                    let u = cross(p0, d) / den;
                    if t > 0.0 && (-0.001..=1.001).contains(&u) {
                        seen = seen.max(t);
                    }
                }
            }
            let mut held = 0.0f32;
            let mut r = 0.0f32;
            while r < radius * 2.0 {
                if sim.ground_height(d.x * r, d.z * r, 3.0).is_some() {
                    held = r;
                }
                r += 0.02;
            }
            worst = worst.max(seen - held);
            over = over.max(held - seen);
            sum += (seen - held).max(0.0);
        }
        println!("ISLE radius {radius} seed {seed}: rim {} unsupported worst {worst:.2} m mean {:.2} m, collider beyond grass {over:.2} m", rim.len(), sum / 360.0);
        assert!(worst < 0.15, "radius {radius} seed {seed}: {worst} m of grass without a collider");
        assert!(over < 0.3, "radius {radius} seed {seed}: collider {over} m past the grass");
    }
}
