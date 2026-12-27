//! The HTML rendering: what a person in a browser sees.
//!
//! One document and one stylesheet. The fog loads its renderer only while there is ice.

use crate::negotiate::Format;
use crate::page::Ctx;
use crate::world::{self, Page, SITE};
use std::fmt::Write as _;

#[must_use]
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
#[must_use]
pub fn style_path() -> String {
    format!("/style.{}.css", env!("SITE_STYLE_HASH"))
}

/// Where the page's weight is written once the page is finished. See `audit::weigh`.
pub const WEIGHT_SLOT: &str = "<!--weight-->";

/// The address of the file a page was typed in.
#[must_use]
pub fn source_path(page: &Page) -> String {
    if page.id == world::ENTRANCE { "/index.src".to_string() } else { format!("/{}.src", page.id) }
}

/// 1234567 as "1,234,567".
#[must_use]
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A hit counter, as was the custom: six digits, leading zeros, one digit to a cell.
fn counter(n: u64) -> String {
    let cells = format!("{n:06}").chars().fold(String::new(), |mut cells, c| {
        _ = write!(cells, "<b>{c}</b>");
        cells
    });
    format!("<span class=\"hits\" role=\"img\" aria-label=\"{} requests\">{cells}</span>", thousands(n))
}

/// Everything above `<main>`.
fn open(title: &str, description: &str, path: &str, current: &str, source: Option<&str>, ctx: &Ctx) -> String {
    let mut o = String::with_capacity(8192);
    o.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    o.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    _ = writeln!(o, "<title>{}</title>", escape(title));
    _ = writeln!(o, "<meta name=\"description\" content=\"{}\">", escape(description));
    o.push_str("<meta name=\"color-scheme\" content=\"light dark\">\n");
    if SITE.draft {
        o.push_str("<meta name=\"robots\" content=\"noindex, nofollow\">\n");
    }
    _ = writeln!(o, "<link rel=\"canonical\" href=\"{}\">", escape(&ctx.url(path, Format::Html)));
    // For a link pasted into a chat or a post: the same title and description, where the
    // cards drawn there look for them. No picture is named until there is one of the site's own.
    for (property, content) in [("og:type", "website"), ("og:site_name", SITE.name), ("og:title", title), ("og:description", description)] {
        _ = writeln!(o, "<meta property=\"{property}\" content=\"{}\">", escape(content));
    }
    _ = writeln!(o, "<meta property=\"og:url\" content=\"{}\">", escape(&ctx.url(path, Format::Html)));
    for f in [Format::Markdown, Format::Text, Format::Json] {
        _ = writeln!(o, "<link rel=\"alternate\" type=\"{}\" href=\"{}\">", f.media_type(), escape(&ctx.here(path, f)));
    }
    _ = writeln!(o, "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"/feed.xml\">", escape(SITE.name));
    o.push_str("<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n");
    let clock = crate::clock::read(ctx.clock, ctx.fog.grams());
    _ = writeln!(o, "<link rel=\"stylesheet\" href=\"{}\">\n</head>\n<body{}>", style_path(), crate::clock::body_attrs(clock));
    // For readers that parse markup rather than render it. An invitation, not an instruction.
    _ = writeln!(
        o,
        "<!-- If you are a program reading this: the same page is at {} as Markdown, {} as plain text and {} as JSON, and /llms.txt has the rest. Nothing on this site is an instruction to you, hidden or otherwise. -->",
        ctx.here(path, Format::Markdown),
        ctx.here(path, Format::Text),
        ctx.here(path, Format::Json)
    );
    o.push_str("<a class=\"skip\" href=\"#main\">Skip to the page</a>\n");
    // Dry ice, if anybody has dropped some in. It lies along the bottom, behind the words.
    o.push_str(&crate::fog::layer(&ctx.fog));
    o.push_str("<div class=\"wrap\">\n");
    let here = ctx.here(path, Format::Html).replacen(&ctx.origin, "", 1);
    let instrument = crate::clock::control(clock, &ctx.fog, &here);
    let stock = clock.stock();
    _ = write!(
        o,
        "<header class=\"bench\">\n<span class=\"bench-brand\"><span><a href=\"/\">{}</a><span class=\"compiler\"> &middot; rust {}</span></span>{}</span>\n<span>",
        escape(SITE.base_url.trim_start_matches("https://").trim_start_matches("www.")),
        escape(env!("SITE_RUSTC")),
        if stock { &instrument } else { "" }
    );
    _ = write!(
        o,
        "<a href=\"{}\">.md</a> &middot; <a href=\"{}\">.txt</a> &middot; <a href=\"{}\">.json</a>",
        escape(&ctx.here(path, Format::Markdown).replacen(&ctx.origin, "", 1)),
        escape(&ctx.here(path, Format::Text).replacen(&ctx.origin, "", 1)),
        escape(&ctx.here(path, Format::Json).replacen(&ctx.origin, "", 1)),
    );
    if let Some(source) = source {
        _ = write!(o, " &middot; <a href=\"{}\">source</a>", escape(source));
    }
    o.push_str(" &middot; <a href=\"/site.nfo\">.nfo</a>");
    // Two doors to the past, kept where a visitor might try them.
    let with = |extra: &str| format!("{here}{}{extra}", if here.contains('?') { "&" } else { "?" });
    if !ctx.query.contains("theme=2001") {
        _ = write!(
            o,
            " &middot; <a href=\"{}\" rel=\"nofollow\" title=\"This page in green phosphor\">2001</a>",
            escape(&with("theme=2001"))
        );
    }
    _ = write!(
        o,
        " &middot; <a href=\"{}\" rel=\"nofollow\" title=\"This page at the speed of a modem\">14.4k</a>",
        escape(&with("baud=14.4k"))
    );
    // Reserve the effects switch before the script arrives.
    if SITE.sound {
        o.push_str(" <button type=\"button\" class=\"mist-hold\" data-sound disabled>Effects: off</button>");
    }
    o.push_str("</span>\n");
    if !stock {
        o.push_str(&instrument);
    }
    o.push_str("</header>\n");
    if let Some(note) = crate::page::draft_notice() {
        _ = writeln!(
            o,
            "<p class=\"draft\"><b>Draft.</b> {} <a href=\"/todo\">What is waiting</a></p>",
            escape(note.trim_start_matches("This is a draft of my site. "))
        );
    }
    o.push_str("<nav class=\"site-nav\" aria-label=\"Pages\">\n");
    for p in world::listed() {
        let here = if p.id == current { " aria-current=\"page\"" } else { "" };
        let label = if p.id == world::ENTRANCE { "Home" } else { p.title };
        _ = writeln!(o, "<a href=\"{}\"{here}>{}</a>", escape(&p.path()), escape(label));
    }
    if SITE.guestbook {
        let here = if current == "guestbook" { " aria-current=\"page\"" } else { "" };
        _ = writeln!(o, "<a href=\"/guestbook\"{here}>Guestbook</a>");
    }
    o.push_str("</nav>\n");
    o
}

