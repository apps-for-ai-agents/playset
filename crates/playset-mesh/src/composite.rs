use crate::geo::*;
use crate::model::{json_color, json_vec3, Look, Model};
use crate::util::c;
use crate::{prefab, resolve_name, suggest, ColliderHint, Params, Prefab, Rig};
use glam::{Affine3A, EulerRot, Quat, Vec3};
use playset_scene::flags;
use serde_json::{Map, Value};

pub const SHAPES: &[&str] = &[
    "box", "rounded_box", "sphere", "ico", "hemisphere", "cylinder", "cone", "frustum", "capsule", "torus", "wedge", "prism", "pyramid", "plane", "star", "heart",
];

const SHAPE_ALIASES: &[(&str, &str)] = &[
    ("cube", "box"),
    ("cuboid", "box"),
    ("rect", "box"),
    ("brick", "box"),
    ("slab", "box"),
    ("rounded", "rounded_box"),
    ("round_box", "rounded_box"),
    ("roundbox", "rounded_box"),
    ("bevel_box", "rounded_box"),
    ("beveled_box", "rounded_box"),
    ("bevelled_box", "rounded_box"),
    ("rounded_cube", "rounded_box"),
    ("ball", "sphere"),
    ("ellipsoid", "sphere"),
    ("orb", "sphere"),
    ("icosphere", "ico"),
    ("icosahedron", "ico"),
    ("faceted_sphere", "ico"),
    ("lowpoly_sphere", "ico"),
    ("dome", "hemisphere"),
    ("half_sphere", "hemisphere"),
    ("cyl", "cylinder"),
    ("tube", "cylinder"),
    ("pipe", "cylinder"),
    ("disc", "cylinder"),
    ("disk", "cylinder"),
    ("column", "cylinder"),
    ("pillar", "cylinder"),
    ("rod", "cylinder"),
    ("pole", "cylinder"),
    ("can", "cylinder"),
    ("spike", "cone"),
    ("truncated_cone", "frustum"),
    ("pill", "capsule"),
    ("ring", "torus"),
    ("donut", "torus"),
    ("doughnut", "torus"),
    ("ramp", "wedge"),
    ("slope", "wedge"),
    ("triangle", "prism"),
    ("triangular_prism", "prism"),
    ("hexagon", "prism"),
    ("hex", "prism"),
    ("quad", "plane"),
    ("floor", "plane"),
];

pub struct Composite {
    pub prefab: Prefab,
    pub warnings: Vec<String>,
}

pub fn composite(spec: &Value) -> Prefab {
    composite_report(spec).prefab
}

pub fn composite_params(p: &Params) -> Prefab {
    let o: Map<String, Value> = p.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    composite(&Value::Object(o))
}

pub fn resolve_shape(name: &str) -> Option<&'static str> {
    let n = name.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    if let Some(s) = SHAPES.iter().find(|s| **s == n) {
        return Some(s);
    }
    SHAPE_ALIASES.iter().find(|(a, _)| *a == n).map(|(_, t)| *t)
}

fn get<'a>(o: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|k| o.get(*k)).filter(|v| !v.is_null())
}

fn num(o: &Map<String, Value>, keys: &[&str]) -> Option<f32> {
    get(o, keys).and_then(|v| v.as_f64().map(|x| x as f32).or_else(|| v.as_str().and_then(|s| s.trim().parse::<f32>().ok())))
}

fn flag(o: &Map<String, Value>, keys: &[&str]) -> Option<bool> {
    get(o, keys).and_then(|v| v.as_bool().or_else(|| v.as_f64().map(|x| x != 0.0)))
}

fn text<'a>(o: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    get(o, keys).and_then(|v| v.as_str())
}

fn vec3_of(o: &Map<String, Value>, keys: &[&str]) -> Option<Vec3> {
    get(o, keys).and_then(json_vec3)
}

fn rot_of(o: &Map<String, Value>, keys: &[&str]) -> Quat {
    let mut q = Quat::IDENTITY;
    if let Some(v) = get(o, keys) {
        if let Some(y) = v.as_f64() {
            q = Quat::from_rotation_y((y as f32).to_radians());
        } else if let Some(r) = json_vec3(v) {
            q = Quat::from_euler(EulerRot::YXZ, r.y.to_radians(), r.x.to_radians(), r.z.to_radians());
        }
    }
    let yaw = num(o, &["yaw"]).unwrap_or(0.0);
    let pitch = num(o, &["pitch"]).unwrap_or(0.0);
    let roll = num(o, &["roll"]).unwrap_or(0.0);
    if yaw != 0.0 || pitch != 0.0 || roll != 0.0 {
        q = Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), pitch.to_radians(), roll.to_radians()) * q;
    }
    q
}

