//! Assemble a finished page in one of the text formats.
//!
//! The page bodies are already rendered by the press. This module adds what surrounds them:
//! the receipts, the links to the rest of the site, and the small facts that change per request.

use crate::negotiate::Format;
use crate::world::{self, Page, SITE};
use serde_json::{Value, json};
use std::fmt::Write as _;

/// The parts of a page that are only known when the request arrives.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    /// Scheme and host the visitor used, without a trailing slash. Links are built on it,
    /// so they work on a preview address as well as on the real domain.
    pub origin: String,
    /// How many times this page has been requested, if the counter could be read.
    pub visits: Option<u64>,
    /// How fast the visitor asked for the page to be run. 0 means they did not say. See `clock`.
    pub clock: f32,
    /// The dry ice in the site at the moment of the request. See `fog`.
    pub fog: crate::fog::Pool,
    /// The part of the visitor's query that makes this page what it is (a search, a ticket, a
    /// page of the guestbook), already encoded, without the leading `?`. Links from a page to
    /// itself in another format keep it. Links to other pages do not.
    pub query: String,
}

impl Ctx {
    #[must_use]
    pub fn url(&self, path: &str, format: Format) -> String {
        match (path, format) {
            ("/", Format::Html) => format!("{}/", self.origin),
            ("/", f) => format!("{}/index{}", self.origin, f.suffix()),
            (p, Format::Html) => format!("{}{p}", self.origin),
            (p, f) => format!("{}{p}{}", self.origin, f.suffix()),
        }
    }

