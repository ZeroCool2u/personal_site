//! The Worker carries the offline edition inside itself, so that the file a visitor downloads
//! and the pages they read are always the same build, and so that it can answer Range
//! requests for it. `scripts/build-rust.sh` writes the file and points `THEO_SQLITE_PATH` at it.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let source = std::env::var("THEO_SQLITE_PATH").map_or_else(|_| manifest.join("../../target/edition/theo.sqlite"), PathBuf::from);
    println!("cargo:rerun-if-env-changed=THEO_SQLITE_PATH");
    println!("cargo:rerun-if-changed={}", source.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("theo.sqlite");
    if let Ok(bytes) = std::fs::read(&source) {
        std::fs::write(&out, bytes).unwrap();
    } else {
        println!("cargo:warning=no offline edition at {}; run scripts/build-rust.sh. Building without one.", source.display());
        std::fs::write(&out, b"").unwrap();
    }
}
