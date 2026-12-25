//! Write every page as static HTML, for looking at the design without running the Worker.
//!
//! `cargo run -p core --example preview -- target/preview`

use site_core::audit;
use site_core::live::{self, Facts};
use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::{html, world};
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "target/preview".into()));
    std::fs::create_dir_all(&out).unwrap();
    let ctx = Ctx { origin: String::new(), visits: Some(1234), query: String::new() };
    let facts = Facts { origin: "https://example.test".into(), sqlite_bytes: Some(61_440) };
    for page in world::PAGES {
        let body = live::fill(&html::page(page, &ctx), |name| live::value(name, &facts));
        // A browser opening a file has no server to hand it the stylesheet, so it goes inline.
        let body =
            body.replace(&format!("<link rel=\"stylesheet\" href=\"{}\">", html::style_path()), &format!("<style>{}</style>", html::STYLE));
        let body = audit::weigh(&body, Format::Html, &page.path(), false);
        let name = if page.id == world::ENTRANCE { "index".to_string() } else { page.id.to_string() };
        std::fs::write(out.join(format!("{name}.html")), body).unwrap();
    }
    println!("wrote {} pages to {}", world::PAGES.len(), out.display());
}
