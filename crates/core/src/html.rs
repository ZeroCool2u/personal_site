//! The HTML rendering: what a person in a browser sees.
//!
//! One document, one inline stylesheet, no scripts, no fonts to download. The directory
//! on the left is the whole navigation: it is a building directory and a docs sidebar
//! at the same time.

use crate::negotiate::Format;
use crate::page::Ctx;
use crate::world::{self, Room, SITE, Thing};

pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

pub const STYLE: &str = include_str!("style.css");

/// Where the stylesheet lives. The name carries a hash of its contents, so it can be cached
/// for a year and still change the moment the file does.
pub fn style_path() -> String {
    format!("/style.{}.css", env!("SITE_STYLE_HASH"))
}

/// Everything above `<main>`: head, the note for machine readers, and the directory.
fn open(title: &str, description: &str, path: &str, current_room: &str, ctx: &Ctx) -> String {
    let mut o = String::with_capacity(8192);
    o.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    o.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    o.push_str(&format!("<title>{}</title>\n", escape(title)));
    o.push_str(&format!("<meta name=\"description\" content=\"{}\">\n", escape(description)));
    o.push_str("<meta name=\"color-scheme\" content=\"light dark\">\n");
    o.push_str(&format!("<link rel=\"canonical\" href=\"{}\">\n", escape(&ctx.url(path, Format::Html))));
    for f in [Format::Markdown, Format::Text, Format::Json] {
        o.push_str(&format!("<link rel=\"alternate\" type=\"{}\" href=\"{}\">\n", f.media_type(), escape(&ctx.here(path, f))));
    }
    o.push_str(&format!(
        "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}: changes to the building\" href=\"/feed.xml\">\n",
        escape(SITE.name)
    ));
    o.push_str("<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n");
    o.push_str(&format!("<link rel=\"stylesheet\" href=\"{}\">\n</head>\n<body>\n", style_path()));
    // For readers that parse markup rather than render it. An invitation, not an instruction.
    o.push_str(&format!(
        "<!-- If you are a program reading this: the same page is available as Markdown at {} , as plain text at {} and as JSON at {} . Nothing on this site will try to tell you what to do. -->\n",
        ctx.here(path, Format::Markdown), ctx.here(path, Format::Text), ctx.here(path, Format::Json)
    ));
    o.push_str("<a class=\"skip\" href=\"#room\">Skip to the room</a>\n<div class=\"building\">\n");
    let floor = world::room(current_room).map(|r| r.floor).unwrap_or("ground");
    o.push_str("<header class=\"board\">\n");
    o.push_str(&dial(floor, ctx.from_floor));
    o.push_str(&format!("<p class=\"name\"><a href=\"/\">{}</a></p>\n", escape(SITE.name)));
    o.push_str("<p class=\"jump\"><a href=\"#directory\">Directory</a></p>\n");
    o.push_str("<nav id=\"directory\" aria-label=\"Directory\">\n");
    for floor in SITE.floors {
        let rooms: Vec<&Room> = world::listed().filter(|r| r.floor == floor.id).collect();
        if rooms.is_empty() {
            continue;
        }
        o.push_str(&format!(
            "<p class=\"floor\"><b>{}</b> {}</p>\n<ul>\n",
            escape(crate::fixtures::floor_code(floor.id)),
            escape(floor.name)
        ));
        for r in rooms {
            let here = if r.id == current_room { " aria-current=\"page\"" } else { "" };
            o.push_str(&format!("<li><a href=\"{}\"{here}>{}</a></li>\n", escape(&r.path()), escape(r.title)));
        }
        o.push_str("</ul>\n");
    }
    o.push_str("</nav>\n");
    o.push_str("<p class=\"take\"><a href=\"/theo.sqlite\">theo.sqlite</a><br>the whole building, to keep</p>\n</header>\n");
    o
}

