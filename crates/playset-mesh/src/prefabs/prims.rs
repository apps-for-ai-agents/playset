use super::*;

fn base_look(cx: &Ctx, d: u32) -> Look {
    let col = cx.col("color", d);
    let mut l = if cx.b("smooth", false) { Look::smooth(col) } else { Look::flat(col) };
    l.rough = cx.f("roughness", l.rough);
    l.metal = cx.f("metallic", 0.0);
    l.emit = cx.f("emissive", 0.0);
    l
}

fn finish_prim(_cx: &Ctx, m: Model, col: ColliderHint) -> Prefab {
    m.finish(Rig::None, col, 0, Vec3::ONE)
}

fn dims(cx: &Ctx, d: Vec3) -> Vec3 {
    cx.p.get("size").or_else(|| cx.p.get("scale")).and_then(json_vec3).unwrap_or(d).max(Vec3::splat(0.001))
}

pub fn block(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let mut m = cx.model();
    let b = cx.f("bevel", 0.0);
    m.add(bevel_box(s, b), Xf::at(0.0, s.y * 0.5, 0.0), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Box { half: s * 0.5, center: Vec3::new(0.0, s.y * 0.5, 0.0) })
}

pub fn rounded_block(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let mut m = cx.model();
    let b = cx.f("bevel", s.min_element() * 0.12);
    m.add(bevel_box(s, b), Xf::at(0.0, s.y * 0.5, 0.0), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Box { half: s * 0.5, center: Vec3::new(0.0, s.y * 0.5, 0.0) })
}

pub fn sphere(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let det = cx.i("detail", 1).clamp(0, 3) as u32;
    let mut m = cx.model();
    m.ground_ao = false;
    let g = if cx.b("smooth", false) { uv_sphere(0.5, 10 + 6 * det as usize, 6 + 4 * det as usize) } else { ico(0.5, det) };
    m.add(g, Xf::id().sv(s), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Sphere { radius: s.max_element() * 0.5, center: Vec3::ZERO })
}

pub fn cylinder_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let seg = cx.i("segments", 12).clamp(3, 48) as usize;
    let mut m = cx.model();
    m.add(cylinder(0.5, 1.0, seg), Xf::id().sv(s), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Cylinder { half_height: s.y * 0.5, radius: s.x.max(s.z) * 0.5, center: Vec3::new(0.0, s.y * 0.5, 0.0) })
}

pub fn cone_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let seg = cx.i("segments", 10).clamp(3, 48) as usize;
    let mut m = cx.model();
    m.add(cone(0.5, 1.0, seg), Xf::id().sv(s), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Convex)
}

pub fn capsule_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::new(0.8, 1.8, 0.8));
    let mut m = cx.model();
    let r = s.x.min(s.z) * 0.5;
    let mut l = base_look(cx, 0xd9d4c7);
    if !cx.has("smooth") {
        l = l.sm();
    }
    m.add(capsule(r, s.y, 14, 5), Xf::at(0.0, s.y * 0.5, 0.0), l);
    finish_prim(cx, m, ColliderHint::Capsule { half_height: (s.y * 0.5 - r).max(0.0), radius: r, center: Vec3::new(0.0, s.y * 0.5, 0.0) })
}

pub fn torus_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::new(1.0, 0.3, 1.0));
    let tube = cx.f("thickness", s.y * 0.5);
    let mut m = cx.model();
    m.ground_ao = false;
    m.add(torus(s.x * 0.5 - tube, tube, 20, 8), Xf::at(0.0, tube, 0.0), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::TriMesh)
}

pub fn ramp(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::new(2.0, 1.0, 3.0));
    let mut m = cx.model();
    m.add(wedge(s), Xf::id(), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Convex)
}

pub fn prism_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::ONE);
    let sides = cx.i("sides", 6).clamp(3, 32) as usize;
    let mut m = cx.model();
    m.add(prism(sides, 0.5, 1.0), Xf::id().sv(s), base_look(cx, 0xd9d4c7));
    finish_prim(cx, m, ColliderHint::Convex)
}

pub fn plane_p(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::new(10.0, 1.0, 10.0));
    let n = cx.i("cells", 10).clamp(1, 256) as usize;
    let mut m = cx.model();
    m.ground_ao = false;
    m.add(plane(s.x, s.z, n, n), Xf::id(), base_look(cx, 0x7cbf55).jit(cx.f("jitter", 0.04)));
    finish_prim(cx, m, ColliderHint::Box { half: Vec3::new(s.x * 0.5, 0.05, s.z * 0.5), center: Vec3::new(0.0, -0.05, 0.0) })
}

pub fn water(cx: &mut Ctx) -> Prefab {
    let s = dims(cx, Vec3::new(40.0, 1.0, 40.0));
    let col = cx.col_opt("color");
    let cells = cx.i("cells", 0) as u32;
    water_prefab(s.x, s.z, cells, col)
}

pub fn composite(cx: &mut Ctx) -> Prefab {
    crate::composite::composite_params(cx.p)
}