fn axis_of(o: &Map<String, Value>) -> Quat {
    let Some(v) = get(o, &["axis", "dir", "direction", "along"]) else {
        return Quat::IDENTITY;
    };
    let d = match v.as_str().map(|s| s.trim().to_ascii_lowercase()) {
        Some(s) if s == "x" || s == "+x" => Vec3::X,
        Some(s) if s == "-x" => -Vec3::X,
        Some(s) if s == "z" || s == "+z" => Vec3::Z,
        Some(s) if s == "-z" => -Vec3::Z,
        Some(s) if s == "-y" => -Vec3::Y,
        Some(_) => Vec3::Y,
        None => json_vec3(v).unwrap_or(Vec3::Y),
    };
    if d.length_squared() < 1e-8 {
        return Quat::IDENTITY;
    }
    Quat::from_rotation_arc(Vec3::Y, d.normalize())
}

fn parse_rig(s: &str) -> Option<Rig> {
    Some(match s.trim().to_ascii_lowercase().as_str() {
        "none" | "static" | "" => Rig::None,
        "biped" | "humanoid" | "character" | "human" => Rig::Biped,
        "quadruped" | "animal" | "quad" | "four_legged" => Rig::Quadruped,
        "vehicle" | "car" | "kart" => Rig::Vehicle,
        "flyer" | "bird" | "wings" | "flying" => Rig::Flyer,
        "spinner" | "spin" | "rotator" => Rig::Spinner,
        "bobber" | "bob" | "squash" | "slime" | "blob" => Rig::Bobber,
        "swayer" | "sway" | "plant" => Rig::Swayer,
        "swimmer" | "swim" | "fish" => Rig::Swimmer,
        _ => return None,
    })
}

fn guess_rig(names: &[String]) -> Rig {
    let has = |p: &str| names.iter().any(|n| n.starts_with(p));
    if has("wheel") {
        Rig::Vehicle
    } else if has("leg_fl") || has("leg_bl") {
        Rig::Quadruped
    } else if has("leg_l") || has("arm_l") {
        Rig::Biped
    } else if has("wing") {
        Rig::Flyer
    } else if has("fin_l") || has("fin_r") {
        Rig::Swimmer
    } else if has("spin") || has("rotor") || has("orbit") {
        Rig::Spinner
    } else if has("crown") || has("sway") || has("cloth") {
        Rig::Swayer
    } else {
        Rig::None
    }
}

fn unit_shape(shape: &str, o: &Map<String, Value>, ext: Vec3) -> Geo {
    let seg = num(o, &["segments", "detail", "sides", "seg"]).map(|x| x.round().clamp(3.0, 48.0) as usize);
    let raw = match shape {
        "box" => cube(Vec3::ONE),
        "sphere" => {
            let s = seg.unwrap_or(14);
            uv_sphere(0.5, s, (s * 2 / 3).max(4))
        }
        "ico" => ico(0.5, num(o, &["subdiv", "subdivisions"]).map(|x| x.clamp(0.0, 3.0) as u32).unwrap_or(1)),
        "hemisphere" => {
            let s = seg.unwrap_or(14);
            hemisphere(0.5, s, (s / 3).max(3))
        }
        "cylinder" => cylinder(0.5, 1.0, seg.unwrap_or(12)),
        "cone" => cone(0.5, 1.0, seg.unwrap_or(12)),
        "frustum" => {
            let top = num(o, &["top", "top_scale", "taper", "radius_top_ratio"]).unwrap_or_else(|| {
                let r = num(o, &["radius", "r", "radius_bottom"]).unwrap_or(0.5);
                num(o, &["radius_top", "r2", "top_radius"]).map(|t| t / r.max(1e-4)).unwrap_or(0.6)
            });
            frustum(0.5, 0.5 * top.clamp(0.0, 4.0), 1.0, seg.unwrap_or(12))
        }
        "wedge" => wedge(Vec3::ONE),
        "prism" => prism(seg.unwrap_or(if o.get("shape").and_then(|v| v.as_str()).map(|s| s.contains("hex")).unwrap_or(false) { 6 } else { 3 }), 0.5, 1.0),
        "pyramid" => cone(0.5, 1.0, seg.unwrap_or(4)).xf(Xf::id().ry(45.0)),
        "plane" => plane(1.0, 1.0, 1, 1),
        "star" => bevel_extrude(&star_poly(seg.unwrap_or(5).max(3), 0.5, 0.5 * num(o, &["inner"]).unwrap_or(0.45)), 1.0, 0.0),
        "heart" => bevel_extrude(&heart_poly(0.5, 24), 1.0, 0.0),
        _ => cube(Vec3::ONE),
    };
    let (lo, hi) = raw.bounds();
    let span = (hi - lo).max(Vec3::splat(1e-4));
    let cen = (lo + hi) * 0.5;
    let target = if shape == "plane" { Vec3::new(ext.x, 1.0, ext.z) } else { ext };
    raw.xf(Xf(Affine3A::from_scale(target / span) * Affine3A::from_translation(-cen)))
}

