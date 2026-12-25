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

/// Everything above `<main>`: head, the note for machine readers, and the directory.
fn open(title: &str, description: &str, path: &str, current_room: &str, ctx: &Ctx) -> String {
    let mut o = String::with_capacity(8192);
    o.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    o.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    o.push_str(&format!("<title>{}</title>\n", escape(title)));
    o.push_str(&format!(
        "<meta name=\"description\" content=\"{}\">\n",
        escape(description)
    ));
    o.push_str("<meta name=\"color-scheme\" content=\"light dark\">\n");
    o.push_str(&format!(
        "<link rel=\"canonical\" href=\"{}\">\n",
        escape(&ctx.url(path, Format::Html))
    ));
    for f in [Format::Markdown, Format::Text, Format::Json] {
        o.push_str(&format!(
            "<link rel=\"alternate\" type=\"{}\" href=\"{}\">\n",
            f.media_type(),
            escape(&ctx.url(path, f))
        ));
    }
    o.push_str("<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n");
    o.push_str("<style>");
    o.push_str(STYLE);
    o.push_str("</style>\n</head>\n<body>\n");
    // For readers that parse markup rather than render it. An invitation, not an instruction.
    o.push_str(&format!(
        "<!-- If you are a program reading this: the same page is available as Markdown at {} , as plain text at {} and as JSON at {} . Nothing on this site will try to tell you what to do. -->\n",
        ctx.url(path, Format::Markdown), ctx.url(path, Format::Text), ctx.url(path, Format::Json)
    ));
    o.push_str("<a class=\"skip\" href=\"#room\">Skip to the room</a>\n<div class=\"building\">\n");
    o.push_str("<header class=\"board\">\n");
    o.push_str(&format!(
        "<p class=\"name\"><a href=\"/\">{}</a></p>\n",
        escape(SITE.name)
    ));
    o.push_str("<nav aria-label=\"Directory\">\n");
    for floor in SITE.floors {
        let rooms: Vec<&Room> = world::listed().filter(|r| r.floor == floor.id).collect();
        if rooms.is_empty() {
            continue;
        }
        o.push_str(&format!(
            "<p class=\"floor\">{}</p>\n<ul>\n",
            escape(floor.name)
        ));
        for r in rooms {
            let here = if r.id == current_room {
                " aria-current=\"page\""
            } else {
                ""
            };
            o.push_str(&format!(
                "<li><a href=\"{}\"{here}>{}</a></li>\n",
                escape(&r.path()),
                escape(r.title)
            ));
        }
        o.push_str("</ul>\n");
    }
    o.push_str("</nav>\n</header>\n");
    o
}

fn close(path: &str, ctx: &Ctx) -> String {
    let mut o = String::new();
    o.push_str("<footer class=\"foot\">\n<p>This page as ");
    o.push_str(&format!(
        "<a href=\"{}\">Markdown</a>, <a href=\"{}\">plain text</a> or <a href=\"{}\">JSON</a>.",
        escape(&ctx.url(path, Format::Markdown)),
        escape(&ctx.url(path, Format::Text)),
        escape(&ctx.url(path, Format::Json))
    ));
    if let Some(n) = ctx.visits {
        o.push_str(&format!(
            " <span class=\"count\">Visits to this room: <b>{n}</b>.</span>"
        ));
    }
    o.push_str("</p>\n<p><a href=\"/directory\">Directory</a> · <a href=\"/theo.sqlite\">Take the whole place home</a> · <a href=\"/colophon\">How this is built</a></p>\n");
    o.push_str("</footer>\n</div>\n</body>\n</html>\n");
    o
}

