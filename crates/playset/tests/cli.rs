use std::process::Command;

fn playset(args: &[&str]) -> (i32, String, String) {
    let bin = std::env::var("PLAYSET_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_playset").to_string());
    let o = Command::new(bin).args(args).output().expect("run playset");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

#[test]
fn help_lists_every_command_with_what_it_does() {
    for flag in ["--help", "-h", "help"] {
        let (code, out, _) = playset(&[flag]);
        assert_eq!(code, 0, "{flag}");
        for cmd in ["new", "run", "check", "playtest", "shot", "clip", "export", "site", "mcp"] {
            assert!(out.lines().any(|l| l.trim_start().starts_with(cmd) && l.len() > 40), "{flag}: no line for {cmd} in\n{out}");
        }
        assert!(out.lines().count() >= 12, "{out}");
    }
    let (code, _, err) = playset(&["frobnicate"]);
    assert_eq!(code, 2);
    assert!(err.contains("playtest"), "{err}");
}

fn site_with(n: usize) -> Option<String> {
    let dir = std::env::temp_dir().join(format!("playset-site-test-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for i in 0..n {
        let g = dir.join("games").join(format!("g{i}"));
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(g.join("game.js"), format!("g.title(\"Game {i}\")\ng.world({{ ground: \"grass\" }})\n")).unwrap();
        std::fs::write(g.join("meta.json"), format!("{{\"title\": \"Game {i}\", \"order\": {i}, \"prompt\": \"make game {i}\"}}")).unwrap();
    }
    let games = dir.join("games");
    let out = dir.join("site");
    let (code, _, err) = playset(&["site", games.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    if code != 0 && err.contains("built without the web runtime") {
        let _ = std::fs::remove_dir_all(&dir);
        eprintln!("skipped: this playset binary has no web runtime");
        return None;
    }
    assert_eq!(code, 0, "{err}");
    let index = std::fs::read_to_string(out.join("index.html")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    Some(index)
}

#[test]
fn seven_gallery_cards_fill_their_rows() {
    let Some(index) = site_with(7) else { return };
    assert_eq!(index.matches("class=\"card feature\"").count(), 1, "one featured card");
    let first = index.find("<article").unwrap();
    assert_eq!(index[first..].find("class=\"card feature\""), Some("<article ".len()), "the featured card is the first one");
    assert!(index.contains(".card.feature{grid-column:1/-1"), "the featured card spans the whole row");
    let six = site_with(6).unwrap();
    assert_eq!(six.matches("card feature").count(), 0);
}