fn extents(shape: &str, o: &Map<String, Value>) -> Vec3 {
    if let Some(s) = vec3_of(o, &["size", "dims", "dimensions", "extent", "extents", "scale_xyz"]) {
        return s.abs().max(Vec3::splat(1e-3));
    }
    let r = num(o, &["radius", "r", "radius_bottom"]);
    let h = num(o, &["height", "h", "length", "len", "thickness_y"]);
    let w = num(o, &["width", "w"]);
    let d = num(o, &["depth", "d"]);
    let dia = r.map(|r| r * 2.0);
    let x = w.or(dia).unwrap_or(1.0);
    let z = d.or(dia).or(w).unwrap_or(x);
    let y = match shape {
        "sphere" | "ico" => h.or(dia).unwrap_or(x),
        "hemisphere" => h.or(r).unwrap_or(x * 0.5),
        "plane" => 0.0,
        "star" | "heart" => h.unwrap_or(x),
        _ => h.unwrap_or(1.0),
    };
    let z = match shape {
        "star" | "heart" => d.unwrap_or((x * 0.2).max(0.02)),
        _ => z,
    };
    Vec3::new(x, y, z).abs().max(Vec3::splat(1e-3))
}

fn shape_geo(shape: &str, o: &Map<String, Value>) -> Geo {
    match shape {
        "capsule" => {
            let ext = extents(shape, o);
            let r = num(o, &["radius", "r"]).unwrap_or(ext.x.min(ext.z) * 0.5).max(0.005);
            let h = num(o, &["height", "h", "length", "len"]).unwrap_or(if vec3_of(o, &["size"]).is_some() { ext.y } else { r * 4.0 });
            let seg = num(o, &["segments", "detail"]).map(|x| x.clamp(4.0, 32.0) as usize).unwrap_or(10);
            let g = capsule(r, (h - 2.0 * r).max(0.0), seg, 3);
            let (lo, hi) = g.bounds();
            let fx = if vec3_of(o, &["size"]).is_some() { ext.x / (hi.x - lo.x).max(1e-4) } else { 1.0 };
            let fz = if vec3_of(o, &["size"]).is_some() { ext.z / (hi.z - lo.z).max(1e-4) } else { 1.0 };
            g.xf(Xf::id().s(fx, 1.0, fz))
        }
        "torus" => {
            let big = num(o, &["radius", "r", "major_radius"]).or_else(|| vec3_of(o, &["size"]).map(|s| s.x * 0.4)).unwrap_or(0.5);
            let tube = num(o, &["thickness", "tube", "minor_radius", "tube_radius"]).unwrap_or(big * 0.3);
            let seg = num(o, &["segments", "detail"]).map(|x| x.clamp(6.0, 48.0) as usize).unwrap_or(16);
            torus(big, tube.min(big * 0.95), seg, (seg / 2).max(5))
        }
        "rounded_box" => {
            let ext = extents(shape, o);
            let r = num(o, &["bevel", "round", "rounding", "corner", "corner_radius"]).unwrap_or(ext.min_element() * 0.18);
            round_box(ext, r)
        }
        _ => unit_shape(shape, o, extents(shape, o)),
    }
}

fn default_smooth(shape: &str) -> bool {
    matches!(shape, "sphere" | "capsule" | "torus" | "hemisphere" | "rounded_box")
}

