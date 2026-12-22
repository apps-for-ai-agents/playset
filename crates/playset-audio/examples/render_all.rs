use playset_audio::analysis as an;
use playset_audio::ambient::{self, Kind};
use playset_audio::music;
use playset_audio::offline::{render_with, wav_bytes};
use playset_audio::sfx::SFX;
use playset_audio::{AudioCmd, Mixer};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const SR: u32 = 48000;

static MIXES: std::sync::OnceLock<Vec<(String, [f32; music::NT])>> = std::sync::OnceLock::new();

fn mixer() -> Mixer {
    let mut m = Mixer::new(SR);
    if let Some(v) = MIXES.get() {
        for (n, mx) in v {
            m.set_mix(n, *mx);
        }
    }
    m
}

fn sfx_cmd(name: &str) -> AudioCmd {
    AudioCmd::Sfx { name: name.to_string(), volume: 1.0, pitch: 1.0, pan: 0.0 }
}

fn music_cmd(style: &str, seed: u64) -> AudioCmd {
    AudioCmd::Music { style: style.to_string(), bpm: 0.0, key: String::new(), seed }
}

static WAV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

fn write_wav(path: &Path, bytes: Vec<u8>) {
    if *WAV.get().unwrap_or(&false) {
        fs::write(path, bytes).unwrap();
    }
}

