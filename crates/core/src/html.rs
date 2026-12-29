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

const BLACK_BAR: &str = r##"<meta name="theme-color" content="#000000">"##;
const GREEN_BAR: &str = r##"<meta name="theme-color" content="#010a03">"##;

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

/// The site's picture of itself, for the card a pasted link is given: 1200 by 630.
pub const PREVIEW: &str = "/preview.png";

/// What that picture shows, for a reader who cannot see it.
const PREVIEW_ALT: &str =
    "Evening across a river. A pair of red boots stands on a roof, a paper plane loops over a wire towards the moon, and a ladder goes up.";

/// What a link pasted into a chat or a post is drawn from: the page's title and description,
/// where the cards drawn there look for them, and the site's own picture of itself. A card is
/// drawn somewhere else, so the picture's address is a whole one.
fn card(title: &str, description: &str, path: &str, ctx: &Ctx) -> String {
    let mut o = String::new();
    for (property, content) in [("og:type", "website"), ("og:site_name", SITE.name), ("og:title", title), ("og:description", description)] {
        _ = writeln!(o, "<meta property=\"{property}\" content=\"{}\">", escape(content));
    }
    _ = writeln!(o, "<meta property=\"og:url\" content=\"{}\">", escape(&ctx.url(path, Format::Html)));
    _ = writeln!(o, "<meta property=\"og:image\" content=\"{}{PREVIEW}\">", escape(&ctx.origin));
    _ = writeln!(
        o,
        "<meta property=\"og:image:width\" content=\"1200\">\n<meta property=\"og:image:height\" content=\"630\">\n<meta property=\"og:image:alt\" content=\"{}\">",
        escape(PREVIEW_ALT)
    );
    o
}

