use playset_scene::{MeshData, Vertex};

pub use crate::prep::{MESH_CUBE, MESH_SHARD};

fn push_face(m: &mut MeshData, pts: &[[f32; 3]], color: [f32; 4], mat: [f32; 4]) {
    let a = glam::Vec3::from(pts[0]);
    let b = glam::Vec3::from(pts[1]);
    let c = glam::Vec3::from(pts[2]);
    let n = (b - a).cross(c - a).normalize_or(glam::Vec3::Y).to_array();
    let base = m.vertices.len() as u32;
    for p in pts {
        m.vertices.push(Vertex { pos: *p, normal: n, color, mat });
    }
    for i in 1..(pts.len() as u32 - 1) {
        m.indices.extend_from_slice(&[base, base + i, base + i + 1]);
    }
}

pub fn cube() -> MeshData {
    let mut m = MeshData::default();
    let c = [1.0, 1.0, 1.0, 1.0];
    let mat = [0.55, 0.0, 0.0, 1.0];
    let h = 0.5;
    let faces: [[[f32; 3]; 4]; 6] = [
        [[h, -h, -h], [h, h, -h], [h, h, h], [h, -h, h]],
        [[-h, -h, h], [-h, h, h], [-h, h, -h], [-h, -h, -h]],
        [[-h, h, -h], [-h, h, h], [h, h, h], [h, h, -h]],
        [[-h, -h, h], [-h, -h, -h], [h, -h, -h], [h, -h, h]],
        [[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]],
        [[h, -h, -h], [-h, -h, -h], [-h, h, -h], [h, h, -h]],
    ];
    for f in faces.iter() {
        push_face(&mut m, f, c, mat);
    }
    m
}

pub fn shard() -> MeshData {
    let mut m = MeshData::default();
    let c = [1.0, 1.0, 1.0, 1.0];
    let mat = [0.4, 0.0, 0.0, 1.0];
    let top = [0.0, 0.5, 0.0];
    let bot = [0.0, -0.5, 0.0];
    let ring = [[0.35, 0.0, 0.0], [0.0, 0.0, -0.3], [-0.3, 0.0, 0.05], [0.05, 0.0, 0.35]];
    for i in 0..4 {
        let a = ring[i];
        let b = ring[(i + 1) % 4];
        push_face(&mut m, &[a, b, top], c, mat);
        push_face(&mut m, &[b, a, bot], c, mat);
    }
    m
}

pub fn water_grid() -> MeshData {
    let n = 128usize;
    let mut m = MeshData::default();
    let map = |u: f32| -> f32 { u * 70.0 + u * u * u * u * u * 1500.0 };
    for j in 0..n {
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let v = j as f32 / (n - 1) as f32 * 2.0 - 1.0;
            m.vertices.push(Vertex { pos: [map(u), 0.0, map(v)], normal: [0.0, 1.0, 0.0], color: [1.0; 4], mat: [0.1, 0.0, 0.0, 1.0] });
        }
    }
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let a = (j * n + i) as u32;
            let b = a + 1;
            let c = a + n as u32;
            let d = c + 1;
            m.indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    m
}
