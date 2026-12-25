//! Render every room to a static HTML file, for looking at the design without a Worker.
//! `cargo run -p core --example preview -- target/preview`
//! The facts only the Worker knows (the swimmer, the flight log, the wall) get stand-ins.

use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::{fixtures, html, live, world};

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "target/preview".into()));
    std::fs::create_dir_all(&out).unwrap();
    let ctx = Ctx { origin: String::new(), visits: Some(1234), from_floor: Some("ground"), query: String::new() };
    for room in world::ROOMS {
        let mut page = html::room(room, &ctx);
        for name in ["map", "lift", "colophon", "sign"] {
            if let Some((_, value)) = fixtures::value(name, Format::Html) {
                page = page.replace(&format!("<p>{{{{live:{name}}}}}</p>"), &value);
            }
        }
        let page = live::fill(&page, |name| {
            Some(match name {
                "whereabouts" => "Last heard from in <a href=\"/lab\">the Lab</a>, 3 days ago. Last seen on <a href=\"/balcony\">the balcony</a>, within the last day. <a href=\"/whereabouts\">How the building knows</a>.".to_string(),
                "swimmer" => live::swimmer_line(live::LAUNCH_MS + 3 * 86_400_000),
                "wave" => "The last visitor through here was a person. They waggled their wings, 2 hours ago.".to_string(),
                "download" => "65536 bytes, 18 rooms".to_string(),
                _ => return None,
            })
        });
        let dir = if room.id == world::ENTRANCE { out.clone() } else { out.join(room.id) };
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), page).unwrap();
    }
    std::fs::write(out.join(html::style_path().trim_start_matches('/')), html::STYLE).unwrap();
    println!("wrote {} rooms to {}", world::ROOMS.len(), out.display());
}
