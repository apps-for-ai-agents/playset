use crate::mixer::Mixer;
use crate::rng::Rng;
use playset_scene::AudioCmd;

pub fn render_timeline(sample_rate: u32, seconds: f32, cmds: &[(f32, AudioCmd)]) -> Vec<f32> {
    let mut m = Mixer::new(sample_rate);
    render_with(&mut m, seconds, cmds)
}

pub fn render_with(m: &mut Mixer, seconds: f32, cmds: &[(f32, AudioCmd)]) -> Vec<f32> {
    let sr = m.sample_rate as f64;
    let frames = (seconds.max(0.0) as f64 * sr).round() as usize;
    let mut order: Vec<usize> = (0..cmds.len()).collect();
    order.sort_by(|&a, &b| cmds[a].0.partial_cmp(&cmds[b].0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = vec![0f32; frames * 2];
    let mut pos = 0usize;
    for &i in &order {
        let (t, ref c) = cmds[i];
        let at = ((t.max(0.0) as f64 * sr).round() as usize).min(frames);
        if at > pos {
            m.render(&mut out[pos * 2..at * 2]);
            pos = at;
        }
        m.handle(c);
    }
    if pos < frames {
        m.render(&mut out[pos * 2..]);
    }
    out
}

pub fn wav_bytes(samples: &[f32], sample_rate: u32, channels: u16) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&channels.to_le_bytes());
    v.extend_from_slice(&sample_rate.to_le_bytes());
    v.extend_from_slice(&(sample_rate * channels as u32 * 2).to_le_bytes());
    v.extend_from_slice(&(channels * 2).to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    let mut r = Rng::new(0xD17E);
    for &s in samples {
        let d = (r.f32() - r.f32()) / 32768.0;
        let x = ((s + d).clamp(-1.0, 1.0) * 32767.0).round() as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

pub fn render_wav(sample_rate: u32, seconds: f32, cmds: &[(f32, AudioCmd)]) -> Vec<u8> {
    wav_bytes(&render_timeline(sample_rate, seconds, cmds), sample_rate, 2)
}
