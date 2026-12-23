use playset_audio::analysis as an;
use playset_audio::music::{self, compose, STYLES};
use playset_audio::offline::render_with;
use playset_audio::sfx::{self, SFX};
use playset_audio::{text, AudioCmd, Mixer};

const SR: u32 = 48000;

fn sfx(name: &str) -> AudioCmd {
    AudioCmd::Sfx { name: name.to_string(), volume: 1.0, pitch: 1.0, pan: 0.0 }
}

fn render_one(name: &str, seed: u64) -> (Vec<f32>, Mixer) {
    let mut m = Mixer::new(SR);
    m.set_seed(seed);
    let i = sfx::index(name).unwrap();
    let mut r = playset_audio::rng::Rng::new(1);
    let len = (SFX[i].build)(&mut r).length() + 0.8;
    let o = render_with(&mut m, len, &[(0.02, sfx(name))]);
    (o, m)
}

#[test]
fn catalogue_covers_the_brief() {
    let need = [
        "jump", "double_jump", "land", "step", "coin", "gem", "pickup", "powerup", "heal", "hit", "hurt", "death", "explosion", "small_explosion", "laser", "shoot", "shotgun", "click", "select", "back", "win", "lose", "whoosh", "dash", "splash", "bounce", "boing", "boost", "countdown", "go", "alarm", "magic", "door", "chest", "build", "place", "harvest", "water_pour", "plant", "swing", "bow", "cannon", "enemy_die", "level_up", "ui_hover",
    ];
    for n in need {
        assert!(Mixer::sfx_names().contains(&n), "missing sfx {n}");
    }
    assert!(Mixer::sfx_names().len() >= 40);
    for n in ["engine", "skid", "wind", "birds", "crickets", "waves", "fire"] {
        assert!(Mixer::loop_names().contains(&n), "missing loop {n}");
    }
    for n in ["upbeat", "chiptune", "cozy", "lofi", "racing", "tense", "epic", "spooky", "boss", "calm", "win", "lose"] {
        assert!(Mixer::music_styles().contains(&n), "missing style {n}");
    }
}