/// Everything above `<main>`.
fn open(title: &str, description: &str, path: &str, current: &str, source: Option<&str>, ctx: &Ctx) -> String {
    let mut o = String::with_capacity(8192);
    o.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    o.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    _ = writeln!(o, "<title>{}</title>", escape(title));
    _ = writeln!(o, "<meta name=\"description\" content=\"{}\">", escape(description));
    _ = writeln!(o, "<meta name=\"color-scheme\" content=\"dark\">\n{BLACK_BAR}");
    if SITE.draft {
        o.push_str("<meta name=\"robots\" content=\"noindex, nofollow\">\n");
    }
    // The home page says whose site this is to the one search console that asks it there.
    if path == "/" && !SITE.google_verification.is_empty() {
        _ = writeln!(o, "<meta name=\"google-site-verification\" content=\"{}\">", escape(SITE.google_verification));
    }
    _ = writeln!(o, "<link rel=\"canonical\" href=\"{}\">", escape(&ctx.url(path, Format::Html)));
    o.push_str(&card(title, description, path, ctx));
    for f in [Format::Markdown, Format::Text, Format::Json] {
        _ = writeln!(o, "<link rel=\"alternate\" type=\"{}\" href=\"{}\">", f.media_type(), escape(&ctx.here(path, f)));
    }
    _ = writeln!(o, "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"/feed.xml\">", escape(SITE.name));
    // The small file first, for a reader that asks for nothing newer; the drawing for one that
    // can show it; and the square one a phone puts on its home screen.
    o.push_str("<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"48x48\">\n");
    o.push_str("<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n");
    o.push_str("<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">\n");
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
    // Reserve the sound switch before the script arrives.
    if SITE.sound {
        o.push_str(" <button type=\"button\" class=\"mist-hold\" data-sound disabled>Sounds: off</button>");
    }
    o.push_str("</span>\n");
    if !stock {
        o.push_str(&instrument);
    }
    o.push_str("</header>\n");
    // The links follow the disclosure so wide layouts can show the very
    // same links even when the native control is closed and hidden.
    o.push_str(
        "<nav class=\"site-nav\" aria-label=\"Site\">\n<details><summary aria-controls=\"page-links\">Pages</summary></details>\n<div id=\"page-links\">\n",
    );
    for p in world::listed() {
        let here = if p.id == current { " aria-current=\"page\"" } else { "" };
        let label = if p.id == world::ENTRANCE { "Home" } else { p.title };
        _ = writeln!(o, "<a href=\"{}\"{here}>{}</a>", escape(&p.path()), escape(label));
    }
    if SITE.guestbook {
        let here = if current == "guestbook" { " aria-current=\"page\"" } else { "" };
        _ = writeln!(o, "<a href=\"/guestbook\"{here}>Guestbook</a>");
    }
    o.push_str("</div>\n");
    if let Some(note) = crate::page::draft_notice() {
        let left = if SITE.waiting == 0 { String::new() } else { format!(" ({})", SITE.waiting) };
        _ = writeln!(
            o,
            "<a class=\"draft\" href=\"/todo\" aria-label=\"Draft{left}. What is waiting\" title=\"{}\">Draft{left}</a>",
            escape(note.trim_start_matches("This is a draft of my site. "))
        );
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

// The top end of the same ladder. Keep the wire itself after the introduction.
fn first_rung(query: &str) -> String {
    let lamp = query
        .split('&')
        .find_map(|p| p.strip_prefix("h="))
        .filter(|h| !h.is_empty() && crate::latch::run(h).is_ok())
        .map_or_else(String::new, |h| format!("?h={h}"));
    format!(
        r##"<a class="rungs" href="/roof{lamp}" aria-label="Climb the ladder" title="Climb the ladder">
<svg viewBox="0 0 52 112" preserveAspectRatio="none" aria-hidden="true">
<g transform="skewX(-7)" fill="none" stroke-linecap="round" stroke-linejoin="round">
<path stroke="#422f20" stroke-width="5" d="M22 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21"/>
<path stroke="#ffda63" stroke-width="2" d="M22 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21m-21 12h21"/>
<path stroke="#422f20" stroke-width="6" d="M15 6a3.5 3.5 0 0 1 7 0v102M36 6a3.5 3.5 0 0 1 7 0v102"/>
<path stroke="#dcab39" stroke-width="3" d="M15 6a3.5 3.5 0 0 1 7 0v96M36 6a3.5 3.5 0 0 1 7 0v96"/>
<path stroke="#ffe193" d="M15 6a3 3 0 0 1 6 0v94M36 6a3 3 0 0 1 6 0v94"/>
<path stroke="#30221c" stroke-width="4" d="M21 109h2m19 0h2"/>
</g>
<g class="up"><rect x="12" y="29" width="34" height="26" rx="4" fill="var(--plate)" stroke="var(--front)"/>
<path stroke="#fff8d8" stroke-width="3" d="M29 50V35m-7 7 7-7 7 7" fill="none"/></g>
</svg></a>
"##
    )
}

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
    // Page effects start disabled. The receiver handles its own playback.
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

// The press emits top-level h2s on both banks of the wire. Balance each
// section separately. WebKit can paint a fragment of the next paragraph
// above a column-spanning heading when they share one column container.
fn columns(out: &mut String, html: &str) {
    let mut parts = html.split("<h2 ");
    out.push_str(parts.next().unwrap_or_default());
    if let Some(first) = parts.next() {
        out.push_str("<div class=\"reading\">\n");
        for section in std::iter::once(first).chain(parts) {
            out.push_str("<h2 ");
            if let Some((heading, copy)) = section.split_once("</h2>") {
                out.push_str(heading);
                out.push_str("</h2>\n<div class=\"columns\">");
                out.push_str(copy);
                out.push_str("</div>\n");
            } else {
                out.push_str(section);
            }
        }
        out.push_str("</div>\n");
    }
}

#[must_use]
pub fn page(page: &'static Page, ctx: &Ctx) -> String {
    let path = page.path();
    let home = page.id == world::ENTRANCE;
    let title = if home { format!("{} · {}", SITE.name, SITE.tagline) } else { format!("{} · {}", page.title, SITE.name) };
    let mut o = open(&title, page.summary, &path, page.id, Some(&source_path(page)), ctx);
    o.push_str("<main id=\"main\">\n");
    let mut copy = page.html;
    if home {
        o.push_str("<div class=\"greeting\">\n");
        if SITE.presence {
            o.push_str(&first_rung(&ctx.query));
        }
        _ = writeln!(o, "<h1>{}</h1>", escape(page.title));
        // Keep the opening line with its heading, exactly as printed by the press.
        if copy.starts_with("<p>")
            && let Some((first, rest)) = copy.split_once("</p>")
        {
            o.push_str(first);
            o.push_str("</p>\n");
            copy = rest;
        }
        o.push_str(
            r#"<a class="portrait" href="/portrait.jpg"><span class="fw-sr">Enlarge photo. </span>
<img src="/portrait-240.webp" srcset="/portrait-240.webp 240w, /portrait-480.webp 480w" sizes="(min-width: 48rem) min(12vw, 16rem), min(26vw, 8rem)" width="240" height="240" alt="Two people smiling together under glowing lanterns at dusk.">
<svg aria-hidden="true" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2"><path d="M8 2h6v6m0-6-5 5M8 14H2V8m0 6 5-5"/></svg></a>
"#,
        );
        o.push_str(include_str!("quay.svg"));
        o.push_str("</div>\n");
    } else {
        _ = writeln!(o, "<h1>{}</h1>", escape(page.title));
        _ = writeln!(o, "<p class=\"lede\">{}</p>", escape(page.summary));
    }
    o.push_str("<div class=\"prose\">\n");
    let placement = copy.split_once(WIRE_MARKER);
    // The ladder stands where the wire is, on the page the site begins with.
    let ladder = if home && SITE.presence { LADDER } else { "" };
    if let Some((above, below)) = placement {
        columns(&mut o, above);
        o.push_str(wire());
        o.push_str(ladder);
        columns(&mut o, below);
    } else {
        o.push_str(copy);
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

/// A class on `<html>` and a matching browser bar give the page green phosphor.
/// No script or storage. To carry the choice from page to page,
/// every link that stays on the site is given the same `?theme=2001`.
#[must_use]
pub fn year_2001(page: &str, back: &str) -> String {
    const OPEN: &str = "<html lang=\"en\">";
    let Some(at) = page.find(OPEN) else { return page.to_string() };
    let mut out = String::with_capacity(page.len() + 2048);
    out.push_str(&page[..at]);
    out.push_str("<html lang=\"en\" class=\"y2k\">");
    let mut rest = &page[at + OPEN.len()..];
    if let Some((head, after)) = rest.split_once(BLACK_BAR) {
        out.push_str(head);
        out.push_str(GREEN_BAR);
        rest = after;
    }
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
            "/favicon.ico",
            "/apple-touch-icon.png",
            "/portrait.jpg",
            PREVIEW,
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
            // A pasted link is given a card somewhere else, so the picture's address is whole;
            // and the head names the two icons a reader may ask for by their usual addresses.
            let picture = format!("<meta property=\"og:image\" content=\"{}{PREVIEW}\">", ctx().origin);
            assert!(h.contains(&picture) && h.contains("og:image:alt"), "{}: no picture for a pasted link", p.id);
            assert!(
                h.contains("href=\"/favicon.ico\"") && h.contains("rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\""),
                "{}",
                p.id
            );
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
    fn the_photo_is_on_home_only_and_the_larger_print_is_a_plain_link_in_both_editions() {
        for p in world::PAGES {
            let h = page(p, &ctx());
            let home = p.id == world::ENTRANCE;
            for doc in [&h, &year_2001(&h, "/")] {
                assert_eq!(doc.matches(r#"href="/portrait.jpg""#).count(), usize::from(home));
                assert_eq!(doc.contains(r#"src="/portrait-240.webp""#), home);
                assert_eq!(doc.contains("/portrait-480.webp 480w"), home);
                assert!(!doc.contains(r#"src="/portrait.jpg"#));
                if home {
                    assert!(doc.contains(r#"width="240" height="240" alt="Two people smiling"#));
                }
            }
        }
    }

    #[test]
    fn the_quay_shares_one_boat_and_keeps_the_live_controls_out_of_the_columns() {
        for p in world::PAGES {
            let h = page(p, &ctx());
            let home = p.id == world::ENTRANCE;
            assert_eq!(h.matches(r#"<svg class="quay" aria-hidden="true""#).count(), usize::from(home));
            if !home {
                continue;
            }
            assert_eq!(h.matches(r#"id="q-tug""#).count(), 1);
            assert_eq!(h.matches(r##"href="#q-tug""##).count(), 2);
            let (head, body) = h.split_once(r#"<div class="prose">"#).unwrap();
            if let Some((opening, _)) = p.html.split_once("</p>") {
                assert!(head.contains(opening));
            }
            for marker in ["{{live:lamp}}", "{{live:relay}}", "{{live:fog}}"] {
                assert_eq!(body.matches(marker).count(), p.html.matches(marker).count());
                assert!(!head.contains(marker));
            }
            assert_eq!(body.matches("<h2 ").count(), p.html.matches("<h2 ").count());
            for green in [false, true] {
                let doc = if green { year_2001(&h, "/") } else { h.clone() };
                let weighed = crate::audit::weigh(&doc, Format::Html, "/", false);
                assert_eq!(crate::audit::stated_weight(&weighed), Some(weighed.len()));
            }
        }
    }

    #[test]
    fn the_next_heading_and_its_copy_start_outside_the_previous_columns() {
        let mut out = String::new();
        columns(&mut out, r#"<p>Lead</p><h2 id="a">A</h2><ul><li>List</li></ul><h2 id="b">B</h2><p>Last</p>"#);
        assert!(out.starts_with("<p>Lead</p><div class=\"reading\">"));
        assert!(out.contains("</ul></div>\n<h2 id=\"b\">B</h2>\n<div class=\"columns\"><p>Last</p></div>"));
        assert_eq!(out.matches("<div class=\"columns\">").count(), 2);
        assert_eq!(out.matches("Last").count(), 1);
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
    fn the_top_of_the_ladder_leads_up_from_home_and_keeps_only_the_lamp() {
        let c = Ctx { query: "h=Ss&hand=elsewhere".into(), ..ctx() };
        for p in world::PAGES {
            let h = page(p, &c);
            assert_eq!(h.contains(r#"class="rungs" href="/roof?h=Ss""#), p.id == world::ENTRANCE && SITE.presence);
        }
        assert!(first_rung("h=bad").contains(r#"href="/roof""#));
        assert_eq!(year_2001(&page(world::entrance(), &c), "/").contains("/roof?h=Ss&amp;theme=2001"), SITE.presence);
    }

    #[test]
    fn the_fold_has_one_set_of_pages_and_keeps_the_draft_outside() {
        let home = page(world::entrance(), &ctx());
        assert_eq!(home.contains(r#"title="Climb the ladder""#), SITE.presence);
        for h in [home, plain_page("Guestbook", "d", "/guestbook", "", &ctx())] {
            let nav = h.split_once("<nav ").unwrap().1.split_once("</nav>").unwrap().0;
            let (fold, rest) = nav.split_once(r#"<div id="page-links">"#).unwrap();
            assert!(fold.contains(r#"<details><summary aria-controls="page-links">Pages</summary></details>"#));
            let (links, after) = rest.split_once("</div>").unwrap();
            assert_eq!(links.matches("<a ").count(), world::listed().count() + usize::from(SITE.guestbook));
            for p in world::listed() {
                assert_eq!(links.matches(&format!("href=\"{}\"", p.path())).count(), 1);
            }
            assert_eq!(links.contains(r#"href="/guestbook""#), SITE.guestbook);
            assert_eq!(after.contains(r#"href="/todo""#), SITE.draft);
            assert!(!nav.contains("/roof") && !nav.contains("Climb"));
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
    fn the_home_page_alone_says_whose_site_this_is_to_the_search_console() {
        let tag = format!(r#"<meta name="google-site-verification" content="{}">"#, SITE.google_verification);
        let home = page(world::entrance(), &ctx());
        // The site this one replaces carries the tag, so this one must, or the console
        // stops recognising the site as its author's on the day it takes over.
        assert!(!SITE.google_verification.is_empty(), "the proof carried over from the old site is gone from site.toml");
        assert_eq!(home.matches(&tag).count(), 1, "the home page's head");
        assert!(home.find(&tag) < home.find("</head>"));
        for other in world::PAGES.iter().filter(|p| p.id != world::ENTRANCE) {
            assert!(!page(other, &ctx()).contains("google-site-verification"), "{}", other.id);
        }
    }

    #[test]
    fn the_sky_and_browser_bar_agree_without_a_device_preference() {
        let normal = page(world::entrance(), &ctx());
        let green = year_2001(&normal, "/");
        for (doc, bar) in [(&normal, BLACK_BAR), (&green, GREEN_BAR)] {
            assert!(doc.contains(r#"<meta name="color-scheme" content="dark">"#));
            assert!(doc.contains(bar));
            assert_eq!(doc.matches(r#"name="theme-color""#).count(), 1);
        }
        assert!(!STYLE.contains("prefers-color-scheme"));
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
