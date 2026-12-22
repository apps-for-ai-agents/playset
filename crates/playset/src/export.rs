use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const PAGE: &str = include_str!("../../../web/page.html");
const HOST: &str = include_str!("../../../web/host.js");
const WORKLET: &str = include_str!("../../../web/worklet.js");
const WASM_DEFLATED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/playset_web_bg.wasm.deflate"));
const GLUE: &str = include_str!(concat!(env!("OUT_DIR"), "/playset_web.js"));
const RUNTIME_INFO: &str = include_str!(concat!(env!("OUT_DIR"), "/runtime.json"));

#[derive(Clone, Debug, Default)]
pub struct PageOpts {
    pub name: String,
    pub source: String,
    pub title: String,
    pub description: String,
    pub og_image: Option<String>,
    pub seed: Option<u64>,
    pub backend: Option<String>,
}

pub fn runtime_available() -> bool {
    !WASM_DEFLATED.is_empty() && !GLUE.is_empty()
}

fn wasm_raw_size() -> u64 {
    serde_json::from_str::<Value>(RUNTIME_INFO).ok().and_then(|v| v["wasm"].as_u64()).unwrap_or(0)
}

pub fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn json_in_html(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default().replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026")
}

fn script_safe(js: &str) -> String {
    let mut out = String::with_capacity(js.len());
    let lower = js.to_ascii_lowercase();
    let mut last = 0;
    for (i, _) in lower.match_indices("</script") {
        out.push_str(&js[last..i]);
        out.push_str("<\\/");
        last = i + 2;
    }
    out.push_str(&js[last..]);
    out
}

fn fill(html: &str, tag: &str, replacement: &str) -> Result<String, String> {
    if html.matches(tag).count() != 1 {
        return Err(format!("web/page.html must contain `{tag}` exactly once"));
    }
    Ok(html.replacen(tag, replacement, 1))
}

pub fn title_from_source(src: &str) -> Option<String> {
    let at = src.find("g.title(")? + "g.title(".len();
    let rest = src[at..].trim_start();
    let q = rest.chars().next()?;
    if !matches!(q, '"' | '\'' | '`') {
        return None;
    }
    let mut out = String::new();
    let mut esc = false;
    for c in rest[1..].chars() {
        if esc {
            out.push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == q {
            return Some(out).filter(|s| !s.trim().is_empty());
        } else {
            out.push(c);
        }
    }
    None
}

pub fn page(o: &PageOpts) -> Result<String, String> {
    if !runtime_available() {
        return Err("this playset binary was built without the web runtime: run `web/build.sh` (needs the wasm32-unknown-unknown target, wasm-bindgen-cli 0.2.130 and ideally wasm-opt), then rebuild playset".into());
    }
    let title = if o.title.trim().is_empty() { "Untitled game".to_string() } else { o.title.trim().to_string() };
    let description = if o.description.trim().is_empty() { format!("{title}, a 3D game made with Playset. Plays in the browser.") } else { o.description.trim().to_string() };
    let mut html = PAGE.replace("{{TITLE}}", &html_escape(&title)).replace("{{DESCRIPTION}}", &html_escape(&description));
    let og = o.og_image.as_ref().map(|u| format!("<meta property=\"og:image\" content=\"{}\">", html_escape(u))).unwrap_or_default();
    html = html.replace("{{OG_IMAGE}}", &og);
    let mut meta = json!({ "title": title, "playset": env!("CARGO_PKG_VERSION") });
    if let Some(s) = o.seed {
        meta["seed"] = json!(s);
    }
    if let Some(b) = &o.backend {
        meta["backend"] = json!(b);
    }
    html = fill(&html, "<script id=\"ps-meta\" type=\"application/json\"></script>", &format!("<script id=\"ps-meta\" type=\"application/json\">{}</script>", json_in_html(&meta)))?;
    html = fill(
        &html,
        "<script id=\"ps-wasm\" type=\"application/octet-stream\"></script>",
        &format!("<script id=\"ps-wasm\" type=\"application/octet-stream\" data-codec=\"deflate-raw\" data-size=\"{}\">{}</script>", wasm_raw_size(), b64(WASM_DEFLATED)),
    )?;
    let game = json!({ "name": o.name, "source": o.source });
    html = fill(&html, "<script id=\"ps-game\" type=\"application/json\"></script>", &format!("<script id=\"ps-game\" type=\"application/json\">{}</script>", json_in_html(&game)))?;
    html = fill(&html, "<script id=\"ps-worklet\" type=\"text/plain\"></script>", &format!("<script id=\"ps-worklet\" type=\"text/plain\">{}</script>", script_safe(WORKLET)))?;
    html = fill(&html, "<script id=\"ps-glue\"></script>", &format!("<script id=\"ps-glue\">\n{}\n</script>", script_safe(GLUE)))?;
    html = fill(&html, "<script id=\"ps-host\"></script>", &format!("<script id=\"ps-host\">\n{}\n</script>", script_safe(HOST)))?;
    Ok(html)
}

pub fn opts_for(game: &Path) -> Result<PageOpts, String> {
    let source = std::fs::read_to_string(game).map_err(|e| format!("cannot read {}: {e}", game.display()))?;
    let stem = game.file_stem().and_then(|s| s.to_str()).unwrap_or("game");
    let dir_name = game.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str()).unwrap_or(stem);
    let fallback = if stem == "game" { dir_name } else { stem };
    let title = title_from_source(&source).unwrap_or_else(|| fallback.replace(['-', '_'], " "));
    let name = game.file_name().and_then(|s| s.to_str()).unwrap_or("game.js").to_string();
    Ok(PageOpts { name, source, title, ..Default::default() })
}

