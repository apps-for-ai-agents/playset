use playset_scene::AudioCmd;

pub struct Mixer {
    pub sample_rate: u32,
}

impl Mixer {
    pub fn new(sample_rate: u32) -> Self {
        Mixer { sample_rate }
    }
    pub fn sfx_names() -> &'static [&'static str] {
        &[]
    }
    pub fn music_styles() -> &'static [&'static str] {
        &[]
    }
    pub fn handle(&mut self, _cmd: &AudioCmd) {}
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
    }
}
