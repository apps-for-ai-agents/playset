use crate::drive::{parse_set, DriveOpts, Driver, View};
use playset_playtest::media::{self, Image};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};

const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub const STARTERS: &[(&str, &str)] = &[
    ("platformer", include_str!("../starters/platformer.js")),
    ("kart", include_str!("../starters/kart.js")),
    ("marble", include_str!("../starters/marble.js")),
    ("twinstick", include_str!("../starters/twinstick.js")),
    ("topdown", include_str!("../starters/topdown.js")),
    ("pointer", include_str!("../starters/pointer.js")),
    ("flyer", include_str!("../starters/flyer.js")),
];

fn path_prop() -> Value {
    json!({"type": "string", "description": "Path to the game's .js file, e.g. \"games/jump.js\"."})
}

fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required})
}

pub fn tools() -> Value {
    json!([
        {
            "name": "guide",
            "title": "Playset guide",
            "description": "Returns the Playset guide for writing games: the g.* API, prefabs, controllers, camera, rules, tuning and the check/playtest loop. Read it once before writing a game. Example: {}",
            "inputSchema": obj(json!({}), &[]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "new_game",
            "title": "New game from a starter",
            "description": format!("Writes a small, beatable starter game for a genre to `path` and returns its source. Genres: {}. Example: {{\"path\": \"games/hop.js\", \"genre\": \"platformer\"}}", STARTERS.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")),
            "inputSchema": obj(json!({
                "path": path_prop(),
                "genre": {"type": "string", "enum": STARTERS.iter().map(|s| s.0).collect::<Vec<_>>()},
                "overwrite": {"type": "boolean", "description": "Replace an existing file. Default false."}
            }), &["path", "genre"])
        },
        {
            "name": "check",
            "title": "Check a game",
            "description": "Fast check (about a second): script errors with line and hint, unknown prefab/option names with \"did you mean\", missing player or goal, entities spawned inside each other or under the ground, a camera that follows nothing, and a rendered frame that is mostly sky, nearly black or blown out. Returns the report and the frame it judged. Example: {\"path\": \"games/hop.js\"}",
            "inputSchema": obj(json!({"path": path_prop(), "seconds": {"type": "number", "description": "Seconds of play for the dynamic part, default 5."}}), &["path"]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "playtest",
            "title": "Playtest with bots",
            "description": "Plays the game headless with bots at novice, good and expert skill (many runs in parallel, far faster than real time) and reports win rates, time to win, why runs fail with coordinates and source lines, unreachable pickups, stuck spots, boredom, difficulty, and fixes computed by re-running with changed g.tune values or physics. Example: {\"path\": \"games/hop.js\", \"runs\": 8, \"set\": {\"gap\": 2}}",
            "inputSchema": obj(json!({
                "path": path_prop(),
                "runs": {"type": "integer", "minimum": 1, "maximum": 64, "description": "Runs per skill level, default 8."},
                "skill": {"type": "string", "description": "Comma list of novice, good, expert. Default all three."},
                "bot": {"type": "string", "description": "Force a bot: platformer, kart, marble, twinstick, topdown, pointer, explorer, script. Default: chosen from the player's controller, or the game's g.bot."},
                "seconds": {"type": "number", "description": "Time limit per run, default 120."},
                "seed": {"type": "integer"},
                "set": {"type": "object", "description": "Values to try without editing the file: g.tune names or physics (speed, jump_height, top_speed, turn, accel, max_speed, dash, air_control). Example {\"gap\": 2, \"jump_height\": 3}.", "additionalProperties": {"type": "number"}},
                "fixes": {"type": "boolean", "description": "Compute fixes by re-running with changed values. Default true."}
            }), &["path"]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "screenshot",
            "title": "Screenshot",
            "description": "Plays the game with a bot to time `at` and returns the rendered frame as an image, from the game camera or other angles (overview, top, side, front, player, or all for a 2x2 sheet). Also saves the PNG. Example: {\"path\": \"games/hop.js\", \"at\": 3, \"angles\": \"all\"}",
            "inputSchema": obj(json!({
                "path": path_prop(),
                "at": {"type": "number", "description": "Seconds of play before the shot, default 2."},
                "angles": {"type": "string", "description": "Comma list: game, overview, top, side, front, player, all. Default game."},
                "size": {"type": "string", "description": "WxH, default 1280x720."},
                "bot": {"type": "string", "description": "Bot that plays until the shot, or none. Default chosen from the game."},
                "out": {"type": "string", "description": "PNG path. Default .playset/<game>-shot.png next to the game."}
            }), &["path"]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "clip",
            "title": "Video clip",
            "description": "Records the game played by a bot to a GIF (default) or MP4 and returns a contact sheet of six frames with timestamps, plus the file paths and how much the picture moves. Example: {\"path\": \"games/hop.js\", \"seconds\": 6, \"out\": \"hop.gif\"}",
            "inputSchema": obj(json!({
                "path": path_prop(),
                "seconds": {"type": "number", "description": "Length, default 6."},
                "start": {"type": "number", "description": "Seconds of play before recording starts, default 0."},
                "out": {"type": "string", "description": ".gif or .mp4 path. Default .playset/<game>-clip.gif next to the game."},
                "fps": {"type": "number"},
                "size": {"type": "string", "description": "WxH. Default 640x360 for GIF, 1280x720 for MP4."},
                "bot": {"type": "string"},
                "angle": {"type": "string", "description": "game, overview, top, side, front or player. Default game."}
            }), &["path"])
        },
        {
            "name": "export_web",
            "title": "Export for the web",
            "description": "Builds one self-contained HTML file that plays the game in a browser (WebGPU, WebGL2 fallback), openable from disk. Example: {\"path\": \"games/hop.js\", \"out\": \"dist/hop.html\"}",
            "inputSchema": obj(json!({"path": path_prop(), "out": {"type": "string", "description": "Output .html path. Default dist/<game>.html next to the game."}, "title": {"type": "string"}}), &["path"])
        },
        {
            "name": "api_search",
            "title": "Search the API",
            "description": "Finds g.* functions, entity methods and names (prefabs, skies, colours, sounds, effects, controllers, AIs) matching a word. A prefab comes with its description, params, size and a g.spawn example; sounds, music, effects and skies with one line each; a theme word (island, space, dungeon, farm, race, castle...) returns its whole kit. Example: {\"query\": \"camera\"}",
            "inputSchema": obj(json!({"query": {"type": "string"}}), &["query"]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "read_file",
            "title": "Read a file",
            "description": "Reads a text file inside the game folder and returns it with line numbers (the numbers are not part of the file). For clients without their own file tools. Example: {\"path\": \"games/hop.js\"}",
            "inputSchema": obj(json!({
                "path": {"type": "string", "description": "Path inside the folder the server runs in, e.g. \"games/hop.js\"."},
                "offset": {"type": "integer", "minimum": 1, "description": "First line, default 1."},
                "limit": {"type": "integer", "minimum": 1, "description": "Most lines to return, default 2000."}
            }), &["path"]),
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "write_file",
            "title": "Write a file",
            "description": "Writes a whole text file inside the game folder, creating folders as needed and replacing any file already there. For clients without their own file tools. Example: {\"path\": \"games/hop.js\", \"content\": \"g.world({ sky: \\\"day\\\" })\\n\"}",
            "inputSchema": obj(json!({
                "path": {"type": "string", "description": "Path inside the folder the server runs in, e.g. \"games/hop.js\"."},
                "content": {"type": "string"}
            }), &["path", "content"])
        },
        {
            "name": "edit_file",
            "title": "Edit a file",
            "description": "Replaces exact text in a file inside the game folder. old_text must match the file exactly, spaces included, and occur once unless replace_all is true. For clients without their own file tools. Example: {\"path\": \"games/hop.js\", \"old_text\": \"sky: \\\"day\\\"\", \"new_text\": \"sky: \\\"sunset\\\"\"}",
            "inputSchema": obj(json!({
                "path": {"type": "string", "description": "Path inside the folder the server runs in, e.g. \"games/hop.js\"."},
                "old_text": {"type": "string"},
                "new_text": {"type": "string"},
                "replace_all": {"type": "boolean", "description": "Replace every occurrence. Default false."}
            }), &["path", "old_text", "new_text"])
        },
        {
            "name": "run_steps",
            "title": "Run with exact inputs",
            "description": "Plays the game with an exact input sequence and reports what happened: player position and speed over time, events (score, hits, deaths, wins), logs and errors, and optionally the final frame. Tokens are keys plus a frame count at 60 frames per second: W forward, S back, A left, D right, J jump, F fire, E action, H alt/drift, . nothing. Example: {\"path\": \"games/hop.js\", \"inputs\": \"W60 WJ20 W40 .30\", \"screenshot\": true}",
            "inputSchema": obj(json!({
                "path": path_prop(),
                "inputs": {"type": "string"},
                "seed": {"type": "integer"},
                "screenshot": {"type": "boolean", "description": "Return the final frame as an image. Default false."}
            }), &["path", "inputs"]),
            "annotations": {"readOnlyHint": true}
        }
    ])
}

fn text(s: impl Into<String>) -> Value {
    json!({"type": "text", "text": s.into()})
}

fn png(img: &Image) -> Value {
    json!({"type": "image", "data": b64(&media::encode_png(img)), "mimeType": "image/png"})
}

pub fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

fn str_arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str())
}

fn num_arg(a: &Value, k: &str) -> Option<f64> {
    a.get(k).and_then(|v| v.as_f64())
}

fn game_path(a: &Value) -> Result<String, String> {
    let p = str_arg(a, "path").ok_or("missing \"path\": the game's .js file")?;
    let (real, _) = confine(p)?;
    need_ext(p, &["js"], "the game's .js file")?;
    if !real.is_file() {
        return Err(format!("{p}: no such file (use new_game to create one)"));
    }
    Ok(p.to_string())
}

fn need_ext(p: &str, exts: &[&str], what: &str) -> Result<(), String> {
    let ext = Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if exts.contains(&ext.as_str()) {
        Ok(())
    } else {
        Err(format!("{p}: must be {what} ({})", exts.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(" or ")))
    }
}

fn out_arg(a: &Value, exts: &[&str], what: &str) -> Result<Option<PathBuf>, String> {
    let Some(o) = str_arg(a, "out") else { return Ok(None) };
    need_ext(o, exts, what)?;
    let (real, _) = confine(o)?;
    if real.is_dir() {
        return Err(format!("{o} is a folder; give a file name such as \"dist/game.{}\"", exts[0]));
    }
    Ok(Some(PathBuf::from(o)))
}

fn local_path(a: &Value) -> Result<(PathBuf, String), String> {
    let p = str_arg(a, "path").ok_or("missing \"path\"")?;
    confine(p)
}

fn confine(p: &str) -> Result<(PathBuf, String), String> {
    let root = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| format!("working folder: {e}"))?;
    let outside = || format!("{p} is outside the game folder {}; use a path inside it, e.g. \"games/hop.js\"", root.display());
    let mut real = root.clone();
    let mut resolved = true;
    for c in Path::new(p).components() {
        match c {
            Component::Prefix(_) | Component::RootDir => {
                real = PathBuf::from(c.as_os_str());
                if let Component::Prefix(_) = c {
                    continue;
                }
                real = real.canonicalize().unwrap_or(real);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !real.pop() {
                    return Err(outside());
                }
            }
            Component::Normal(n) => {
                real.push(n);
                if resolved {
                    if std::fs::symlink_metadata(&real).is_ok() {
                        real = real.canonicalize().map_err(|_| format!("{p}: {} is a link that points nowhere", real.display()))?;
                    } else {
                        resolved = false;
                    }
                }
            }
        }
        if resolved && !real.starts_with(&root) && !root.starts_with(&real) {
            return Err(outside());
        }
    }
    if !real.starts_with(&root) {
        return Err(outside());
    }
    Ok((real, p.to_string()))
}

fn read_file(a: &Value) -> Result<(Vec<Value>, Option<Value>), String> {
    let (path, shown) = local_path(a)?;
    let src = std::fs::read_to_string(&path).map_err(|e| format!("{shown}: {e}"))?;
    let total = src.lines().count();
    let from = num_arg(a, "offset").map(|v| v.max(1.0) as usize).unwrap_or(1);
    let limit = num_arg(a, "limit").map(|v| v.max(1.0) as usize).unwrap_or(2000);
    let mut out = String::new();
    for (i, line) in src.lines().enumerate().skip(from - 1).take(limit) {
        out.push_str(&format!("{:>5}\t{line}\n", i + 1));
    }
    let last = (from - 1 + limit).min(total);
    if last < total {
        out.push_str(&format!("... {} more lines; pass offset {} to read on\n", total - last, last + 1));
    }
    if total == 0 {
        out.push_str("(empty file)\n");
    }
    Ok((vec![text(out)], Some(json!({"path": shown, "lines": total}))))
}

fn write_file(a: &Value) -> Result<(Vec<Value>, Option<Value>), String> {
    let (path, shown) = local_path(a)?;
    let content = str_arg(a, "content").ok_or("missing \"content\"")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&path, content).map_err(|e| format!("{shown}: {e}"))?;
    let n = content.lines().count();
    let next = if shown.ends_with(".js") { " Next: check." } else { "" };
    Ok((vec![text(format!("wrote {shown} ({n} lines).{next}"))], Some(json!({"path": shown, "lines": n}))))
}

fn edit_file(a: &Value) -> Result<(Vec<Value>, Option<Value>), String> {
    let (path, shown) = local_path(a)?;
    let old = str_arg(a, "old_text").ok_or("missing \"old_text\"")?;
    let new = str_arg(a, "new_text").ok_or("missing \"new_text\"")?;
    if old.is_empty() {
        return Err("old_text is empty; use write_file to write a whole file".into());
    }
    if old == new {
        return Err("old_text and new_text are the same".into());
    }
    let src = std::fs::read_to_string(&path).map_err(|e| format!("{shown}: {e}"))?;
    let n = src.matches(old).count();
    let all = a.get("replace_all").and_then(|v| v.as_bool()).unwrap_or(false);
    if n == 0 {
        return Err(format!("old_text was not found in {shown}. It must match exactly, spaces and line breaks included; read_file shows the current text"));
    }
    if n > 1 && !all {
        return Err(format!("old_text occurs {n} times in {shown}; include more of the surrounding lines so it occurs once, or set replace_all"));
    }
    let at = src.find(old).unwrap_or(0);
    let out = if all { src.replace(old, new) } else { src.replacen(old, new, 1) };
    std::fs::write(&path, &out).map_err(|e| format!("{shown}: {e}"))?;
    let line = src[..at].lines().count().max(1);
    let next = if shown.ends_with(".js") { " Next: check." } else { "" };
    Ok((vec![text(format!("edited {shown}: replaced {} occurrence{} (first at line {line}).{next}", if all { n } else { 1 }, if all && n > 1 { "s" } else { "" }))], Some(json!({"path": shown, "replaced": if all { n } else { 1 }}))))
}

fn out_dir(game: &str) -> PathBuf {
    let dir = Path::new(game).parent().map(|p| p.to_path_buf()).unwrap_or_default().join(".playset");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn stem(game: &str) -> String {
    Path::new(game).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "game".into())
}

fn drive_opts(a: &Value) -> Result<DriveOpts, String> {
    let mut d = DriveOpts { bot: str_arg(a, "bot").map(|s| s.to_string()), ..DriveOpts::default() };
    if let Some(s) = num_arg(a, "seed") {
        d.seed = s as u64;
    }
    if let Some(Value::Object(m)) = a.get("set") {
        for (k, v) in m {
            let x = v.as_f64().ok_or_else(|| format!("set.{k} must be a number"))?;
            parse_set(&format!("{k}={x}"), &mut d.tunables, &mut d.overrides)?;
        }
    }
    Ok(d)
}

pub fn find_guide(_near: Option<&Path>) -> Option<(PathBuf, String)> {
    if let Ok(p) = std::env::var("PLAYSET_GUIDE") {
        if let Ok(s) = std::fs::read_to_string(&p) {
            return Some((PathBuf::from(p), s));
        }
    }
    Some((PathBuf::from("AGENTS.md"), include_str!("../../../AGENTS.md").to_string()))
}

fn builtin_guide() -> String {
    let mut s = String::from("# Playset\n\nA game is one JavaScript file that calls the global `g`. Loop: new_game -> edit -> check -> playtest -> screenshot/clip -> export_web.\n\nMinimal game:\n\n```js\ng.title(\"Hop\", { goal: \"Reach the green box\" })\ng.world({ sky: \"day\", ground: \"grass\" })\nconst p = g.spawn(\"capsule\", { at: [0, 1, 0], control: \"platformer\", tag: \"player\" })\ng.camera.follow(p)\ng.spawn(\"box\", { at: [0, 0.5, 8], color: \"lime\", tag: \"goal\" })\n```\n\nBuilt-in rules: touching `pickup`/`coin` scores and removes it, touching `goal` wins (after all pickups), `hazard`/`enemy`/`bullet` hurt, falling below the world respawns. Use `g.tune(name, value, { min, max })` for numbers the playtester may sweep.\n\n");
    s.push_str("## API\n\n");
    for (sig, _) in api_entries() {
        s.push_str(&format!("- `{sig}`\n"));
    }
    for (kind, names) in name_lists() {
        s.push_str(&format!("\n{kind}: {}\n", names.join(", ")));
    }
    s
}

fn api_entries() -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut scope = "";
    for (i, line) in playset_script::PRELUDE.lines().enumerate() {
        let t = line.trim_start();
        let indent = line.len() - t.len();
        if indent == 2 {
            scope = if t.starts_with("class Entity") {
                "e."
            } else if t.starts_with("const g = {") {
                "g."
            } else if t.starts_with("const camera = {") {
                "g.camera."
            } else if t.starts_with("const ui = {") {
                "g.ui."
            } else {
                ""
            };
            continue;
        }
        if scope.is_empty() || indent != 4 {
            continue;
        }
        let name_end = t.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(0);
        if name_end == 0 {
            continue;
        }
        let (name, rest) = t.split_at(name_end);
        let sig = if let Some(r) = rest.strip_prefix('(') {
            let close = r.find(')').unwrap_or(r.len());
            format!("{scope}{name}({})", &r[..close])
        } else if t.starts_with("get ") || t.starts_with("set ") {
            let n = t[4..].split('(').next().unwrap_or("");
            format!("{scope}{n}")
        } else if rest.starts_with(':') {
            format!("{scope}{name}")
        } else {
            continue;
        };
        if name.starts_with('_') || name == "constructor" {
            continue;
        }
        if !out.iter().any(|(s, _): &(String, u32)| *s == sig) {
            out.push((sig, i as u32 + 1));
        }
    }
    out
}

fn name_lists() -> Vec<(&'static str, Vec<String>)> {
    let n = playset_playtest::check::Names::engine();
    let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    vec![
        ("prefabs", v(&n.prefabs)),
        ("skies", v(&n.skies)),
        ("colours", v(&n.colors)),
        ("sounds", v(&n.sfx)),
        ("music", v(&n.music)),
        ("effects", v(&n.fx)),
        ("controllers", v(playset_playtest::check::CONTROLLERS)),
        ("ai", v(playset_playtest::check::AIS)),
    ]
}

fn api_search(q: &str) -> String {
    const SKY: &[(&str, &str)] = &[
        ("day", "clear blue sky, high white sun, light haze"),
        ("golden", "the default: low warm sun, long shadows, golden light"),
        ("sunset", "orange horizon under a violet-blue sky, low sun from the side"),
        ("night", "dark blue sky with stars and dim moonlight; lamps and glowing things stand out"),
        ("overcast", "grey cloud cover, soft flat light, thicker fog"),
        ("desert", "pale sandy horizon, strong hot sun, light haze"),
        ("snow", "cold pale-blue sky, bright soft light, misty distance"),
        ("space", "black sky full of stars, no fog, bright sun: for space games"),
        ("dawn", "pink horizon and soft low morning sun"),
        ("cave", "near-black surroundings, dim light, dense fog: for caves and dungeons"),
    ];
    const MUSIC: &[(&str, &str)] = &[
        ("upbeat", "bright major-key pop loop, 124 bpm: platformers, collectathons"),
        ("chiptune", "fast 8-bit arcade loop, 150 bpm: retro and arcade games"),
        ("cozy", "warm gentle major loop, 96 bpm: farming, villages, puzzles"),
        ("lofi", "slow relaxed beat, 80 bpm: chill and idle games"),
        ("racing", "driving minor-key loop, 150 bpm: races and chases"),
        ("tense", "dark suspense loop, 96 bpm: stealth, timers, danger"),
        ("epic", "heroic minor-key loop, 100 bpm: adventures, battles, space"),
        ("spooky", "eerie minor loop, 108 bpm: dungeons, ghosts, night levels"),
        ("boss", "fast aggressive loop, 168 bpm: boss fights and final waves"),
        ("calm", "slow soft major loop, 72 bpm: exploring, menus, sea and snow"),
        ("win", "short victory stinger, plays once"),
        ("lose", "short defeat stinger, plays once"),
    ];
    const SFX: &[(&str, &str)] = &[
        ("jump", "springy jump"),
        ("double_jump", "higher second jump in the air"),
        ("land", "soft thud on landing"),
        ("step", "footstep"),
        ("coin", "bright pickup chime for coins"),
        ("gem", "sparkling chime for gems; rises with pitch"),
        ("pickup", "generic item pickup"),
        ("powerup", "rising power-up sweep"),
        ("heal", "gentle healing shimmer"),
        ("hit", "punchy impact when something is struck"),
        ("hurt", "player takes damage"),
        ("death", "character dies or is knocked out"),
        ("explosion", "big boom"),
        ("small_explosion", "small pop-boom for little blasts"),
        ("laser", "sci-fi laser zap"),
        ("shoot", "gunshot or blaster shot"),
        ("shotgun", "heavy spread shot"),
        ("click", "UI click"),
        ("select", "UI confirm"),
        ("back", "UI cancel or back"),
        ("win", "victory jingle"),
        ("lose", "defeat jingle"),
        ("whoosh", "fast air swoosh: dashes, boost pads, passing objects"),
        ("dash", "quick dash burst"),
        ("splash", "water splash"),
        ("bounce", "rubbery bounce"),
        ("boing", "cartoon spring boing: springs and trampolines"),
        ("boost", "engine boost surge"),
        ("countdown", "countdown beep before a start"),
        ("go", "start signal after the countdown"),
        ("alarm", "warning alarm"),
        ("magic", "magical sparkle cast"),
        ("door", "door opening"),
        ("chest", "treasure chest opening"),
        ("build", "construction thunk when something is built"),
        ("place", "placing an object or tile"),
        ("harvest", "picking a crop"),
        ("water_pour", "watering can pour"),
        ("plant", "planting a seed in soil"),
        ("swing", "weapon swing through the air"),
        ("bow", "bow string release"),
        ("cannon", "heavy cannon blast"),
        ("enemy_die", "enemy defeated"),
        ("level_up", "level-up fanfare"),
        ("ui_hover", "faint UI hover tick"),
        ("error", "error buzz for a refused action"),
        ("pop", "light pop: bubbles, balloons, small pickups"),
        ("punch", "fist punch impact"),
        ("throw", "throwing an object"),
        ("unlock", "lock or gate opening"),
        ("checkpoint", "checkpoint reached"),
        ("tick", "clock tick for timers"),
    ];
    const FX: &[(&str, &str)] = &[
        ("explosion", "fireball burst with smoke and flying debris"),
        ("dust", "small dust puff at the feet"),
        ("sparkle", "twinkling star sparkles: pickups, magic, rewards"),
        ("smoke", "rising smoke plume (continuous)"),
        ("confetti", "colourful confetti shower: wins and celebrations"),
        ("splash", "water splash droplets"),
        ("fire", "burning flames (continuous): campfires, torches, burning things"),
        ("embers", "drifting glowing embers (continuous)"),
        ("magic", "swirling magic motes"),
        ("hit", "impact burst where something is struck"),
        ("coin_burst", "gold coin spray for scoring or loot"),
        ("trail", "fading trail behind a moving thing (continuous)"),
        ("skid", "tyre smoke from skidding (continuous)"),
        ("boost", "speed boost streaks (continuous)"),
        ("snow", "falling snowflakes"),
        ("rain", "falling rain"),
        ("leaves", "drifting leaves"),
        ("heal", "rising green healing glow"),
        ("shockwave", "expanding ground ring"),
        ("debris", "chunks and shards flying apart"),
        ("puff", "soft cloud puff: appear, vanish, poof"),
        ("death", "defeat burst when a character dies"),
        ("jump", "dust kick on take-off"),
        ("land", "dust ring on landing"),
        ("pickup", "sparkle pop when an item is collected"),
        ("portal", "swirling portal glow"),
        ("spark", "metal sparks: scraping, hits on armour"),
        ("drift_sparks", "kart drift sparks from the rear wheels (per step)"),
        ("boost_flame", "exhaust flame while boosting (per step)"),
        ("speed_lines", "radial speed streaks at the camera (per step)"),
        ("exhaust", "idle exhaust puffs"),
        ("dirt", "dirt spray off the track edge"),
    ];
    const KITS: &[(&str, &str)] = &[
        ("island islands beach tropical sky_island floating", "floating_island palm platform rock bush grass flowers cloud boat water coin gem | sky golden day sunset | music upbeat cozy | sfx jump land coin gem splash whoosh | fx splash leaves sparkle dust"),
        ("space spaceship galaxy asteroid asteroids planet stars sci-fi scifi", "spaceship asteroid planet satellite space_station robot portal gem | sky space | music epic tense boss | sfx laser shoot explosion small_explosion boost alarm powerup | fx explosion debris spark shockwave boost_flame portal"),
        ("dungeon dungeons crawler crypt catacomb cave", "dungeon_floor pillar torch chest door key skeleton ghost bat slime golem knight crate barrel spikes button portal | sky cave night | music spooky tense boss | sfx door chest unlock swing hit hurt enemy_die pickup | fx fire embers hit death magic smoke dust"),
        ("farm farming garden crops harvest", "wheat carrot pumpkin soil watering_can scarecrow barn fence windmill well chicken cow sheep pig hut | sky golden day | music cozy calm | sfx plant water_pour harvest place coin | fx leaves dust sparkle splash"),
        ("winter snowy ice christmas", "snowman ice_block pine penguin rock house | sky snow | music calm cozy | sfx step whoosh | fx snow puff"),
        ("sea ocean underwater reef", "fish coral boat water rock palm | sky day | music calm | sfx splash pop | fx splash"),
        ("race racing kart karts car cars", "kart car truck checkpoint traffic_cone tyres flag ramp | sky day sunset | music racing | sfx countdown go boost whoosh hit | fx drift_sparks boost_flame speed_lines exhaust dirt skid spark"),
        ("castle medieval knight kingdom", "castle_wall castle_tower tower knight wizard bridge flag cannon house market_stall well | sky golden | music epic | sfx swing hit cannon bow | fx smoke explosion"),
        ("desert canyon western", "cactus mesa arch_rock rock_tall rock_flat dead_tree | sky desert | music tense | sfx step whoosh | fx dust"),
        ("forest woods woodland", "tree pine birch bush mushroom log stump flowers grass rock fox bunny bear | sky day dawn | music cozy calm | fx leaves"),
        ("defense towers tower_defense td", "tower_arrow tower_cannon tower_magic creep coin | music tense epic | sfx build place shoot cannon enemy_die coin | fx explosion hit coin_burst debris"),
        ("sports football soccer golf bowling", "ball goal bowling_pin golf_flag golf_hole domino plank target | music upbeat | sfx bounce hit click win | fx confetti"),
        ("village town city", "house house_tall hut lamp bench sign fence market_stall well windmill bridge | sky golden | music cozy | sfx step door | fx leaves"),
        ("platformer platform jumping", "platform spring coin gem star heart key checkpoint flag spikes button slime | music chiptune upbeat | sfx jump double_jump land coin boing | fx jump land coin_burst sparkle"),
        ("spooky halloween haunted ghosts", "ghost bat skeleton pumpkin dead_tree lamp torch | sky night | music spooky | sfx magic | fx magic smoke"),
    ];
    let q = q.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() {
        return "give a word, e.g. \"camera\" or \"spawn\"".into();
    }
    let hit = |s: &str| {
        let l = s.to_lowercase();
        words.iter().all(|w| l.contains(w))
    };
    let infos = playset_mesh::prefab_info();
    let aliases = playset_mesh::prefab_aliases();
    let prefab_line = |name: &str| -> Option<String> {
        let info = infos.iter().find(|i| i.name == name)?;
        let mut s = format!("{} ({}): {}", info.name, info.category, info.about);
        if !info.params.is_empty() {
            s.push_str(&format!("; params {}", info.params));
        }
        if info.name != "composite" {
            if let Some(p) = playset_mesh::prefab(name, &playset_mesh::Params::new()) {
                let (lo, hi) = p.bounds();
                let d = hi - lo;
                let about = info.about.to_lowercase();
                let at = if ["pivot", "bottom at", "top at", "top is", "centred", "centered"].iter().any(|k| about.contains(k)) {
                    String::new()
                } else if lo.y >= 0.05 {
                    format!(", it floats {:.1} m above at", lo.y)
                } else if lo.y > -0.2 {
                    ", at is the base".to_string()
                } else if hi.y.abs() < 0.05 {
                    ", at is the top".to_string()
                } else if (lo.y + hi.y).abs() < 0.1 * d.y.max(0.5) {
                    ", at is the centre".to_string()
                } else {
                    format!(", at is {:.1} m above the bottom", -lo.y)
                };
                s.push_str(&format!(". g.spawn(\"{name}\", {{ at: [0, 0, 0], size: {:.1} }})  // as built {:.1} x {:.1} x {:.1} m (w h d){at}", d.max_element(), d.x, d.y, d.z));
            }
        }
        Some(s)
    };
    let named = |kind: &str, name: &str| -> Option<String> {
        let (table, call): (&[(&str, &str)], String) = match kind {
            "sky" => (SKY, format!("g.world({{ sky: \"{name}\" }})")),
            "music" => (MUSIC, format!("g.music(\"{name}\")")),
            "sfx" => (SFX, format!("g.sfx(\"{name}\")")),
            _ => (FX, format!("g.fx(\"{name}\", pos)")),
        };
        table.iter().find(|(n, _)| *n == name).map(|(_, d)| format!("{kind} {name}: {d}. {call}"))
    };
    let engine = playset_playtest::check::Names::engine();
    let kinds: [(&str, &[&str], &Vec<&str>); 4] = [
        ("sky", &["sky", "skies"], &engine.skies),
        ("music", &["music", "song", "songs"], &engine.music),
        ("sfx", &["sfx", "sound", "sounds"], &engine.sfx),
        ("fx", &["fx", "effect", "effects", "particles"], &engine.fx),
    ];
    let mut out: Vec<String> = Vec::new();
    let push = |out: &mut Vec<String>, l: String| {
        if !out.contains(&l) {
            out.push(l);
        }
    };
    if let Some(n) = playset_mesh::resolve_name(&words.join("_")) {
        if let Some(l) = prefab_line(n) {
            push(&mut out, l);
        }
    }
    for (keys, members) in KITS {
        let picked = words.iter().any(|w| keys.split_whitespace().any(|k| k == *w || (w.len() >= 4 && (w.starts_with(k) || k.starts_with(w)))));
        if !picked {
            continue;
        }
        push(&mut out, format!("kit {}:", keys.split_whitespace().next().unwrap_or("")));
        let mut kind = "prefab";
        for tok in members.split_whitespace() {
            match tok {
                "|" => {}
                "sky" | "music" | "sfx" | "fx" => kind = tok,
                n if kind == "prefab" => {
                    if let Some(l) = prefab_line(n) {
                        push(&mut out, l);
                    }
                }
                n => {
                    if let Some(l) = named(kind, n) {
                        push(&mut out, l);
                    }
                }
            }
        }
    }
    let fns: Vec<String> = api_entries().into_iter().filter(|(s, _)| hit(s)).map(|(s, _)| s).collect();
    for f in fns.iter().take(20) {
        push(&mut out, f.clone());
    }
    let kind_word = |ws: &[&str]| words.len() == 1 && ws.contains(&words[0]);
    if kind_word(&["prefab", "prefabs", "models", "model"]) {
        push(&mut out, format!("prefabs: {}", infos.iter().map(|i| i.name).collect::<Vec<_>>().join(", ")));
    } else {
        let mut extra: Vec<&str> = Vec::new();
        let mut shown = 0;
        for i in &infos {
            let al: Vec<&str> = aliases.iter().filter(|(_, t)| *t == i.name).map(|(a, _)| *a).collect();
            if !hit(&format!("{} {} {} {}", i.name, i.category, i.about, al.join(" "))) {
                continue;
            }
            if shown < 20 {
                if let Some(l) = prefab_line(i.name) {
                    push(&mut out, l);
                }
                shown += 1;
            } else {
                extra.push(i.name);
            }
        }
        if !extra.is_empty() {
            push(&mut out, format!("more prefabs: {}", extra.join(", ")));
        }
    }
    for (kind, ws, names) in &kinds {
        let all = kind_word(ws);
        for n in names.iter() {
            if let Some(l) = named(kind, n) {
                if all || hit(&l[..l.rfind(". ").unwrap_or(l.len())]) {
                    push(&mut out, l);
                }
            } else if all || hit(n) {
                push(&mut out, format!("{kind} {n}"));
            }
        }
    }
    for (kind, names) in name_lists() {
        if matches!(kind, "prefabs" | "skies" | "sounds" | "music" | "effects") {
            continue;
        }
        let m: Vec<&String> = names.iter().filter(|n| hit(n)).collect();
        if hit(kind) {
            push(&mut out, format!("{kind}: {}", names.join(", ")));
        } else if !m.is_empty() {
            push(&mut out, format!("{kind}: {}", m.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    if let Some((p, g)) = find_guide(None) {
        let mut n = 0;
        for (i, l) in g.lines().enumerate() {
            if hit(l) && n < 8 {
                push(&mut out, format!("{}:{}: {}", p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), i + 1, l.trim()));
                n += 1;
            }
        }
    }
    if out.is_empty() {
        let all: Vec<String> = api_entries().into_iter().map(|(s, _)| s).collect();
        let names: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
        let near = playset_playtest::check::did_you_mean(&q, &names);
        return match near {
            Some(n) => format!("nothing matches \"{q}\". Did you mean {n}?"),
            None => format!("nothing matches \"{q}\". Try spawn, camera, world, tune, onTouch, ui, sfx, track."),
        };
    }
    if out.len() > 60 {
        let more = out.len() - 58;
        out.truncate(58);
        out.push(format!("... {more} more lines; add a word to narrow the search"));
    }
    out.join("\n") + "\n"
}

pub fn input_at(script: &str, frame: u64) -> Option<playset_scene::Input> {
    let mut t = 0u64;
    for tok in script.split_whitespace() {
        let split = tok.find(|c: char| c.is_ascii_digit()).unwrap_or(tok.len());
        let (keys, n) = tok.split_at(split);
        let n: u64 = if n.is_empty() { 1 } else { n.parse().unwrap_or(1) };
        if frame < t + n {
            let mut i = playset_scene::Input::default();
            for k in keys.chars() {
                match k.to_ascii_uppercase() {
                    'W' => i.move_dir[1] = 1.0,
                    'S' => i.move_dir[1] = -1.0,
                    'A' => i.move_dir[0] = -1.0,
                    'D' => i.move_dir[0] = 1.0,
                    'J' => i.jump = true,
                    'F' => i.fire = true,
                    'E' => i.action = true,
                    'H' => i.alt = true,
                    _ => {}
                }
            }
            return Some(i);
        }
        t += n;
    }
    None
}

pub fn validate_inputs(script: &str) -> Result<u64, String> {
    let mut total = 0u64;
    for tok in script.split_whitespace() {
        let split = tok.find(|c: char| c.is_ascii_digit()).unwrap_or(tok.len());
        let (keys, n) = tok.split_at(split);
        if let Some(bad) = keys.chars().find(|c| !"WASDJFEHwasdjfeh.".contains(*c)) {
            return Err(format!("input token \"{tok}\": unknown key '{bad}'. Keys: W A S D J F E H and . for nothing, then a frame count, e.g. \"W30 WJ10 .20\""));
        }
        total += if n.is_empty() { 1 } else { n.parse::<u64>().map_err(|_| format!("input token \"{tok}\": bad frame count"))? };
    }
    if total == 0 {
        return Err("inputs is empty; example \"W60 WJ20 .30\"".into());
    }
    Ok(total.min(60 * 600))
}

fn run_steps(a: &Value) -> Result<(Vec<Value>, Value), String> {
    let path = game_path(a)?;
    let inputs = str_arg(a, "inputs").ok_or("missing \"inputs\", e.g. \"W60 WJ20 .30\"")?;
    let frames = validate_inputs(inputs)?;
    let mut d = Driver::new(&path, &DriveOpts { bot: Some("none".into()), seed: num_arg(a, "seed").unwrap_or(1.0) as u64, ..DriveOpts::default() })?;
    let mut lines = Vec::new();
    let mut events = Vec::new();
    let mut track = Vec::new();
    let mut err = None;
    for f in 0..frames {
        let i = input_at(inputs, f).unwrap_or_default();
        if let Err(e) = d.sim.game.step(&i) {
            err = Some(e.to_string());
            break;
        }
        for ev in d.sim.game.events() {
            if matches!(ev.kind.as_str(), "spawned" | "destroyed" | "metric") {
                continue;
            }
            let who = |id: Option<u32>| id.and_then(|i| d.sim.game.with_core(|c| c.observe().entities.iter().find(|e| e.id == i).map(|e| format!("{}#{}", e.prefab, i)))).unwrap_or_else(|| id.map(|i| format!("#{i}")).unwrap_or_default());
            let s = format!("{:6.2} s  {} {} {} {}", ev.time, ev.kind, who(ev.a), who(ev.b), if ev.text.is_empty() { if ev.value != 0.0 { format!("{}", ev.value) } else { String::new() } } else { ev.text.clone() });
            events.push(s.trim_end().to_string());
        }
        if f % 30 == 29 || f + 1 == frames {
            if let Some(p) = d.sim.game.player() {
                let sp = (p.vel[0] * p.vel[0] + p.vel[2] * p.vel[2]).sqrt();
                track.push(json!({"t": p.pos, "time": d.time()}));
                lines.push(format!("{:6.2} s  player ({:.2}, {:.2}, {:.2})  speed {:.1} m/s  vy {:.1}{}", d.time(), p.pos[0], p.pos[1], p.pos[2], sp, p.vel[1], if p.grounded { "  grounded" } else { "" }));
            }
        }
    }
    let st = d.sim.game.status();
    let logs = d.sim.game.take_logs();
    let mut out = format!("{} frames ({:.2} s) of {}\nstate {} score {} health {} lives {}\n\nplayer every 0.5 s:\n{}\n", frames, frames as f32 / 60.0, d.loader.file_name(), st.state.name(), st.score, st.health.map(|h| format!("{h}")).unwrap_or_else(|| "-".into()), st.lives, lines.join("\n"));
    if !events.is_empty() {
        out.push_str(&format!("\nevents:\n{}\n", events.iter().take(80).cloned().collect::<Vec<_>>().join("\n")));
    }
    if !logs.is_empty() {
        out.push_str(&format!("\nlogs:\n{}\n", logs.iter().take(40).cloned().collect::<Vec<_>>().join("\n")));
    }
    if let Some(e) = &err {
        out.push_str(&format!("\nscript error: {e}\n"));
    }
    let mut content = vec![text(out)];
    if a.get("screenshot").and_then(|v| v.as_bool()).unwrap_or(false) {
        let mut v = View::new(960, 540)?;
        content.push(png(&v.capture(&mut d, None)));
    }
    let structured = json!({"state": st.state.name(), "score": st.score, "time": st.time, "won": st.state.name() == "won", "events": events, "error": err, "track": track});
    Ok((content, structured))
}

fn call(name: &str, a: &Value) -> Result<(Vec<Value>, Option<Value>), String> {
    match name {
        "guide" => {
            let near = str_arg(a, "path").map(Path::new);
            let g = find_guide(near).map(|(_, t)| t).unwrap_or_else(builtin_guide);
            Ok((vec![text(g)], None))
        }
        "new_game" => {
            let path = str_arg(a, "path").ok_or("missing \"path\"")?;
            let genre = str_arg(a, "genre").unwrap_or("platformer");
            let src = STARTERS.iter().find(|s| s.0 == genre).map(|s| s.1).ok_or_else(|| format!("unknown genre \"{genre}\"; genres: {}", STARTERS.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")))?;
            confine(path)?;
            need_ext(path, &["js"], "a .js game file")?;
            let p = Path::new(path);
            if p.exists() && !a.get("overwrite").and_then(|v| v.as_bool()).unwrap_or(false) {
                return Err(format!("{path} already exists; pass \"overwrite\": true to replace it"));
            }
            if let Some(dir) = p.parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                }
            }
            std::fs::write(p, src).map_err(|e| format!("{path}: {e}"))?;
            Ok((vec![text(format!("wrote {path} ({genre} starter, {} lines). Next: check, then playtest, then screenshot.\n\n{src}", src.lines().count()))], Some(json!({"path": path, "genre": genre}))))
        }
        "check" => {
            let path = game_path(a)?;
            let c = crate::check::check_game(&path, num_arg(a, "seconds").unwrap_or(5.0) as f32, true)?;
            let mut content = vec![text(c.report.to_text())];
            if let Some(img) = &c.image {
                content.push(png(img));
            }
            Ok((content, serde_json::from_str(&c.report.to_json()).ok()))
        }
        "playtest" => {
            let path = game_path(a)?;
            let mut cfg = playset_playtest::Config::default();
            if let Some(r) = num_arg(a, "runs") {
                cfg.runs_per_skill = (r as usize).clamp(1, 64);
            }
            let mut args = vec![];
            if let Some(s) = str_arg(a, "skill") {
                args.extend(["--skill".to_string(), s.to_string()]);
            }
            if let Some(b) = str_arg(a, "bot") {
                args.extend(["--bot".to_string(), b.to_string()]);
            }
            let parsed = crate::playtest::config_from(&crate::drive::Args::parse(&args, &[]))?;
            cfg.skills = parsed.skills;
            cfg.bot = parsed.bot;
            if let Some(s) = num_arg(a, "seconds") {
                cfg.max_time = (s as f32).clamp(1.0, 3600.0);
            }
            if let Some(s) = num_arg(a, "seed") {
                cfg.seed = s as u64;
            }
            if let Some(f) = a.get("fixes").and_then(|v| v.as_bool()) {
                cfg.fixes = f;
            }
            let d = drive_opts(a)?;
            cfg.tunables = d.tunables;
            cfg.overrides = d.overrides;
            let r = crate::playtest::run(&path, &cfg)?;
            Ok((vec![text(r.to_text())], serde_json::from_str(&r.to_json()).ok()))
        }
        "screenshot" => {
            let path = game_path(a)?;
            let out = out_arg(a, &["png"], "a .png image")?;
            let mut o = crate::shot::ShotOpts { drive: drive_opts(a)?, ..crate::shot::ShotOpts::default() };
            if let Some(t) = num_arg(a, "at") {
                o.at = t as f32;
            }
            if let Some(s) = str_arg(a, "angles").or(str_arg(a, "angle")) {
                o.angles = vec![s.to_string()];
            }
            if let Some(s) = str_arg(a, "size") {
                o.size = crate::drive::parse_size(s)?;
            }
            let shot = crate::shot::shoot(&path, &o)?;
            let out = out.unwrap_or_else(|| out_dir(&path).join(format!("{}-shot.png", stem(&path))));
            if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&out, media::encode_png(&shot.image)).map_err(|e| format!("{}: {e}", out.display()))?;
            let show = if shot.image.w > 1600 { shot.image.fit(1600, 1600) } else { shot.image.clone() };
            Ok((vec![text(format!("saved {}\n{}", out.display(), shot.summary)), png(&show)], Some(json!({"path": out.display().to_string(), "error": shot.error}))))
        }
        "clip" => {
            let path = game_path(a)?;
            let out = out_arg(a, &["gif", "mp4"], "a .gif or .mp4 file")?;
            let mut o = crate::clip::ClipOpts { drive: drive_opts(a)?, ..crate::clip::ClipOpts::default() };
            if let Some(s) = num_arg(a, "seconds") {
                o.seconds = s as f32;
            }
            if let Some(s) = num_arg(a, "start") {
                o.start = s as f32;
            }
            if let Some(s) = num_arg(a, "fps") {
                o.fps = Some(s as f32);
            }
            if let Some(s) = str_arg(a, "size") {
                o.size = Some(crate::drive::parse_size(s)?);
            }
            if let Some(s) = str_arg(a, "angle") {
                o.angle = s.to_string();
            }
            let out = out.unwrap_or_else(|| out_dir(&path).join(format!("{}-clip.gif", stem(&path))));
            let c = crate::clip::clip(&path, &out, &o)?;
            Ok((vec![text(format!("files: {}\n{}", c.files.join(", "), c.summary)), png(&c.sheet)], Some(json!({"files": c.files, "error": c.error}))))
        }
        "export_web" => {
            let path = game_path(a)?;
            let out = out_arg(a, &["html", "htm"], "an .html file")?.map(|p| p.display().to_string()).unwrap_or_else(|| Path::new(&path).parent().unwrap_or(Path::new(".")).join("dist").join(format!("{}.html", stem(&path))).display().to_string());
            if Path::new(&out).exists() {
                let old = std::fs::read(&out).map_err(|e| format!("{out}: {e}"))?;
                if !String::from_utf8_lossy(&old).contains("id=\"ps-wasm\"") {
                    return Err(format!("{out} already exists and is not a Playset export, so export_web will not replace it; pass another \"out\" or delete the file first"));
                }
            }
            if let Some(dir) = Path::new(&out).parent() {
                if !dir.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(dir);
                }
            }
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let mut cmd = std::process::Command::new(exe);
            cmd.args(["export", &path, "-o", &out]);
            if let Some(t) = str_arg(a, "title") {
                cmd.args(["--title", t]);
            }
            let o = cmd.output().map_err(|e| e.to_string())?;
            let msg = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            if o.status.code() == Some(2) && msg.contains("usage: playset <") {
                return Err("export_web is not available in this build yet (the web exporter has not landed)".into());
            }
            if !o.status.success() {
                return Err(format!("export failed: {}", msg.trim()));
            }
            Ok((vec![text(msg.trim().to_string())], Some(json!({"out": out}))))
        }
        "api_search" => Ok((vec![text(api_search(str_arg(a, "query").unwrap_or("")))], None)),
        "run_steps" => run_steps(a).map(|(c, s)| (c, Some(s))),
        "read_file" => read_file(a),
        "write_file" => write_file(a),
        "edit_file" => edit_file(a),
        _ => Err(format!("unknown tool \"{name}\"; tools: {}", tools().as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect::<Vec<_>>().join(", "))),
    }
}

fn call_safe(name: &str, a: &Value) -> Result<(Vec<Value>, Option<Value>), String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(name, a))) {
        Ok(r) => r,
        Err(p) => {
            let m = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "unknown panic".into());
            Err(format!("internal error in {name}: {m}"))
        }
    }
}

