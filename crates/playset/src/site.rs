use crate::export::{html_escape, opts_for, page};
use serde_json::Value;
use std::path::{Path, PathBuf};

const INDEX: &str = include_str!("../../../web/site/index.html");
const COVER_NAMES: &[&str] = &["cover", "shot", "screenshot"];
const COVER_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp"];

struct Entry {
    slug: String,
    title: String,
    prompt: String,
    followups: Vec<String>,
    made: String,
    source: Option<String>,
    cover: Option<String>,
    bytes: usize,
    order: i64,
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let t = out.trim_matches('-').to_string();
    if t.is_empty() {
        "game".into()
    } else {
        t
    }
}

fn find_cover(dir: &Path) -> Option<PathBuf> {
    for n in COVER_NAMES {
        for e in COVER_EXTS {
            let p = dir.join(format!("{n}.{e}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn read_prompt(dir: &Path, meta: &Value) -> String {
    if let Some(p) = meta["prompt"].as_str() {
        return p.trim().to_string();
    }
    for n in ["prompt.txt", "prompt.md"] {
        if let Ok(s) = std::fs::read_to_string(dir.join(n)) {
            return s.trim().to_string();
        }
    }
    String::new()
}

fn made_line(meta: &Value) -> String {
    let (Some(secs), Some(turns)) = (meta["wall_seconds"].as_f64(), meta["agent_turns"].as_i64()) else {
        return String::new();
    };
    let mins = (secs / 60.0).max(1.0).round() as i64;
    let asks = meta["user_turns"].as_i64().unwrap_or(1);
    let asks = if asks <= 1 { "one prompt".to_string() } else { format!("{asks} messages") };
    format!("Made by Claude Code in {mins} min from {asks}, {turns} agent turns.")
}

pub fn feature_first(count: usize) -> bool {
    count >= 7 && (count - 1) % 6 == 0
}

fn card(e: &Entry, feature: bool) -> String {
    let cover = match &e.cover {
        Some(c) => format!("<img src=\"{}/{}\" alt=\"\" loading=\"lazy\" decoding=\"async\">", e.slug, html_escape(c)),
        None => format!("<div class=\"ph\"><span>{}</span></div>", html_escape(&e.title.chars().next().unwrap_or('?').to_string())),
    };
    let prompt = if e.prompt.is_empty() {
        String::new()
    } else {
        format!("<blockquote><span class=\"lbl\">Prompt</span>{}</blockquote>", html_escape(&e.prompt).replace('\n', "<br>"))
    };
    let followups: String = e.followups.iter().map(|f| format!("<blockquote class=\"fu\"><span class=\"lbl\">Follow-up</span>{}</blockquote>", html_escape(f))).collect();
    let made = match (&e.made, &e.source) {
        (m, _) if m.is_empty() => String::new(),
        (m, Some(u)) => format!("<p class=\"made\">{} <a href=\"{}\">transcript</a></p>", html_escape(m), html_escape(u)),
        (m, None) => format!("<p class=\"made\">{}</p>", html_escape(m)),
    };
    format!(
        "<article class=\"card{feat}\"><a class=\"cover\" href=\"{slug}/\" aria-label=\"Play {t}\">{cover}<span class=\"go\"><svg viewBox=\"0 0 24 24\" fill=\"currentColor\"><path d=\"M7 4.6v14.8c0 .8.9 1.3 1.6.9l11.6-7.4c.6-.4.6-1.4 0-1.8L8.6 3.7C7.9 3.3 7 3.8 7 4.6z\"/></svg></span></a><div class=\"body\"><h2><a href=\"{slug}/\">{t}</a></h2>{prompt}{followups}{made}<div class=\"foot\"><a class=\"play\" href=\"{slug}/\">Play</a><span class=\"size\">{mb:.1} MB, one file</span></div></div></article>",
        slug = e.slug,
        t = html_escape(&e.title),
        cover = cover,
        prompt = prompt,
        followups = followups,
        made = made,
        mb = e.bytes as f64 / 1e6,
        feat = if feature { " feature" } else { "" }
    )
}

pub fn build(games: &Path, out: &Path) -> Result<Vec<String>, String> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(games)
        .map_err(|e| format!("cannot read {}: {e}", games.display()))?
        .filter_map(|d| d.ok().map(|d| d.path()))
        .filter(|p| p.join("game.js").is_file())
        .collect();
    if games.join("game.js").is_file() {
        dirs.push(games.to_path_buf());
    }
    dirs.sort();
    if dirs.is_empty() {
        return Err(format!("no games in {}: expected <dir>/<name>/game.js", games.display()));
    }
    std::fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut notes = Vec::new();
    let mut entries = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    for dir in dirs {
        let meta: Value = std::fs::read_to_string(dir.join("meta.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
        let mut o = opts_for(&dir.join("game.js"))?;
        if let Some(t) = meta["title"].as_str() {
            o.title = t.to_string();
        }
        let prompt = read_prompt(&dir, &meta);
        let base = slugify(dir.file_name().and_then(|s| s.to_str()).unwrap_or(&o.title));
        let mut slug = base.clone();
        let mut n = 2;
        while !used.insert(slug.clone()) {
            slug = format!("{base}-{n}");
            n += 1;
        }
        let gdir = out.join(&slug);
        std::fs::create_dir_all(&gdir).map_err(|e| format!("cannot create {}: {e}", gdir.display()))?;
        let cover = find_cover(&dir).map(|src| {
            let name = format!("cover.{}", src.extension().and_then(|e| e.to_str()).unwrap_or("png"));
            let _ = std::fs::copy(&src, gdir.join(&name));
            name
        });
        if cover.is_none() {
            notes.push(format!("{slug}: no cover image (cover.png or shot.png in {}); `node web/test/harness.mjs --covers {}` makes them", dir.display(), games.display()));
        }
        o.description = meta["description"].as_str().map(str::to_string).unwrap_or_else(|| prompt.clone());
        o.og_image = cover.clone();
        let html = page(&o)?;
        std::fs::write(gdir.join("index.html"), &html).map_err(|e| format!("cannot write {}: {e}", gdir.display()))?;
        let followups = meta["followups"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let made = made_line(&meta);
        let source = meta["source_url"].as_str().map(str::to_string);
        entries.push(Entry { slug, title: o.title.clone(), prompt, followups, made, source, cover, bytes: html.len(), order: meta["order"].as_i64().unwrap_or(0) });
    }
    entries.sort_by(|a, b| a.order.cmp(&b.order).then(a.title.to_lowercase().cmp(&b.title.to_lowercase())));
    let feature = feature_first(entries.len());
    let cards: String = entries.iter().enumerate().map(|(i, e)| card(e, feature && i == 0)).collect::<Vec<_>>().join("\n");
    let count = format!("{} game{}", entries.len(), if entries.len() == 1 { "" } else { "s" });
    let index = INDEX.replace("{{CARDS}}", &cards).replace("{{COUNT}}", &count).replace("{{VERSION}}", env!("CARGO_PKG_VERSION"));
    std::fs::write(out.join("index.html"), index).map_err(|e| format!("cannot write index: {e}"))?;
    let _ = std::fs::write(out.join(".nojekyll"), "");
    notes.insert(0, format!("wrote {} with {count}", out.join("index.html").display()));
    Ok(notes)
}

pub fn main(args: &[String]) -> i32 {
    let mut games = None;
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 1;
            }
            a if a.starts_with('-') => {
                eprintln!("usage: playset site <games-dir> -o <out-dir>");
                return 2;
            }
            a => games = Some(PathBuf::from(a)),
        }
        i += 1;
    }
    let (Some(games), Some(out)) = (games, out) else {
        eprintln!("usage: playset site <games-dir> -o <out-dir>");
        return 2;
    };
    match build(&games, &out) {
        Ok(notes) => {
            for n in notes {
                println!("{n}");
            }
            0
        }
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_url_safe() {
        assert_eq!(slugify("Marble Mayhem!"), "marble-mayhem");
        assert_eq!(slugify("---"), "game");
    }
}