fn write_png(path: &Path, img: &an::Image) {
    let f = fs::File::create(path).unwrap();
    let w = std::io::BufWriter::new(f);
    let mut e = png::Encoder::new(w, img.w as u32, img.h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut wr = e.write_header().unwrap();
    wr.write_image_data(&img.rgb).unwrap();
}

fn sfx_len(name: &str) -> f32 {
    let i = playset_audio::sfx::index(name).unwrap();
    let mut r = playset_audio::rng::Rng::new(1);
    (SFX[i].build)(&mut r).length()
}

fn render_sfx(name: &str, seed: u64, trims: &[(u8, String, f32)]) -> (Vec<f32>, Mixer) {
    let mut m = mixer();
    m.set_seed(seed);
    for (k, n, d) in trims {
        m.set_trim(*k, n, *d);
    }
    let len = sfx_len(name) + 0.9;
    let out = render_with(&mut m, len, &[(0.02, sfx_cmd(name))]);
    (out, m)
}

fn loop_cmds(k: Kind, secs: f32) -> Vec<(f32, AudioCmd)> {
    let name = ambient::kind_name(k).to_string();
    let mut c = vec![(0.0, AudioCmd::LoopStart { id: 1, name, volume: 1.0, pitch: 1.0 })];
    if k == Kind::Engine {
        let steps = 40;
        for i in 0..=steps {
            let t = 1.0 + (secs - 3.0) * i as f32 / steps as f32;
            let x = i as f32 / steps as f32;
            let p = 1.0 + 2.0 * (x * std::f32::consts::PI).sin();
            c.push((t, AudioCmd::LoopSet { id: 1, volume: 0.6 + 0.4 * x, pitch: p }));
        }
    }
    c.push((secs - 0.5, AudioCmd::LoopStop { id: 1 }));
    c
}

fn render_loop(k: Kind, secs: f32, trims: &[(u8, String, f32)]) -> (Vec<f32>, Mixer) {
    let mut m = mixer();
    for (kk, n, d) in trims {
        m.set_trim(*kk, n, *d);
    }
    let out = render_with(&mut m, secs, &loop_cmds(k, secs));
    (out, m)
}

fn render_music(style: &str, seed: u64, secs: f32, intensity: f32, trims: &[(u8, String, f32)]) -> (Vec<f32>, Mixer) {
    let mut m = mixer();
    for (kk, n, d) in trims {
        m.set_trim(*kk, n, *d);
    }
    let out = render_with(&mut m, secs, &[(0.0, AudioCmd::MusicIntensity(intensity)), (0.0, music_cmd(style, seed))]);
    (out, m)
}

fn role_target(style: &str, t: usize) -> f32 {
    let base = [-6.0, -13.0, -8.0, -10.0, -13.0, -9.0, -11.0, -18.0, -20.0, -19.0, -17.0, -13.0];
    let o: &[(usize, f32)] = match style {
        "calm" => &[(0, -7.0), (3, -6.0), (2, -10.0), (4, -10.0), (5, -18.0), (9, -20.0)],
        "tense" => &[(3, -6.0), (0, -9.0), (4, -10.0), (11, -11.0), (5, -8.0)],
        "spooky" => &[(0, -6.0), (3, -9.0), (4, -10.0), (2, -10.0), (5, -12.0), (9, -16.0)],
        "epic" => &[(5, -7.0), (11, -10.0), (3, -9.0), (1, -11.0)],
        "lofi" => &[(5, -8.0), (6, -10.0), (3, -8.0), (0, -7.0)],
        "cozy" => &[(3, -9.0), (4, -12.0), (6, -15.0), (9, -18.0), (5, -12.0)],
        "chiptune" => &[(2, -9.0), (5, -12.0), (6, -12.0), (4, -12.0)],
        _ => &[],
    };
    o.iter().find(|(i, _)| *i == t).map(|(_, v)| *v).unwrap_or(base[t])
}

fn stem_lufs(style: &str, mix: [f32; music::NT], mask: u32) -> f32 {
    let mut m = mixer();
    m.set_mix(style, mix);
    m.handle(&AudioCmd::MusicIntensity(1.0));
    m.handle(&music_cmd(style, 7));
    if mask != 0 {
        m.music_solo(mask);
    }
    let o = render_with(&mut m, 32.0, &[]);
    an::integrated(&o, SR)
}

fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let chunk = items.len().div_ceil(8).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = items.chunks(chunk).map(|c| sc.spawn(|| c.iter().map(&f).collect::<Vec<R>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

fn zero_mean(st: &music::Style, mix: &mut [f32; music::NT]) {
    let act: Vec<usize> = (0..music::NT).filter(|&t| st.levels[t] > -59.0 && st.thresholds[t] <= 1.0).collect();
    if act.is_empty() {
        return;
    }
    let m = act.iter().map(|&t| mix[t]).sum::<f32>() / act.len() as f32;
    for &t in &act {
        mix[t] -= m;
    }
}

fn balance_style(st: &music::Style) -> (String, [f32; music::NT]) {
    let mut mix = playset_audio::trims::mix(st.name);
    zero_mean(st, &mut mix);
    for pass in 0..5 {
        let full = stem_lufs(st.name, mix, 0);
        let mut worst = 0.0f32;
        for t in 0..music::NT {
            if st.levels[t] <= -59.0 || st.thresholds[t] > 1.0 {
                continue;
            }
            let l = stem_lufs(st.name, mix, 1 << t);
            if l <= -69.0 {
                continue;
            }
            let d = (role_target(st.name, t) - (l - full)).clamp(-18.0, 18.0);
            worst = worst.max(d.abs());
            mix[t] += d * 0.85;
        }
        zero_mean(st, &mut mix);
        eprintln!("balance {} pass {pass}: worst {worst:.1} LU", st.name);
        if worst < 1.0 {
            break;
        }
    }
    (st.name.to_string(), mix)
}

fn balance() -> Vec<(String, [f32; music::NT])> {
    let styles: Vec<&music::Style> = music::STYLES.iter().collect();
    par_map(&styles, |st| balance_style(st))
}

fn stems(out: &Path) {
    let mut md = String::from("| style | full | lead | counter | bass | pad | arp | kick | snare | hat | ohat | perc | crash | tom |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (si, st) in music::STYLES.iter().enumerate() {
        let full = {
            let (o, _) = render_music(st.name, 7, 32.0, 1.0, &[]);
            an::integrated(&o, SR)
        };
        let _ = write!(md, "| {} | {:.1} |", st.name, full);
        for t in 0..music::NT {
            if st.levels[t] <= -59.0 || st.thresholds[t] > 1.0 {
                md.push_str(" - |");
                continue;
            }
            let mut m = mixer();
            m.handle(&AudioCmd::MusicIntensity(1.0));
            m.handle(&music_cmd(st.name, 7));
            m.music_solo(1 << t);
            let o = render_with(&mut m, 32.0, &[]);
            let l = an::integrated(&o, SR);
            let _ = write!(md, " {:.1} |", l - full);
        }
        md.push('\n');
        let _ = si;
    }
    fs::write(out.join("stems.md"), &md).unwrap();
    println!("{md}");
}

fn mean_db(v: &[f32]) -> f32 {
    let p: f64 = v.iter().map(|&x| 10f64.powf(x as f64 / 10.0)).sum::<f64>() / v.len() as f64;
    (10.0 * p.log10()) as f32
}

fn calibrate(out: &Path) -> (Vec<(u8, String, f32)>, Vec<(String, [f32; music::NT])>) {
    let mixes = balance();
    let mut trims: Vec<(u8, String, f32)> = Vec::new();
    for d in SFX {
        trims.push((0, d.name.to_string(), playset_audio::trims::sfx(d.name)));
    }
    for (n, _) in ambient::LOOPS {
        trims.push((1, n.to_string(), playset_audio::trims::ambient(n)));
    }
    for s in Mixer::music_styles() {
        trims.push((2, s.to_string(), playset_audio::trims::music(s)));
    }
    for it in 0..6 {
        let snapshot = trims.clone();
        let meas: Vec<(f32, f32, f32)> = par_map(&snapshot, |(k, name, _)| match *k {
            0 => {
                let d = SFX.iter().find(|d| d.name == name).unwrap();
                let mut pk = 0.0f32;
                let v: Vec<f32> = (0..4)
                    .map(|s| {
                        let (o, m) = render_sfx(name, 100 + s, &snapshot);
                        pk = pk.max(m.stats.pre_limiter_peak);
                        an::momentary_max(&o, SR)
                    })
                    .collect();
                (mean_db(&v), d.cat.target_lufs(), 20.0 * pk.max(1e-6).log10())
            }
            1 => {
                let kind = ambient::kind_of(name).unwrap();
                let (o, _) = render_loop(kind, 16.0, &snapshot);
                (an::integrated(&o, SR), ambient::target_lufs(kind), -100.0)
            }
            _ => {
                let st = music::style_index(name).unwrap() >= music::STYLES.len();
                let mut mm = mixer();
                for (kk, n, d) in &snapshot {
                    mm.set_trim(*kk, n, *d);
                }
                for (n, mx) in &mixes {
                    mm.set_mix(n, *mx);
                }
                let o = render_with(&mut mm, if st { 6.0 } else { 40.0 }, &[(0.0, AudioCmd::MusicIntensity(0.8)), (0.0, music_cmd(name, 7))]);
                (if st { an::momentary_max(&o, SR) } else { an::integrated(&o, SR) }, if st { -15.0 } else { -19.0 }, -100.0)
            }
        });
        let mut worst = 0.0f32;
        for (i, (m, t, pk)) in meas.iter().enumerate() {
            let delta = (t - m).clamp(-24.0, 24.0).min(-1.5 - pk);
            worst = worst.max(delta.abs());
            trims[i].2 += delta * if it == 0 { 1.0 } else { 0.8 };
        }
        eprintln!("calibration pass {it}: worst correction {worst:.2} dB");
        if worst < 0.3 {
            break;
        }
    }
    let mut s = String::new();
    s.push_str("pub fn sfx(name: &str) -> f32 {\n    SFX.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)\n}\n\n");
    s.push_str("pub fn ambient(name: &str) -> f32 {\n    AMBIENT.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)\n}\n\n");
    s.push_str("pub fn music(name: &str) -> f32 {\n    MUSIC.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or(0.0)\n}\n\n");
    s.push_str("pub fn mix(style: &str) -> [f32; 12] {\n    MIX.iter().find(|(n, _)| *n == style).map(|(_, d)| *d).unwrap_or([0.0; 12])\n}\n\nstatic MIX: &[(&str, [f32; 12])] = &[\n");
    for (n, mx) in &mixes {
        let v: Vec<String> = mx.iter().map(|x| format!("{:.1}", x)).collect();
        let _ = writeln!(s, "    (\"{n}\", [{}]),", v.join(", "));
    }
    s.push_str("];\n");
    for (k, label) in [(0u8, "SFX"), (1, "AMBIENT"), (2, "MUSIC")] {
        let _ = write!(s, "\nstatic {label}: &[(&str, f32)] = &[\n");
        for (kk, n, d) in &trims {
            if *kk == k {
                let _ = writeln!(s, "    (\"{n}\", {:.2}),", d);
            }
        }
        s.push_str("];\n");
    }
    fs::write(out.join("trims.rs"), s).unwrap();
    (trims, mixes)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(args.get(1).cloned().unwrap_or_else(|| ".box-out".into()));
    let cal = args.iter().any(|a| a == "--calibrate");
    let quick = args.iter().any(|a| a == "--quick");
    let wav = args.iter().any(|a| a == "--wav");
    let _ = WAV.set(wav);
    if wav {
        fs::create_dir_all(out.join("wav")).unwrap();
    }
    fs::create_dir_all(out.join("spec")).unwrap();
    if args.iter().any(|a| a == "--stems") {
        stems(&out);
        return;
    }
    let (trims, mixes) = if cal { calibrate(&out) } else { (Vec::new(), Vec::new()) };
    if !mixes.is_empty() {
        let _ = MIXES.set(mixes);
    }
    let mut md = String::new();
    let mut csv = String::from("kind,name,category,target_lufs,lufs,delta,peak_dbfs,dc,dur_s,centroid_hz,low_frac,flatness,clicks,voice_start,voice_end,limiter_gr_db,rt_x\n");
    md.push_str("| sfx | cat | target | LUFS-M max (4 seeds) | spread | peak dBFS | DC | dur s | centroid Hz | <250 Hz | flatness | clicks | voice edge |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let t0 = std::time::Instant::now();
    let mut audio_secs = 0.0f64;
    for d in SFX {
        let mut ls = Vec::new();
        let mut first = Vec::new();
        let mut edge = 0.0f32;
        let mut clicks = 0;
        let mut pk = 0.0f32;
        let mut dcm = 0.0f32;
        let mut lim = 1.0f32;
        for s in 0..4 {
            let (o, m) = render_sfx(d.name, 100 + s, &trims);
            audio_secs += o.len() as f64 / 2.0 / SR as f64;
            ls.push(an::momentary_max(&o, SR));
            edge = edge.max(m.stats.max_voice_start).max(m.stats.max_voice_end);
            clicks += an::silence_clicks(&o, SR).count;
            pk = pk.max(an::peak(&o));
            dcm = dcm.max(an::active_dc(&o).abs());
            lim = lim.min(m.stats.limiter_min_gain);
            if s == 0 {
                first = o;
            }
        }
        let l = mean_db(&ls);
        let spread = ls.iter().cloned().fold(f32::MIN, f32::max) - ls.iter().cloned().fold(f32::MAX, f32::min);
        let sp = an::stft(&an::mono(&first), SR, 2048, 256);
        let c = an::centroid(&sp);
        let low = an::band_fraction(&sp, 20.0, 250.0);
        let fl = an::flatness(&sp, 200.0, 12000.0);
        let dur = an::duration_above(&first, SR, -40.0);
        let tgt = d.cat.target_lufs();
        let pkdb = 20.0 * pk.max(1e-9).log10();
        let _ = writeln!(md, "| {} | {} | {:.0} | {:.1} | {:.1} | {:.1} | {:.5} | {:.2} | {:.0} | {:.2} | {:.2} | {} | {:.1e} |", d.name, d.cat.name(), tgt, l, spread, pkdb, dcm, dur, c, low, fl, clicks, edge);
        let _ = writeln!(csv, "sfx,{},{},{},{:.2},{:.2},{:.2},{:.6},{:.3},{:.0},{:.3},{:.3},{},{:.2e},{:.2e},{:.2},", d.name, d.cat.name(), tgt, l, l - tgt, pkdb, dcm, dur, c, low, fl, clicks, edge, edge, 20.0 * lim.log10());
        write_wav(&out.join("wav").join(format!("sfx_{}.wav", d.name)), wav_bytes(&first, SR, 2));
        let mut m = mixer();
        for (k, n, dd) in &trims {
            m.set_trim(*k, n, *dd);
        }
        let gap = sfx_len(d.name) + 0.25;
        let cmds: Vec<(f32, AudioCmd)> = (0..3).map(|i| (0.02 + i as f32 * gap, sfx_cmd(d.name))).collect();
        let o3 = render_with(&mut m, gap * 3.0 + 0.3, &cmds);
        let w = ((gap * 3.0 + 0.3) * 260.0).clamp(300.0, 1400.0) as usize;
        write_png(&out.join("spec").join(format!("sfx_{}.png", d.name)), &an::spectrogram_image(&o3, SR, w, 220, 50));
        if quick {
            continue;
        }
    }
    md.push_str("\n| loop | target | LUFS-I | peak dBFS | DC | centroid Hz | clicks |\n|---|---|---|---|---|---|---|\n");
    for (name, k) in ambient::LOOPS {
        let (o, _) = render_loop(*k, 16.0, &trims);
        audio_secs += 16.0;
        let li = an::integrated(&o, SR);
        let sp = an::stft(&an::mono(&o), SR, 2048, 1024);
        let c = an::centroid(&sp);
        let pk = 20.0 * an::peak(&o).max(1e-9).log10();
        let dcv = an::active_dc(&o);
        let cl = an::silence_clicks(&o, SR).count;
        let tgt = ambient::target_lufs(*k);
        let _ = writeln!(md, "| {} | {:.0} | {:.1} | {:.1} | {:.5} | {:.0} | {} |", name, tgt, li, pk, dcv, c, cl);
        let _ = writeln!(csv, "loop,{},ambient,{},{:.2},{:.2},{:.2},{:.6},16,{:.0},,,{},,,,", name, tgt, li, li - tgt, pk, dcv, c, cl);
        write_wav(&out.join("wav").join(format!("loop_{}.wav", name)), wav_bytes(&o, SR, 2));
        write_png(&out.join("spec").join(format!("loop_{}.png", name)), &an::spectrogram_image(&o, SR, 1200, 260, 50));
    }
    md.push_str("\n| music | bpm | key | loop s | LUFS-I @0.8 | LUFS-I @0 | @0.5 | @1.0 | peak dBFS | DC | seam step / p99.99 step | voice edge | max voices |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for s in Mixer::music_styles() {
        let si = music::style_index(s).unwrap();
        let stinger = si >= music::STYLES.len();
        let p = music::MusicPlayer::new(si, None, 0.0, 7, SR as f32, 0.8, 1.0);
        let loop_s = p.loop_secs();
        let secs = if stinger { 6.0 } else { loop_s * 2.0 + 1.0 };
        let (o, m) = render_music(s, 7, secs, 0.8, &trims);
        audio_secs += secs as f64;
        let li = if stinger { an::momentary_max(&o, SR) } else { an::integrated(&o, SR) };
        let pk = 20.0 * an::peak(&o).max(1e-9).log10();
        let dcv = an::active_dc(&o);
        let mut lv = [0.0f32; 3];
        if !stinger {
            for (j, x) in [0.0f32, 0.5, 1.0].iter().enumerate() {
                let (oo, _) = render_music(s, 7, 24.0, *x, &trims);
                audio_secs += 24.0;
                lv[j] = an::integrated(&oo, SR);
            }
        }
        let seam = if stinger {
            String::from("-")
        } else {
            let i = (loop_s * SR as f32).round() as usize;
            let j = (i * 2).min(o.len() - 2);
            let st = (o[j] - o[j - 2]).abs().max((o[j + 1] - o[j - 1]).abs());
            let q = an::step_quantile(&o, 0.9999);
            format!("{:.4} / {:.4}", st, q)
        };
        let _ = writeln!(
            md,
            "| {} | {:.0} | {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.5} | {} | {:.1e} | {} |",
            s, p.bpm, key_name(p.key), loop_s, li, lv[0], lv[1], lv[2], pk, dcv, seam, m.stats.max_voice_start.max(m.stats.max_voice_end), m.stats.max_music_voices
        );
        let _ = writeln!(csv, "music,{},{},{},{:.2},{:.2},{:.2},{:.6},{:.1},,,,,{:.2e},,,", s, if stinger { "stinger" } else { "loop" }, if stinger { -15.0 } else { -19.0 }, li, li - if stinger { -15.0 } else { -19.0 }, pk, dcv, loop_s, m.stats.max_voice_start, );
        let excerpt_len = ((if stinger { 6.0 } else { 16.0f32 }) * SR as f32) as usize * 2;
        let ex = &o[..excerpt_len.min(o.len())];
        write_wav(&out.join("wav").join(format!("music_{}.wav", s)), wav_bytes(&o[..(o.len()).min((40.0 * SR as f32) as usize * 2)], SR, 2));
        write_png(&out.join("spec").join(format!("music_{}.png", s)), &an::spectrogram_image(ex, SR, 1400, 320, 60));
    }
    let mut m = mixer();
    for (k, n, d) in &trims {
        m.set_trim(*k, n, *d);
    }
    let mut cmds = vec![(0.0, AudioCmd::MusicIntensity(0.0)), (0.0, music_cmd("racing", 3))];
    for i in 0..=40 {
        cmds.push((i as f32 * 0.75, AudioCmd::MusicIntensity(i as f32 / 40.0)));
    }
    cmds.push((32.0, music_cmd("boss", 3)));
    cmds.push((40.0, music_cmd("win", 3)));
    let o = render_with(&mut m, 45.0, &cmds);
    write_wav(&out.join("wav").join("music_intensity_crossfade.wav"), wav_bytes(&o, SR, 2));
    write_png(&out.join("spec").join("music_intensity_crossfade.png"), &an::spectrogram_image(&o, SR, 1600, 320, 60));
    let _ = writeln!(md, "\nintensity sweep 0→1 over 30 s on racing, crossfade to boss at 32 s, win stinger at 40 s: peak {:.1} dBFS, clipped samples {}, voice edge {:.1e}", 20.0 * m.stats.peak.log10(), m.stats.clipped, m.stats.max_voice_start.max(m.stats.max_voice_end));
    let mut m = mixer();
    let mut cmds = vec![(0.0, music_cmd("upbeat", 1))];
    let mut r = playset_audio::rng::Rng::new(5);
    for i in 0..400 {
        let d = &SFX[r.below(SFX.len())];
        cmds.push((0.5 + i as f32 * 0.01, AudioCmd::Sfx { name: d.name.to_string(), volume: r.range(0.5, 1.5), pitch: r.range(0.7, 1.4), pan: r.bi() }));
    }
    let o = render_with(&mut m, 8.0, &cmds);
    let _ = writeln!(
        md,
        "\nstress: 400 random sfx in 4 s at volume up to 1.5 over music: peak {:.2} dBFS, clipped {}, limiter max GR {:.1} dB, max sfx voices {}, stolen {}, voice edge {:.1e}, silence clicks {}",
        20.0 * m.stats.peak.log10(),
        m.stats.clipped,
        -20.0 * m.stats.limiter_min_gain.log10(),
        m.stats.max_sfx_voices,
        m.stats.sfx_stolen,
        m.stats.max_voice_start.max(m.stats.max_voice_end),
        an::silence_clicks(&o, SR).count
    );
    write_wav(&out.join("wav").join("stress.wav"), wav_bytes(&o, SR, 2));
    let el = t0.elapsed().as_secs_f64();
    let _ = writeln!(md, "\nrendered {:.0} s of audio in {:.1} s wall ({:.0}x real time, includes analysis and file writes)", audio_secs, el, audio_secs / el);
    fs::write(out.join("measure.md"), &md).unwrap();
    fs::write(out.join("measure.csv"), &csv).unwrap();
    println!("{md}");
}

fn key_name(k: i32) -> &'static str {
    ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"][k.rem_euclid(12) as usize]
}
