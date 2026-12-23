use crate::drive::{angle_camera, parse_set, parse_size, Args, DriveOpts, Driver, View, ANGLES};
use playset_playtest::media::{self, frame_stats, Image};

pub struct ShotOpts {
    pub at: f32,
    pub size: (u32, u32),
    pub angles: Vec<String>,
    pub drive: DriveOpts,
}

impl Default for ShotOpts {
    fn default() -> Self {
        ShotOpts { at: 2.0, size: (1280, 720), angles: vec!["game".into()], drive: DriveOpts::default() }
    }
}

pub struct Shot {
    pub image: Image,
    pub views: Vec<(String, Image)>,
    pub summary: String,
    pub error: Option<String>,
}

pub fn expand_angles(list: &[String]) -> Vec<String> {
    let mut v = Vec::new();
    for a in list {
        for part in a.split(',') {
            let p = part.trim();
            if p == "all" {
                for x in ["game", "overview", "top", "side"] {
                    v.push(x.to_string());
                }
            } else if !p.is_empty() {
                v.push(p.to_string());
            }
        }
    }
    if v.is_empty() {
        v.push("game".into());
    }
    v
}

pub fn shoot(path: &str, o: &ShotOpts) -> Result<Shot, String> {
    let angles = expand_angles(&o.angles);
    let mut d = Driver::new(path, &o.drive)?;
    d.run_to(o.at);
    let (w, h) = o.size;
    let mut view = View::new(w, h)?;
    let base = d.frame().camera;
    let mut views = Vec::new();
    for a in &angles {
        let cam = angle_camera(a, &d, &base, w as f32 / h as f32)?;
        views.push((a.clone(), view.capture(&mut d, cam)));
    }
    let st = d.sim.game.status();
    let t = st.time;
    let image = if views.len() == 1 {
        views[0].1.clone()
    } else {
        let cols = if views.len() <= 4 { 2 } else { 3 };
        let labelled: Vec<(Image, String)> = views.iter().map(|(a, im)| (im.clone(), format!("{a}  {}", media::format_time(t)))).collect();
        media::grid(&labelled, cols, (w / cols).max(320))
    };
    let s = frame_stats(&views[0].1);
    let mut summary = format!(
        "{} at {:.1} s, {}x{}, bot {}, view {}: mean brightness {:.2}, dark {:.0} %, blown {:.0} %; game {} score {}",
        d.loader.file_name(),
        t,
        image.w,
        image.h,
        d.bot_name,
        angles.join("+"),
        s.mean_luma,
        s.dark_fraction * 100.0,
        s.clipped_fraction * 100.0,
        st.state.name(),
        st.score
    );
    let mut obs = playset_playtest::sim::Sim::observe(&d.sim);
    obs.camera = Some(base.clone());
    if let Some(fr) = playset_playtest::framing::measure(&obs, Some(&d.sim)) {
        let line = playset_playtest::framing::summary(&fr, h, d.world.genre);
        if !line.is_empty() {
            summary.push_str(&format!("; game camera: {line}"));
        }
    }
    if let Some(e) = &d.error {
        summary.push_str(&format!("\nscript error during the run: {e}"));
    }
    Ok(Shot { image, views, summary, error: d.error.clone() })
}

pub fn opts_from(a: &Args) -> Result<ShotOpts, String> {
    let mut o = ShotOpts::default();
    o.at = a.num("at", o.at)?;
    if let Some(s) = a.get("size") {
        o.size = parse_size(s)?;
    }
    let angles = a.all("angle");
    if !angles.is_empty() {
        o.angles = angles;
    }
    o.drive.bot = a.get("bot").map(|s| s.to_string());
    o.drive.seed = a.num("seed", 1.0)? as u64;
    for s in a.all("set") {
        parse_set(&s, &mut o.drive.tunables, &mut o.drive.overrides)?;
    }
    Ok(o)
}

fn usage() -> i32 {
    eprintln!("usage: playset shot game.js -o shot.png [--at 2.0] [--size 1280x720] [--angle game|{}|all] [--bot NAME|none] [--seed N] [--set name=value]", ANGLES[1..].join("|"));
    2
}

pub fn main(args: &[String]) -> i32 {
    let a = Args::parse(args, &[]);
    let Some(path) = a.pos.first() else { return usage() };
    let o = match opts_from(&a) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let out = a.get("o").or(a.get("out")).map(|s| s.to_string()).unwrap_or_else(|| "shot.png".into());
    match shoot(path, &o) {
        Ok(s) => {
            if let Err(e) = std::fs::write(&out, media::encode_png(&s.image)) {
                eprintln!("{out}: {e}");
                return 1;
            }
            println!("wrote {out}\n{}", s.summary);
            if s.error.is_some() {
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