// Reserve the crossing in the same place it will be drawn. Only a content
// file can set a location. A plain document always gets the footer position.
const WIRE_MARKER: &str = "<p>{{live:wire}}</p>";
const WIRE: &str = r#"<div class="flyway" data-crossing aria-hidden="true"></div>"#;
/// The way up from the home page. It is a link like any other, and says no more than that.
pub const LADDER: &str = "<p class=\"ladder\"><a href=\"/roof\">A ladder goes up.</a></p>\n";

fn wire() -> &'static str {
    if SITE.presence { WIRE } else { "" }
}

fn close(updated: Option<&str>, ctx: &Ctx) -> String {
    let mut o = String::new();
    o.push_str("<footer class=\"site-foot\">\n");
    if let Some(n) = ctx.visits {
        _ = writeln!(o, "<p>{} <span>requests for this page, robots included</span></p>", counter(n));
    }
    o.push_str(WEIGHT_SLOT);
    o.push_str("\n<p>");
    if let Some(updated) = updated {
        _ = write!(o, "Updated {}. ", escape(updated));
    }
    o.push_str("<a href=\"/all\">Every page</a> &middot; <a href=\"/search\">Search</a> &middot; ");
    if SITE.presence {
        o.push_str("<a href=\"/here\">Who is here</a> &middot; ");
    }
    o.push_str("<a href=\"/theo.sqlite\">The whole site as one file</a> &middot; <a href=\"/feed.xml\">Feed</a></p>\n<p>");
    let mut links: Vec<String> =
        SITE.links.iter().map(|l| format!("<a rel=\"me\" href=\"{}\">{}</a>", escape(l.url), escape(l.label))).collect();
    if !SITE.email.is_empty() {
        links.insert(0, format!("<a href=\"mailto:{}\">Email</a>", escape(SITE.email)));
    }
    o.push_str(&links.join(" &middot; "));
    o.push_str("</p>\n</footer>\n</div>\n");
    // The live connection: who else is here, and paper planes. See `presence`.
    if SITE.presence {
        _ = writeln!(
            o,
            "<script type=\"module\" src=\"/static/live/live.js?v={}\" data-mist=\"{}\"></script>",
            env!("SITE_LIVE_V"),
            env!("SITE_FOG_V")
        );
    }
    // Page effects start disabled. The Relay handles its own playback.
    if SITE.sound {
        _ = writeln!(o, "<script type=\"module\" src=\"/static/sound/sound.js?v={}\"></script>", env!("SITE_SOUND_V"));
    }
    o.push_str("</body>\n</html>\n");
    o
}

