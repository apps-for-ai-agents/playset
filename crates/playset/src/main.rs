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
        Some("--help") | Some("-h") | Some("help") => {
            print!("{}", usage());
            0
        }
        _ => {
            eprint!("{}", usage());
            2
        }
    };
    std::process::exit(code);
}

pub fn usage() -> String {
    let genres = mcp::STARTERS.iter().map(|s| s.0).collect::<Vec<_>>().join(", ");
    let rows = [
        ("new <genre> [game.js]", format!("write a starter game; genres: {genres}")),
        ("run <game.js>", "play the game in a window".to_string()),
        ("check <game.js>", "load it, run a few seconds and list errors and warnings with fixes".to_string()),
        ("playtest <game.js>", "bots play it at three skill levels: win rates, where players fall or get stuck".to_string()),
        ("shot <game.js> -o shot.png", "save a screenshot".to_string()),
        ("clip <game.js> -o clip.gif", "save a short GIF or MP4 of a bot playing".to_string()),
        ("export <game.js> -o game.html", "write the game as one web page".to_string()),
        ("site <games-dir> -o <out-dir>", "build a web gallery of several games".to_string()),
        ("mcp", "serve the tools to an agent over MCP (stdio)".to_string()),
    ];
    let mut out = format!("playset {}: a game engine an AI agent can see, test and ship with\n\nusage: playset <command> [options]\n\n", env!("CARGO_PKG_VERSION"));
    for (c, d) in rows {
        out.push_str(&format!("  {c:<32}{d}\n"));
    }
    out.push_str("\nEach command prints its options with --help. playset --version prints the version.\n");
    out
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
