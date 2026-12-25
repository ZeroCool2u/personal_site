//! Assemble a finished page for one room in one format.
//!
//! The room bodies are already rendered by the press. This module adds what surrounds
//! them: the doors, the things, the sources, and the small facts that change per request.

use crate::negotiate::Format;
use crate::world::{self, Room, SITE, Thing};
use serde_json::{Value, json};

/// The parts of a page that are only known when the request arrives.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    /// Scheme and host the visitor used, without a trailing slash. Links are built on it,
    /// so they work on a preview address as well as on the real domain.
    pub origin: String,
    /// How many times this room has been visited, if the counter could be read.
    pub visits: Option<u64>,
}

impl Ctx {
    pub fn url(&self, path: &str, format: Format) -> String {
        match (path, format) {
            ("/", Format::Html) => format!("{}/", self.origin),
            ("/", f) => format!("{}/index{}", self.origin, f.suffix()),
            (p, Format::Html) => format!("{}{p}", self.origin),
            (p, f) => format!("{}{p}{}", self.origin, f.suffix()),
        }
    }
}

fn first_sentence(markdown: &str) -> String {
    let flat: String = markdown
        .lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with('#') && !l.starts_with('>'))
        .unwrap_or("")
        .to_string();
    match flat.find(". ") {
        Some(i) if i < 160 => flat[..=i].to_string(),
        _ if flat.chars().count() > 160 => {
            format!("{}…", flat.chars().take(157).collect::<String>())
        }
        _ => flat,
    }
}

fn thing_path(room: &Room, thing: &Thing) -> String {
    if room.id == world::ENTRANCE {
        format!("/{}/{}", room.id, thing.id)
    } else {
        format!("{}/{}", room.path(), thing.id)
    }
}

/// Markdown: what an agent, or a person with curl, reads.
pub fn markdown(room: &'static Room, thing: Option<&'static Thing>, ctx: &Ctx) -> String {
    let f = Format::Markdown;
    let mut o = String::with_capacity(room.markdown.len() + 2048);
    if let Some(t) = thing {
        o.push_str(&format!(
            "# {}\n\n*In the {}, {}.*\n\n{}\n\n",
            capitalise(t.name),
            room.title,
            SITE.name,
            t.markdown.trim()
        ));
        o.push_str(&format!(
            "## Doors\n\n- [Back to the {}]({})\n",
            room.title,
            ctx.url(&room.path(), f)
        ));
        o.push_str(&footer_md(&thing_path(room, t), ctx));
        return o;
    }
    o.push_str(&format!(
        "# {}\n\n*{} · {}*\n\n{}\n\n",
        room.title,
        room.floor_name(),
        SITE.name,
        room.blurb
    ));
    o.push_str(room.markdown.trim());
    o.push_str("\n\n");
    if !room.things.is_empty() {
        o.push_str("## Things in this room\n\n");
        for t in room.things {
            o.push_str(&format!(
                "- [{}]({}): {}\n",
                capitalise(t.name),
                ctx.url(&thing_path(room, t), f),
                first_sentence(t.markdown)
            ));
        }
        o.push('\n');
    }
    o.push_str("## Doors\n\n");
    for d in room.doors {
        if let Some(to) = world::room(d.to) {
            o.push_str(&format!(
                "- [{}]({}): {}\n",
                d.label,
                ctx.url(&to.path(), f),
                to.blurb
            ));
        }
    }
    if !room.sources.is_empty() {
        o.push_str("\n## Sources\n\n");
        for s in room.sources {
            let date = if s.date.is_empty() {
                String::new()
            } else {
                format!(", {}", s.date)
            };
            o.push_str(&format!("- [{}]({}){date}\n", s.label, s.url));
        }
    }
    o.push_str(&footer_md(&room.path(), ctx));
    o
}

