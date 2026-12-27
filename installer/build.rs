use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let payload = env::var_os("BYTEON_SETUP_PAYLOAD")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("payload.zip"));
    println!("cargo:rerun-if-changed={}", payload.display());
    println!("cargo:rerun-if-env-changed=BYTEON_SETUP_PAYLOAD");
    println!("cargo:rerun-if-env-changed=BYTEON_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    if !payload.is_file() {
        panic!(
            "installer payload not found at {}; run scripts/package-release.ps1 or set BYTEON_SETUP_PAYLOAD",
            payload.display()
        );
    }
    fs::copy(&payload, out_dir.join("payload.zip"))
        .unwrap_or_else(|e| panic!("copy payload {}: {e}", payload.display()));
    let version = env::var("BYTEON_VERSION").unwrap_or_else(|_| "0.2.0".to_string());
    fs::write(out_dir.join("version.txt"), version.trim()).unwrap();
}