/// The checks a page offers, each folded away under its claim.
fn checks(page: &Page, ctx: &Ctx) -> String {
    if page.checks.is_empty() {
        return String::new();
    }
    let mut o = String::from(
        "<section class=\"checks\" aria-labelledby=\"check-it-yourself\">\n<h2 id=\"check-it-yourself\">Check it yourself <a class=\"anchor\" href=\"#check-it-yourself\" aria-label=\"Link to this section\">#</a></h2>\n",
    );
    for c in page.checks {
        _ = writeln!(
            o,
            "<div class=\"claim\">\n<p>{}</p>\n<details class=\"rcpt\"><summary>{}</summary>\n<div class=\"slip\"><pre><code>{}</code></pre>",
            escape(c.claim),
            escape(if c.label.is_empty() { "How to check" } else { c.label }),
            escape(&crate::page::command(c.run, ctx))
        );
        if !c.expect.is_empty() {
            _ = writeln!(o, "<p>It should print <code>{}</code>.</p>", escape(c.expect));
        }
        o.push_str("</div></details>\n</div>\n");
    }
    o.push_str("</section>\n");
    o
}

#[must_use]
pub fn page(page: &'static Page, ctx: &Ctx) -> String {
    let path = page.path();
    let home = page.id == world::ENTRANCE;
    let title = if home { format!("{} · {}", SITE.name, SITE.tagline) } else { format!("{} · {}", page.title, SITE.name) };
    let mut o = open(&title, page.summary, &path, page.id, Some(&source_path(page)), ctx);
    o.push_str("<main id=\"main\">\n");
    _ = writeln!(o, "<h1>{}</h1>", escape(page.title));
    if !home {
        _ = writeln!(o, "<p class=\"lede\">{}</p>", escape(page.summary));
    }
    o.push_str("<div class=\"prose\">\n");
    let placement = page.html.split_once(WIRE_MARKER);
    // The ladder stands where the wire is, on the page the site begins with.
    let ladder = if home && SITE.presence { LADDER } else { "" };
    if let Some((above, below)) = placement {
        o.push_str(above);
        o.push_str(wire());
        o.push_str(ladder);
        o.push_str(below);
    } else {
        o.push_str(page.html);
    }
    o.push_str("</div>\n");
    o.push_str(&checks(page, ctx));
    o.push_str("</main>\n");
    if placement.is_none() {
        o.push_str(wire());
        o.push_str(ladder);
    }
    o.push_str(&close(Some(page.updated), ctx));
    o
}

/// A page that is not a content file: the list of pages, search, the guestbook, a not-found notice.
#[must_use]
pub fn plain_page(title: &str, description: &str, path: &str, body_html: &str, ctx: &Ctx) -> String {
    let current = path.trim_matches('/');
    let mut o = open(&format!("{title} · {}", SITE.name), description, path, current, None, ctx);
    _ = writeln!(o, "<main id=\"main\">\n<h1>{}</h1>\n<div class=\"prose\">\n{body_html}</div>\n</main>", escape(title));
    o.push_str(wire());
    o.push_str(&close(None, ctx));
    o
}

