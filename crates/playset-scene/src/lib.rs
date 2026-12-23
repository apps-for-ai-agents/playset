use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};

pub mod presets;

pub type MeshId = u32;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub mat: [f32; 4],
}

impl Vertex {
    pub fn new(pos: [f32; 3], normal: [f32; 3], color: [f32; 4]) -> Self {
        Vertex { pos, normal, color, mat: [0.8, 0.0, 0.0, 1.0] }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for v in &self.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(v.pos[i]);
                hi[i] = hi[i].max(v.pos[i]);
            }
        }
        if self.vertices.is_empty() {
            ([0.0; 3], [0.0; 3])
        } else {
            (lo, hi)
        }
    }
}

pub mod flags {
    pub const CAST_SHADOW: u32 = 1;
    pub const RECEIVE_SHADOW: u32 = 2;
    pub const UNLIT: u32 = 4;
    pub const OUTLINE: u32 = 8;
    pub const WIND: u32 = 16;
    pub const WATER: u32 = 32;
    pub const FLAT: u32 = 64;
    pub const GLASS: u32 = 128;
    pub const FADE: u32 = 256;
    pub const DEFAULT: u32 = CAST_SHADOW | RECEIVE_SHADOW;
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Instance {
    pub mesh: MeshId,
    pub model: [[f32; 4]; 4],
    pub tint: [f32; 4],
    pub emissive: f32,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub ortho_height: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            eye: [0.0, 6.0, 12.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_y: 50f32.to_radians(),
            near: 0.1,
            far: 500.0,
            ortho_height: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Environment {
    pub sky_zenith: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub ground: [f32; 3],
    pub sun_dir: [f32; 3],
    pub sun_color: [f32; 3],
    pub sun_intensity: f32,
    pub ambient: f32,
    pub fog_color: [f32; 3],
    pub fog_density: f32,
    pub fog_start: f32,
    pub fog_height_falloff: f32,
    pub clouds: f32,
    pub stars: f32,
    pub exposure: f32,
    pub bloom: f32,
    pub bloom_threshold: f32,
    pub saturation: f32,
    pub contrast: f32,
    pub vignette: f32,
    pub ao: f32,
    pub shadow_distance: f32,
    pub outline: f32,
    pub toon: f32,
    pub water_level: Option<f32>,
    pub water_color: [f32; 3],
    #[serde(default)]
    pub open_below: bool,
    #[serde(default)]
    pub deep_space: bool,
}

impl Default for Environment {
    fn default() -> Self {
        presets::environment("day").unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PointLight {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

pub mod shapes {
    pub const SOFT: u8 = 0;
    pub const CUBE: u8 = 1;
    pub const SHARD: u8 = 2;
    pub const STREAK: u8 = 3;
    pub const RING: u8 = 4;
    pub const SMOKE: u8 = 5;
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Particle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub size: f32,
    pub rot: f32,
    pub color: [f32; 4],
    pub emissive: f32,
    pub shape: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    #[default]
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HudItem {
    Text { text: String, anchor: Anchor, offset: [f32; 2], size: f32, color: [f32; 4], shadow: bool, align: Anchor },
    Rect { anchor: Anchor, offset: [f32; 2], size: [f32; 2], color: [f32; 4], radius: f32 },
    Bar { anchor: Anchor, offset: [f32; 2], size: [f32; 2], value: f32, color: [f32; 4], back: [f32; 4], radius: f32 },
    WorldText { pos: [f32; 3], text: String, size: f32, color: [f32; 4] },
    WorldBar { pos: [f32; 3], width: f32, value: f32, color: [f32; 4] },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub camera: Camera,
    pub env: Environment,
    pub instances: Vec<Instance>,
    pub lights: Vec<PointLight>,
    pub particles: Vec<Particle>,
    pub hud: Vec<HudItem>,
    pub time: f32,
    pub fade: [f32; 4],
}

impl Default for Frame {
    fn default() -> Self {
        Frame {
            camera: Camera::default(),
            env: Environment::default(),
            instances: Vec::new(),
            lights: Vec::new(),
            particles: Vec::new(),
            hud: Vec::new(),
            time: 0.0,
            fade: [0.0; 4],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub move_dir: [f32; 2],
    pub aim: [f32; 2],
    pub aim_active: bool,
    pub jump: bool,
    pub fire: bool,
    pub action: bool,
    pub alt: bool,
    pub pause: bool,
    pub pointer: Option<[f32; 2]>,
    pub pointer_down: bool,
    pub keys: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AudioCmd {
    Sfx { name: String, volume: f32, pitch: f32, pan: f32 },
    Music { style: String, bpm: f32, key: String, seed: u64 },
    MusicIntensity(f32),
    StopMusic,
    LoopStart { id: u32, name: String, volume: f32, pitch: f32 },
    LoopSet { id: u32, volume: f32, pitch: f32 },
    LoopStop { id: u32 },
    Master(f32),
}

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn parse_color(s: &str) -> Option<[f32; 3]> {
    let s = s.trim();
    let hex = s.strip_prefix('#').map(|h| h.to_string()).or_else(|| presets::named_color(s).map(|h| h.trim_start_matches('#').to_string()))?;
    let h = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex
    };
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(&h, 16).ok()?;
    let r = ((v >> 16) & 255) as f32 / 255.0;
    let g = ((v >> 8) & 255) as f32 / 255.0;
    let b = (v & 255) as f32 / 255.0;
    Some([srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b)])
}
