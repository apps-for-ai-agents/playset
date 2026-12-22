use glam::Vec3;
use playset_mesh::geo::*;
use playset_mesh::*;
use playset_scene::MeshData;
use serde_json::json;

fn params(v: serde_json::Value) -> Params {
    v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn check_mesh(name: &str, m: &MeshData) -> (usize, usize) {
    let n = m.vertices.len() as u32;
    assert!(m.indices.len() % 3 == 0, "{name}: index count");
    let mut agree = 0;
    let mut total = 0;
    for v in &m.vertices {
        for k in 0..3 {
            assert!(v.pos[k].is_finite() && v.normal[k].is_finite(), "{name}: non-finite vertex");
        }
        let l = Vec3::from(v.normal).length();
        assert!((l - 1.0).abs() < 0.02, "{name}: normal length {l}");
        assert!(v.color.iter().all(|c| (0.0..=4.0).contains(c)), "{name}: colour out of range {:?}", v.color);
        assert!((0.27..=1.0001).contains(&v.mat[3]), "{name}: ao {}", v.mat[3]);
    }
    for t in m.indices.chunks_exact(3) {
        assert!(t.iter().all(|&i| i < n), "{name}: index out of range");
        let a = Vec3::from(m.vertices[t[0] as usize].pos);
        let b = Vec3::from(m.vertices[t[1] as usize].pos);
        let c = Vec3::from(m.vertices[t[2] as usize].pos);
        let f = (b - a).cross(c - a);
        if f.length_squared() < 1e-12 {
            continue;
        }
        let nv = Vec3::from(m.vertices[t[0] as usize].normal) + Vec3::from(m.vertices[t[1] as usize].normal) + Vec3::from(m.vertices[t[2] as usize].normal);
        total += 1;
        if f.normalize().dot(nv.normalize_or_zero()) > 0.0 {
            agree += 1;
        }
    }
    (agree, total)
}

fn budget(category: &str, name: &str) -> usize {
    match (category, name) {
        (_, "water") | (_, "composite") => 20_000,
        ("character", _) => 1_500,
        ("vehicle", _) => 2_600,
        ("building", _) => 4_500,
        ("nature", "tree" | "pine" | "palm" | "birch" | "dead_tree") => 400,
        ("nature", "floating_island") => 2_000,
        ("nature", "mesa" | "arch_rock") => 1_800,
        ("space", "asteroid" | "satellite") => 1_400,
        ("space", _) => 2_600,
        ("dungeon", "pillar") => 700,
        ("dungeon", _) => 1_600,
        ("winter", "snowman") => 1_500,
        ("winter", _) => 600,
        ("sea", _) => 1_500,
        ("nature", _) => 600,
        ("primitive", _) => 600,
        (_, "checkpoint" | "well" | "portal") => 1_600,
        (_, "scarecrow") => 900,
        ("prop" | "pickup" | "hazard" | "sports" | "farm", _) => 700,
        ("defense", _) => 1_200,
        _ => 2_000,
    }
}

#[test]
fn every_prefab_builds_with_outward_faces_and_budget() {
    let info = prefab_info();
    assert!(info.len() >= 100, "registry has {}", info.len());
    for i in &info {
        for seed in [0u64, 1, 7] {
            let p = prefab(i.name, &params(json!({ "seed": seed }))).unwrap_or_else(|| panic!("{} did not build", i.name));
            if i.name == "composite" {
                continue;
            }
            assert!(!p.parts.is_empty(), "{} has no parts", i.name);
            let mut agree = 0;
            let mut total = 0;
            for part in &p.parts {
                let (a, t) = check_mesh(i.name, &part.mesh);
                agree += a;
                total += t;
            }
            let frac = agree as f32 / total.max(1) as f32;
            assert!(frac > 0.97, "{} seed {seed}: only {:.1}% of faces agree with their normals", i.name, frac * 100.0);
            let tris = p.tri_count();
            assert!(tris <= budget(i.category, i.name), "{} ({}) has {tris} triangles, budget {}", i.name, i.category, budget(i.category, i.name));
            let (lo, hi) = p.bounds();
            assert!((hi - lo).min_element() >= 0.0 && (hi - lo).max_element() < 200.0, "{} bounds {lo} {hi}", i.name);
        }
    }
}

#[test]
fn props_sit_on_the_ground() {
    for i in prefab_info() {
        if matches!(i.name, "marble" | "ball" | "cloud" | "water" | "composite" | "plane" | "sphere" | "capsule" | "torus" | "coin" | "gem" | "heart" | "key" | "star" | "ghost" | "bat" | "spaceship" | "plane_vehicle" | "soil" | "golf_hole" | "boat" | "creep" | "bridge" | "cliff" | "mountain" | "carrot" | "floating_island" | "asteroid" | "planet" | "satellite" | "space_station" | "fish") {
            continue;
        }
        let p = prefab(i.name, &Params::new()).unwrap();
        let (lo, _) = p.bounds();
        assert!(lo.y > -0.25 && lo.y < 0.12, "{} lowest point {}", i.name, lo.y);
    }
}

#[test]
fn closed_primitives_have_positive_volume() {
    let shapes: Vec<(&str, Geo)> = vec![
        ("cube", cube(Vec3::ONE)),
        ("bevel_box", bevel_box(Vec3::new(1.0, 0.5, 2.0), 0.1)),
        ("round_box", round_box(Vec3::new(1.0, 0.5, 2.0), 0.15)),
        ("round_box_1", round_box_n(Vec3::new(1.0, 0.5, 2.0), 0.15, 1)),
        ("cylinder", cylinder(0.5, 1.0, 12)),
        ("cone", cone(0.5, 1.0, 9)),
        ("frustum", frustum(0.5, 0.2, 1.0, 9)),
        ("prism", prism(3, 0.5, 1.0)),
        ("uv_sphere", uv_sphere(0.5, 12, 8)),
        ("ico", ico(0.5, 1)),
        ("capsule", capsule(0.3, 0.6, 10, 3)),
        ("torus", torus(0.5, 0.15, 12, 6)),
        ("wedge", wedge(Vec3::ONE)),
        ("extrude", bevel_extrude(&star_poly(5, 0.5, 0.2), 0.2, 0.03)),
    ];
    for (name, g) in shapes {
        let v = g.signed_volume();
        assert!(v > 0.0, "{name}: signed volume {v}");
        let mut bad = 0;
        for t in &g.tris {
            let a = g.pos[t[0] as usize];
            let b = g.pos[t[1] as usize];
            let c = g.pos[t[2] as usize];
            let f = (b - a).cross(c - a);
            let n = g.nrm[t[0] as usize] + g.nrm[t[1] as usize] + g.nrm[t[2] as usize];
            if f.length_squared() > 1e-12 && f.dot(n) <= 0.0 {
                bad += 1;
            }
        }
        assert!(bad * 50 <= g.tris.len(), "{name}: {bad} of {} faces wound inward", g.tris.len());
    }
}

#[test]
fn same_seed_same_mesh_and_seeds_vary() {
    for name in ["tree", "rock", "house", "hero", "cloud", "flowers"] {
        let a = prefab(name, &params(json!({ "seed": 5 }))).unwrap();
        let b = prefab(name, &params(json!({ "seed": 5 }))).unwrap();
        let c = prefab(name, &params(json!({ "seed": 6 }))).unwrap();
        let ma = a.merged();
        let mb = b.merged();
        assert_eq!(ma.indices, mb.indices, "{name} not deterministic");
        assert!(ma.vertices.iter().zip(mb.vertices.iter()).all(|(x, y)| x.pos == y.pos && x.color == y.color), "{name} not deterministic");
        let mc = c.merged();
        let differs = ma.vertices.len() != mc.vertices.len() || ma.vertices.iter().zip(mc.vertices.iter()).any(|(x, y)| x.pos != y.pos || x.color != y.color);
        assert!(differs, "{name}: seed has no effect");
    }
}

#[test]
fn size_and_color_params_apply() {
    let a = prefab("crate", &Params::new()).unwrap();
    let b = prefab("crate", &params(json!({ "size": 2.0 }))).unwrap();
    let (la, ha) = a.bounds();
    let (lb, hb) = b.bounds();
    let ra = (hb - lb).y / (ha - la).y;
    assert!((ra - 2.0).abs() < 0.05, "size 2 gave ratio {ra}");
    let red = prefab("block", &params(json!({ "color": "red" }))).unwrap();
    let v = red.parts[0].mesh.vertices[0].color;
    assert!(v[0] > v[1] * 3.0, "red block colour {:?}", v);
}

#[test]
fn names_resolve_and_suggest() {
    assert_eq!(resolve_name("Oak Tree").or(resolve_name("oak")), Some("tree"));
    assert_eq!(resolve_name("box"), Some("block"));
    assert_eq!(resolve_name("Traffic-Cone"), Some("traffic_cone"));
    assert!(suggest("treee").contains(&"tree"));
    assert!(prefab("no_such_thing", &Params::new()).is_none());
}

#[test]
fn rigs_pose_every_part() {
    let st = |speed: f32, t: f32| AnimState { time: t, speed, vertical_speed: 0.0, grounded: true, turn: 0.0, action: t, distance: speed * t };
    for name in ["hero", "knight", "cow", "kart", "bat", "slime", "windmill", "flag", "chest"] {
        let p = prefab(name, &Params::new()).unwrap();
        let a = p.pose(&st(3.0, 0.3));
        let b = p.pose(&st(3.0, 0.55));
        assert_eq!(a.len(), p.parts.len());
        assert!(a.iter().all(|m| m.is_finite()), "{name}: non-finite pose");
        assert!(a.iter().zip(b.iter()).any(|(x, y)| !x.abs_diff_eq(*y, 1e-4)), "{name}: pose does not change over time");
    }
    let hero = prefab("hero", &Params::new()).unwrap();
    let names: Vec<&str> = hero.parts.iter().map(|p| p.name.as_str()).collect();
    for want in ["body", "head", "arm_l", "arm_r", "leg_l", "leg_r"] {
        assert!(names.contains(&want), "hero lacks {want}: {names:?}");
    }
    let kart = prefab("kart", &Params::new()).unwrap();
    let names: Vec<&str> = kart.parts.iter().map(|p| p.name.as_str()).collect();
    for want in ["body", "wheel_fl", "wheel_fr", "wheel_bl", "wheel_br", "driver"] {
        assert!(names.contains(&want), "kart lacks {want}: {names:?}");
    }
}

#[test]
fn composite_builds_groups_and_warns() {
    let spec = json!({
        "parts": [
            { "shape": "sphere", "radius": 0.6, "at": [0, 0.6, 0], "color": "white" },
            { "shape": "cone", "radius": 0.06, "height": 0.3, "at": [0, 1.2, 0.5], "rot": [90, 0, 0], "color": "orange" },
            { "shape": "Cube", "size": [0.2, 0.2, 0.2], "at": [0.3, 1.0, 0], "mirror": "x", "color": [255, 0, 0] },
            { "shape": "cylinder", "radius": 0.3, "height": 0.1, "at": [0.6, 0.3, 0.8], "axis": "x", "part": "wheel_fl" },
            { "shape": "blobby", "at": [0, 2, 0] },
            { "prefab": "tree", "at": [3, 0, 0], "scale": 0.5 },
            { "socket": "muzzle", "at": [0, 1, 1] }
        ],
        "rig": "vehicle"
    });
    let out = composite_report(&spec);
    assert_eq!(out.prefab.rig, Rig::Vehicle);
    assert!(out.prefab.parts.iter().any(|p| p.name == "wheel_fl"));
    assert!(out.prefab.socket("muzzle").is_some());
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert!(out.warnings[0].contains("blobby"));
    for p in &out.prefab.parts {
        let (a, t) = check_mesh("composite", &p.mesh);
        assert!(a * 100 >= t * 97, "composite part {} winding {a}/{t}", p.name);
    }
    let (lo, hi) = out.prefab.bounds();
    assert!(hi.x > 3.0 && lo.y > -0.05, "bounds {lo} {hi}");
    let via_registry = prefab("model", &params(spec)).unwrap();
    assert_eq!(via_registry.tri_count(), out.prefab.tri_count());
    let bare = composite(&json!([{ "shape": "box" }]));
    assert_eq!(bare.tri_count(), 12);
    let text = composite(&json!("[{\"shape\":\"ball\",\"r\":1}]"));
    assert!(text.tri_count() > 50);
    let empty = composite_report(&json!({}));
    assert!(!empty.prefab.parts.is_empty() && !empty.warnings.is_empty());
}

#[test]
fn water_is_flagged() {
    let w = water(10.0, 10.0, 8, None);
    assert!(w.flags & playset_scene::flags::WATER != 0);
    assert_eq!(w.tri_count(), 8 * 8 * 2);
}
