//! Write every page as static HTML, for looking at the site without running the Worker.
//!
//! `cargo run -p core --example preview -- target/preview`, then serve that folder.
//! Each page is written as `<id>/index.html`, so the links between pages work.

use site_core::audit;
use site_core::latch;
use site_core::live::{self, Facts};
use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::{html, world};
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "target/preview".into()));
    std::fs::create_dir_all(&out).unwrap();
    let ctx = Ctx { visits: Some(1234), ..Default::default() };
    let facts = Facts { origin: "https://example.test".into(), sqlite_bytes: Some(61_440) };
    let (run, _) = latch::play("");
    for page in world::PAGES {
        let body = html::page(page, &ctx);
        // The circuit and its lamp are drawn as they wake up. Their buttons need the Worker.
        let body = latch::place(&body, Format::Html, &run, None, &page.path(), std::string::ToString::to_string);
        let body =
            latch::place_lamp(&body, Format::Html, &run, &page.path(), std::string::ToString::to_string, std::string::ToString::to_string);
        let body = live::fill(&body, |name| live::value(name, &facts));
        // A browser opening a file has no server to hand it the stylesheet, so it goes inline.
        let body =
            body.replace(&format!("<link rel=\"stylesheet\" href=\"{}\">", html::style_path()), &format!("<style>{}</style>", html::STYLE));
        let body = audit::weigh(&body, Format::Html, &page.path(), false);
        let dir = if page.id == world::ENTRANCE { out.clone() } else { out.join(page.id) };
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), body).unwrap();
    }
    println!("wrote {} pages to {}", world::PAGES.len(), out.display());
}
