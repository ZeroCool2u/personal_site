//! The site, minus I/O.
//!
//! Everything here is plain Rust with no Cloudflare types, so it runs under `cargo test`
//! on a laptop exactly as it runs inside the Worker.

pub mod audit;
pub mod dialup;
pub mod doc;
pub mod fixtures;
pub mod fortune;
pub mod guest;
pub mod html;
pub mod hunt;
pub mod live;
pub mod mcp;
pub mod negotiate;
pub mod page;
pub mod range;
pub mod search;
pub mod token;
pub mod whereabouts;
pub mod world;
