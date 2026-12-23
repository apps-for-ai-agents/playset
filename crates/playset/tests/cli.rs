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