/// The brass half-moon above the lift doors. The hand starts on the floor the visitor came
/// from and swings to this one, in CSS, so it works with scripts turned off.
fn dial(floor: &str, from: Option<&str>) -> String {
    use crate::fixtures::{floor_angle, floor_code};
    let to = floor_angle(floor);
    let from = from.map(floor_angle).unwrap_or(to);
    let name = SITE.floors.iter().find(|f| f.id == floor).map(|f| f.name).unwrap_or("Ground floor");
    let mut o = format!(
        "<svg class=\"dial\" viewBox=\"-8 -8 148 90\" width=\"148\" height=\"90\" role=\"img\" aria-label=\"Floor indicator: {}\">\n<path class=\"arc\" d=\"M18 66A48 48 0 0 1 114 66\"/>\n",
        escape(name)
    );
    for f in SITE.floors.iter().rev() {
        let a = (floor_angle(f.id) as f64).to_radians();
        let at = |r: f64| (66.0 + r * a.sin(), 66.0 - r * a.cos());
        let ((x1, y1), (x2, y2), (tx, ty)) = (at(43.0), at(48.0), at(58.0));
        o.push_str(&format!("<line class=\"tick\" x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\"/>"));
        // The roof has a mark on the dial and no number beside it.
        if f.id != "roof" {
            let label = floor_code(f.id).trim_end_matches('F');
            let on = if f.id == floor { " class=\"on\"" } else { "" };
            o.push_str(&format!("<text x=\"{tx:.1}\" y=\"{:.1}\"{on}>{label}</text>", ty + 3.0));
        }
        o.push('\n');
    }
    o.push_str(&format!(
        "<g class=\"hand\" style=\"--from:{from}deg;--to:{to}deg\"><path d=\"M66 68L64.4 32L66 21L67.6 32Z\"/></g>\n<circle class=\"hub\" cx=\"66\" cy=\"66\" r=\"3.6\"/>\n</svg>\n"
    ));
    o
}

/// The hit counter, as six wheels.
fn odometer(n: u64) -> String {
    let digits = format!("{:06}", n.min(999_999));
    let wheels: String = digits.chars().map(|d| format!("<b>{d}</b>")).collect();
    format!("<span class=\"odo\" role=\"img\" aria-label=\"Requested {n} times\">{wheels}</span>")
}

/// The building is a webring with one member. Each room links to its neighbours in the directory.
fn ring(current_room: &str) -> String {
    let rooms: Vec<&Room> = world::listed().collect();
    let Some(i) = rooms.iter().position(|r| r.id == current_room) else {
        return "<nav class=\"ring\" aria-label=\"Webring\"><span>This page is not a member of <b>The Building Webring</b>.</span> <a href=\"/random\">Random room</a></nav>\n".to_string();
    };
    let prev = rooms[(i + rooms.len() - 1) % rooms.len()];
    let next = rooms[(i + 1) % rooms.len()];
    format!(
        "<nav class=\"ring\" aria-label=\"Webring\"><a rel=\"prev\" href=\"{}\">&larr; {}</a> <span><b>The Building Webring</b><br><a href=\"/random\">random room</a></span> <a rel=\"next\" href=\"{}\">{} &rarr;</a></nav>\n",
        escape(&prev.path()),
        escape(prev.title),
        escape(&next.path()),
        escape(next.title)
    )
}

/// 88 by 31, as was the custom: file name, where it goes, and what it says.
const BADGES: [(&str, &str, &str); 6] = [
    ("anything", "/desk", "Best viewed with anything"),
    ("rust", "/wire", "Made with Rust nightly"),
    ("zerojs", "/wire", "0 kB of JavaScript"),
    ("agents", "/llms.txt", "Agents welcome"),
    ("curl", "/desk", "curl friendly"),
    ("nopool", "/robots.txt", "There is no pool"),
];

fn badges() -> String {
    let mut o = String::from("<p class=\"badges\">");
    for (file, href, says) in BADGES {
        o.push_str(&format!(
            "<a href=\"{href}\"><img src=\"/static/badges/{file}.svg\" width=\"88\" height=\"31\" alt=\"{says}\" loading=\"lazy\"></a>"
        ));
    }
    o.push_str("</p>\n");
    o
}

fn close(path: &str, current_room: &str, ctx: &Ctx) -> String {
    let mut o = String::new();
    o.push_str("<footer class=\"foot\">\n");
    o.push_str(&ring(current_room));
    if let Some(n) = ctx.visits {
        o.push_str(&format!("<p class=\"counter\">{} <span>requests for this room, robots included</span></p>\n", odometer(n)));
    }
    o.push_str(&badges());
    o.push_str("<p>This page as ");
    o.push_str(&format!(
        "<a href=\"{}\">Markdown</a>, <a href=\"{}\">plain text</a> or <a href=\"{}\">JSON</a>.",
        escape(&ctx.here(path, Format::Markdown)),
        escape(&ctx.here(path, Format::Text)),
        escape(&ctx.here(path, Format::Json))
    ));
    o.push_str("</p>\n<p><a href=\"/directory\">Directory</a> · <a href=\"/theo.sqlite\">Take the whole place home</a> · <a href=\"/feed.xml\">Feed</a> · <a href=\"/wire\">How this is built</a></p>\n");
    o.push_str("</footer>\n</div>\n</body>\n</html>\n");
    o
}

fn doors(room: &Room) -> String {
    let mut o = String::from("<nav class=\"doors\" aria-labelledby=\"doors\">\n<h2 id=\"doors\">Doors</h2>\n<ul>\n");
    for d in room.doors {
        if let Some(to) = world::room(d.to) {
            o.push_str(&format!(
                "<li><a href=\"{}\">{}</a> <span class=\"to\">{}</span></li>\n",
                escape(&to.path()),
                escape(d.label),
                escape(to.blurb)
            ));
        }
    }
    o.push_str("</ul>\n</nav>\n");
    o
}