fn usage() -> i32 {
    eprintln!("usage: playset export <game.js> [-o <out.html>] [--title <text>] [--description <text>] [--seed <n>] [--backend webgl2]");
    2
}

pub fn main(args: &[String]) -> i32 {
    let mut game: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut title = None;
    let mut description = None;
    let mut seed = None;
    let mut backend = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let next = args.get(i + 1).cloned();
        match a {
            "-o" | "--out" => {
                out = next.map(PathBuf::from);
                i += 1;
            }
            "--title" => {
                title = next;
                i += 1;
            }
            "--description" => {
                description = next;
                i += 1;
            }
            "--seed" => {
                seed = next.and_then(|s| s.parse::<u64>().ok());
                i += 1;
            }
            "--backend" => {
                backend = next;
                i += 1;
            }
            "-h" | "--help" => return usage(),
            _ if a.starts_with('-') => {
                eprintln!("error: unknown option {a}");
                return usage();
            }
            _ => game = Some(PathBuf::from(a)),
        }
        i += 1;
    }
    let Some(game) = game else { return usage() };
    let mut o = match opts_for(&game) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    if let Some(t) = title {
        o.title = t;
    }
    if let Some(d) = description {
        o.description = d;
    }
    o.seed = seed;
    o.backend = backend;
    let out = out.unwrap_or_else(|| game.with_extension("html"));
    match page(&o) {
        Ok(html) => {
            if let Err(e) = std::fs::write(&out, &html) {
                eprintln!("error: cannot write {}: {e}", out.display());
                return 1;
            }
            println!("wrote {} ({:.2} MB, engine {:.2} MB packed); open it in a browser or put it on any static host", out.display(), html.len() as f64 / 1_048_576.0, WASM_DEFLATED.len() as f64 / 1_048_576.0);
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
    fn base64_matches_known_vectors() {
        assert_eq!(b64(b""), "");
        assert_eq!(b64(b"f"), "Zg==");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(b64(b"foo"), "Zm9v");
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn title_is_read_from_the_first_call() {
        assert_eq!(title_from_source("g.title(\"Marble \\\"Mayhem\\\"\")\n").as_deref(), Some("Marble \"Mayhem\""));
        assert_eq!(title_from_source("g.title( 'Kart' )").as_deref(), Some("Kart"));
        assert_eq!(title_from_source("g.title(name)"), None);
    }

    #[test]
    fn script_text_cannot_close_its_tag() {
        assert_eq!(script_safe("a</script>b</SCRIPT>"), "a<\\/script>b<\\/SCRIPT>");
        let v = json!({ "source": "x = '</script><!--'" });
        let s = json_in_html(&v);
        assert!(!s.contains('<'));
        assert_eq!(serde_json::from_str::<Value>(&s).unwrap(), v);
    }

    #[test]
    fn template_has_every_slot_once() {
        for tag in ["ps-meta", "ps-wasm", "ps-game", "ps-worklet", "ps-glue", "ps-host"] {
            assert_eq!(PAGE.matches(&format!("id=\"{tag}\"")).count(), 1, "{tag}");
        }
        assert!(!HOST.to_ascii_lowercase().contains("</script"));
        assert!(!WORKLET.to_ascii_lowercase().contains("</script"));
    }
}