fn look_of(o: &Map<String, Value>, shape: &str, base: Option<Vec3>, warnings: &mut Vec<String>, idx: usize) -> Look {
    let col = match get(o, &["color", "colour", "col", "tint"]) {
        Some(v) => json_color(v).unwrap_or_else(|| {
            warnings.push(format!("part {idx}: could not read color {v}, using grey; use a name like \"red\", hex \"#e5484d\" or [r,g,b]"));
            c(0xc9c2b8)
        }),
        None => base.unwrap_or(c(0xc9c2b8)),
    };
    let smooth = flag(o, &["smooth"]).or_else(|| flag(o, &["flat", "faceted"]).map(|f| !f)).unwrap_or(default_smooth(shape));
    let mut look = if smooth { Look::smooth(col) } else { Look::flat(col) };
    if let Some(r) = num(o, &["roughness", "rough"]) {
        look = look.rough(r.clamp(0.0, 1.0));
    }
    if let Some(m) = num(o, &["metallic", "metal", "metalness"]) {
        look = look.metal(m.clamp(0.0, 1.0));
    }
    let emit = match get(o, &["emissive", "emit", "glow", "emission"]) {
        Some(Value::Bool(true)) => 1.5,
        Some(v) => v.as_f64().map(|x| x as f32).unwrap_or(if json_color(v).is_some() { 1.5 } else { 0.0 }),
        None => 0.0,
    };
    if emit > 0.0 {
        look = look.emit(emit.min(20.0)).no_ao();
        if let Some(ec) = get(o, &["emissive", "emit", "glow", "emission"]).and_then(json_color) {
            look.color = ec;
        }
    }
    if let Some(j) = num(o, &["jitter", "variation"]) {
        look = look.jit(j.clamp(0.0, 0.5));
    }
    look
}

fn local_xf(o: &Map<String, Value>) -> Affine3A {
    let at = vec3_of(o, &["at", "pos", "position", "offset", "center", "translate"]).unwrap_or(Vec3::ZERO);
    let q = rot_of(o, &["rot", "rotation", "euler", "angles"]) * axis_of(o);
    let s = vec3_of(o, &["scale"]).unwrap_or(Vec3::ONE);
    Affine3A::from_scale_rotation_translation(s, q, at)
}

fn mirror_axes(o: &Map<String, Value>) -> Vec<Vec3> {
    let mut out = vec![Vec3::ONE];
    let Some(v) = get(o, &["mirror", "symmetric", "mirrored"]) else {
        return out;
    };
    let axes: String = match v {
        Value::Bool(true) => "x".into(),
        Value::String(s) => s.to_ascii_lowercase(),
        Value::Array(a) => a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("").to_ascii_lowercase(),
        _ => String::new(),
    };
    for (ch, m) in [('x', Vec3::new(-1.0, 1.0, 1.0)), ('y', Vec3::new(1.0, -1.0, 1.0)), ('z', Vec3::new(1.0, 1.0, -1.0))] {
        if axes.contains(ch) {
            let extra: Vec<Vec3> = out.iter().map(|s| *s * m).collect();
            out.extend(extra);
        }
    }
    out
}

fn repeats(o: &Map<String, Value>) -> Vec<Affine3A> {
    let n = num(o, &["repeat", "count", "copies", "array"]).map(|x| x.round().clamp(1.0, 64.0) as usize).unwrap_or(1);
    let step = vec3_of(o, &["step", "spacing", "repeat_step"]).unwrap_or(Vec3::ZERO);
    let srot = match get(o, &["step_rot", "spin", "repeat_rot", "around"]) {
        Some(v) if v.as_f64().is_some() => Vec3::new(0.0, v.as_f64().unwrap() as f32, 0.0),
        Some(v) => json_vec3(v).unwrap_or(Vec3::ZERO),
        None => Vec3::ZERO,
    };
    let srot = if n > 1 && srot == Vec3::ZERO && step == Vec3::ZERO && get(o, &["around"]).is_none() { Vec3::new(0.0, 360.0 / n as f32, 0.0) } else { srot };
    (0..n)
        .map(|i| {
            let k = i as f32;
            let q = Quat::from_euler(EulerRot::YXZ, (srot.y * k).to_radians(), (srot.x * k).to_radians(), (srot.z * k).to_radians());
            Affine3A::from_rotation_translation(q, step * k)
        })
        .collect()
}