fn footer_md(path: &str, ctx: &Ctx) -> String {
    let mut o = String::from("\n---\n\n");
    o.push_str(&format!(
        "You are at <{}>. The same page as [HTML]({}), [plain text]({}) or [JSON]({}).\n",
        ctx.url(path, Format::Markdown),
        ctx.url(path, Format::Html),
        ctx.url(path, Format::Text),
        ctx.url(path, Format::Json)
    ));
    if let Some(n) = ctx.visits {
        o.push_str(&format!("Visits to this room so far: {n}.\n"));
    }
    o.push_str(&format!(
        "[Directory]({}) · [Take the whole place home]({}/theo.sqlite)\n",
        ctx.url("/directory", Format::Markdown),
        ctx.origin
    ));
    o
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Plain text, for the terminal and for the smallest readers.
pub fn text(room: &'static Room, thing: Option<&'static Thing>, ctx: &Ctx) -> String {
    let f = Format::Text;
    let mut o = String::with_capacity(room.text.len() + 2048);
    let rule = "=".repeat(60);
    if let Some(t) = thing {
        o.push_str(&format!(
            "{}\n{rule}\nIn the {}, {}\n\n{}\n",
            t.name.to_uppercase(),
            room.title,
            SITE.name,
            t.text.trim_end()
        ));
        o.push_str(&format!(
            "\nDOORS\n  [1] Back to the {}\n      {}\n",
            room.title,
            ctx.url(&room.path(), f)
        ));
        return o;
    }
    o.push_str(&format!(
        "{}\n{rule}\n{} · {}\n\n{}\n\n{}\n",
        room.title.to_uppercase(),
        room.floor_name(),
        SITE.name,
        room.blurb,
        room.text.trim_end()
    ));
    if !room.things.is_empty() {
        o.push_str("\nTHINGS IN THIS ROOM\n");
        for t in room.things {
            o.push_str(&format!(
                "  * {}\n      {}\n",
                t.name,
                ctx.url(&thing_path(room, t), f)
            ));
        }
    }
    o.push_str("\nDOORS\n");
    for (i, d) in room.doors.iter().enumerate() {
        if let Some(to) = world::room(d.to) {
            o.push_str(&format!(
                "  [{}] {}\n      {}\n",
                i + 1,
                d.label,
                ctx.url(&to.path(), f)
            ));
        }
    }
    if !room.sources.is_empty() {
        o.push_str("\nSOURCES\n");
        for s in room.sources {
            let date = if s.date.is_empty() {
                String::new()
            } else {
                format!(" ({})", s.date)
            };
            o.push_str(&format!("  - {}{date}\n      {}\n", s.label, s.url));
        }
    }
    o.push_str(&format!(
        "\n{}\nYou are at {}\n",
        "-".repeat(60),
        ctx.url(&room.path(), f)
    ));
    if let Some(n) = ctx.visits {
        o.push_str(&format!("Visits to this room so far: {n}\n"));
    }
    o.push_str(&format!(
        "Directory: {}\nThe whole place, to keep: {}/theo.sqlite\n",
        ctx.url("/directory", f),
        ctx.origin
    ));
    o
}

/// JSON, for programs.
pub fn json(room: &'static Room, thing: Option<&'static Thing>, ctx: &Ctx) -> Value {
    let f = Format::Json;
    if let Some(t) = thing {
        return json!({
            "kind": "thing", "id": t.id, "name": t.name, "room": room.id,
            "url": ctx.url(&thing_path(room, t), f),
            "markdown": t.markdown,
            "doors": [{ "to": room.id, "label": format!("Back to the {}", room.title), "url": ctx.url(&room.path(), f) }],
        });
    }
    let path = room.path();
    json!({
        "kind": "room",
        "id": room.id,
        "title": room.title,
        "floor": { "id": room.floor, "name": room.floor_name() },
        "blurb": room.blurb,
        "does": room.does,
        "updated": room.updated,
        "url": ctx.url(&path, f),
        "formats": {
            "html": ctx.url(&path, Format::Html),
            "markdown": ctx.url(&path, Format::Markdown),
            "text": ctx.url(&path, Format::Text),
            "json": ctx.url(&path, Format::Json),
        },
        "markdown": room.markdown,
        "things": room.things.iter().map(|t| json!({ "id": t.id, "name": t.name, "url": ctx.url(&thing_path(room, t), f) })).collect::<Vec<_>>(),
        "doors": room.doors.iter().filter_map(|d| world::room(d.to).map(|to| json!({
            "to": to.id, "label": d.label, "title": to.title, "blurb": to.blurb, "url": ctx.url(&to.path(), f),
        }))).collect::<Vec<_>>(),
        "sources": room.sources.iter().map(|s| json!({ "label": s.label, "url": s.url, "date": s.date })).collect::<Vec<_>>(),
        "visits": ctx.visits,
        "site": { "name": SITE.name, "directory": ctx.url("/directory", f), "offline_copy": format!("{}/theo.sqlite", ctx.origin) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx {
            origin: "https://example.test".into(),
            visits: Some(7),
        }
    }

    #[test]
    fn markdown_lists_every_door_as_a_markdown_link() {
        for room in world::ROOMS {
            let md = markdown(room, None, &ctx());
            assert!(md.starts_with(&format!("# {}", room.title)));
            for d in room.doors {
                let to = world::room(d.to).unwrap();
                assert!(
                    md.contains(&ctx().url(&to.path(), Format::Markdown)),
                    "{} is missing its door to {}",
                    room.id,
                    d.to
                );
            }
        }
    }

    #[test]
    fn links_stay_in_the_format_the_visitor_arrived_in() {
        let c = ctx();
        assert_eq!(c.url("/", Format::Html), "https://example.test/");
        assert_eq!(
            c.url("/", Format::Markdown),
            "https://example.test/index.md"
        );
        assert_eq!(
            c.url("/vault", Format::Text),
            "https://example.test/vault.txt"
        );
    }

    #[test]
    fn json_is_well_formed_and_carries_the_doors() {
        for room in world::ROOMS {
            let v = json(room, None, &ctx());
            assert_eq!(v["id"], room.id);
            assert_eq!(v["doors"].as_array().unwrap().len(), room.doors.len());
            assert_eq!(v["visits"], 7);
        }
    }

    #[test]
    fn text_numbers_the_doors() {
        let t = text(world::entrance(), None, &ctx());
        assert!(t.contains("DOORS\n  [1] "), "{t}");
    }
}
