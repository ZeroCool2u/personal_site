//! Run the press over `content/` and compile the result into the crate as static data.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // A draft can be built from another folder of content without touching this one:
    // SITE_CONTENT_DIR=/somewhere/else cargo run -p core --example preview
    println!("cargo:rerun-if-env-changed=SITE_CONTENT_DIR");
    let content = std::env::var("SITE_CONTENT_DIR").map_or_else(|_| manifest.join("../../content"), PathBuf::from);
    println!("cargo:rerun-if-changed={}", content.display());
    println!("cargo:rerun-if-changed=build.rs");
    let world = match press::build(&content) {
        Ok(world) => world,
        Err(problems) => {
            for p in &problems {
                println!("cargo:warning=content problem: {p}");
            }
            panic!("content/ has {} problem(s); see the warnings above", problems.len());
        }
    };
    // The stylesheet is served as its own file and cached for a year, so its address has to
    // change whenever its contents do. FNV-1a, because it is ten lines and needs no crate.
    let css = std::fs::read(manifest.join("src/style.css")).unwrap();
    println!("cargo:rerun-if-changed=src/style.css");
    let hash = css.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3));
    println!("cargo:rustc-env=SITE_STYLE_HASH={:010x}", hash & 0xff_ffff_ffff);
    // The site states which compiler built it, so ask the one doing it.
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version =
        std::process::Command::new(rustc).arg("--version").output().ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    let short = version.split_whitespace().nth(1).unwrap_or("nightly").to_string();
    println!("cargo:rustc-env=SITE_RUSTC={short}");
    // The day the site was built, as the build script was told it. See scripts/build-rust.sh.
    println!("cargo:rerun-if-env-changed=SNAPSHOT_DATE");
    println!("cargo:rustc-env=SITE_BUILT={}", std::env::var("SNAPSHOT_DATE").unwrap_or_else(|_| "an unrecorded day".into()));
    // The entrance carries a small receiver. Its mount is its authors' own snippet; when a
    // speech model has been staged the build script passes the same snippet with that
    // model's addresses and checksums bound into it (scripts/relay_home/speech_mount.py).
    let delivered = manifest.join("../../scripts/relay_home/mount.html");
    println!("cargo:rerun-if-changed={}", delivered.display());
    println!("cargo:rerun-if-env-changed=SITE_RELAY_HOME_MOUNT");
    let mount = std::env::var("SITE_RELAY_HOME_MOUNT")
        .ok()
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| std::fs::read_to_string(&delivered).expect("scripts/relay_home/mount.html is part of the site"));
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("relay_home_mount.html"), mount.trim()).unwrap();
    // The Relay's authors say how many recordings there are; the site repeats their number.
    let lines = manifest.join("../../llm/receiver/utterances.json");
    println!("cargo:rerun-if-changed={}", lines.display());
    let count = std::fs::read_to_string(&lines)
        .ok()
        .and_then(|s| {
            let rest = s.split_once("\"count\":")?.1;
            let digits: String = rest.chars().skip_while(|c| c.is_whitespace()).take_while(char::is_ascii_digit).collect();
            (!digits.is_empty()).then_some(digits)
        })
        .unwrap_or_else(|| "some".into());
    println!("cargo:rustc-env=SITE_RELAY_LINES={count}");
    // And which files hold the model's weights and, once it has one, its engine. Their
    // names change with their format, so the site reads them off the delivery.
    let receiver = manifest.join("../../llm/receiver");
    println!("cargo:rerun-if-changed={}", receiver.display());
    let delivered: Vec<String> = std::fs::read_dir(&receiver)
        .map(|d| d.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    let named = |starts: &str, ends: &str| {
        delivered.iter().filter(|n| n.starts_with(starts) && n.ends_with(ends)).max().cloned().unwrap_or_default()
    };
    println!("cargo:rustc-env=SITE_RELAY_WEIGHTS={}", named("relay.tlm", ""));
    println!("cargo:rustc-env=SITE_RELAY_ENGINE={}", named("", ".wasm"));
    // The fog's script and module are fetched at an address that carries their checksum.
    println!("cargo:rerun-if-env-changed=SITE_JS_BYTES");
    println!("cargo:rustc-env=SITE_JS_BYTES={}", std::env::var("SITE_JS_BYTES").unwrap_or_else(|_| "0".into()));
    println!("cargo:rerun-if-env-changed=SITE_SOUND_V");
    println!("cargo:rustc-env=SITE_SOUND_V={}", std::env::var("SITE_SOUND_V").unwrap_or_else(|_| "dev".into()));
    println!("cargo:rerun-if-env-changed=SITE_LIVE_V");
    println!("cargo:rustc-env=SITE_LIVE_V={}", std::env::var("SITE_LIVE_V").unwrap_or_else(|_| "dev".into()));
    println!("cargo:rerun-if-env-changed=SITE_FOG_V");
    println!("cargo:rustc-env=SITE_FOG_V={}", std::env::var("SITE_FOG_V").unwrap_or_else(|_| "dev".into()));
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("world.rs");
    std::fs::write(out, press::codegen::rust(&world)).unwrap();
}