fn parts_of(spec: &Value) -> (Vec<Value>, Map<String, Value>) {
    match spec {
        Value::Array(a) => (a.clone(), Map::new()),
        Value::Object(o) => {
            let list = get(o, &["parts", "shapes", "model", "children", "pieces", "items"]).and_then(|v| v.as_array()).cloned();
            match list {
                Some(l) => (l, o.clone()),
                None if o.contains_key("shape") || o.contains_key("prefab") => (vec![spec.clone()], Map::new()),
                None => (Vec::new(), o.clone()),
            }
        }
        Value::String(s) => match serde_json::from_str::<Value>(s) {
            Ok(v) if !v.is_string() => parts_of(&v),
            _ => (Vec::new(), Map::new()),
        },
        _ => (Vec::new(), Map::new()),
    }
}

pub fn composite_report(spec: &Value) -> Composite {
    let (list, top) = parts_of(spec);
    let mut warnings = Vec::new();
    let seed = num(&top, &["seed"]).unwrap_or(0.0) as u64;
    let base_col = get(&top, &["color", "colour"]).and_then(json_color);
    let mut m = Model::new(seed);
    let mut pivots: Vec<(String, bool)> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    if list.is_empty() {
        warnings.push(format!("no parts given; pass {{\"parts\": [{{\"shape\": \"box\", \"size\": [1,1,1], \"at\": [0,0.5,0], \"color\": \"red\"}}]}}; shapes: {}", SHAPES.join(", ")));
    }
    for (idx, item) in list.iter().enumerate() {
        let o = match item {
            Value::Object(o) => o.clone(),
            Value::String(s) => {
                let mut o = Map::new();
                o.insert("shape".into(), Value::String(s.clone()));
                o
            }
            _ => {
                warnings.push(format!("part {idx}: expected an object like {{\"shape\": \"box\"}}, skipped"));
                continue;
            }
        };
        if let Some(name) = text(&o, &["socket", "anchor", "attach_point"]) {
            let at = vec3_of(&o, &["at", "pos", "position"]).unwrap_or(Vec3::ZERO);
            m.socket(name, at);
            if text(&o, &["shape", "type", "kind", "prim", "primitive"]).is_none() && get(&o, &["prefab"]).is_none() {
                continue;
            }
        }
        let group = text(&o, &["part", "group", "bone", "node"]).map(|s| s.trim().to_ascii_lowercase().replace([' ', '-'], "_"));
        match &group {
            Some(g) => {
                let explicit = vec3_of(&o, &["pivot", "origin", "joint"]);
                let known = pivots.iter().position(|(n, _)| n == g);
                match (known, explicit) {
                    (Some(_), Some(p)) => {
                        m.part(g, p);
                    }
                    (Some(_), None) => {
                        let piv = m.parts.iter().find(|p| &p.name == g).map(|p| p.pivot).unwrap_or(Vec3::ZERO);
                        m.part(g, piv);
                    }
                    (None, p) => {
                        let at = p.unwrap_or_else(|| vec3_of(&o, &["at", "pos", "position", "offset", "center"]).unwrap_or(Vec3::ZERO));
                        m.part(g, at);
                        pivots.push((g.clone(), p.is_some()));
                        names.push(g.clone());
                    }
                }
            }
            None => {
                m.part("main", Vec3::ZERO);
            }
        }
        let shape_name = text(&o, &["shape", "type", "kind", "prim", "primitive"]).map(|s| s.to_string());
        let prefab_name = text(&o, &["prefab", "asset", "object"]).map(|s| s.to_string());
        let local = local_xf(&o);
        let mirrors = mirror_axes(&o);
        let reps = repeats(&o);
        let place = |m: &mut Model, f: &mut dyn FnMut(&mut Model, Affine3A)| {
            for r in &reps {
                for s in &mirrors {
                    let x = Affine3A::from_scale(*s) * *r * local;
                    f(m, x);
                }
            }
        };
        let shape = match (&shape_name, &prefab_name) {
            (Some(s), _) => match resolve_shape(s) {
                Some(sh) => Ok(sh),
                None => match resolve_name(s) {
                    Some(p) => Err(p.to_string()),
                    None => {
                        let mut near: Vec<String> = suggest_shape(s).into_iter().map(|x| x.to_string()).collect();
                        near.extend(suggest(s).into_iter().take(2).map(|x| x.to_string()));
                        warnings.push(format!("part {idx}: unknown shape \"{s}\", drew a box; did you mean {}? shapes: {}", near.join(", "), SHAPES.join(", ")));
                        Ok("box")
                    }
                },
            },
            (None, Some(p)) => match resolve_name(p) {
                Some(p) => Err(p.to_string()),
                None => {
                    warnings.push(format!("part {idx}: unknown prefab \"{p}\", skipped; did you mean {}?", suggest(p).join(", ")));
                    continue;
                }
            },
            (None, None) => {
                if num(&o, &["radius", "r"]).is_some() && num(&o, &["height", "h"]).is_none() {
                    Ok("sphere")
                } else if num(&o, &["radius", "r"]).is_some() {
                    Ok("cylinder")
                } else {
                    Ok("box")
                }
            }
        };
        match shape {
            Ok(sh) => {
                let g = shape_geo(sh, &o);
                let look = look_of(&o, sh, base_col, &mut warnings, idx);
                place(&mut m, &mut |m: &mut Model, x: Affine3A| {
                    m.add_geo(&g.clone().xf(Xf(x)), look);
                });
            }
            Err(pname) => {
                let mut params: Params = get(&o, &["params", "options", "args"]).and_then(|v| v.as_object()).map(|p| p.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
                for k in ["color", "colour", "seed", "variant", "size"] {
                    if let Some(v) = o.get(k) {
                        params.entry(if k == "colour" { "color".into() } else { k.into() }).or_insert(v.clone());
                    }
                }
                if let Some(p) = prefab(&pname, &params) {
                    let mesh = p.merged();
                    place(&mut m, &mut |m: &mut Model, x: Affine3A| m.add_mesh(&mesh, x));
                }
            }
        }
    }
    let rig = match text(&top, &["rig", "animation", "anim"]) {
        Some(r) => parse_rig(r).unwrap_or_else(|| {
            warnings.push(format!("unknown rig \"{r}\"; rigs: none, biped, quadruped, vehicle, flyer, spinner, bobber, swayer"));
            guess_rig(&names)
        }),
        None => guess_rig(&names),
    };
    let collider = match text(&top, &["collider", "collision", "physics"]).map(|s| s.to_ascii_lowercase()) {
        Some(s) if s == "none" || s == "off" => ColliderHint::None,
        Some(s) if s == "sphere" || s == "ball" => m.auto_sphere(),
        Some(s) if s == "capsule" => m.auto_capsule(),
        Some(s) if s == "cylinder" => m.auto_cyl(None),
        Some(s) if s == "mesh" || s == "trimesh" => ColliderHint::TriMesh,
        Some(s) if s == "convex" || s == "hull" => ColliderHint::Convex,
        _ => m.auto_box(),
    };
    let mut extra = 0;
    if flag(&top, &["outline"]).unwrap_or(false) {
        extra |= flags::OUTLINE;
    }
    if flag(&top, &["wind"]).unwrap_or(false) {
        extra |= flags::WIND;
    }
    if !flag(&top, &["ground_ao", "ao"]).unwrap_or(true) {
        m.ground_ao = false;
    }
    let size = vec3_of(&top, &["scale", "size"]).unwrap_or(Vec3::ONE).abs().max(Vec3::splat(1e-3));
    let mut prefab = m.finish(rig, collider, extra, size);
    if prefab.parts.is_empty() {
        let mut fb = Model::new(0);
        fb.add(cube(Vec3::splat(0.5)), Xf::at(0.0, 0.25, 0.0), Look::flat(c(0xff40c0)));
        let col = fb.auto_box();
        prefab = fb.finish(Rig::None, col, 0, Vec3::ONE);
    }
    Composite { prefab, warnings }
}

fn suggest_shape(s: &str) -> Vec<&'static str> {
    let n = s.to_ascii_lowercase();
    let mut v: Vec<(usize, &'static str)> = SHAPES.iter().map(|k| (lev(&n, k), *k)).chain(SHAPE_ALIASES.iter().map(|(a, t)| (lev(&n, a), *t))).collect();
    v.sort();
    let mut out = Vec::new();
    for (_, k) in v {
        if !out.contains(&k) {
            out.push(k);
        }
        if out.len() == 2 {
            break;
        }
    }
    out
}

fn lev(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}
