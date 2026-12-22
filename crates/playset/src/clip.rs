use crate::drive::{angle_camera, parse_set, parse_size, Args, DriveOpts, Driver, View};
use playset_playtest::media::{self, diff_fraction, encode_gif_capped, encode_wav, Image, Mp4Writer, GIF_CAP};
use std::path::{Path, PathBuf};

pub struct ClipOpts {
    pub seconds: f32,
    pub start: f32,
    pub fps: Option<f32>,
    pub size: Option<(u32, u32)>,
    pub angle: String,
    pub drive: DriveOpts,
    pub sheet_cols: u32,
    pub sheet_rows: u32,
}

impl Default for ClipOpts {
    fn default() -> Self {
        ClipOpts { seconds: 6.0, start: 0.0, fps: None, size: None, angle: "game".into(), drive: DriveOpts::default(), sheet_cols: 3, sheet_rows: 2 }
    }
}

pub struct Clip {
    pub files: Vec<String>,
    pub sheet: Image,
    pub summary: String,
    pub error: Option<String>,
}

pub fn sheet_path(out: &Path) -> PathBuf {
    let stem = out.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "clip".into());
    out.with_file_name(format!("{stem}-sheet.png"))
}

pub fn clip(path: &str, out: &Path, o: &ClipOpts) -> Result<Clip, String> {
    let ext = out.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mp4 = match ext.as_str() {
        "gif" => false,
        "mp4" => true,
        _ => return Err(format!("{}: clip output must end in .gif or .mp4", out.display())),
    };
    if mp4 && !media::ffmpeg_available() {
        return Err("ffmpeg is not installed, so .mp4 is not available here; write a .gif instead".into());
    }
    let fps = o.fps.unwrap_or(if mp4 { 30.0 } else { 15.0 }).clamp(1.0, 60.0);
    let (w, h) = o.size.unwrap_or(if mp4 { (1280, 720) } else { (640, 360) });
    let seconds = o.seconds.clamp(0.1, 120.0);
    let mut d = Driver::new(path, &o.drive)?;
    d.run_to(o.start);
    let mut view = View::new(w, h)?;
    let n = (seconds * fps).round().max(1.0) as usize;
    let cells = (o.sheet_cols * o.sheet_rows) as usize;
    let keep: Vec<usize> = media::pick_evenly(n, cells.min(n));
    let tmp_video = out.with_extension("video.mp4");
    let mut writer = if mp4 { Some(Mp4Writer::start(&tmp_video, w, h, fps, None)?) } else { None };
    let mut gif_frames: Vec<Image> = Vec::new();
    let mut sheet_frames: Vec<(Image, f32)> = Vec::new();
    let mut prev: Option<Image> = None;
    let mut motion = 0.0f32;
    let mut still = 0usize;
    let t0 = d.time();
    let cell_w = 480u32.min(w);
    let cell_h = (cell_w as f32 * h as f32 / w as f32).round() as u32;
    let mut spans = Spans::default();
    for i in 0..n {
        d.run_to(t0 + i as f32 / fps);
        let base = d.frame().camera;
        let cam = angle_camera(&o.angle, &d, &base, w as f32 / h as f32)?;
        let img = view.capture(&mut d, cam);
        let now = d.time();
        let st = media::frame_stats(&img);
        let blank = st.dark_fraction > 0.85 || st.p95 - st.p05 < 0.03;
        let probe = if o.angle == "game" { playset_playtest::sim::Sim::camera_probe(&d.sim) } else { None };
        let sky = probe.as_ref().is_some_and(|p| p.sky && p.inside.is_none()) && !blank;
        let inside = probe.as_ref().and_then(|p| p.inside.clone());
        let player = d.sim.game.player().map(|e| glam::Vec3::from(e.center));
        spans.track(0, blank, now, player, inside.clone());
        spans.track(1, sky, now, player, None);
        if let Some(p) = &prev {
            let f = diff_fraction(p, &img, 10);
            motion += f;
            if f < 0.002 {
                still += 1;
            }
        }
        if keep.contains(&i) {
            sheet_frames.push((img.resize(cell_w, cell_h), d.time()));
        }
        if let Some(wr) = writer.as_mut() {
            wr.push(&img)?;
            prev = Some(img);
        } else {
            prev = Some(img.clone());
            gif_frames.push(img);
        }
    }
    let mut files = Vec::new();
    let mut audio_note = String::new();
    if let Some(wr) = writer {
        wr.finish()?;
        let sounds = d.audio.len();
        if sounds > 0 {
            let wav = out.with_extension("wav");
            std::fs::write(&wav, render_audio(&d.audio, t0, seconds)).map_err(|e| format!("{}: {e}", wav.display()))?;
            mux(&tmp_video, &wav, out)?;
            let _ = std::fs::remove_file(&wav);
            let _ = std::fs::remove_file(&tmp_video);
            audio_note = format!(", audio: {sounds} sound commands mixed offline");
        } else {
            std::fs::rename(&tmp_video, out).map_err(|e| format!("{}: {e}", out.display()))?;
            audio_note = ", no sound played".into();
        }
    } else {
        let g = encode_gif_capped(&gif_frames, fps, GIF_CAP);
        if !g.note.is_empty() {
            audio_note = format!("; kept under {} MB: {}", GIF_CAP >> 20, g.note);
        }
        std::fs::write(out, g.bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    files.push(out.display().to_string());
    let title = format!("{}  bot {}  {} frames at {} fps", d.loader.file_name(), d.bot_name, n, fps);
    let sheet = media::contact_sheet(&sheet_frames, o.sheet_cols, o.sheet_rows, cell_w, Some(&title));
    let sp = sheet_path(out);
    std::fs::write(&sp, media::encode_png(&sheet)).map_err(|e| format!("{}: {e}", sp.display()))?;
    files.push(sp.display().to_string());
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    let st = d.sim.game.status();
    let avg = if n > 1 { motion / (n - 1) as f32 } else { 0.0 };
    let mut summary = format!(
        "{} {:.1} s from {:.1} s, {}x{} at {} fps, {} KB{}; bot {}; on average {:.0} % of pixels change per frame, {} of {} frames identical to the previous one; game {} score {}",
        out.display(),
        seconds,
        t0,
        w,
        h,
        fps,
        size / 1024,
        audio_note,
        d.bot_name,
        avg * 100.0,
        still,
        n.saturating_sub(1),
        st.state.name(),
        st.score
    );
    spans.close(t0 + seconds);
    for line in spans.lines() {
        summary.push('\n');
        summary.push_str(&line);
    }
    if avg < 0.002 {
        summary.push_str("\nthe picture barely moves: check that the camera follows the player and that the bot can move it (try --bot or g.bot)");
    }
    if let Some(e) = &d.error {
        summary.push_str(&format!("\nscript error during the clip: {e}"));
    }
    Ok(Clip { files, sheet, summary, error: d.error.clone() })
}

#[derive(Default)]
struct Spans {
    open: [Option<(f32, f32, Option<glam::Vec3>, Option<String>)>; 2],
    done: Vec<(usize, f32, f32, Option<glam::Vec3>, Option<String>)>,
}

impl Spans {
    fn track(&mut self, k: usize, on: bool, now: f32, player: Option<glam::Vec3>, what: Option<String>) {
        match (on, &mut self.open[k]) {
            (true, None) => self.open[k] = Some((now, now, player, what)),
            (true, Some(s)) => {
                s.1 = now;
                if s.3.is_none() {
                    s.3 = what;
                }
            }
            (false, Some(_)) => self.finish(k, now),
            (false, None) => {}
        }
    }

    fn finish(&mut self, k: usize, now: f32) {
        if let Some((a, _, p, w)) = self.open[k].take() {
            if now - a >= playset_playtest::run::CAM_MIN_S {
                self.done.push((k, a, now, p, w));
            }
        }
    }

    fn close(&mut self, end: f32) {
        self.finish(0, end);
        self.finish(1, end);
    }

    fn lines(&self) -> Vec<String> {
        let at = |p: &Option<glam::Vec3>| p.map(|v| format!(", player at ({:.1}, {:.1}, {:.1})", v.x, v.y, v.z)).unwrap_or_default();
        self.done
            .iter()
            .take(4)
            .map(|(k, a, b, p, w)| match k {
                0 => format!("camera problem: the frame is black or one colour for {:.1} s from {:.1} s{}{}", b - a, a, w.as_ref().map(|w| format!(" (camera inside the {w})")).unwrap_or_default(), at(p)),
                _ => format!("camera problem: the camera shows only sky for {:.1} s from {:.1} s{}", b - a, a, at(p)),
            })
            .collect()
    }
}

fn render_audio(cmds: &[(f32, playset_scene::AudioCmd)], t0: f32, seconds: f32) -> Vec<u8> {
    let rate = 48_000u32;
    let mut mixer = playset_audio::Mixer::new(rate);
    let total = (seconds * rate as f32) as usize;
    let block = (rate / 60) as usize;
    let mut out: Vec<f32> = Vec::with_capacity(total * 2);
    let mut next = 0usize;
    let mut buf = vec![0.0f32; block * 2];
    let mut pos = 0usize;
    while pos < total {
        let t = t0 + pos as f32 / rate as f32;
        while next < cmds.len() && cmds[next].0 <= t + 1e-4 {
            mixer.handle(&cmds[next].1);
            next += 1;
        }
        let n = block.min(total - pos);
        buf.resize(n * 2, 0.0);
        mixer.render(&mut buf);
        out.extend_from_slice(&buf);
        pos += n;
    }
    encode_wav(&out, rate)
}

fn mux(video: &Path, wav: &Path, out: &Path) -> Result<(), String> {
    let st = std::process::Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(video)
        .arg("-i")
        .arg(wav)
        .args(["-c:v", "copy", "-c:a", "aac", "-b:a", "160k", "-shortest"])
        .arg(out)
        .status()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    if !st.success() {
        return Err(format!("ffmpeg could not add the audio track ({st})"));
    }
    Ok(())
}

pub fn opts_from(a: &Args) -> Result<ClipOpts, String> {
    let mut o = ClipOpts::default();
    o.seconds = a.num("seconds", o.seconds)?;
    o.start = a.num("start", 0.0)?;
    if a.has("fps") {
        o.fps = Some(a.num("fps", 15.0)?);
    }
    if let Some(s) = a.get("size") {
        o.size = Some(parse_size(s)?);
    }
    if let Some(s) = a.get("angle") {
        o.angle = s.to_string();
    }
    o.drive.bot = a.get("bot").map(|s| s.to_string());
    o.drive.seed = a.num("seed", 1.0)? as u64;
    if let Some(s) = a.get("skill") {
        o.drive.skill = playset_playtest::skill::Skill::parse(s).ok_or_else(|| format!("unknown skill \"{s}\"; skills: novice, good, expert"))?;
    }
    for s in a.all("set") {
        parse_set(&s, &mut o.drive.tunables, &mut o.drive.overrides)?;
    }
    Ok(o)
}

pub fn main(args: &[String]) -> i32 {
    let a = Args::parse(args, &[]);
    let Some(path) = a.pos.first() else {
        eprintln!("usage: playset clip game.js -o clip.gif|clip.mp4 [--seconds 6] [--start 0] [--fps 15] [--size 640x360] [--angle game|overview|top|side|front|player] [--bot NAME|none] [--skill novice|good|expert] [--seed N] [--set name=value]");
        return 2;
    };
    let o = match opts_from(&a) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let out = PathBuf::from(a.get("o").or(a.get("out")).unwrap_or("clip.gif"));
    match clip(path, &out, &o) {
        Ok(c) => {
            println!("wrote {}\n{}", c.files.join(", "), c.summary);
            if c.error.is_some() {
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
