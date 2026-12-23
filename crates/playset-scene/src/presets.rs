use crate::{srgb_to_linear, Environment};

fn lin(hex: u32) -> [f32; 3] {
    let r = ((hex >> 16) & 255) as f32 / 255.0;
    let g = ((hex >> 8) & 255) as f32 / 255.0;
    let b = (hex & 255) as f32 / 255.0;
    [srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b)]
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

pub const ENVIRONMENTS: &[&str] = &["day", "sunset", "night", "overcast", "desert", "snow", "space", "dawn", "cave"];

pub fn environment(name: &str) -> Option<Environment> {
    let base = Environment {
        sky_zenith: lin(0x3d7fd6),
        sky_horizon: lin(0xbfe3f5),
        ground: lin(0x6f8f4e),
        sun_dir: norm([-0.45, -0.8, -0.35]),
        sun_color: lin(0xffe9c8),
        sun_intensity: 3.2,
        ambient: 0.55,
        fog_color: lin(0xbfe3f5),
        fog_density: 0.006,
        fog_start: 20.0,
        fog_height_falloff: 0.05,
        clouds: 0.35,
        stars: 0.0,
        exposure: 1.0,
        bloom: 0.25,
        bloom_threshold: 1.0,
        saturation: 1.0,
        contrast: 1.05,
        vignette: 0.25,
        ao: 0.8,
        shadow_distance: 80.0,
        outline: 0.0,
        toon: 0.0,
        water_level: None,
        water_color: lin(0x2a9bb5),
        open_below: false,
        deep_space: false,
    };
    let e = match name {
        "day" => base,
        "sunset" => Environment {
            sky_zenith: lin(0x4a5ca8),
            sky_horizon: lin(0xffa56e),
            ground: lin(0x5b6e48),
            sun_dir: norm([-0.8, -0.27, -0.3]),
            sun_color: lin(0xffb27a),
            sun_intensity: 3.4,
            ambient: 0.6,
            fog_color: lin(0xe8a993),
            fog_density: 0.004,
            bloom: 0.45,
            saturation: 1.12,
            ..base
        },
        "dawn" => Environment {
            sky_zenith: lin(0x6c7fc4),
            sky_horizon: lin(0xf7c6c9),
            sun_dir: norm([0.7, -0.3, -0.4]),
            sun_color: lin(0xffd2b8),
            fog_color: lin(0xf1d2d6),
            ..base
        },
        "night" => Environment {
            sky_zenith: lin(0x060a1c),
            sky_horizon: lin(0x1b2850),
            ground: lin(0x161c2c),
            sun_dir: norm([0.35, -0.55, -0.6]),
            sun_color: lin(0x9db2ff),
            sun_intensity: 0.45,
            ambient: 0.3,
            fog_color: lin(0x121a36),
            stars: 1.0,
            clouds: 0.1,
            bloom: 0.6,
            ..base
        },
        "overcast" => Environment {
            sky_zenith: lin(0x8a96a3),
            sky_horizon: lin(0xc9d0d6),
            sun_intensity: 1.2,
            ambient: 0.9,
            fog_color: lin(0xc0c7ce),
            fog_density: 0.015,
            clouds: 0.9,
            saturation: 0.9,
            ..base
        },
        "desert" => Environment {
            sky_zenith: lin(0x4a8fd8),
            sky_horizon: lin(0xf3dcb0),
            ground: lin(0xd9b77a),
            sun_color: lin(0xffe6bf),
            sun_intensity: 3.8,
            fog_color: lin(0xecd2a4),
            fog_density: 0.008,
            clouds: 0.1,
            ..base
        },
        "snow" => Environment {
            sky_zenith: lin(0x7fa6d6),
            sky_horizon: lin(0xe6eef7),
            ground: lin(0xf2f6fa),
            sun_color: lin(0xfff5ea),
            sun_intensity: 2.6,
            ambient: 0.75,
            fog_color: lin(0xdfe8f2),
            fog_density: 0.012,
            ..base
        },
        "space" => Environment {
            sky_zenith: lin(0x02030a),
            sky_horizon: lin(0x0c1030),
            ground: lin(0x101018),
            sun_color: lin(0xffffff),
            sun_intensity: 3.5,
            ambient: 0.25,
            fog_density: 0.0,
            stars: 1.0,
            clouds: 0.0,
            bloom: 0.7,
            deep_space: true,
            ..base
        },
        "cave" => Environment {
            sky_zenith: lin(0x0b0a10),
            sky_horizon: lin(0x1b1720),
            ground: lin(0x2a2420),
            sun_intensity: 0.4,
            ambient: 0.3,
            fog_color: lin(0x15121a),
            fog_density: 0.03,
            clouds: 0.0,
            bloom: 0.7,
            ..base
        },
        _ => return None,
    };
    Some(e)
}

pub const NAMED_COLORS: &[(&str, &str)] = &[
    ("red", "#e5484d"),
    ("crimson", "#c62f3e"),
    ("orange", "#f76b15"),
    ("amber", "#ffb224"),
    ("yellow", "#ffe629"),
    ("gold", "#f5c242"),
    ("lime", "#99d52a"),
    ("grass", "#5fae4b"),
    ("green", "#30a46c"),
    ("forest", "#2f6e3b"),
    ("mint", "#3dd6b0"),
    ("teal", "#12a594"),
    ("cyan", "#00a2c7"),
    ("sky", "#7ccdf2"),
    ("blue", "#0090ff"),
    ("navy", "#1f3a8a"),
    ("indigo", "#3e63dd"),
    ("violet", "#6e56cf"),
    ("purple", "#8e4ec6"),
    ("plum", "#ab4aba"),
    ("pink", "#e93d82"),
    ("rose", "#f2667e"),
    ("brown", "#8d5a36"),
    ("wood", "#a8744f"),
    ("sand", "#e2c58f"),
    ("stone", "#8b8d98"),
    ("slate", "#5b6170"),
    ("charcoal", "#2b2d33"),
    ("black", "#141414"),
    ("white", "#f4f4f2"),
    ("snow", "#fbfcff"),
    ("cream", "#f6eed9"),
    ("water", "#2a9bb5"),
    ("lava", "#ff5a1f"),
];

pub fn named_color(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    NAMED_COLORS.iter().find(|(k, _)| *k == n).map(|(_, v)| *v)
}
