pub mod input;

#[cfg(target_arch = "wasm32")]
mod gfx;
#[cfg(target_arch = "wasm32")]
mod ops;
#[cfg(target_arch = "wasm32")]
mod runtime;

#[cfg(target_arch = "wasm32")]
pub use runtime::Runtime;

pub const PRELUDE: &str = include_str!(concat!(env!("OUT_DIR"), "/prelude.js"));

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
