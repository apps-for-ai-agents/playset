use crate::util::smoothstep;
use crate::{AnimParams, AnimState, Prefab, Rig};
use glam::{EulerRot, Mat4, Quat, Vec3};

fn rot(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians())
}

fn tr(t: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, t)
}

fn trs(t: Vec3, q: Quat, s: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(s, q, t)
}

fn phase(s: &AnimState, stride: f32) -> f32 {
    let d = if s.distance != 0.0 { s.distance } else { s.time * s.speed };
    d / stride.max(0.05) * std::f32::consts::TAU * 0.5
}

fn parent_of(rig: Rig, part: &str) -> Option<&'static str> {
    match rig {
        Rig::Biped => match part {
            "body" | "leg_l" | "leg_r" => None,
            _ => Some("body"),
        },
        Rig::Quadruped => match part {
            "head" | "tail" | "neck" => Some("body"),
            _ => None,
        },
        Rig::Vehicle => match part {
            "driver" | "turret" | "prop" | "rotor" => Some("body"),
            "gun" => Some("turret"),
            _ => None,
        },
        Rig::Flyer | Rig::Swimmer => match part {
            "body" => None,
            _ => Some("body"),
        },
        _ => None,
    }
}

pub fn pose(p: &Prefab, s: &AnimState) -> Vec<Mat4> {
    let local: Vec<Mat4> = p.parts.iter().map(|q| Mat4::from_translation(q.pivot) * animate_with(p.rig, &q.name, s, &p.anim)).collect();
    let find = |n: &str| p.parts.iter().position(|q| q.name == n);
    let mut out = local.clone();
    for (i, q) in p.parts.iter().enumerate() {
        let mut cur = parent_of(p.rig, &q.name);
        let mut depth = 0;
        while let Some(pn) = cur {
            if depth > 4 {
                break;
            }
            if let Some(j) = find(pn) {
                let pp = p.parts[j].pivot;
                out[i] = local[j] * Mat4::from_translation(-pp) * out[i];
            }
            cur = parent_of(p.rig, pn);
            depth += 1;
        }
    }
    out
}

pub fn animate_with(rig: Rig, part: &str, s: &AnimState, a: &AnimParams) -> Mat4 {
    let s = &AnimState { turn: s.turn.clamp(-1.0, 1.0), ..*s };
    let sc = a.scale.max(0.01);
    let t = s.time;
    match part {
        "lid" => return tr(Vec3::ZERO, rot(-s.action.clamp(0.0, 1.0) * 105.0, 0.0, 0.0)),
        "door" => return tr(Vec3::ZERO, rot(0.0, s.action.clamp(-1.0, 1.0) * 100.0, 0.0)),
        "cap" => return tr(Vec3::new(0.0, -s.action.clamp(0.0, 1.0) * 0.07 * sc, 0.0), Quat::IDENTITY),
        "top" => return tr(Vec3::new(0.0, s.action.clamp(0.0, 1.0) * 0.35 * sc, 0.0), Quat::IDENTITY),
        "recoil" => return tr(Vec3::new(0.0, 0.0, -s.action.clamp(0.0, 1.0) * 0.25 * sc), Quat::IDENTITY),
        "flame" => {
            let f = 1.0 + 0.12 * (t * 17.0).sin() * (t * 7.3 + 1.0).sin() + 0.06 * (t * 29.0).sin();
            let w = 1.0 - 0.06 * (t * 13.0 + 0.5).sin();
            return Mat4::from_scale_rotation_translation(Vec3::new(w, f, w), Quat::from_rotation_y(t * 2.0) * Quat::from_rotation_z(0.06 * (t * 5.0).sin()), Vec3::ZERO);
        }
        _ => {}
    }
    match rig {
        Rig::None => Mat4::IDENTITY,
        Rig::Biped => biped(part, s, a, sc, t),
        Rig::Quadruped => quadruped(part, s, a, sc, t),
        Rig::Vehicle => vehicle(part, s, a, sc, t),
        Rig::Flyer => flyer(part, s, a, sc, t),
        Rig::Spinner => match part {
            "spin" => tr(Vec3::new(0.0, (t * 2.2).sin() * a.bob * sc, 0.0), rot(0.0, (t * a.spin_rate).to_degrees(), 0.0)),
            "rotor" => tr(Vec3::ZERO, rot(0.0, 0.0, (t * a.spin_rate * (1.0 + s.speed * 0.2)).to_degrees())),
            "prop" => tr(Vec3::ZERO, rot(0.0, 0.0, (t * 30.0).to_degrees())),
            "orbit" => tr(Vec3::ZERO, rot(0.0, (t * a.spin_rate * 0.6).to_degrees(), 0.0)),
            _ => Mat4::IDENTITY,
        },
        Rig::Bobber => match part {
            "body" | "main" => {
                let air = !s.grounded;
                let sy = if air {
                    1.0 + (s.vertical_speed.abs() * 0.05).min(0.28)
                } else {
                    1.0 + (t * 3.6).sin() * 0.06 + (s.speed * 0.15).min(0.3) * (s.distance * 3.0 + t * 8.0).sin().abs() * -0.4 + s.action.clamp(0.0, 1.0) * -0.35
                };
                let sxz = 1.0 / sy.max(0.3).sqrt();
                trs(Vec3::ZERO, rot(0.0, 0.0, s.turn * -6.0), Vec3::new(sxz, sy, sxz))
            }
            _ => Mat4::IDENTITY,
        },
        Rig::Swimmer => swimmer(part, s, sc, t),
        Rig::Swayer => match part {
            "crown" | "sway" => tr(Vec3::ZERO, rot((t * 1.3).sin() * 2.5, 0.0, (t * 1.7).sin() * 3.5)),
            "cloth" => tr(Vec3::ZERO, rot(0.0, (t * 3.1).sin() * 12.0, (t * 2.3).sin() * 3.0)),
            _ => Mat4::IDENTITY,
        },
    }
}

