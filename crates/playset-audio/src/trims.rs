pub fn sfx(name: &str) -> f32 {
    SFX.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)
}

pub fn ambient(name: &str) -> f32 {
    AMBIENT.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)
}

pub fn music(name: &str) -> f32 {
    MUSIC.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)
}

static SFX: &[(&str, f32)] = &[];
static AMBIENT: &[(&str, f32)] = &[];
static MUSIC: &[(&str, f32)] = &[];