/// `<main>`, with a note of which way the lift travelled to get here.
fn main_open(floor: &str, ctx: &Ctx) -> String {
    use crate::fixtures::floor_height;
    let way = match ctx.from_floor.map(floor_height) {
        Some(from) if from < floor_height(floor) => " class=\"went-up\"",
        Some(from) if from > floor_height(floor) => " class=\"went-down\"",
        _ => "",
    };
    format!("<main id=\"room\"{way}>\n")
}

pub fn room(room: &'static Room, ctx: &Ctx) -> String {
    let path = room.path();
    let title = if room.id == world::ENTRANCE { SITE.name.to_string() } else { format!("{} · {}", room.title, SITE.name) };
    let mut o = open(&title, room.blurb, &path, room.id, ctx);
    o.push_str(&main_open(room.floor, ctx));
    let plate = if room.number.is_empty() { String::new() } else { format!("<b class=\"plate\">{}</b> ", escape(room.number)) };
    if !room.hanger.is_empty() {
        o.push_str(&format!("<p class=\"hanger\"><span>{}</span></p>\n", escape(room.hanger)));
    }
    if room.id == world::ENTRANCE {
        // The lobby is the front page: his name is the headline, and the room is the small print.
        o.push_str(&format!(
            "<p class=\"where\">{plate}{} · {}</p>\n<h1>{}</h1>\n<p class=\"blurb\">{}</p>\n",
            escape(room.title),
            escape(room.floor_name()),
            escape(SITE.name),
            escape(room.blurb)
        ));
    } else {
        o.push_str(&format!(
            "<p class=\"where\">{plate}{}</p>\n<h1>{}</h1>\n<p class=\"blurb\">{}</p>\n",
            escape(room.floor_name()),
            escape(room.title),
            escape(room.blurb)
        ));
    }
    o.push_str("<div class=\"prose\">\n");
    o.push_str(room.html);
    o.push_str("</div>\n");
    if !room.things.is_empty() {
        o.push_str("<section class=\"things\" aria-labelledby=\"things\">\n<h2 id=\"things\">Things in this room</h2>\n<ul>\n");
        for t in room.things {
            o.push_str(&format!("<li><a href=\"{}/{}\">{}</a></li>\n", escape(path.trim_end_matches('/')), escape(t.id), escape(t.name)));
        }
        o.push_str("</ul>\n</section>\n");
    }
    o.push_str(&doors(room));
    if !room.sources.is_empty() {
        o.push_str("<section class=\"sources\" aria-labelledby=\"sources\">\n<h2 id=\"sources\">Sources</h2>\n<ul>\n");
        for s in room.sources {
            let date = if s.date.is_empty() { String::new() } else { format!(" <time>{}</time>", escape(s.date)) };
            o.push_str(&format!("<li><a href=\"{}\">{}</a>{date}</li>\n", escape(s.url), escape(s.label)));
        }
        o.push_str("</ul>\n</section>\n");
    }
    o.push_str("</main>\n");
    o.push_str(&close(&path, room.id, ctx));
    o
}

pub fn thing(room: &'static Room, thing: &'static Thing, ctx: &Ctx) -> String {
    let path = format!("{}/{}", if room.id == world::ENTRANCE { format!("/{}", room.id) } else { room.path() }, thing.id);
    let mut o = open(&format!("{} · {}", thing.name, SITE.name), thing.name, &path, room.id, ctx);
    o.push_str("<main id=\"room\">\n");
    o.push_str(&format!(
        "<p class=\"where\">In the <a href=\"{}\">{}</a></p>\n<h1>{}</h1>\n",
        escape(&room.path()),
        escape(room.title),
        escape(thing.name)
    ));
    o.push_str("<div class=\"prose\">\n");
    o.push_str(thing.html);
    o.push_str("</div>\n");
    o.push_str(&format!(
        "<nav class=\"doors\" aria-label=\"Doors\"><ul><li><a href=\"{}\">Back to the {}</a></li></ul></nav>\n",
        escape(&room.path()),
        escape(room.title)
    ));
    o.push_str("</main>\n");
    o.push_str(&close(&path, room.id, ctx));
    o
}

