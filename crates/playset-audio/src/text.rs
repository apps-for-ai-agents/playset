use playset_scene::AudioCmd;
use std::fmt::Write as _;

fn word(s: &str) -> String {
    let w: String = s.chars().map(|c| if c.is_whitespace() { '_' } else { c }).collect();
    if w.is_empty() {
        "-".to_string()
    } else {
        w
    }
}

pub fn encode(cmd: &AudioCmd, out: &mut String) {
    match cmd {
        AudioCmd::Sfx { name, volume, pitch, pan } => {
            let _ = writeln!(out, "sfx {} {} {} {}", word(name), volume, pitch, pan);
        }
        AudioCmd::Music { style, bpm, key, seed } => {
            let _ = writeln!(out, "music {} {} {} {}", word(style), bpm, word(key), seed);
        }
        AudioCmd::MusicIntensity(x) => {
            let _ = writeln!(out, "intensity {}", x);
        }
        AudioCmd::StopMusic => out.push_str("stopmusic\n"),
        AudioCmd::LoopStart { id, name, volume, pitch } => {
            let _ = writeln!(out, "loop {} {} {} {}", id, word(name), volume, pitch);
        }
        AudioCmd::LoopSet { id, volume, pitch } => {
            let _ = writeln!(out, "loopset {} {} {}", id, volume, pitch);
        }
        AudioCmd::LoopStop { id } => {
            let _ = writeln!(out, "loopstop {}", id);
        }
        AudioCmd::Master(v) => {
            let _ = writeln!(out, "master {}", v);
        }
    }
}

pub fn encode_all(cmds: &[AudioCmd]) -> String {
    let mut s = String::new();
    for c in cmds {
        encode(c, &mut s);
    }
    s
}

pub fn parse(line: &str) -> Option<AudioCmd> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let op = *parts.first()?;
    let num = |i: usize, d: f32| parts.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
    let txt = |i: usize| parts.get(i).map(|s| if *s == "-" { String::new() } else { s.to_string() }).unwrap_or_default();
    let id = |i: usize| parts.get(i).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
    Some(match op {
        "sfx" => AudioCmd::Sfx { name: txt(1), volume: num(2, 1.0), pitch: num(3, 1.0), pan: num(4, 0.0) },
        "music" => AudioCmd::Music { style: txt(1), bpm: num(2, 0.0), key: txt(3), seed: parts.get(4).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) },
        "intensity" => AudioCmd::MusicIntensity(num(1, 0.8)),
        "stopmusic" => AudioCmd::StopMusic,
        "loop" => AudioCmd::LoopStart { id: id(1), name: txt(2), volume: num(3, 1.0), pitch: num(4, 1.0) },
        "loopset" => AudioCmd::LoopSet { id: id(1), volume: num(2, 1.0), pitch: num(3, 1.0) },
        "loopstop" => AudioCmd::LoopStop { id: id(1) },
        "master" => AudioCmd::Master(num(1, 1.0)),
        _ => return None,
    })
}

pub fn parse_all(text: &str) -> Vec<AudioCmd> {
    text.lines().filter_map(parse).collect()
}
