use crate::ControllerDesc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlatformerTuning {
    pub speed: f32,
    pub jump_height: f32,
    pub air_control: f32,
    pub time_to_apex: f32,
    pub fall_gravity: f32,
    pub jump_cut_gravity: f32,
    pub max_fall_speed: f32,
    pub accel_time: f32,
    pub decel_time: f32,
    pub skid_time: f32,
    pub turn_rate: f32,
    pub face_rate: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub air_jumps: u32,
    pub air_jump_height: f32,
    pub dash_speed: f32,
    pub dash_time: f32,
    pub dash_cooldown: f32,
    pub step_height: f32,
    pub max_slope_deg: f32,
    pub snap_distance: f32,
    pub radius: f32,
    pub height: f32,
    pub push_mass: f32,
    pub bounce_height: f32,
}

impl PlatformerTuning {
    pub fn new(speed: f32, jump_height: f32, air_control: f32) -> Self {
        PlatformerTuning {
            speed: speed.max(0.1),
            jump_height: jump_height.max(0.05),
            air_control: air_control.clamp(0.0, 1.0),
            time_to_apex: 0.36 * (jump_height.max(0.05) / 2.2).sqrt().clamp(0.6, 1.6),
            fall_gravity: 1.65,
            jump_cut_gravity: 3.0,
            max_fall_speed: 32.0,
            accel_time: 0.13,
            decel_time: 0.08,
            skid_time: 0.06,
            turn_rate: 15.0,
            face_rate: 18.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
            air_jumps: 0,
            air_jump_height: jump_height.max(0.05) * 0.8,
            dash_speed: 0.0,
            dash_time: 0.18,
            dash_cooldown: 0.45,
            step_height: 0.35,
            max_slope_deg: 46.0,
            snap_distance: 0.4,
            radius: 0.35,
            height: 1.7,
            push_mass: 40.0,
            bounce_height: jump_height.max(0.05) * 1.6,
        }
    }

    pub fn rise_gravity(&self) -> f32 {
        2.0 * self.jump_height / (self.time_to_apex * self.time_to_apex)
    }

