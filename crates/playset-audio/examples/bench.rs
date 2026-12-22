use playset_audio::sfx::SFX;
use playset_audio::{AudioCmd, Mixer};
use std::time::Instant;

fn run(label: &str, style: &str, sfx_every: f32, loops: usize, secs: f32) {
    let sr = 48000u32;
    let mut m = Mixer::new(sr);
    m.handle(&AudioCmd::MusicIntensity(1.0));
    m.handle(&AudioCmd::Music { style: style.into(), bpm: 0.0, key: String::new(), seed: 1 });
    for k in 0..loops {
        m.handle(&AudioCmd::LoopStart { id: k as u32, name: Mixer::loop_names()[k].into(), volume: 0.7, pitch: 1.4 });
    }
    let mut r = playset_audio::rng::Rng::new(2);
    let block = 128usize;
    let mut buf = vec![0f32; block * 2];
    let frames = (secs * sr as f32) as usize;
    let mut next = 0.0f32;
    let mut worst = 0.0f64;
    let t0 = Instant::now();
    let mut done = 0;
    while done < frames {
        let t = done as f32 / sr as f32;
        while sfx_every > 0.0 && t >= next {
            let d = &SFX[r.below(SFX.len())];
            m.handle(&AudioCmd::Sfx { name: d.name.into(), volume: 1.0, pitch: r.range(0.8, 1.2), pan: r.bi() });
            next += sfx_every;
        }
        let b = Instant::now();
        m.render(&mut buf);
        worst = worst.max(b.elapsed().as_secs_f64());
        done += block;
    }
    let el = t0.elapsed().as_secs_f64();
    let budget = block as f64 / sr as f64;
    println!(
        "{label:<34} {:>6.1}x real time, {:>5.2}% of one core, worst 128-frame block {:.3} ms of {:.3} ms, sfx voices max {}, music voices max {}",
        secs as f64 / el,
        100.0 * el / secs as f64,
        worst * 1000.0,
        budget * 1000.0,
        m.stats.max_sfx_voices,
        m.stats.max_music_voices
    );
}

fn main() {
    run("music boss only", "boss", 0.0, 0, 30.0);
    run("music lofi only", "lofi", 0.0, 0, 30.0);
    run("racing + engine + skid + 4 sfx/s", "racing", 0.25, 2, 30.0);
    run("upbeat + 3 loops + 10 sfx/s", "upbeat", 0.1, 3, 30.0);
    run("stress: epic + 6 loops + 40 sfx/s", "epic", 0.025, 6, 30.0);
}