fn biped(part: &str, s: &AnimState, a: &AnimParams, sc: f32, t: f32) -> Mat4 {
    let ph = phase(s, a.stride * sc);
    let walk = smoothstep(0.05, 1.2 * sc, s.speed);
    let run = smoothstep(a.run_speed * 0.55 * sc, a.run_speed * sc, s.speed);
    let air = if s.grounded { 0.0 } else { 1.0 };
    let up = smoothstep(-1.5, 1.5, s.vertical_speed);
    let ground = 1.0 - air;
    let idle = (1.0 - walk) * ground;
    let sw = ph.sin();
    let leg_amp = 32.0 * walk + 22.0 * run;
    let arm_amp = 28.0 * walk + 40.0 * run;
    let breathe = (t * 2.2).sin();
    let act = s.action.clamp(0.0, 1.0);
    match part {
        "body" => {
            let bob = ((ph.cos()).abs() * (0.035 + 0.04 * run) * walk + breathe * 0.008 * idle) * sc * ground;
            let lean = 6.0 * walk + 9.0 * run;
            let twist = sw * (5.0 * walk + 4.0 * run) * ground;
            let roll = -s.turn * 7.0 * walk;
            let air_tilt = air * (up * -4.0 + (1.0 - up) * 6.0);
            tr(Vec3::new(0.0, bob, 0.0), rot(lean * ground + air_tilt, twist, roll))
        }
        "head" => {
            let nod = (ph * 2.0).sin() * 2.5 * walk * ground + breathe * 1.5 * idle;
            let look = s.turn * 14.0 + (t * 0.45).sin() * 8.0 * idle;
            let lean_back = -(6.0 * walk + 8.0 * run) * 0.6 * ground;
            tr(Vec3::new(0.0, breathe * 0.006 * sc * idle, 0.0), rot(nod + lean_back + air * up * -6.0, look, (t * 0.7).sin() * 3.0 * idle))
        }
        "leg_l" | "leg_r" => {
            let side = if part == "leg_l" { 1.0 } else { -1.0 };
            let swing = sw * leg_amp * side * ground;
            let jump_pose = if side > 0.0 { -38.0 } else { 18.0 };
            let fall_pose = if side > 0.0 { -14.0 + (t * 11.0).sin() * 10.0 } else { 10.0 - (t * 11.0).sin() * 10.0 };
            let air_pose = air * (up * jump_pose + (1.0 - up) * fall_pose);
            let spread = air * (1.0 - up) * 8.0 * side;
            tr(Vec3::ZERO, rot(swing + air_pose, 0.0, spread))
        }
        "arm_l" | "arm_r" => {
            let side = if part == "arm_l" { 1.0 } else { -1.0 };
            let swing = -sw * arm_amp * side * ground;
            let out = 7.0 + 4.0 * run + breathe * 2.0 * idle;
            let run_bend = -18.0 * run;
            let jump_x = -150.0;
            let jump_z = 18.0;
            let fall_x = -40.0 + (t * 13.0 + side).sin() * 12.0;
            let fall_z = 72.0 + (t * 13.0 + side * 1.7).sin() * 14.0;
            let ax = swing + run_bend * ground + air * (up * jump_x + (1.0 - up) * fall_x);
            let az = out * ground + air * (up * jump_z + (1.0 - up) * fall_z);
            let mut q = rot(ax, 0.0, az * side);
            if side < 0.0 && act > 0.0 {
                let p = slash(act);
                q = rot(p.x, p.y, p.z) * q;
            }
            tr(Vec3::ZERO, q)
        }
        "tail" | "cape" => {
            let flow = 12.0 * walk + 20.0 * run + air * 25.0;
            tr(Vec3::ZERO, rot(flow + (t * 5.0).sin() * (3.0 + 4.0 * walk), (t * 3.0).sin() * 6.0, 0.0))
        }
        "wing_l" | "wing_r" => {
            let side = if part == "wing_l" { 1.0 } else { -1.0 };
            let flap = (t * 18.0).sin() * 35.0 * air + (t * 2.0).sin() * 4.0;
            tr(Vec3::ZERO, rot(0.0, 0.0, flap * side))
        }
        _ => Mat4::IDENTITY,
    }
}

