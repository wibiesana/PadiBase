use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=VERSION");

    let fallback = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let version = Path::new("VERSION");
    let resolved = fs::read_to_string(version)
        .ok()
        .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback);

    println!("cargo:rustc-env=PADIBASE_VERSION={}", resolved);
}
