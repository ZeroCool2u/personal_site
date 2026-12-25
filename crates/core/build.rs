//! Run the press over `content/` and compile the result into the crate as static data.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let content = manifest.join("../../content");
    println!("cargo:rerun-if-changed={}", content.display());
    println!("cargo:rerun-if-changed=build.rs");
    let world = match press::build(&content) {
        Ok(world) => world,
        Err(problems) => {
            for p in &problems {
                println!("cargo:warning=content problem: {p}");
            }
            panic!(
                "content/ has {} problem(s); see the warnings above",
                problems.len()
            );
        }
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("world.rs");
    std::fs::write(out, press::codegen::rust(&world)).unwrap();
}