const SLASH: [(f32, Vec3); 5] = [
    (0.0, Vec3::ZERO),
    (0.3, Vec3::new(-20.0, -40.0, -30.0)),
    (0.5, Vec3::new(-55.0, 40.0, -10.0)),
    (0.68, Vec3::new(-30.0, 110.0, 0.0)),
    (1.0, Vec3::ZERO),
];

fn slash(act: f32) -> Vec3 {
    for w in SLASH.windows(2) {
        let ((t0, a), (t1, b)) = (w[0], w[1]);
        if act <= t1 {
            let u = smoothstep(t0, t1, act);
            return a + (b - a) * u;
        }
    }
    Vec3::ZERO
}

fn quadruped(part: &str, s: &AnimState, a: &AnimParams, sc: f32, t: f32) -> Mat4 {
    let ph = phase(s, a.stride * sc);
    let walk = smoothstep(0.05, 1.0 * sc, s.speed);
    let run = smoothstep(a.run_speed * 0.55 * sc, a.run_speed * sc, s.speed);
    let air = if s.grounded { 0.0 } else { 1.0 };
    let idle = (1.0 - walk) * (1.0 - air);
    let amp = (24.0 * walk + 18.0 * run) * (1.0 - air);
    let sw = ph.sin();
    match part {
        "body" => {
            let bob = (ph.cos()).abs() * 0.03 * sc * walk + (t * 2.0).sin() * 0.006 * sc * idle;
            tr(Vec3::new(0.0, bob, 0.0), rot(sw * 2.0 * run - air * 5.0, 0.0, -s.turn * 4.0 * walk))
        }
        "head" | "neck" => {
            let graze = smoothstep(0.55, 0.95, (t * 0.35).sin()) * 28.0 * idle;
            tr(Vec3::ZERO, rot((ph * 2.0).sin() * 4.0 * walk + graze, s.turn * 15.0 + (t * 0.6).sin() * 6.0 * idle, 0.0))
        }
        "leg_fl" | "leg_br" => tr(Vec3::ZERO, rot(sw * amp + air * if part == "leg_fl" { -30.0 } else { 30.0 }, 0.0, 0.0)),
        "leg_fr" | "leg_bl" => tr(Vec3::ZERO, rot(-sw * amp + air * if part == "leg_fr" { -30.0 } else { 30.0 }, 0.0, 0.0)),
        "tail" => tr(Vec3::ZERO, rot(10.0 * walk, (t * (5.0 + 6.0 * walk)).sin() * (14.0 + 8.0 * walk), 0.0)),
        _ => Mat4::IDENTITY,
    }
}

