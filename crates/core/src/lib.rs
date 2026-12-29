//! The site, minus I/O.
//!
//! Everything here is plain Rust with no Cloudflare types, so it runs under `cargo test`
//! on a laptop exactly as it runs inside the Worker.

pub mod audit;
pub mod clock;
pub mod dialup;
pub mod doc;
pub mod fog;
pub mod form;
pub mod guest;
pub mod hops;
pub mod html;
pub mod hunt;
pub mod latch;
pub mod live;
pub mod mcp;
pub mod negotiate;
pub mod page;
pub mod presence;
pub mod processor;
pub mod race;
pub mod range;
pub mod receipt;
pub mod relay;
pub mod ring;
pub mod roof;
pub mod search;
pub mod spells;
pub mod stored;
mod switchboard;
pub mod world;
