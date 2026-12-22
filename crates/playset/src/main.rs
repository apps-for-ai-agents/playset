mod check;
mod clip;
mod drive;
mod export;
mod mcp;
mod playtest;
mod run;
mod shot;
mod site;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rest = if args.len() > 2 { &args[2..] } else { &[] };
    let code = match args.get(1).map(|s| s.as_str()) {
        Some("--version") => {
            println!("playset {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("run") => {
            run::main(rest);
            0
        }
        Some("check") => check::main(rest),
        Some("playtest") => playtest::main(rest),
        Some("shot") => shot::main(rest),
        Some("clip") => clip::main(rest),
        Some("mcp") => mcp::main(rest),
        Some("export") => export::main(rest),
        Some("site") => site::main(rest),
        Some("new") => new_game(rest),
        _ => {
            eprintln!("usage: playset <run|check|playtest|shot|clip|export|site|mcp|new> ...");
            2
        }
    };
    std::process::exit(code);
}

fn new_game(args: &[String]) -> i32 {
    let genres = mcp::STARTERS.iter().map(|s| s.0).collect::<Vec<_>>().join("|");
    let (Some(genre), path) = (args.first(), args.get(1).cloned().unwrap_or_else(|| "game.js".into())) else {
        eprintln!("usage: playset new <{genres}> [game.js]");
        return 2;
    };
    let Some(src) = mcp::STARTERS.iter().find(|s| s.0 == genre).map(|s| s.1) else {
        eprintln!("unknown genre \"{genre}\"; genres: {genres}");
        return 2;
    };
    if std::path::Path::new(&path).exists() {
        eprintln!("{path} already exists");
        return 1;
    }
    if let Err(e) = std::fs::write(&path, src) {
        eprintln!("{path}: {e}");
        return 1;
    }
    println!("wrote {path} ({genre} starter). Next: playset run {path}");
    0
}
