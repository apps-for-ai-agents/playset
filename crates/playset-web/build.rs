use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let real = root.join("crates/playset-script/js/prelude.js");
    let stub = root.join("web/stub/prelude.js");
    println!("cargo:rerun-if-changed={}", root.join("crates/playset-script").display());
    println!("cargo:rerun-if-changed={}", stub.display());
    let src = std::fs::read_to_string(&real).or_else(|_| std::fs::read_to_string(&stub)).unwrap_or_default();
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("prelude.js");
    std::fs::write(out, src).unwrap();
}
