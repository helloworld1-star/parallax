//! Locates the example contracts built for `wasm32v1-none`.

use std::path::PathBuf;

/// Path of an example contract's Wasm. Build the examples first (see README).
///
/// Prefers `PARALLAX_WASM_DIR`, then the examples workspace output under
/// `examples/target` (not the main crate's `CARGO_TARGET_DIR`, which may point
/// elsewhere when tests run in a sandboxed or shared target directory).
pub fn wasm_path(example: &str) -> PathBuf {
    let name = format!("parallax_example_{}.wasm", example.replace('-', "_"));
    let candidates: Vec<PathBuf> = {
        let mut dirs = Vec::new();
        if let Some(dir) = std::env::var_os("PARALLAX_WASM_DIR") {
            dirs.push(PathBuf::from(dir));
        }
        dirs.push(repo_path("examples/target/wasm32v1-none/release"));
        if let Some(target) = std::env::var_os("CARGO_TARGET_DIR") {
            dirs.push(PathBuf::from(target).join("wasm32v1-none/release"));
        }
        dirs.into_iter().map(|d| d.join(&name)).collect()
    };
    if let Some(path) = candidates.iter().find(|p| p.is_file()) {
        return path.clone();
    }
    panic!(
        "{} not found; run `cargo build --manifest-path examples/Cargo.toml --target wasm32v1-none --release --locked`",
        candidates[0].display()
    );
}

pub fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}
