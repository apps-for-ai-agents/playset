use crate::conv::{rpose, rv};
use crate::Shape;
use glam::Vec3;
use playset_scene::MeshData;
use rapier3d::geometry::SharedShape;
use rapier3d::parry::shape::{HeightFieldFlags, TriMeshFlags};
use rapier3d::parry::utils::Array2;

pub(crate) fn shared(shape: &Shape) -> SharedShape {
    match shape {
        Shape::Box { half } => SharedShape::cuboid(half.x.max(1e-3), half.y.max(1e-3), half.z.max(1e-3)),
        Shape::Sphere { radius } => SharedShape::ball(radius.max(1e-3)),
        Shape::Capsule { half_height, radius } => SharedShape::capsule_y(half_height.max(0.0), radius.max(1e-3)),
        Shape::Cylinder { half_height, radius } => SharedShape::cylinder(half_height.max(1e-3), radius.max(1e-3)),
        Shape::Cone { half_height, radius } => SharedShape::cone(half_height.max(1e-3), radius.max(1e-3)),
        Shape::Convex { points } => {
            let pts: Vec<_> = points.iter().map(|p| rv(*p)).collect();
            SharedShape::convex_hull(&pts).unwrap_or_else(|| SharedShape::ball(bound_radius(points)))
        }
        Shape::TriMesh { vertices, indices } => {
            let vs: Vec<_> = vertices.iter().map(|p| rv(*p)).collect();
            let is: Vec<[u32; 3]> = indices
                .iter()
                .copied()
                .filter(|t| t.iter().all(|&i| (i as usize) < vertices.len()) && t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
                .collect();
            if is.is_empty() {
                return SharedShape::ball(bound_radius(vertices).max(0.01));
            }
            SharedShape::trimesh_with_flags(vs.clone(), is.clone(), TriMeshFlags::FIX_INTERNAL_EDGES_TWO_SIDED | TriMeshFlags::DELETE_DEGENERATE_TRIANGLES)
                .or_else(|_| SharedShape::trimesh(vs, is))
                .unwrap_or_else(|_| SharedShape::ball(bound_radius(vertices).max(0.01)))
        }
        Shape::Heightfield { heights, rows, cols, size } => {
            let rows = (*rows).max(2);
            let cols = (*cols).max(2);
            let mut data = vec![0.0f32; rows * cols];
            for r in 0..rows {
                for c in 0..cols {
                    data[r + c * rows] = heights.get(r * cols + c).copied().unwrap_or(0.0);
                }
            }
            SharedShape::heightfield_with_flags(Array2::new(rows, cols, data), rv(*size), HeightFieldFlags::FIX_INTERNAL_EDGES)
        }
        Shape::Compound { parts } => {
            let ps: Vec<_> = parts
                .iter()
                .filter(|(s, _, _)| !matches!(s, Shape::Compound { .. } | Shape::TriMesh { .. } | Shape::Heightfield { .. }))
                .map(|(s, p, q)| (rpose(*p, *q), shared(s)))
                .collect();
            if ps.is_empty() {
                SharedShape::ball(0.1)
            } else {
                SharedShape::compound(ps)
            }
        }
    }
}

fn bound_radius(points: &[Vec3]) -> f32 {
    points.iter().map(|p| p.length()).fold(0.05, f32::max)
}

pub(crate) fn local_aabb(s: &SharedShape) -> (Vec3, Vec3) {
    let a = s.compute_local_aabb();
    (Vec3::new(a.mins.x, a.mins.y, a.mins.z), Vec3::new(a.maxs.x, a.maxs.y, a.maxs.z))
}

pub fn trimesh_from_mesh(mesh: &MeshData) -> Shape {
    let vertices: Vec<Vec3> = mesh.vertices.iter().map(|v| Vec3::from_array(v.pos)).collect();
    let indices: Vec<[u32; 3]> = mesh.indices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    Shape::TriMesh { vertices, indices }
}

pub fn convex_from_mesh(mesh: &MeshData) -> Shape {
    Shape::Convex { points: mesh.vertices.iter().map(|v| Vec3::from_array(v.pos)).collect() }
}

pub fn heightfield_from_fn(rows: usize, cols: usize, size: Vec3, f: impl Fn(f32, f32) -> f32) -> Shape {
    let rows = rows.max(2);
    let cols = cols.max(2);
    let mut heights = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        let z = -size.z * 0.5 + size.z * r as f32 / (rows - 1) as f32;
        for c in 0..cols {
            let x = -size.x * 0.5 + size.x * c as f32 / (cols - 1) as f32;
            heights.push(f(x, z));
        }
    }
    Shape::Heightfield { heights, rows, cols, size: Vec3::new(size.x, 1.0, size.z) }
}