pub fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let id = id?;
    let result: Result<Value, (i64, String)> = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or(VERSIONS[1]);
            let ver = if VERSIONS.contains(&asked) { asked } else { VERSIONS[1] };
            Ok(json!({
                "protocolVersion": ver,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "playset", "title": "Playset 3D game engine", "version": env!("CARGO_PKG_VERSION")},
                "instructions": "Playset makes 3D browser games from one JavaScript file. Read guide once, start with new_game, run check after every edit, playtest to learn whether novice and expert players can win and why not, look at screenshot and clip before calling a game done, then export_web. A game is done only when check has no errors and the last playtest reports no too_easy, too_hard, stuck, lose_at_start or goal_overshoot. Every tool reads and writes only inside the folder the server runs in; a client without its own file tools can use read_file, write_file and edit_file there."
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let known = tools().as_array().unwrap().iter().any(|t| t["name"] == name);
            if !known {
                Err((-32602, format!("unknown tool \"{name}\"")))
            } else {
                match call_safe(name, &args) {
                    Ok((content, _)) => Ok(json!({"content": content, "isError": false})),
                    Err(e) => Ok(json!({"content": [text(e)], "isError": true})),
                }
            }
        }
        "resources/list" => Ok(json!({"resources": []})),
        "resources/templates/list" => Ok(json!({"resourceTemplates": []})),
        "prompts/list" => Ok(json!({"prompts": []})),
        _ => Err((-32601, format!("method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err((code, m)) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": m}}),
    })
}

pub fn serve() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let parsed: Result<Value, _> = serde_json::from_str(&line);
        let replies: Vec<Value> = match parsed {
            Ok(Value::Array(items)) => items.iter().filter_map(handle).collect(),
            Ok(v) => handle(&v).into_iter().collect(),
            Err(e) => vec![json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("parse error: {e}")}})],
        };
        if replies.len() > 1 {
            writeln!(out, "{}", Value::Array(replies))?;
        } else {
            for r in replies {
                writeln!(out, "{r}")?;
            }
        }
        out.flush()?;
    }
    Ok(())
}

pub fn main(_args: &[String]) -> i32 {
    match serve() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("mcp: {e}");
            1
        }
    }
}
