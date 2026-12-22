use glam::{Quat, Vec3};
use rapier3d::math::{Pose, Rotation, Vector};

#[inline]
pub(crate) fn rv(v: Vec3) -> Vector {
    Vector::new(v.x, v.y, v.z)
}

#[inline]
pub(crate) fn gv(v: Vector) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

#[inline]
pub(crate) fn rq(q: Quat) -> Rotation {
    Rotation::from_xyzw(q.x, q.y, q.z, q.w)
}

#[inline]
pub(crate) fn gq(q: Rotation) -> Quat {
    Quat::from_xyzw(q.x, q.y, q.z, q.w)
}

#[inline]
pub(crate) fn rpose(p: Vec3, q: Quat) -> Pose {
    Pose::from_parts(rv(p), rq(q))
}

pub(crate) fn approach(cur: f32, target: f32, max_delta: f32) -> f32 {
    if cur < target {
        (cur + max_delta).min(target)
    } else {
        (cur - max_delta).max(target)
    }
}

pub(crate) fn approach_vec(cur: Vec3, target: Vec3, max_delta: f32) -> Vec3 {
    let d = target - cur;
    let l = d.length();
    if l <= max_delta || l < 1e-9 {
        target
    } else {
        cur + d * (max_delta / l)
    }
}

pub(crate) fn wrap_angle(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub(crate) fn horizontal(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

pub(crate) fn exp_blend(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
