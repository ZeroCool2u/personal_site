//! The site, minus I/O.
//!
//! Everything here is plain Rust with no Cloudflare types, so it runs under `cargo test`
//! on a laptop exactly as it runs inside the Worker.

pub mod html;
pub mod negotiate;
pub mod page;
pub mod world;
