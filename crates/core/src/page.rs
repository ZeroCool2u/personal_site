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
    /// The floor of the page the visitor just left, when they came from inside the building.
    /// The dial's hand starts there.
    pub from_floor: Option<&'static str>,
    /// The part of the visitor's query that makes this page what it is (a search, a lift
    /// ticket, a page of the wall), already encoded, without the leading `?`. Links from a
    /// page to itself in another format keep it. Links to other pages do not.
    pub query: String,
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

    /// The address of the page being served, in another format, with its query intact.
    /// The format suffix goes before the `?`.
    pub fn here(&self, path: &str, format: Format) -> String {
        let url = self.url(path, format);
        if self.query.is_empty() { url } else { format!("{url}?{}", self.query) }
    }
}

/// Rewrite the site-relative links in a rendered body so that they are absolute and stay in
/// the format the visitor arrived in. `open` is what precedes a link target in this rendering
/// (`](` in Markdown, `<` in plain text) and `close` is what ends it.
pub fn absolutise(body: &str, open: &str, close: char, ctx: &Ctx, format: Format) -> String {
    let needle = format!("{open}/");
    if !body.contains(&needle) {
        return body.to_string();
    }
    let mut out = String::with_capacity(body.len() + 256);
    let mut rest = body;
    while let Some(at) = rest.find(&needle) {
        let start = at + open.len();
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        match after.find(close) {
            Some(end) if !after[..end].contains(char::is_whitespace) && !after.starts_with("//") => {
                let target = &after[..end];
                let cut = target.find(['?', '#']).unwrap_or(target.len());
                let (path, tail) = target.split_at(cut);
                if world::resolve(path).is_some() {
                    out.push_str(&ctx.url(path, format));
                } else {
                    out.push_str(&ctx.origin);
                    out.push_str(path);
                }
                out.push_str(tail);
                rest = &after[end..];
            }
            _ => {
                out.push('/');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn first_sentence(markdown: &str) -> String {
    // The first paragraph, with its line breaks taken out: content files are wrapped by hand.
    let flat: String = markdown
        .split("\n\n")
        .map(str::trim)
        .find(|p| !p.is_empty() && !p.starts_with('#') && !p.starts_with('>') && !p.starts_with("```"))
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    match flat.find(". ") {
        Some(i) if i < 200 => flat[..=i].to_string(),
        _ if flat.chars().count() > 200 => format!("{}…", flat.chars().take(197).collect::<String>()),
        _ => flat,
    }
}

fn thing_path(room: &Room, thing: &Thing) -> String {
    if room.id == world::ENTRANCE { format!("/{}/{}", room.id, thing.id) } else { format!("{}/{}", room.path(), thing.id) }
}

/// Markdown: what an agent, or a person with curl, reads.
pub fn markdown(room: &'static Room, thing: Option<&'static Thing>, ctx: &Ctx) -> String {
    let f = Format::Markdown;
    let mut o = String::with_capacity(room.markdown.len() + 2048);
    if let Some(t) = thing {
        let body = absolutise(t.markdown.trim(), "](", ')', ctx, f);
        o.push_str(&format!("# {}\n\n*In the {}, {}.*\n\n{body}\n\n", capitalise(t.name), room.title, SITE.name));
        o.push_str(&format!("## Doors\n\n- [Back to the {}]({})\n", room.title, ctx.url(&room.path(), f)));
        o.push_str(&footer_md(&thing_path(room, t), ctx));
        return o;
    }
    o.push_str(&format!("# {}\n\n*{}{} · {}*\n\n{}\n\n", room.title, door(room), room.floor_name(), SITE.name, room.blurb));
    if !room.hanger.is_empty() {
        o.push_str(&format!("The card on the door handle says: {}\n\n", room.hanger));
    }
    o.push_str(&absolutise(room.markdown.trim(), "](", ')', ctx, f));
    o.push_str("\n\n");
    if !room.things.is_empty() {
        o.push_str("## Things in this room\n\n");
        for t in room.things {
            o.push_str(&format!("- [{}]({}): {}\n", capitalise(t.name), ctx.url(&thing_path(room, t), f), first_sentence(t.markdown)));
        }
        o.push('\n');
    }
    o.push_str("## Doors\n\n");
    for d in room.doors {
        if let Some(to) = world::room(d.to) {
            o.push_str(&format!("- [{}]({}): {}\n", d.label, ctx.url(&to.path(), f), to.blurb));
        }
    }
    if !room.sources.is_empty() {
        o.push_str("\n## Sources\n\n");
        for s in room.sources {
            let date = if s.date.is_empty() { String::new() } else { format!(", {}", s.date) };
            o.push_str(&format!("- [{}]({}){date}\n", s.label, s.url));
        }
    }
    o.push_str(&footer_md(&room.path(), ctx));
    o
}

/// "Room 301 · " for a door with a number on it, and nothing for the one without.
fn door(room: &Room) -> String {
    if room.number.is_empty() { String::new() } else { format!("Room {} · ", room.number) }
}

/// "once", "twice", "7 times".
fn times(n: u64) -> String {
    match n {
        1 => "once".to_string(),
        2 => "twice".to_string(),
        n => format!("{n} times"),
    }
}

fn footer_md(path: &str, ctx: &Ctx) -> String {
    let mut o = String::from("\n---\n\n");
    o.push_str(&format!(
        "You are at <{}>. The same page as [HTML]({}), [plain text]({}) or [JSON]({}).\n",
        ctx.here(path, Format::Markdown),
        ctx.here(path, Format::Html),
        ctx.here(path, Format::Text),
        ctx.here(path, Format::Json)
    ));
    if let Some(n) = ctx.visits {
        o.push_str(&format!("This room has been requested {}.\n", times(n)));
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
        let body = absolutise(t.text.trim_end(), "<", '>', ctx, f);
        o.push_str(&format!("{}\n{rule}\nIn the {}, {}\n\n{body}\n", t.name.to_uppercase(), room.title, SITE.name));
        o.push_str(&format!("\nDOORS\n  [1] Back to the {}\n      {}\n", room.title, ctx.url(&room.path(), f)));
        return o;
    }
    o.push_str(&format!(
        "{}\n{rule}\n{}{} · {}\n\n{}\n{}\n{}\n",
        room.title.to_uppercase(),
        door(room),
        room.floor_name(),
        SITE.name,
        room.blurb,
        if room.hanger.is_empty() { String::new() } else { format!("\nThe card on the door handle says: {}\n", room.hanger) },
        absolutise(room.text.trim_end(), "<", '>', ctx, f)
    ));
    if !room.things.is_empty() {
        o.push_str("\nTHINGS IN THIS ROOM\n");
        for t in room.things {
            o.push_str(&format!("  * {}\n      {}\n", t.name, ctx.url(&thing_path(room, t), f)));
        }
    }
    o.push_str("\nDOORS\n");
    for (i, d) in room.doors.iter().enumerate() {
        if let Some(to) = world::room(d.to) {
            o.push_str(&format!("  [{}] {}\n      {}\n", i + 1, d.label, ctx.url(&to.path(), f)));
        }
    }
    if !room.sources.is_empty() {
        o.push_str("\nSOURCES\n");
        for s in room.sources {
            let date = if s.date.is_empty() { String::new() } else { format!(" ({})", s.date) };
            o.push_str(&format!("  - {}{date}\n      {}\n", s.label, s.url));
        }
    }
    o.push_str(&format!("\n{}\nYou are at {}\n", "-".repeat(60), ctx.here(&room.path(), f)));
    if let Some(n) = ctx.visits {
        o.push_str(&format!("This room has been requested {}.\n", times(n)));
    }
    o.push_str(&format!("Directory: {}\nThe whole place, to keep: {}/theo.sqlite\n", ctx.url("/directory", f), ctx.origin));
    o
}

/// JSON, for programs.
pub fn json(room: &'static Room, thing: Option<&'static Thing>, ctx: &Ctx) -> Value {
    let f = Format::Json;
    if let Some(t) = thing {
        return json!({
            "kind": "thing", "id": t.id, "name": t.name, "room": room.id,
            "url": ctx.url(&thing_path(room, t), f),
            "markdown": absolutise(t.markdown, "](", ')', ctx, f),
            "doors": [{ "to": room.id, "label": format!("Back to the {}", room.title), "url": ctx.url(&room.path(), f) }],
        });
    }
    let path = room.path();
    json!({
        "kind": "room",
        "id": room.id,
        "title": room.title,
        "floor": { "id": room.floor, "name": room.floor_name() },
        "number": room.number,
        "door_hanger": room.hanger,
        "blurb": room.blurb,
        "does": room.does,
        "updated": room.updated,
        "url": ctx.here(&path, f),
        "formats": {
            "html": ctx.here(&path, Format::Html),
            "markdown": ctx.here(&path, Format::Markdown),
            "text": ctx.here(&path, Format::Text),
            "json": ctx.here(&path, Format::Json),
        },
        "markdown": absolutise(room.markdown, "](", ')', ctx, f),
        "things": room.things.iter().map(|t| json!({ "id": t.id, "name": t.name, "url": ctx.url(&thing_path(room, t), f) })).collect::<Vec<_>>(),
        "doors": room.doors.iter().filter_map(|d| world::room(d.to).map(|to| json!({
            "to": to.id, "label": d.label, "title": to.title, "blurb": to.blurb, "url": ctx.url(&to.path(), f),
        }))).collect::<Vec<_>>(),
        "sources": room.sources.iter().map(|s| json!({ "label": s.label, "url": s.url, "date": s.date })).collect::<Vec<_>>(),
        "requests": ctx.visits,
        "site": { "name": SITE.name, "directory": ctx.url("/directory", f), "offline_copy": format!("{}/theo.sqlite", ctx.origin) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { origin: "https://example.test".into(), visits: Some(7), from_floor: None, query: String::new() }
    }

    #[test]
    fn markdown_lists_every_door_as_a_markdown_link() {
        for room in world::ROOMS {
            let md = markdown(room, None, &ctx());
            assert!(md.starts_with(&format!("# {}", room.title)));
            for d in room.doors {
                let to = world::room(d.to).unwrap();
                assert!(md.contains(&ctx().url(&to.path(), Format::Markdown)), "{} is missing its door to {}", room.id, d.to);
            }
        }
    }

    #[test]
    fn links_stay_in_the_format_the_visitor_arrived_in() {
        let c = ctx();
        assert_eq!(c.url("/", Format::Html), "https://example.test/");
        assert_eq!(c.url("/", Format::Markdown), "https://example.test/index.md");
        assert_eq!(c.url("/vault", Format::Text), "https://example.test/vault.txt");
    }

    #[test]
    fn json_is_well_formed_and_carries_the_doors() {
        for room in world::ROOMS {
            let v = json(room, None, &ctx());
            assert_eq!(v["id"], room.id);
            assert_eq!(v["doors"].as_array().unwrap().len(), room.doors.len());
            assert_eq!(v["requests"], 7);
        }
    }

    #[test]
    fn links_inside_a_room_are_absolute_outside_a_browser() {
        let c = ctx();
        let md = absolutise(
            "See [his work](/work), [the file](/theo.sqlite) and [a search](/search?q=fed). Not [this](https://x.test/a).",
            "](",
            ')',
            &c,
            Format::Markdown,
        );
        assert_eq!(
            md,
            "See [his work](https://example.test/work.md), [the file](https://example.test/theo.sqlite) and [a search](https://example.test/search?q=fed). Not [this](https://x.test/a)."
        );
        let txt = absolutise("His work </work> and the lobby </>.", "<", '>', &c, Format::Text);
        assert_eq!(txt, "His work <https://example.test/work.txt> and the lobby <https://example.test/index.txt>.");
        for room in world::ROOMS {
            assert!(!markdown(room, None, &c).contains("](/"), "{} still has a relative link in Markdown", room.id);
            assert!(!text(room, None, &c).contains(" </"), "{} still has a relative link in plain text", room.id);
        }
    }

    #[test]
    fn a_page_keeps_its_query_when_it_changes_format_and_drops_it_when_it_leaves() {
        let c = Ctx { origin: "https://example.test".into(), visits: None, from_floor: None, query: "ticket=206&sender=DUCK".into() };
        assert_eq!(c.here("/lift", Format::Text), "https://example.test/lift.txt?ticket=206&sender=DUCK");
        assert_eq!(c.here("/", Format::Markdown), "https://example.test/index.md?ticket=206&sender=DUCK");
        assert_eq!(c.here("/roof", Format::Html), "https://example.test/roof?ticket=206&sender=DUCK");
        let lift = world::room("lift").unwrap();
        let md = markdown(lift, None, &c);
        assert!(md.contains("You are at <https://example.test/lift.md?ticket=206&sender=DUCK>"), "{md}");
        assert!(md.contains("(https://example.test/lift.txt?ticket=206&sender=DUCK)"));
        assert!(text(lift, None, &c).contains("You are at https://example.test/lift.txt?ticket=206&sender=DUCK"));
        assert_eq!(json(lift, None, &c)["formats"]["markdown"], "https://example.test/lift.md?ticket=206&sender=DUCK");
        // Doors lead to other rooms, and a ticket for one room is not a ticket for another.
        assert!(md.contains("(https://example.test/work.md)") && !md.contains("work.md?ticket"));
    }

    #[test]
    fn text_numbers_the_doors() {
        let t = text(world::entrance(), None, &ctx());
        assert!(t.contains("DOORS\n  [1] "), "{t}");
    }
}
