use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    println!("cargo:rerun-if-env-changed=PLAYSET_WEB_DIST");
    let dist = std::env::var("PLAYSET_WEB_DIST").map(PathBuf::from).unwrap_or_else(|_| root.join("web/dist"));
    println!("cargo:rerun-if-changed={}", dist.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    for name in ["playset_web_bg.wasm.deflate", "playset_web.js", "runtime.json"] {
        let data = std::fs::read(dist.join(name)).unwrap_or_default();
        std::fs::write(out.join(name), data).unwrap();
    }
}