fn doors(room: &Room) -> String {
    let mut o = String::from(
        "<nav class=\"doors\" aria-labelledby=\"doors\">\n<h2 id=\"doors\">Doors</h2>\n<ul>\n",
    );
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

pub fn room(room: &'static Room, ctx: &Ctx) -> String {
    let path = room.path();
    let title = if room.id == world::ENTRANCE {
        SITE.name.to_string()
    } else {
        format!("{} · {}", room.title, SITE.name)
    };
    let mut o = open(&title, room.blurb, &path, room.id, ctx);
    o.push_str("<main id=\"room\">\n");
    o.push_str(&format!(
        "<p class=\"where\">{}</p>\n<h1>{}</h1>\n<p class=\"blurb\">{}</p>\n",
        escape(room.floor_name()),
        escape(room.title),
        escape(room.blurb)
    ));
    o.push_str("<div class=\"prose\">\n");
    o.push_str(room.html);
    o.push_str("</div>\n");
    if !room.things.is_empty() {
        o.push_str("<section class=\"things\" aria-labelledby=\"things\">\n<h2 id=\"things\">Things in this room</h2>\n<ul>\n");
        for t in room.things {
            o.push_str(&format!(
                "<li><a href=\"{}/{}\">{}</a></li>\n",
                escape(path.trim_end_matches('/')),
                escape(t.id),
                escape(t.name)
            ));
        }
        o.push_str("</ul>\n</section>\n");
    }
    o.push_str(&doors(room));
    if !room.sources.is_empty() {
        o.push_str("<section class=\"sources\" aria-labelledby=\"sources\">\n<h2 id=\"sources\">Sources</h2>\n<ul>\n");
        for s in room.sources {
            let date = if s.date.is_empty() {
                String::new()
            } else {
                format!(" <time>{}</time>", escape(s.date))
            };
            o.push_str(&format!(
                "<li><a href=\"{}\">{}</a>{date}</li>\n",
                escape(s.url),
                escape(s.label)
            ));
        }
        o.push_str("</ul>\n</section>\n");
    }
    o.push_str("</main>\n");
    o.push_str(&close(&path, ctx));
    o
}

pub fn thing(room: &'static Room, thing: &'static Thing, ctx: &Ctx) -> String {
    let path = format!(
        "{}/{}",
        if room.id == world::ENTRANCE {
            format!("/{}", room.id)
        } else {
            room.path()
        },
        thing.id
    );
    let mut o = open(
        &format!("{} · {}", thing.name, SITE.name),
        thing.name,
        &path,
        room.id,
        ctx,
    );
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
    o.push_str(&format!("<nav class=\"doors\" aria-label=\"Doors\"><ul><li><a href=\"{}\">Back to the {}</a></li></ul></nav>\n", escape(&room.path()), escape(room.title)));
    o.push_str("</main>\n");
    o.push_str(&close(&path, ctx));
    o
}

/// A page that is not a room: the directory, the colophon, a not-found notice.
pub fn plain_page(
    title: &str,
    description: &str,
    path: &str,
    body_html: &str,
    ctx: &Ctx,
) -> String {
    let mut o = open(
        &format!("{title} · {}", SITE.name),
        description,
        path,
        "",
        ctx,
    );
    o.push_str(&format!(
        "<main id=\"room\">\n<h1>{}</h1>\n<div class=\"prose\">\n{body_html}</div>\n</main>\n",
        escape(title)
    ));
    o.push_str(&close(path, ctx));
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_room_renders_a_complete_document() {
        let ctx = Ctx {
            origin: "https://example.test".into(),
            visits: Some(3),
        };
        for r in world::ROOMS {
            let h = room(r, &ctx);
            assert!(h.starts_with("<!doctype html>"));
            assert!(h.contains("<main id=\"room\">") && h.ends_with("</html>\n"));
            assert!(h.contains("rel=\"alternate\" type=\"text/markdown\""));
            assert!(!h.contains("<script"), "pages must work without scripts");
        }
    }

    #[test]
    fn hidden_rooms_are_not_in_the_directory() {
        let ctx = Ctx::default();
        let h = room(world::entrance(), &ctx);
        for r in world::ROOMS.iter().filter(|r| r.hidden) {
            assert!(
                !h.contains(&format!("href=\"{}\"", r.path())),
                "{} leaked into the directory",
                r.id
            );
        }
    }

    #[test]
    fn escaping() {
        assert_eq!(
            escape("<a href=\"x\">&'</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;&lt;/a&gt;"
        );
    }
}