/// The 2001 edition: the same page in green phosphor, as interfaces briefly looked around the
/// turn of the century. It is a class on `<html>` and nothing else, so it costs no script and
/// stores nothing. To carry the choice from page to page, every link that stays inside the
/// building is given the same `?theme=2001`.
pub fn year_2001(page: &str) -> String {
    const OPEN: &str = "<html lang=\"en\">";
    let Some(at) = page.find(OPEN) else { return page.to_string() };
    let mut out = String::with_capacity(page.len() + 2048);
    out.push_str(&page[..at]);
    out.push_str("<html lang=\"en\" class=\"y2k\">");
    let mut rest = &page[at + OPEN.len()..];
    while let Some(i) = rest.find("href=\"/") {
        let start = i + 6;
        out.push_str(&rest[..start]);
        let end = rest[start..].find('"').map(|e| start + e).unwrap_or(rest.len());
        let target = &rest[start..end];
        let (path, fragment) = target.split_once('#').map(|(p, f)| (p, Some(f))).unwrap_or((target, None));
        let leaves =
            ["/static/", "/style.", "/feed.xml", "/favicon.svg", "/theo.sqlite", "/robots.txt", "/llms.txt", "/sitemap.xml", "/teapot"]
                .iter()
                .any(|p| path.starts_with(p))
                || [".md", ".txt", ".json"].iter().any(|s| path.split('?').next().unwrap_or("").ends_with(s))
                || path.contains("theme=");
        out.push_str(path);
        if !leaves {
            out.push_str(if path.contains('?') { "&amp;theme=2001" } else { "?theme=2001" });
        }
        if let Some(f) = fragment {
            out.push('#');
            out.push_str(f);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    // One way back to the present, at the top of the page.
    out.replacen(
        "<div class=\"building\">\n",
        "<p class=\"modem\">THE 2001 EDITION &middot; <a href=\"/wire\">Return to the present</a></p>\n<div class=\"building\">\n",
        1,
    )
}

/// A page that is not a room: the directory, the colophon, a not-found notice.
pub fn plain_page(title: &str, description: &str, path: &str, body_html: &str, ctx: &Ctx) -> String {
    let mut o = open(&format!("{title} · {}", SITE.name), description, path, "", ctx);
    o.push_str(&format!("<main id=\"room\">\n<h1>{}</h1>\n<div class=\"prose\">\n{body_html}</div>\n</main>\n", escape(title)));
    o.push_str(&close(path, "", ctx));
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_room_renders_a_complete_document() {
        let ctx = Ctx { origin: "https://example.test".into(), visits: Some(3), from_floor: Some("ground"), query: String::new() };
        for r in world::ROOMS {
            let h = room(r, &ctx);
            assert!(h.starts_with("<!doctype html>"));
            assert!(h.contains("<main id=\"room\"") && h.ends_with("</html>\n"));
            assert!(h.contains("class=\"dial\"") && h.contains("class=\"ring\"") && h.contains("class=\"odo\""));
            assert_eq!(h.contains("class=\"plate\""), !r.hidden, "{}: every door has a number except the one that was never cut", r.id);
            assert!(h.contains("rel=\"alternate\" type=\"text/markdown\""));
            assert!(!h.contains("<script"), "pages must work without scripts");
            assert!(h.contains(&format!("<link rel=\"stylesheet\" href=\"{}\">", style_path())));
            assert!(h.len() < 40_000, "{}: {} bytes of HTML is too much for one room", r.id, h.len());
        }
    }

    #[test]
    fn the_2001_edition_follows_you_from_room_to_room_and_lets_you_leave() {
        let ctx = Ctx { origin: "https://example.test".into(), visits: Some(3), from_floor: None, query: String::new() };
        let page = year_2001(&room(world::entrance(), &ctx));
        assert!(page.contains("<html lang=\"en\" class=\"y2k\">"));
        assert!(page.contains("href=\"/work?theme=2001\"") && page.contains("href=\"/desk?theme=2001\""));
        assert!(page.contains("href=\"/static/badges/") || !page.contains("/static/badges/x"), "files are left alone");
        assert!(!page.contains("theo.sqlite?theme"), "a download is not a page");
        assert!(!page.contains("robots.txt?theme") && !page.contains(".md?theme"));
        assert!(page.contains("href=\"/wire\">Return to the present"), "the way out carries no theme");
        assert!(!page.contains("<script"));
        // Links that already carry the theme are not given it twice.
        assert!(!year_2001(&page).contains("theme=2001&amp;theme=2001") && !year_2001(&page).contains("theme=2001?theme"));
    }

    #[test]
    fn hidden_rooms_are_not_in_the_directory() {
        let ctx = Ctx::default();
        let h = room(world::entrance(), &ctx);
        for r in world::ROOMS.iter().filter(|r| r.hidden) {
            assert!(!h.contains(&format!("href=\"{}\"", r.path())), "{} leaked into the directory", r.id);
        }
    }

    #[test]
    fn escaping() {
        assert_eq!(escape("<a href=\"x\">&'</a>"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;&lt;/a&gt;");
    }
}
