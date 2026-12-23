use playset_playtest::check::{check, static_check, Names};
use playset_playtest::sim::GameLoader;

fn guide_blocks() -> Vec<(usize, String)> {
    let path = format!("{}/../../AGENTS.md", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = Vec::new();
    let mut cur: Option<(usize, String)> = None;
    for (i, line) in text.lines().enumerate() {
        match (&mut cur, line.trim_start()) {
            (None, l) if l.starts_with("```js") => cur = Some((i + 1, String::new())),
            (Some(_), l) if l.starts_with("```") => out.push(cur.take().unwrap()),
            (Some((_, s)), _) => {
                s.push_str(line);
                s.push('\n');
            }
            _ => {}
        }
    }
    out
}

fn report(src: &str) -> playset_playtest::report::Report {
    let loader = GameLoader { path: "guide.js".into(), source: src.to_string() };
    check(&loader, 1.0).report
}

#[test]
fn every_guide_snippet_passes_the_static_check() {
    let names = Names::engine();
    let blocks = guide_blocks();
    assert!(blocks.len() >= 18, "found {} js blocks", blocks.len());
    let mut bad = Vec::new();
    for (line, src) in &blocks {
        for f in static_check(src, &names) {
            bad.push(format!("AGENTS.md block at line {line}: {} {} {}", f.code, f.message, f.fix));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn documented_calls_are_known_to_check() {
    let api = playset_playtest::check::g_api();
    for name in ["onStart", "onWin", "onLose", "onLap", "onKeyUp", "rad", "log", "names", "dot", "sub", "maxHealth", "place", "spawn", "camera", "ui", "player"] {
        assert!(api.contains(&name), "g.{name} missing from {api:?}");
    }
    assert!(!api.contains(&"constructor"));
}

#[test]
fn css_colour_names_load_and_pass_check() {
    let src = "g.title(\"Colours\")\ng.world({ sky: \"day\", ground: \"grass\" })\nconst p = g.spawn(\"hero\", { at: [0, 0, 0], control: \"platformer\", tag: \"player\", color: \"dodgerblue\" })\ng.spawn(\"box\", { at: [0, 0.5, 8], color: \"tomato\", tag: \"goal\" })\ng.spawn(\"box\", { at: [3, 0.5, 8], color: \"ivory\" })\ng.spawn(\"box\", { at: [-3, 0.5, 8], color: \"Light Sea Green\" })\n";
    let r = report(src);
    assert!(r.loaded, "{}", r.to_text());
    assert_eq!(r.errors(), 0, "{}", r.to_text());
    assert!(!r.findings.iter().any(|f| f.code == "unknown_color"), "{}", r.to_text());
    let typo = static_check("g.spawn(\"box\", { at: [0, 0.5, 0], color: \"dodgerblu\" })\n", &Names::engine());
    assert!(typo.iter().any(|f| f.code == "unknown_color" && f.fix.contains("dodgerblue")), "{:?}", typo.iter().map(|x| x.fix.clone()).collect::<Vec<_>>());
}

#[test]
fn every_documented_backdrop_loads() {
    for b in ["mountains", "hills", "desert", "snow"] {
        let src = format!("g.world({{ sky: \"day\", ground: \"grass\", backdrop: \"{b}\" }})\nconst p = g.spawn(\"hero\", {{ at: [0, 0, 0], control: \"platformer\", tag: \"player\" }})\ng.spawn(\"flag\", {{ at: [0, 0, 12], tag: \"goal\" }})\n");
        let r = report(&src);
        assert!(r.loaded && r.errors() == 0, "backdrop {b}: {}", r.to_text());
    }
}

#[test]
fn documented_handlers_are_not_flagged() {
    let src = "g.onStart(() => g.banner(\"Go!\"))\ng.onWin(() => g.sfx(\"win\"))\ng.onLose(() => {})\ng.onLap((lap, t) => g.log(lap, t))\ng.onKeyUp(\"shift\", () => {})\nconst a = g.rad(90) + g.dot([1, 0, 0], g.sub([2, 0, 0], [1, 0, 0]))\ng.maxHealth = 3\n";
    let f = static_check(src, &Names::engine());
    assert!(f.is_empty(), "{:?}", f.iter().map(|x| x.message.clone()).collect::<Vec<_>>());
    let typo = static_check("g.onStrat(() => {})\n", &Names::engine());
    assert!(typo.iter().any(|x| x.code == "unknown_api" && x.fix.contains("onStart")), "{:?}", typo.iter().map(|x| x.message.clone()).collect::<Vec<_>>());
}