    /// The address of the page being served, in another format, with its query intact.
    #[must_use]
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
                if world::resolve(path).is_some() || world::NEGOTIATED.contains(&path) {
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

/// "once", "twice", "7 times".
#[must_use]
pub fn times(n: u64) -> String {
    match n {
        1 => "once".to_string(),
        2 => "twice".to_string(),
        n => format!("{n} times"),
    }
}

/// The command for a check, with the visitor's own address in it.
#[must_use]
pub fn command(run: &str, ctx: &Ctx) -> String {
    run.replace("{origin}", &ctx.origin)
}

/// Things on a page a reader can check for themselves.
fn checks_md(page: &Page, ctx: &Ctx) -> String {
    if page.checks.is_empty() {
        return String::new();
    }
    let mut o = String::from("\n## Check it yourself\n\n");
    for c in page.checks {
        _ = writeln!(o, "{}\n\n```sh\n{}\n```", c.claim, command(c.run, ctx));
        if !c.expect.is_empty() {
            _ = writeln!(o, "\nIt should print `{}`.", c.expect);
        }
        o.push('\n');
    }
    o
}

/// The line a draft carries in every format, so nobody mistakes it for the finished site.
#[must_use]
pub fn draft_notice() -> Option<String> {
    SITE.draft.then(|| match SITE.waiting {
        0 => "This is a draft of my site. It is not published yet.".to_string(),
        n => format!("This is a draft of my site. It can't be published until I've confirmed every passage that was drafted for me. {n} to go; they are marked."),
    })
}

fn footer_md(path: &str, ctx: &Ctx) -> String {
    let mut o = String::from("\n---\n\n");
    _ = writeln!(
        o,
        "You are at <{}>. The same page as [HTML]({}), [plain text]({}) or [JSON]({}).",
        ctx.here(path, Format::Markdown),
        ctx.here(path, Format::Html),
        ctx.here(path, Format::Text),
        ctx.here(path, Format::Json)
    );
    if let Some(n) = ctx.visits {
        _ = writeln!(o, "This page has been requested {}.", times(n));
    }
    // A reader who arrived with one request is told where the map is and who else is here,
    // and not only where everything is: those two are what a program asks for next.
    _ = writeln!(
        o,
        "[Every page]({}) · [The short map]({}/llms.txt) · [Who is here]({}) · [The whole site as one file]({}/theo.sqlite)",
        ctx.url("/all", Format::Markdown),
        ctx.origin,
        ctx.url("/here", Format::Markdown),
        ctx.origin
    );
    o
}

/// Markdown: what an agent, or a person with curl, reads.
#[must_use]
pub fn markdown(page: &'static Page, ctx: &Ctx) -> String {
    let f = Format::Markdown;
    let mut o = String::with_capacity(page.markdown.len() + 2048);
    _ = write!(o, "# {}\n\n", page.title);
    if page.id == crate::relay::PAGE {
        _ = write!(o, "{}\n\n", page.summary);
    }
    if let Some(note) = draft_notice() {
        _ = write!(o, "*{note}*\n\n");
    }
    o.push_str(&absolutise(page.markdown.trim(), "](", ')', ctx, f));
    o.push('\n');
    o.push_str(&checks_md(page, ctx));
    o.push_str("\n## Elsewhere on this site\n\n");
    for to in world::listed().filter(|p| p.id != page.id) {
        let title = if to.id == world::ENTRANCE { "Home" } else { to.title };
        _ = writeln!(o, "- [{title}]({}): {}", ctx.url(&to.path(), f), to.summary);
    }
    o.push_str(&footer_md(&page.path(), ctx));
    o
}

/// Plain text, for the terminal and for the smallest readers.
#[must_use]
pub fn text(page: &'static Page, ctx: &Ctx) -> String {
    let f = Format::Text;
    let mut o = String::with_capacity(page.text.len() + 2048);
    let rule = "=".repeat(60);
    _ = write!(o, "{}\n{rule}\n\n", page.title.to_uppercase());
    if page.id == crate::relay::PAGE {
        _ = write!(o, "{}\n\n", page.summary);
    }
    if let Some(note) = draft_notice() {
        _ = write!(o, "[{note}]\n\n");
    }
    o.push_str(&absolutise(page.text.trim_end(), "<", '>', ctx, f));
    o.push('\n');
    if !page.checks.is_empty() {
        o.push_str("\nCHECK IT YOURSELF\n");
        for c in page.checks {
            _ = writeln!(o, "  {}\n      $ {}", c.claim, command(c.run, ctx));
            if !c.expect.is_empty() {
                _ = writeln!(o, "      {}", c.expect);
            }
        }
    }
    o.push_str("\nELSEWHERE ON THIS SITE\n");
    for to in world::listed().filter(|p| p.id != page.id) {
        let title = if to.id == world::ENTRANCE { "Home" } else { to.title };
        _ = writeln!(o, "  * {title}\n      {}", ctx.url(&to.path(), f));
    }
    _ = writeln!(o, "\n{}\nYou are at {}", "-".repeat(60), ctx.here(&page.path(), f));
    if let Some(n) = ctx.visits {
        _ = writeln!(o, "This page has been requested {}.", times(n));
    }
    _ = writeln!(
        o,
        "Every page: {}\nThe short map: {}/llms.txt\nWho is here: {}\nThe whole site as one file: {}/theo.sqlite",
        ctx.url("/all", f),
        ctx.origin,
        ctx.url("/here", f),
        ctx.origin
    );
    o
}

/// JSON, for programs. The checks are data here, so a program can run them.
#[must_use]
pub fn json(page: &'static Page, ctx: &Ctx) -> Value {
    let f = Format::Json;
    let path = page.path();
    // Replace the receiver inside the Markdown string before JSON escaping.
    let mut markdown = absolutise(page.markdown, "](", ')', ctx, f);
    if markdown.contains(crate::relay::MARKER) {
        let guide = if page.id == world::ENTRANCE {
            crate::relay::says_home(&ctx.origin, &ctx.url(crate::relay::PATH, f), true)
        } else {
            crate::relay::says(&ctx.origin, true)
        };
        markdown = markdown.replacen(crate::relay::MARKER, &guide, 1);
    }
    // The processor: the reading the instrument draws. A program is told it is there at all.
    let cpu = crate::clock::read(ctx.clock, ctx.fog.grams());
    let processor = crate::processor::json(cpu);
    json!({
        "kind": "page",
        "id": page.id,
        "title": page.title,
        "summary": page.summary,
        "updated": page.updated,
        "draft": SITE.draft,
        "url": ctx.here(&path, f),
        "formats": {
            "html": ctx.here(&path, Format::Html),
            "markdown": ctx.here(&path, Format::Markdown),
            "text": ctx.here(&path, Format::Text),
            "json": ctx.here(&path, Format::Json),
            "source": format!("{}{}.src", ctx.origin, if page.id == world::ENTRANCE { "/index".to_string() } else { path.clone() }),
        },
        "markdown": markdown,
        "checks": page.checks.iter().map(|c| json!({ "claim": c.claim, "run": command(c.run, ctx), "expect": c.expect })).collect::<Vec<_>>(),
        "elsewhere": world::listed().filter(|p| p.id != page.id).map(|to| json!({
            "id": to.id, "title": to.title, "summary": to.summary, "url": ctx.url(&to.path(), f),
        })).collect::<Vec<_>>(),
        "requests": ctx.visits,
        "processor": processor,
        // The lists a page carries of the site name its pages. The ladder is not a page, and a
        // program reading only this should still be able to find that something goes up.
        "site": { "name": SITE.name, "every_page": ctx.url("/all", f), "whole_site_as_one_file": format!("{}/theo.sqlite", ctx.origin), "a_ladder": ctx.url("/roof", f) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { origin: "https://example.test".into(), visits: Some(7), ..Default::default() }
    }

    #[test]
    fn every_page_links_to_every_other_in_every_text_format() {
        for page in world::PAGES {
            let md = markdown(page, &ctx());
            assert!(md.starts_with(&format!("# {}", page.title)));
            for to in world::listed().filter(|p| p.id != page.id) {
                assert!(md.contains(&ctx().url(&to.path(), Format::Markdown)), "{} is missing its link to {}", page.id, to.id);
            }
            assert!(md.contains("## Elsewhere on this site"));
            assert!(!md.contains("](/"), "{} still has a relative link in Markdown", page.id);
            assert!(!text(page, &ctx()).contains(" </"), "{} still has a relative link in plain text", page.id);
        }
    }

    #[test]
    fn links_stay_in_the_format_the_visitor_arrived_in() {
        let c = ctx();
        assert_eq!(c.url("/", Format::Html), "https://example.test/");
        assert_eq!(c.url("/", Format::Markdown), "https://example.test/index.md");
        assert_eq!(c.url("/bit", Format::Text), "https://example.test/bit.txt");
        let md = absolutise("See [a bit](/bit), [the file](/theo.sqlite) and [a search](/search?q=fed).", "](", ')', &c, Format::Markdown);
        assert_eq!(
            md,
            "See [a bit](https://example.test/bit.md), [the file](https://example.test/theo.sqlite) and [a search](https://example.test/search.md?q=fed)."
        );
        assert_eq!(absolutise("[Sign](/guestbook)", "](", ')', &c, Format::Text), "[Sign](https://example.test/guestbook.txt)");
    }

    #[test]
    fn a_page_keeps_its_query_when_it_changes_format() {
        let c = Ctx { origin: "https://example.test".into(), query: "q=rust".into(), ..Default::default() };
        assert_eq!(c.here("/search", Format::Text), "https://example.test/search.txt?q=rust");
        assert_eq!(c.here("/", Format::Markdown), "https://example.test/index.md?q=rust");
    }

    #[test]
    fn json_is_well_formed_and_checks_are_data() {
        for page in world::PAGES {
            let v = json(page, &ctx());
            assert_eq!(v["id"], page.id);
            assert_eq!(v["checks"].as_array().unwrap().len(), page.checks.len());
            assert_eq!(v["requests"], 7);
            for c in v["checks"].as_array().unwrap() {
                assert!(!c["run"].as_str().unwrap().contains("{origin}"), "the command carries a real address");
            }
        }
    }

    #[test]
    fn a_draft_says_so_in_every_format() {
        let home = world::entrance();
        assert_eq!(markdown(home, &ctx()).contains("This is a draft of my site."), SITE.draft);
        assert_eq!(text(home, &ctx()).contains("This is a draft of my site."), SITE.draft);
        assert_eq!(json(home, &ctx())["draft"], SITE.draft);
    }

    #[test]
    fn counts_read_like_a_person_wrote_them() {
        assert_eq!((times(1), times(2), times(7)), ("once".to_string(), "twice".to_string(), "7 times".to_string()));
    }
}
