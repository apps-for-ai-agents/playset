mod export;
mod run;
mod site;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("--version") => println!("playset {}", env!("CARGO_PKG_VERSION")),
        Some("run") => run::main(&args[2..]),
        Some("export") => std::process::exit(export::main(&args[2..])),
        Some("site") => std::process::exit(site::main(&args[2..])),
        _ => {
            eprintln!("usage: playset <run|check|playtest|shot|clip|export|mcp|new|bench> ...");
            std::process::exit(2);
        }
    }
}
