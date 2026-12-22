use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Mcp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Mcp {
    fn start() -> Mcp {
        let bin = std::env::var("PLAYSET_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_playset").to_string());
        let mut child = Command::new(bin).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().expect("start playset mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut m = Mcp { child, stdin, stdout, next: 1 };
        m.call("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}));
        writeln!(m.stdin, "{}", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).unwrap();
        m
    }
    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        writeln!(self.stdin, "{}", json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})).unwrap();
        self.stdin.flush().unwrap();
        let mut s = String::new();
        self.stdout.read_line(&mut s).unwrap();
        serde_json::from_str(&s).unwrap_or_else(|e| panic!("bad reply {s}: {e}"))
    }
    fn search(&mut self, q: &str) -> String {
        let r = self.call("tools/call", json!({"name": "api_search", "arguments": {"query": q}}));
        r["result"]["content"].as_array().unwrap().iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn prefab_hits_carry_description_params_and_a_spawn_example() {
    let mut m = Mcp::start();
    let t = m.search("floating_island");
    let first = t.lines().next().unwrap_or("");
    assert!(first.starts_with("floating_island (nature): floating island: grass top"), "{t}");
    assert!(first.contains("params seed, color (grass), earth, rock, radius, depth, decor"), "{t}");
    assert!(first.contains("g.spawn(\"floating_island\", { at: [0, 0, 0], size: "), "{t}");
    assert!(first.contains("(top is y=0)") && first.contains("// as built "), "{t}");
    let alias = m.search("sky island");
    assert!(alias.lines().next().unwrap_or("").starts_with("floating_island (nature)"), "{alias}");
    let crate_hit = m.search("crate");
    assert!(crate_hit.contains("crate (prop): wooden crate") && crate_hit.contains("at is the base"), "{crate_hit}");
}

#[test]
fn kits_return_prefabs_sky_music_sounds_and_effects() {
    let mut m = Mcp::start();
    for (q, want) in [
        ("island", &["kit island:", "floating_island (nature)", "palm (nature)", "sky golden:", "music upbeat:", "sfx splash:", "fx splash:"][..]),
        ("space", &["kit space:", "spaceship (vehicle)", "asteroid (space)", "planet (space)", "space_station (space)", "sky space:", "music epic:", "sfx laser:", "fx explosion:"][..]),
        ("dungeon", &["kit dungeon:", "dungeon_floor (dungeon)", "pillar (dungeon)", "torch (prop)", "chest (prop)", "skeleton (character)", "sky cave:", "music spooky:", "sfx door:", "fx fire:"][..]),
    ] {
        let t = m.search(q);
        let n = t.lines().count();
        println!("{q}: {n} lines");
        assert!(n <= 60, "{q}: {n} lines\n{t}");
        for w in want {
            assert!(t.lines().any(|l| l.starts_with(w)), "{q}: no line starting {w:?}\n{t}");
        }
    }
}

#[test]
fn every_sound_music_effect_and_sky_has_a_line() {
    let mut m = Mcp::start();
    let names = playset_playtest::check::Names::engine();
    for (kind, list) in [("sfx", &names.sfx), ("music", &names.music), ("fx", &names.fx), ("sky", &names.skies)] {
        for n in list.iter() {
            let t = m.search(n);
            let head = format!("{kind} {n}: ");
            let line = t.lines().find(|l| l.starts_with(&head)).unwrap_or_else(|| panic!("no description line for {kind} {n}:\n{t}"));
            assert!(line.len() > head.len() + 8, "{line}");
        }
    }
    for q in ["sfx", "sounds", "music", "fx", "sky", "explosion", "camera", "boost"] {
        let n = m.search(q).lines().count();
        assert!(n <= 60, "{q}: {n} lines");
    }
}