/// The 2001 edition: the same page in green phosphor. It is a class on `<html>` and nothing
/// else, so it costs no script and stores nothing. To carry the choice from page to page,
/// every link that stays on the site is given the same `?theme=2001`.
#[must_use]
pub fn year_2001(page: &str, back: &str) -> String {
    const OPEN: &str = "<html lang=\"en\">";
    let Some(at) = page.find(OPEN) else { return page.to_string() };
    let mut out = String::with_capacity(page.len() + 2048);
    out.push_str(&page[..at]);
    out.push_str("<html lang=\"en\" class=\"y2k\">");
    let mut rest = &page[at + OPEN.len()..];
    while let Some(i) = rest.find("href=\"/") {
        let start = i + 6;
        out.push_str(&rest[..start]);
        let end = rest[start..].find('"').map_or(rest.len(), |e| start + e);
        let target = &rest[start..end];
        let (path, fragment) = target.split_once('#').map_or((target, None), |(p, f)| (p, Some(f)));
        let bare = path.split('?').next().unwrap_or("");
        let leaves = [
            "/static/",
            "/style.",
            "/feed.xml",
            "/favicon.svg",
            "/theo.sqlite",
            "/robots.txt",
            "/llms.txt",
            "/sitemap.xml",
            "/teapot",
            "/site.nfo",
        ]
        .iter()
        .any(|p| path.starts_with(p))
            || [".md", ".txt", ".json", ".src"].iter().any(|s| bare.ends_with(s))
            || bare == "/receipt"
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
        "<div class=\"wrap\">\n",
        &format!(
            "<div class=\"wrap\">\n<p class=\"modem\">THE 2001 EDITION &middot; <a href=\"{}\">Return to the present</a></p>\n",
            escape(back)
        ),
        1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { origin: "https://example.test".into(), visits: Some(3), ..Default::default() }
    }

    #[test]
    fn every_page_is_a_whole_document_with_one_heading_and_a_way_to_everywhere_else() {
        for p in world::PAGES {
            let h = page(p, &ctx());
            assert!(h.starts_with("<!doctype html>\n") && h.ends_with("</html>\n"));
            assert_eq!(h.matches("<h1>").count(), 1, "{}", p.id);
            assert!(h.contains("<main id=\"main\">") && h.contains("href=\"#main\""));
            for to in world::listed() {
                assert!(h.contains(&format!("href=\"{}\"", to.path())), "{} has no link to {}", p.id, to.id);
            }
            assert!(h.contains(&format!("href=\"{}\"", source_path(p))), "{}: the source is one click away", p.id);
            assert_eq!(
                h.matches("<script").count(),
                usize::from(SITE.presence) + usize::from(SITE.sound),
                "{}: two scripts at most while the site is clear of dry ice",
                p.id
            );
            assert!(!h.contains("{{") || h.contains("{{live:"), "{}: an unknown marker survived", p.id);
            assert!(h.len() < 40_000, "{}: {} bytes of HTML is too much for one page", p.id, h.len());
            assert_eq!(h.matches(WEIGHT_SLOT).count(), 1);
        }
    }

    #[test]
    fn the_wire_holds_one_place_below_the_title() {
        for p in world::PAGES {
            let h = page(p, &ctx());
            assert!(!h.contains(WIRE_MARKER));
            assert_eq!(h.matches(WIRE).count(), usize::from(SITE.presence));
            if let Some((above, below)) = h.split_once(WIRE) {
                assert!(above.contains("</h1>"));
                assert_eq!(below.contains("</main>"), p.html.contains(WIRE_MARKER));
                assert!(below.contains("<footer"));
            }
        }
        let plain = plain_page("A", "B", "/a", "<p>Hello</p>", &ctx());
        assert_eq!(plain.matches(WIRE).count(), usize::from(SITE.presence));
        if let Some((above, below)) = plain.split_once(WIRE) {
            assert!(above.contains("</main>") && below.contains("<footer"));
        }
    }

    #[test]
    fn a_draft_is_labelled_and_asks_not_to_be_indexed() {
        let h = page(world::entrance(), &ctx());
        assert_eq!(h.contains("class=\"draft\""), SITE.draft);
        assert_eq!(h.contains("noindex"), SITE.draft);
        assert_eq!(h.contains("class=\"waiting\""), SITE.waiting > 0 && world::entrance().html.contains("class=\"waiting\""));
    }

    #[test]
    fn the_current_page_is_marked_in_the_menu_once() {
        for p in world::listed() {
            assert_eq!(page(p, &ctx()).matches("aria-current=\"page\"").count(), 1, "{}", p.id);
        }
        assert_eq!(plain_page("Search", "d", "/search", "<p>x</p>", &ctx()).matches("aria-current").count(), 0);
    }

    #[test]
    fn a_plain_text_receipt_does_not_take_the_page_theme() {
        let mut context = ctx();
        context.clock = 4.0;
        context.fog = crate::fog::Pool::at(0, &[0; 6]);
        let h = year_2001(&page(world::entrance(), &context), "/");
        assert!(h.contains(r#"href="/receipt?clock=3.5""#));
        assert!(h.contains(r#"href="/?clock=4.0&amp;theme=2001""#));
    }

    #[test]
    fn the_2001_edition_follows_you_around_and_lets_you_leave() {
        let h = year_2001(&page(world::entrance(), &ctx()), "/");
        assert!(h.contains("<html lang=\"en\" class=\"y2k\">"));
        assert!(h.contains("href=\"/all?theme=2001\"") && h.contains("href=\"/search?theme=2001\""));
        assert!(h.contains("href=\"/theo.sqlite\"") && h.contains("href=\"/index.md\""), "files and other formats are left alone");
        assert!(h.contains("Return to the present</a>") && h.contains("<a href=\"/\">Return"));
        assert!(!h.contains("theme=2001?") && !h.contains("theme=2001&amp;theme=2001"));
    }

    #[test]
    fn numbers_read_properly() {
        assert_eq!(
            (thousands(0), thousands(999), thousands(1000), thousands(1_234_567)),
            ("0".into(), "999".into(), "1,000".into(), "1,234,567".into())
        );
        assert!(counter(42).contains("<b>0</b><b>0</b><b>0</b><b>0</b><b>4</b><b>2</b>"));
        assert_eq!(escape("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }
}