#[test]
fn every_sfx_is_clean_and_on_target() {
    let mut fails = Vec::new();
    for d in SFX {
        let mut ls = Vec::new();
        for s in 0..3 {
            let (o, m) = render_one(d.name, 40 + s);
            ls.push(an::momentary_max(&o, SR));
            if m.stats.clipped > 0 {
                fails.push(format!("{} clipped", d.name));
            }
            if an::peak(&o) > 0.892 {
                fails.push(format!("{} peak {:.3}", d.name, an::peak(&o)));
            }
            if an::active_dc(&o).abs() > 0.003 {
                fails.push(format!("{} dc {:.4}", d.name, an::active_dc(&o)));
            }
            let edge = m.stats.max_voice_start.max(m.stats.max_voice_end);
            if edge > 1e-3 {
                fails.push(format!("{} voice edge {edge:.2e}", d.name));
            }
            let c = an::silence_clicks(&o, SR);
            if c.count > 0 && d.cat != sfx::Cat::Ui {
                fails.push(format!("{} silence clicks {} worst {:.3} at {:.3}s", d.name, c.count, c.worst, c.worst_at));
            }
        }
        let p: f64 = ls.iter().map(|&x| 10f64.powf(x as f64 / 10.0)).sum::<f64>() / ls.len() as f64;
        let l = (10.0 * p.log10()) as f32;
        if (l - d.cat.target_lufs()).abs() > 2.0 {
            fails.push(format!("{} loudness {:.1} vs target {:.0}", d.name, l, d.cat.target_lufs()));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn repeats_vary_but_stay_the_same_sound() {
    for name in ["coin", "step", "hit", "laser", "jump", "explosion"] {
        let mut m = Mixer::new(SR);
        m.set_seed(9);
        let o = render_with(&mut m, 3.0, &[(0.0, sfx(name)), (1.5, sfx(name))]);
        let half = (1.5 * SR as f32) as usize * 2;
        let a = &o[..half];
        let b = &o[half..half * 2];
        let diff: f32 = a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / a.len() as f32;
        assert!(diff > 1e-5, "{name} repeats are identical");
        let ca = an::centroid(&an::stft(&an::mono(a), SR, 2048, 512));
        let cb = an::centroid(&an::stft(&an::mono(b), SR, 2048, 512));
        assert!((ca / cb - 1.0).abs() < 0.35, "{name} variation too wide: centroid {ca:.0} vs {cb:.0}");
    }
}

#[test]
fn deterministic_with_same_seed() {
    let run = || {
        let mut m = Mixer::new(SR);
        m.set_seed(77);
        render_with(&mut m, 4.0, &[(0.0, AudioCmd::Music { style: "chiptune".into(), bpm: 0.0, key: String::new(), seed: 3 }), (0.5, sfx("explosion")), (1.0, sfx("coin"))])
    };
    assert_eq!(run(), run());
}

fn track(name: &str) -> Vec<(f32, f32)> {
    let (o, _) = render_one(name, 5);
    let sp = an::stft(&an::mono(&o), SR, 2048, 256);
    let t = an::peak_track(&sp, 60.0, 12000.0);
    let mx = t.iter().fold(0.0f32, |a, x| a.max(x.1));
    t.into_iter().filter(|(_, m)| *m > mx * 0.03).collect()
}

#[test]
fn presets_have_the_right_shape() {
    let t = track("coin");
    let early = t[1].0;
    let late = t[t.len() / 2].0;
    let st = 12.0 * (late / early).log2();
    assert!((st - 5.0).abs() < 1.0, "coin should step up a fourth, got {st:.2} semitones ({early:.0} -> {late:.0})");
    let t = track("laser");
    let low = t.iter().take(t.len() * 2 / 3).map(|x| x.0).fold(f32::MAX, f32::min);
    assert!(t[1].0 > low * 2.0, "laser should fall: {:?}", (t[1].0, low));
    let t = track("jump");
    let lo = t[1].0;
    let hi = t.iter().take(t.len() * 2 / 3).map(|x| x.0).fold(0.0, f32::max);
    assert!(hi > lo * 1.6, "jump should rise: {lo:.0} -> {hi:.0}");
    let t = track("death");
    assert!(t[2].0 > t[t.len() - 3].0 * 3.0, "death should fall over octaves");
    let (o, _) = render_one("explosion", 5);
    let sp = an::stft(&an::mono(&o), SR, 2048, 512);
    assert!(an::band_fraction(&sp, 20.0, 250.0) > 0.3, "explosion needs a low end");
    assert!(an::flatness(&sp, 200.0, 8000.0) > 0.02, "explosion should be noise");
    assert!(an::duration_above(&o, SR, -40.0) > 0.8);
    for short in ["click", "tick", "ui_hover"] {
        let (o, _) = render_one(short, 5);
        assert!(an::duration_above(&o, SR, -30.0) < 0.06, "{short} should be short");
    }
    for long in ["win", "lose", "level_up"] {
        let (o, _) = render_one(long, 5);
        assert!(an::duration_above(&o, SR, -40.0) > 1.0, "{long} should be long");
    }
    let (o, _) = render_one("gem", 5);
    assert!(an::centroid(&an::stft(&an::mono(&o), SR, 2048, 512)) > 2500.0, "gem should sparkle");
    let (o, _) = render_one("whoosh", 5);
    let sp = an::stft(&an::mono(&o), SR, 2048, 512);
    assert!(an::flatness(&sp, 200.0, 8000.0) > 0.01 && an::band_fraction(&sp, 20.0, 250.0) < 0.15, "whoosh is band noise");
}

#[test]
fn engine_pitch_follows_speed() {
    let f = |p: f32| {
        let mut m = Mixer::new(SR);
        let o = render_with(&mut m, 2.0, &[(0.0, AudioCmd::LoopStart { id: 1, name: "engine".into(), volume: 1.0, pitch: p })]);
        let tail = &o[o.len() / 2..];
        let sp = an::stft(&an::mono(tail), SR, 8192, 4096);
        let t = an::peak_track(&sp, 20.0, 400.0);
        t[t.len() / 2].0
    };
    let a = f(1.0);
    let b = f(2.0);
    assert!((b / a - 2.0).abs() < 0.25, "engine fundamental {a:.1} Hz at 1x, {b:.1} Hz at 2x");
}

#[test]
fn loops_are_clean() {
    for name in Mixer::loop_names() {
        let mut m = Mixer::new(SR);
        let o = render_with(&mut m, 6.0, &[(0.0, AudioCmd::LoopStart { id: 1, name: name.to_string(), volume: 1.0, pitch: 1.0 }), (4.0, AudioCmd::LoopStop { id: 1 })]);
        assert_eq!(m.stats.clipped, 0, "{name}");
        assert!(an::active_dc(&o).abs() < 0.003, "{name} dc {}", an::active_dc(&o));
        assert_eq!(an::silence_clicks(&o, SR).count, 0, "{name} clicks");
        let tail = &o[(5.0 * SR as f32) as usize * 2..];
        assert!(an::peak(tail) < 0.05, "{name} did not stop");
    }
}

#[test]
fn music_is_in_key_and_structured() {
    for (si, st) in STYLES.iter().enumerate() {
        for seed in 0..4u64 {
            let song = compose(si, None, 0.0, seed);
            let key = song.key;
            let mut scale = [false; 12];
            for &s in st.scale {
                scale[((key + s).rem_euclid(12)) as usize] = true;
            }
            let pads: Vec<_> = song.notes.iter().filter(|n| n.track == music::PAD).collect();
            let mut outside = 0;
            let mut total = 0;
            for n in song.notes.iter().filter(|n| n.track == music::LEAD || n.track == music::ARP || n.track == music::COUNTER) {
                total += 1;
                let pc = (n.midi.round() as i32).rem_euclid(12);
                let in_chord = pads.iter().any(|p| p.at <= n.at + 0.5 && n.at < p.at + p.len as f64 * 0.999 && (p.midi.round() as i32).rem_euclid(12) == pc);
                if !scale[pc as usize] && !in_chord {
                    outside += 1;
                }
            }
            assert!(total > 20, "{} seed {seed}: too few notes", st.name);
            assert!((outside as f32) / (total as f32) < 0.03, "{} seed {seed}: {outside}/{total} melodic notes outside both scale and chord", st.name);
            let lead: Vec<_> = song.notes.iter().filter(|n| n.track == music::LEAD).collect();
            assert!(lead.len() >= 8, "{} has no melody", st.name);
            let ph = (st.bar * 2) as f64;
            let rhythm = |k: f64| -> Vec<i64> { lead.iter().filter(|n| n.at >= k * ph - 0.5 && n.at < (k + 1.0) * ph - 0.5).map(|n| ((n.at - k * ph) * 2.0).round() as i64).collect() };
            let a = rhythm(0.0);
            let a2 = rhythm(if st.mel.sparse { 6.0 } else { 3.0 });
            let shared = a.iter().filter(|x| a2.iter().any(|y| (*y - **x).abs() <= 1)).count();
            assert!(!a.is_empty() && shared * 2 >= a.len(), "{} seed {seed}: phrase A does not return ({a:?} vs {a2:?})", st.name);
            let mut onsets: Vec<f64> = pads.iter().map(|p| p.at).collect();
            onsets.sort_by(|x, y| x.partial_cmp(y).unwrap());
            onsets.dedup_by(|x, y| (*x - *y).abs() < 0.75);
            let chord = |t: f64| -> Vec<i32> {
                let mut v: Vec<i32> = pads.iter().filter(|p| (p.at - t).abs() < 0.75).map(|p| p.midi.round() as i32).collect();
                v.sort();
                v.dedup();
                v
            };
            let mut moves = 0.0f32;
            let mut voices = 0usize;
            for w in onsets.windows(2) {
                let (x, y) = (chord(w[0]), chord(w[1]));
                if x.len() == y.len() && x.len() >= 3 {
                    moves += x.iter().zip(&y).map(|(a, b)| (a - b).abs() as f32).sum::<f32>();
                    voices += x.len();
                }
            }
            if voices > 0 {
                let avg = moves / voices as f32;
                assert!(avg < 3.0, "{} seed {seed}: pad voices move {avg:.2} semitones on average", st.name);
            }
        }
        let a = compose(si, None, 0.0, 1);
        let b = compose(si, None, 0.0, 2);
        let same = a.notes.len() == b.notes.len() && a.notes.iter().zip(&b.notes).all(|(x, y)| x.midi == y.midi && x.at == y.at);
        assert!(!same, "{}: seeds give the same song", st.name);
    }
}

#[test]
fn music_loops_seamlessly_and_layers_by_intensity() {
    for st in Mixer::music_styles() {
        let si = music::style_index(st).unwrap();
        if si >= STYLES.len() {
            continue;
        }
        let p = music::MusicPlayer::new(si, None, 0.0, 7, SR as f32, 0.8, 1.0);
        let ls = p.loop_secs();
        let mut m = Mixer::new(SR);
        let o = render_with(&mut m, ls + 2.0, &[(0.0, AudioCmd::Music { style: st.to_string(), bpm: 0.0, key: String::new(), seed: 7 })]);
        assert_eq!(m.stats.clipped, 0, "{st}");
        let i = (ls * SR as f32).round() as usize * 2;
        let seam = (o[i] - o[i - 2]).abs().max((o[i + 1] - o[i - 1]).abs());
        let q = an::step_quantile(&o, 0.9999);
        assert!(seam <= q * 1.5 + 1e-4, "{st}: seam step {seam:.4} vs p99.99 {q:.4}");
        assert!(m.stats.max_voice_start.max(m.stats.max_voice_end) < 1e-3, "{st} voice edges");
        let lv = |x: f32| {
            let mut m = Mixer::new(SR);
            let o = render_with(&mut m, 16.0, &[(0.0, AudioCmd::MusicIntensity(x)), (0.0, AudioCmd::Music { style: st.to_string(), bpm: 0.0, key: String::new(), seed: 7 })]);
            an::integrated(&o, SR)
        };
        let (l0, l1) = (lv(0.0), lv(1.0));
        assert!(l1 - l0 > 2.0, "{st}: intensity 0 {l0:.1} vs 1 {l1:.1}");
    }
}

#[test]
fn crossfade_and_stingers_are_clean() {
    let mut m = Mixer::new(SR);
    let cmds = vec![
        (0.0, AudioCmd::Music { style: "upbeat".into(), bpm: 0.0, key: String::new(), seed: 1 }),
        (3.0, AudioCmd::Music { style: "boss".into(), bpm: 0.0, key: String::new(), seed: 1 }),
        (3.1, AudioCmd::Music { style: "boss".into(), bpm: 0.0, key: String::new(), seed: 1 }),
        (6.0, AudioCmd::Music { style: "win".into(), bpm: 0.0, key: String::new(), seed: 1 }),
        (10.0, AudioCmd::Music { style: "calm".into(), bpm: 0.0, key: String::new(), seed: 1 }),
        (13.0, AudioCmd::StopMusic),
    ];
    let o = render_with(&mut m, 16.0, &cmds);
    assert_eq!(m.stats.clipped, 0);
    assert!(m.stats.max_voice_start.max(m.stats.max_voice_end) < 1e-3);
    let tail = &o[(15.5 * SR as f32) as usize * 2..];
    assert!(an::peak(tail) < 0.02, "music did not stop: {}", an::peak(tail));
}

#[test]
fn stress_never_clips() {
    let mut m = Mixer::new(SR);
    let mut cmds = vec![(0.0, AudioCmd::Music { style: "racing".into(), bpm: 0.0, key: String::new(), seed: 2 }), (0.0, AudioCmd::Master(1.6))];
    let mut r = playset_audio::rng::Rng::new(3);
    for i in 0..600 {
        let d = &SFX[r.below(SFX.len())];
        cmds.push((0.2 + i as f32 * 0.008, AudioCmd::Sfx { name: d.name.into(), volume: r.range(0.5, 2.0), pitch: r.range(0.6, 1.6), pan: r.bi() }));
    }
    for k in 0..6u32 {
        cmds.push((0.1 * k as f32, AudioCmd::LoopStart { id: k, name: Mixer::loop_names()[k as usize].into(), volume: 1.0, pitch: 1.5 }));
    }
    let o = render_with(&mut m, 8.0, &cmds);
    assert_eq!(m.stats.clipped, 0);
    assert!(an::peak(&o) <= 0.8913 + 1e-4, "peak {}", an::peak(&o));
    assert!(m.stats.max_sfx_voices <= playset_audio::mixer::SFX_POOL);
    assert!(m.stats.max_voice_end < 5e-3, "stolen voices must fade, edge {}", m.stats.max_voice_end);
    assert!(an::active_dc(&o).abs() < 0.003);
}

#[test]
fn limiter_is_brickwall() {
    let mut l = playset_audio::dsp::Limiter::new(48000.0);
    let mut r = playset_audio::rng::Rng::new(1);
    let mut mx = 0.0f32;
    for i in 0..200000 {
        let g = if (i / 5000) % 2 == 0 { 8.0 } else { 0.2 };
        let (a, b) = l.tick(r.bi() * g, r.bi() * g);
        mx = mx.max(a.abs()).max(b.abs());
    }
    assert!(mx <= l.ceiling + 1e-6, "limiter let {mx} through");
}

#[test]
fn text_protocol_round_trips() {
    let cmds = vec![
        AudioCmd::Sfx { name: "coin".into(), volume: 0.5, pitch: 1.25, pan: -0.5 },
        AudioCmd::Music { style: "lofi".into(), bpm: 82.0, key: "F#".into(), seed: 12345678901 },
        AudioCmd::Music { style: "calm".into(), bpm: 0.0, key: String::new(), seed: 0 },
        AudioCmd::MusicIntensity(0.3),
        AudioCmd::StopMusic,
        AudioCmd::LoopStart { id: 7, name: "engine".into(), volume: 0.8, pitch: 1.7 },
        AudioCmd::LoopSet { id: 7, volume: 0.2, pitch: 2.5 },
        AudioCmd::LoopStop { id: 7 },
        AudioCmd::Master(0.9),
    ];
    assert_eq!(text::parse_all(&text::encode_all(&cmds)), cmds);
}

#[test]
fn ring_moves_commands_between_threads() {
    let (mut tx, mut rx) = playset_audio::ring::ring::<AudioCmd>(64);
    let h = std::thread::spawn(move || {
        let mut got = 0;
        while got < 10000 {
            if let Some(AudioCmd::MusicIntensity(x)) = rx.pop() {
                assert_eq!(x, got as f32);
                got += 1;
            }
        }
        got
    });
    let mut i = 0;
    while i < 10000 {
        if tx.push(AudioCmd::MusicIntensity(i as f32)).is_ok() {
            i += 1;
        }
    }
    assert_eq!(h.join().unwrap(), 10000);
}

#[test]
fn planar_matches_interleaved() {
    let cmds = [(0.0, sfx("coin")), (0.0, AudioCmd::Music { style: "cozy".into(), bpm: 0.0, key: String::new(), seed: 1 })];
    let mut a = Mixer::new(SR);
    let o = render_with(&mut a, 1.0, &cmds);
    let mut b = Mixer::new(SR);
    for (_, c) in &cmds {
        b.handle(c);
    }
    let n = SR as usize;
    let mut l = vec![0f32; n];
    let mut r = vec![0f32; n];
    for k in 0..n / 128 + 1 {
        let s = k * 128;
        let e = (s + 128).min(n);
        if s < e {
            let (ls, rs) = (&mut l[s..e], &mut r[s..e]);
            b.render_planar(ls, rs);
        }
    }
    for i in 0..n {
        assert_eq!(o[i * 2], l[i]);
        assert_eq!(o[i * 2 + 1], r[i]);
    }
}