fn vehicle(part: &str, s: &AnimState, a: &AnimParams, sc: f32, t: f32) -> Mat4 {
    let d = if s.distance != 0.0 { s.distance } else { s.time * s.speed };
    let spin = d / (a.wheel_radius * sc).max(0.01);
    let steer = s.turn.clamp(-1.0, 1.0) * 24.0;
    let sp = (s.speed.abs() / 12.0).min(1.0);
    match part {
        "wheel_fl" | "wheel_fr" => tr(Vec3::ZERO, Quat::from_rotation_y(steer.to_radians()) * Quat::from_rotation_x(spin)),
        "wheel_bl" | "wheel_br" | "wheel" | "wheels" => tr(Vec3::ZERO, Quat::from_rotation_x(spin)),
        "body" => {
            let bob = ((t * 19.0).sin() * 0.006 + (t * 7.3).sin() * 0.004) * sc * sp;
            let land = if s.grounded { 0.0 } else { (s.vertical_speed * 0.012).clamp(-0.05, 0.05) * sc };
            let pitch = if s.grounded { 0.0 } else { (-s.vertical_speed * 0.8).clamp(-6.0, 6.0) };
            let roll = s.turn * 4.0 * sp;
            tr(Vec3::new(0.0, bob + land, 0.0), rot(pitch, 0.0, roll))
        }
        "driver" => tr(Vec3::ZERO, rot(-sp * 3.0, s.turn * 10.0, -s.turn * 14.0 * (0.4 + sp))),
        "prop" | "rotor" => tr(Vec3::ZERO, rot(0.0, 0.0, (t * (14.0 + s.speed * 2.0)).to_degrees())),
        "turret" => tr(Vec3::ZERO, rot(0.0, s.turn * 30.0, 0.0)),
        "track_l" | "track_r" => Mat4::IDENTITY,
        _ => Mat4::IDENTITY,
    }
}

fn swimmer(part: &str, s: &AnimState, sc: f32, t: f32) -> Mat4 {
    let fwd = (s.speed / (3.0 * sc)).clamp(0.0, 1.5);
    let rate = 5.0 + 6.0 * fwd;
    let ph = t * rate + s.distance / sc * 1.5;
    let w = ph.sin();
    let pitch = (-s.vertical_speed * 6.0).clamp(-30.0, 30.0);
    match part {
        "body" => tr(Vec3::new(0.0, (t * 1.6).sin() * 0.04 * sc, 0.0), rot(pitch + (t * 1.1).sin() * 2.0, w * (3.0 + 2.0 * fwd) + s.turn * 10.0, -s.turn * 20.0)),
        "tail" => tr(Vec3::ZERO, rot(0.0, -(ph - 0.9).sin() * (18.0 + 14.0 * fwd), 0.0)),
        "fin_l" | "fin_r" => {
            let side = if part == "fin_l" { 1.0 } else { -1.0 };
            tr(Vec3::ZERO, rot(0.0, side * (ph * 0.8 + side).sin() * 18.0, side * (ph * 0.8).cos() * 14.0))
        }
        "fin_top" | "fin" => tr(Vec3::ZERO, rot(0.0, 0.0, (ph - 0.5).sin() * 6.0)),
        "sway" | "crown" => tr(Vec3::ZERO, rot((t * 1.3).sin() * 4.0, 0.0, (t * 1.7).sin() * 5.0)),
        _ => Mat4::IDENTITY,
    }
}

fn flyer(part: &str, s: &AnimState, a: &AnimParams, sc: f32, t: f32) -> Mat4 {
    let rate = a.flap_rate * (1.0 + (s.speed * 0.05).min(0.5));
    let f = (t * rate).sin();
    let fwd = (s.speed / 8.0).min(1.0);
    match part {
        "body" => tr(Vec3::new(0.0, -f * a.bob * 0.6 * sc + (t * 1.7).sin() * 0.05 * sc, 0.0), rot(fwd * 14.0, 0.0, -s.turn * 18.0 + (t * 1.1).sin() * 3.0)),
        "wing_l" | "wing_r" => {
            let side = if part == "wing_l" { 1.0 } else { -1.0 };
            tr(Vec3::ZERO, rot((t * rate).cos() * 8.0, 0.0, (f * 48.0 + 8.0) * side))
        }
        "arm_l" | "arm_r" => {
            let side = if part == "arm_l" { 1.0 } else { -1.0 };
            tr(Vec3::ZERO, rot((t * 2.6 + side).sin() * 18.0 - fwd * 25.0, 0.0, ((t * 2.2 + side * 0.8).sin() * 16.0 + 10.0) * side))
        }
        "head" => tr(Vec3::ZERO, rot((t * 1.3).sin() * 5.0, s.turn * 15.0, 0.0)),
        "tail" => tr(Vec3::ZERO, rot((t * 3.0).sin() * 10.0, (t * 2.1).sin() * 12.0, 0.0)),
        "prop" | "rotor" => tr(Vec3::ZERO, rot(0.0, 0.0, (t * 30.0).to_degrees())),
        _ => Mat4::IDENTITY,
    }
}