    pub fn jump_speed_for(&self, h: f32) -> f32 {
        (2.0 * self.rise_gravity() * h.max(0.0)).sqrt()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KartTuning {
    pub top_speed: f32,
    pub accel: f32,
    pub turn: f32,
    pub drift: bool,
    pub radius: f32,
    pub reverse_speed: f32,
    pub brake: f32,
    pub coast_drag: f32,
    pub grip: f32,
    pub drift_grip: f32,
    pub air_grip: f32,
    pub min_turn_speed: f32,
    pub high_speed_turn: f32,
    pub drift_turn_in: f32,
    pub drift_turn_mid: f32,
    pub drift_turn_out: f32,
    pub drift_min_speed: f32,
    pub drift_angle_deg: f32,
    pub hop_speed: f32,
    pub drift_levels: [f32; 3],
    pub boost_times: [f32; 3],
    pub boost_speed: f32,
    pub boost_accel: f32,
    pub boost_pad_time: f32,
    pub offroad_speed: f32,
    pub offroad_drag: f32,
    pub wall_bounce: f32,
    pub wall_speed_keep: f32,
    pub wall_glance: f32,
    pub gravity_scale: f32,
    pub tilt_rate: f32,
}

impl KartTuning {
    pub fn new(top_speed: f32, accel: f32, turn: f32, drift: bool) -> Self {
        KartTuning {
            top_speed: top_speed.max(1.0),
            accel: accel.max(0.5),
            turn: turn.max(0.1),
            drift,
            radius: 0.5,
            reverse_speed: 0.35,
            brake: 30.0,
            coast_drag: 4.0,
            grip: 11.0,
            drift_grip: 2.6,
            air_grip: 0.6,
            min_turn_speed: 5.0,
            high_speed_turn: 0.72,
            drift_turn_in: 1.3,
            drift_turn_mid: 0.85,
            drift_turn_out: 0.42,
            drift_min_speed: 0.4,
            drift_angle_deg: 24.0,
            hop_speed: 2.6,
            drift_levels: [0.55, 1.25, 2.2],
            boost_times: [0.45, 0.85, 1.3],
            boost_speed: 1.32,
            boost_accel: 3.0,
            boost_pad_time: 0.9,
            offroad_speed: 0.5,
            offroad_drag: 14.0,
            wall_bounce: 0.35,
            wall_speed_keep: 0.7,
            wall_glance: 0.85,
            gravity_scale: 2.0,
            tilt_rate: 12.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MarbleTuning {
    pub roll_accel: f32,
    pub max_speed: f32,
    pub jump_height: f32,
    pub radius: f32,
    pub air_accel: f32,
    pub brake: f32,
    pub grip: f32,
    pub air_grip: f32,
    pub counter_brake: f32,
    pub overspeed_drag: f32,
    pub friction: f32,
    pub restitution: f32,
    pub angular_damping: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
}

impl MarbleTuning {
    pub fn new(torque: f32, max_speed: f32, jump_height: f32) -> Self {
        MarbleTuning {
            roll_accel: torque.max(0.1),
            max_speed: max_speed.max(0.5),
            jump_height: jump_height.max(0.0),
            radius: 0.5,
            air_accel: 5.0,
            brake: 0.0,
            grip: 14.0,
            air_grip: 3.0,
            counter_brake: 20.0,
            overspeed_drag: 3.0,
            friction: 1.0,
            restitution: 0.25,
            angular_damping: 0.35,
            coyote_time: 0.08,
            jump_buffer: 0.1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoverTuning {
    pub speed: f32,
    pub accel_time: f32,
    pub decel_time: f32,
    pub dash_distance: f32,
    pub dash_time: f32,
    pub dash_cooldown: f32,
    pub invuln_extra: f32,
    pub face_rate: f32,
    pub aim: bool,
    pub radius: f32,
    pub height: f32,
}

impl MoverTuning {
    pub fn twinstick(speed: f32, dash: f32) -> Self {
        MoverTuning {
            speed: speed.max(0.1),
            accel_time: 0.07,
            decel_time: 0.06,
            dash_distance: dash.max(0.0),
            dash_time: 0.14,
            dash_cooldown: 0.5,
            invuln_extra: 0.06,
            face_rate: 30.0,
            aim: true,
            radius: 0.4,
            height: 1.6,
        }
    }

    pub fn topdown(speed: f32) -> Self {
        MoverTuning {
            speed: speed.max(0.1),
            accel_time: 0.11,
            decel_time: 0.09,
            dash_distance: 0.0,
            dash_time: 0.14,
            dash_cooldown: 0.5,
            invuln_extra: 0.0,
            face_rate: 12.0,
            aim: false,
            radius: 0.4,
            height: 1.6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlyerTuning {
    pub speed: f32,
    pub turn: f32,
    pub pitch_rate: f32,
    pub max_pitch_deg: f32,
    pub max_bank_deg: f32,
    pub accel: f32,
    pub boost_speed: f32,
    pub boost_time: f32,
    pub boost_recharge: f32,
    pub min_speed: f32,
    pub radius: f32,
    pub bounce: f32,
}

impl FlyerTuning {
    pub fn new(speed: f32, turn: f32) -> Self {
        FlyerTuning {
            speed: speed.max(1.0),
            turn: turn.max(0.1),
            pitch_rate: 1.3,
            max_pitch_deg: 55.0,
            max_bank_deg: 50.0,
            accel: 10.0,
            boost_speed: 1.8,
            boost_time: 1.5,
            boost_recharge: 0.35,
            min_speed: 0.45,
            radius: 0.6,
            bounce: 0.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Tuning {
    Platformer(PlatformerTuning),
    Kart(KartTuning),
    Marble(MarbleTuning),
    Mover(MoverTuning),
    Flyer(FlyerTuning),
}

macro_rules! fields {
    ($t:expr, $name:expr, $value:expr, [$($f:ident),*], [$($u:ident),*], [$($b:ident),*]) => {{
        let mut list: Vec<(String, f32)> = Vec::new();
        let mut hit = false;
        $(
            if let Some(v) = $value {
                if $name == stringify!($f) { $t.$f = v; hit = true; }
            }
            list.push((stringify!($f).to_string(), $t.$f as f32));
        )*
        $(
            if let Some(v) = $value {
                if $name == stringify!($u) { $t.$u = v.max(0.0).round() as u32; hit = true; }
            }
            list.push((stringify!($u).to_string(), $t.$u as f32));
        )*
        $(
            if let Some(v) = $value {
                if $name == stringify!($b) { $t.$b = v != 0.0; hit = true; }
            }
            list.push((stringify!($b).to_string(), if $t.$b { 1.0 } else { 0.0 }));
        )*
        (hit, list)
    }};
}

impl Tuning {
    pub fn from_desc(desc: &ControllerDesc) -> Tuning {
        match *desc {
            ControllerDesc::Platformer { speed, jump_height, air_control } => Tuning::Platformer(PlatformerTuning::new(speed, jump_height, air_control)),
            ControllerDesc::Kart { top_speed, accel, turn, drift } => Tuning::Kart(KartTuning::new(top_speed, accel, turn, drift)),
            ControllerDesc::Marble { torque, max_speed, jump_height } => Tuning::Marble(MarbleTuning::new(torque, max_speed, jump_height)),
            ControllerDesc::TwinStick { speed, dash } => Tuning::Mover(MoverTuning::twinstick(speed, dash)),
            ControllerDesc::TopDown { speed } => Tuning::Mover(MoverTuning::topdown(speed)),
            ControllerDesc::Flyer { speed, turn } => Tuning::Flyer(FlyerTuning::new(speed, turn)),
        }
    }

    fn access(&mut self, name: &str, value: Option<f32>) -> (bool, Vec<(String, f32)>) {
        let name = match name {
            "double_jump" => "air_jumps",
            "dash" => "dash_speed",
            "jump" => "jump_height",
            "top_speed" => "top_speed",
            n => n,
        };
        match self {
            Tuning::Platformer(t) => {
                let mut value = value;
                if name == "dash_speed" {
                    if let Some(v) = value {
                        if v > 0.0 && v <= 1.0 {
                            value = Some(t.speed * 2.6);
                        }
                    }
                }
                fields!(
                    t,
                    name,
                    value,
                    [speed, jump_height, air_control, time_to_apex, fall_gravity, jump_cut_gravity, max_fall_speed, accel_time, decel_time, skid_time, turn_rate, face_rate, coyote_time, jump_buffer, air_jump_height, dash_speed, dash_time, dash_cooldown, step_height, max_slope_deg, snap_distance, radius, height, push_mass, bounce_height],
                    [air_jumps],
                    []
                )
            }
            Tuning::Kart(t) => fields!(
                t,
                name,
                value,
                [top_speed, accel, turn, radius, reverse_speed, brake, coast_drag, grip, drift_grip, air_grip, min_turn_speed, high_speed_turn, drift_turn_in, drift_turn_mid, drift_turn_out, drift_min_speed, drift_angle_deg, hop_speed, boost_speed, boost_accel, boost_pad_time, offroad_speed, offroad_drag, wall_bounce, wall_speed_keep, wall_glance, gravity_scale, tilt_rate],
                [],
                [drift]
            ),
            Tuning::Marble(t) => {
                let name = if name == "torque" { "roll_accel" } else if name == "speed" { "max_speed" } else { name };
                fields!(t, name, value, [roll_accel, max_speed, jump_height, radius, air_accel, brake, grip, air_grip, counter_brake, overspeed_drag, friction, restitution, angular_damping, coyote_time, jump_buffer], [], [])
            }
            Tuning::Mover(t) => {
                let name = if name == "dash" || name == "dash_speed" { "dash_distance" } else { name };
                fields!(t, name, value, [speed, accel_time, decel_time, dash_distance, dash_time, dash_cooldown, invuln_extra, face_rate, radius, height], [], [aim])
            }
            Tuning::Flyer(t) => fields!(t, name, value, [speed, turn, pitch_rate, max_pitch_deg, max_bank_deg, accel, boost_speed, boost_time, boost_recharge, min_speed, radius, bounce], [], []),
        }
    }

    pub fn set(&mut self, name: &str, value: f32) -> bool {
        self.access(name, Some(value)).0
    }

    pub fn get(&self, name: &str) -> Option<f32> {
        let mut c = self.clone();
        let (_, list) = c.access(name, None);
        let key = match name {
            "double_jump" => "air_jumps",
            "dash" => match self {
                Tuning::Platformer(_) => "dash_speed",
                _ => "dash_distance",
            },
            "jump" => "jump_height",
            "torque" => "roll_accel",
            n => n,
        };
        list.into_iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn list(&self) -> Vec<(String, f32)> {
        let mut c = self.clone();
        c.access("", None).1
    }
}
