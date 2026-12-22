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
        _ => {
            eprintln!("usage: playset <run|check|playtest|shot|clip|export|site|mcp|new|bench> ...");
            2
        }
    };
    std::process::exit(code);
}
