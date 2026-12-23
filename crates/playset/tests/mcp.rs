use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Session {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Session {
    fn start() -> Session {
        Session::start_in(&std::env::current_dir().unwrap())
    }
    fn start_in(dir: &std::path::Path) -> Session {
        let bin = std::env::var("PLAYSET_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_playset").to_string());
        let mut child = Command::new(bin).arg("mcp").current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().expect("start playset mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Session { child, stdin, stdout, next: 1 }
    }
    fn send_raw(&mut self, line: &str) -> Value {
        writeln!(self.stdin, "{line}").unwrap();
        self.stdin.flush().unwrap();
        let mut s = String::new();
        self.stdout.read_line(&mut s).unwrap();
        serde_json::from_str(&s).unwrap_or_else(|e| panic!("bad reply {s}: {e}"))
    }
    fn notify(&mut self, method: &str) {
        writeln!(self.stdin, "{}", json!({"jsonrpc": "2.0", "method": method})).unwrap();
        self.stdin.flush().unwrap();
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let r = self.send_raw(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string());
        assert_eq!(r["id"], json!(id), "{r}");
        r
    }
    fn tool(&mut self, name: &str, args: Value) -> Value {
        let r = self.request("tools/call", json!({"name": name, "arguments": args}));
        r["result"].clone()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn text_of(r: &Value) -> String {
    r["content"].as_array().unwrap().iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn text_first(r: &Value) -> bool {
    r.get("structuredContent").is_none() && r["content"][0]["type"] == "text"
}

fn images(r: &Value) -> usize {
    r["content"].as_array().unwrap().iter().filter(|c| c["type"] == "image").count()
}

#[test]
fn full_session() {
    let dir = std::env::temp_dir().join(format!("playset-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let game = dir.join("hop.js");
    let game_s = game.display().to_string();
    let render = std::env::var("PLAYSET_TEST_RENDER").map(|v| v != "0").unwrap_or(true);

    let mut s = Session::start();
    let init = s.request("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "playset");
    let old = s.request("initialize", json!({"protocolVersion": "2024-11-05"}));
    assert_eq!(old["result"]["protocolVersion"], "2024-11-05");
    let odd = s.request("initialize", json!({"protocolVersion": "1999-01-01"}));
    assert_eq!(odd["result"]["protocolVersion"], "2025-06-18");
    s.notify("notifications/initialized");
    assert_eq!(s.request("ping", json!({}))["result"], json!({}));

    let list = s.request("tools/list", json!({}));
    let names: Vec<String> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    for want in ["guide", "new_game", "check", "playtest", "screenshot", "clip", "export_web", "api_search", "run_steps", "read_file", "write_file", "edit_file"] {
        assert!(names.iter().any(|n| n == want), "missing tool {want}: {names:?}");
    }
    for t in list["result"]["tools"].as_array().unwrap() {
        assert!(t["description"].as_str().unwrap().contains("Example"), "{} has no example", t["name"]);
        assert_eq!(t["inputSchema"]["type"], "object");
    }

    let g = s.tool("guide", json!({}));
    assert_eq!(g["isError"], false);
    assert!(text_of(&g).contains("g.spawn"), "{}", text_of(&g));

    let api = s.tool("api_search", json!({"query": "camera"}));
    assert!(text_of(&api).contains("g.camera.follow"), "{}", text_of(&api));
    let typo = s.tool("api_search", json!({"query": "spwan"}));
    assert!(text_of(&typo).contains("spawn"), "{}", text_of(&typo));

    let made = s.tool("new_game", json!({"path": game_s, "genre": "platformer"}));
    assert_eq!(made["isError"], false, "{}", text_of(&made));
    assert!(made.get("structuredContent").is_none() && text_of(&made).contains("g.spawn"), "{made}");
    assert!(game.exists());
    let again = s.tool("new_game", json!({"path": game_s, "genre": "platformer"}));
    assert_eq!(again["isError"], true);

    let pt = s.tool("playtest", json!({"path": game_s, "runs": 3, "seconds": 60}));
    assert_eq!(pt["isError"], false, "{}", text_of(&pt));
    assert!(pt.get("structuredContent").is_none(), "{pt}");
    assert!(text_of(&pt).lines().next().unwrap_or("").contains(": beatable"), "{}", text_of(&pt));
    assert!(text_of(&pt).contains("wins"), "{}", text_of(&pt));

    let steps = s.tool("run_steps", json!({"path": game_s, "inputs": "W90 WJ20 W60"}));
    assert_eq!(steps["isError"], false, "{}", text_of(&steps));
    assert!(text_of(&steps).contains("player"), "{}", text_of(&steps));
    let bad = s.tool("run_steps", json!({"path": game_s, "inputs": "Q30"}));
    assert_eq!(bad["isError"], true);
    assert!(text_of(&bad).contains("unknown key"), "{}", text_of(&bad));

    let broken = dir.join("broken.js");
    std::fs::write(&broken, "g.world({ sky: \"day\" })\nconst p = g.spawn(\"capsul\", { at: [0, 1, 0], control: \"platformer\", tag: \"player\" })\n").unwrap();
    let ck = s.tool("check", json!({"path": broken.display().to_string()}));
    let t = text_of(&ck);
    assert!(t.contains("capsule"), "{t}");
    assert!(t.contains("line 2") || t.contains(":2"), "{t}");

    let missing = s.tool("check", json!({"path": dir.join("nope.js").display().to_string()}));
    assert_eq!(missing["isError"], true);

    if render {
        let ck = s.tool("check", json!({"path": game_s}));
        assert_eq!(ck["isError"], false, "{}", text_of(&ck));
        assert_eq!(images(&ck), 1, "{}", text_of(&ck));
        assert!(text_first(&ck) && text_of(&ck).lines().next().unwrap_or("").contains(": ok"), "{ck}");
        let shot = s.tool("screenshot", json!({"path": game_s, "at": 1.5, "angles": "all", "size": "640x360"}));
        assert_eq!(shot["isError"], false, "{}", text_of(&shot));
        assert_eq!(images(&shot), 1);
        assert!(text_first(&shot), "{shot}");
        let p = text_of(&shot).lines().next().unwrap().strip_prefix("saved ").unwrap().to_string();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
        let clip = s.tool("clip", json!({"path": game_s, "seconds": 1.5, "fps": 10}));
        assert_eq!(clip["isError"], false, "{}", text_of(&clip));
        assert_eq!(images(&clip), 1);
        assert!(text_first(&clip), "{clip}");
        let files = text_of(&clip).lines().next().unwrap().strip_prefix("files: ").unwrap().to_string();
        for f in files.split(", ") {
            assert!(std::fs::metadata(f).unwrap().len() > 1000, "{f}");
        }
    }

    let unknown = s.request("tools/call", json!({"name": "nope", "arguments": {}}));
    assert_eq!(unknown["error"]["code"], -32602);
    let m = s.request("no/such", json!({}));
    assert_eq!(m["error"]["code"], -32601);
    let parse = s.send_raw("{not json");
    assert_eq!(parse["error"]["code"], -32700);
    let batch = s.send_raw(&json!([{"jsonrpc": "2.0", "id": 900, "method": "ping"}, {"jsonrpc": "2.0", "id": 901, "method": "ping"}]).to_string());
    assert_eq!(batch.as_array().map(|a| a.len()), Some(2), "{batch}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn file_tools() {
    let dir = std::env::temp_dir().join(format!("playset-mcp-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = Session::start_in(&dir);
    s.request("initialize", json!({"protocolVersion": "2025-06-18"}));
    let w = s.tool("write_file", json!({"path": "games/hop.js", "content": "g.world({ sky: \"day\" })\ng.title(\"Hop\")\n"}));
    assert_eq!(w["isError"], false, "{}", text_of(&w));
    assert_eq!(std::fs::read_to_string(dir.join("games/hop.js")).unwrap().lines().count(), 2);
    let r = s.tool("read_file", json!({"path": "games/hop.js"}));
    assert!(r.get("structuredContent").is_none(), "{r}");
    assert!(text_of(&r).contains("    2\tg.title(\"Hop\")"), "{}", text_of(&r));
    let e = s.tool("edit_file", json!({"path": "games/hop.js", "old_text": "sky: \"day\"", "new_text": "sky: \"sunset\""}));
    assert_eq!(e["isError"], false, "{}", text_of(&e));
    assert!(std::fs::read_to_string(dir.join("games/hop.js")).unwrap().contains("sunset"));
    let miss = s.tool("edit_file", json!({"path": "games/hop.js", "old_text": "nope", "new_text": "x"}));
    assert_eq!(miss["isError"], true);
    std::fs::write(dir.join("two.js"), "a a").unwrap();
    let twice = s.tool("edit_file", json!({"path": "two.js", "old_text": "a", "new_text": "b"}));
    assert_eq!(twice["isError"], true);
    assert!(text_of(&twice).contains("2 times"), "{}", text_of(&twice));
    let all = s.tool("edit_file", json!({"path": "two.js", "old_text": "a", "new_text": "b", "replace_all": true}));
    assert_eq!(all["isError"], false, "{}", text_of(&all));
    assert_eq!(std::fs::read_to_string(dir.join("two.js")).unwrap(), "b b");
    for bad in ["../escape.js", "/etc/hosts", "games/../../escape.js"] {
        let o = s.tool("write_file", json!({"path": bad, "content": "x"}));
        assert_eq!(o["isError"], true, "{bad}: {}", text_of(&o));
        let o = s.tool("read_file", json!({"path": bad}));
        assert_eq!(o["isError"], true, "{bad}: {}", text_of(&o));
    }
    assert!(!dir.parent().unwrap().join("escape.js").exists());
    let ck = s.tool("check", json!({"path": "games/hop.js", "seconds": 0.5}));
    assert!(text_of(&ck).len() > 0);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}
