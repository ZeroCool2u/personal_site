//! The press reads `content/`, checks it against the site's rules, and renders every
//! page into every format. It runs at build time, on the machine doing the build.

pub mod check;
pub mod codegen;
pub mod load;
pub mod model;
pub mod render;
pub mod voice;

use std::path::Path;

/// Load and check. Returns the world, or every problem found.
///
/// # Errors
///
/// Every problem found in the content, each as a sentence.
pub fn build(content: &Path) -> Result<model::World, Vec<String>> {
    let world = load::load(content).map_err(|e| vec![e.to_string()])?;
    let problems = check::check(&world);
    if problems.is_empty() { Ok(world) } else { Err(problems) }
}

/// The offline edition's `user_version`: the bytes `DUCK`, big-endian, at offset 60 of the file.
/// The Worker's hunt (`core::hunt`) expects exactly this and a test there says so.
pub const DUCK: u32 = u32::from_be_bytes(*b"DUCK");
