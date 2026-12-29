//! The rules the content has to obey before anything is built.
//!
//! If one fails, the build fails; nothing half-right ships.

use crate::model::World;
use std::collections::BTreeSet;

/// The page at `/`.
pub const ENTRANCE: &str = "home";

/// Addresses the Worker answers that are not content pages. A page may link to them.
pub const BUILT_IN: &[&str] = &[
    "all",
    "search",
    "guestbook",
    "fog",
    "route",
    "race",
    "roof",
    "here",
    "llm",
    "receipt",
    "jump",
    ".well-known",
    "plane",
    "live",
    "teapot",
    "duck",
    "random",
    "bill",
    "wire",
    "site.nfo",
    "theo.sqlite",
    "feed.xml",
    "llms.txt",
    "robots.txt",
    "sitemap.xml",
    "mcp",
    "todo",
    "files",
];

/// Site-relative link targets in a piece of Markdown: `](/work)` gives `work`.
fn internal_links(markdown: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = markdown;
    while let Some(at) = rest.find("](/") {
        let after = &rest[at + 3..];
        let end = after.find(')').unwrap_or(after.len());
        let target = &after[..end];
        found.push(target.split(['?', '#']).next().unwrap_or("").trim_end_matches('/').to_string());
        rest = &after[end..];
    }
    found
}

#[must_use]
pub fn check(world: &World) -> Vec<String> {
    let mut problems = Vec::new();
    let ids: BTreeSet<&str> = world.pages.iter().map(|p| p.front.id.as_str()).collect();

    if ids.len() != world.pages.len() {
        problems.push("two pages share an id".to_string());
    }
    if !ids.contains(ENTRANCE) {
        problems.push(format!("there is no page with id {ENTRANCE:?}"));
    }
    for (what, value) in [("name", &world.site.name), ("tagline", &world.site.tagline), ("base_url", &world.site.base_url)] {
        if value.trim().is_empty() {
            problems.push(format!("site.toml: {what} is empty"));
        }
    }
    // Both go into a page or an address as they are, so they are held to the shapes Google
    // gives them: a token of letters, digits, hyphens and underscores, and a file named
    // google, some hexadecimal digits, .html.
    let token = &world.site.google_verification;
    if !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        problems.push("site.toml: google_verification is a token of letters, digits, hyphens and underscores".to_string());
    }
    let file = &world.site.google_verification_file;
    let named = file.strip_prefix("google").and_then(|rest| rest.strip_suffix(".html"));
    if !file.is_empty() && !named.is_some_and(|hex| !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit())) {
        problems.push("site.toml: google_verification_file is named google, hexadecimal digits, .html".to_string());
    }

    for page in &world.pages {
        let f = &page.front;
        let ok_id = !f.id.is_empty() && f.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !ok_id {
            problems.push(format!("page id {:?} must be lowercase letters, digits and hyphens", f.id));
        }
        if BUILT_IN.contains(&f.id.as_str()) {
            problems.push(format!("{}: that address is already taken by the site itself", f.id));
        }
        for (what, value) in [("title", &f.title), ("summary", &f.summary), ("updated", &f.updated)] {
            if value.trim().is_empty() {
                problems.push(format!("{}: {what} is empty", f.id));
            }
        }
        if page.markdown.trim().is_empty() {
            problems.push(format!("{}: the page is empty", f.id));
        }
        for target in internal_links(&page.markdown) {
            let first = target.split('/').next().unwrap_or("");
            // A page may be linked to in a particular format, or as the file it was typed in.
            let bare = [".md", ".txt", ".json", ".src"].iter().find_map(|s| target.strip_suffix(s)).unwrap_or(&target);
            let known = target.is_empty()
                || BUILT_IN.contains(&first)
                || first == "static"
                || bare == "index"
                || ids.contains(bare)
                || BUILT_IN.contains(&bare.split('/').next().unwrap_or(""));
            if !known {
                problems.push(format!("{}: a link goes to /{target}, which does not exist", f.id));
            }
        }
        if !(200..300).contains(&f.status) {
            problems.push(format!("{}: status {} is not a success, and a page that exists should say so", f.id, f.status));
        }
        for c in &f.checks {
            if c.claim.trim().is_empty() || c.run.trim().is_empty() {
                problems.push(format!("{}: a check needs both a claim and a command to run", f.id));
            }
        }
        problems.extend(crate::voice::check(&page.markdown, &f.id));
        problems.extend(crate::voice::check(&f.summary, &format!("{} (summary)", f.id)));
    }

    for list in &world.lists {
        for item in &list.items {
            for image in &item.images {
                if !image.src.starts_with("/static/") {
                    problems.push(format!("lists/{}: a picture has to live under /static/, and {:?} does not", list.id, image.src));
                }
                if image.alt.trim().is_empty() {
                    problems.push(format!("lists/{}: the picture {:?} needs alt text", list.id, image.src));
                }
            }
            if !item.corrected.is_empty() && item.correction.is_empty() {
                problems.push(format!("lists/{}: an entry has a correction date and no correction", list.id));
            }
            if !item.series.is_empty() && crate::load::slug(&item.series).is_empty() {
                problems.push(format!("lists/{}: the series name {:?} has no letters or digits in it", list.id, item.series));
            }
            if item.name.is_empty() && item.note.is_empty() {
                problems.push(format!("lists/{}: an entry has neither a name nor a note", list.id));
            }
            if list.dated && item.date.is_empty() {
                problems.push(format!("lists/{}: every entry in a dated list needs a date", list.id));
            }
            if !item.url.is_empty() && !item.url.starts_with("https://") && !item.url.starts_with('/') {
                problems.push(format!("lists/{}: {:?} is not an https link", list.id, item.name));
            }
            if !item.date.is_empty() && (item.date.len() != 10 || item.date.as_bytes()[4] != b'-' || item.date.as_bytes()[7] != b'-') {
                problems.push(format!("lists/{}: the date on {:?} should look like 2026-12-25", list.id, item.name));
            }
        }
    }

    // Nothing that somebody else drafted is published until its author has confirmed it.
    if !world.site.draft && !world.open.is_empty() {
        problems.push(format!(
            "draft = false, but {} passage(s) are still waiting for their author. Run `cargo run -p press -- todo content` to list them; confirm each by deleting its [THEO] marker, or delete the passage.",
            world.open.len()
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn page(id: &str, markdown: &str) -> Page {
        Page {
            front: Front {
                id: id.into(),
                title: id.to_uppercase(),
                summary: "s".into(),
                updated: "2026-12-25".into(),
                order: 0,
                unlisted: false,
                listed_when: String::new(),
                status: 200,
                checks: vec![],
            },
            source: String::new(),
            html: String::new(),
            text: String::new(),
            markdown: markdown.into(),
        }
    }

    fn world(pages: Vec<Page>) -> World {
        World {
            site: Site {
                name: "N".into(),
                tagline: "T".into(),
                base_url: "https://example.test".into(),
                email: String::new(),
                draft: true,
                guestbook: false,
                presence: false,
                sound: false,
                edit_base: String::new(),
                google_verification: String::new(),
                google_verification_file: String::new(),
                links: vec![],
                nfo: String::new(),
            },
            pages,
            lists: vec![],
            open: vec![],
        }
    }

    #[test]
    fn a_sound_site_passes() {
        let w = world(vec![
            page("home", "Hi. See [my work](/work), [as text](/work.txt), [its source](/work.src) or [everything](/all)."),
            page("work", "I work. [Home](/) and [home again](/index.md)"),
        ]);
        assert_eq!(check(&w), Vec::<String>::new());
    }

    #[test]
    fn a_proof_of_ownership_is_held_to_its_shape() {
        let mut w = world(vec![page(ENTRANCE, "Hello.")]);
        w.site.google_verification = "5rTm-VWC_Gnc4".into();
        w.site.google_verification_file = "google5c05f843f708ea4b.html".into();
        assert!(check(&w).is_empty(), "{:?}", check(&w));
        w.site.google_verification = "\"><script>".into();
        w.site.google_verification_file = "../secrets.html".into();
        let problems = check(&w).join(" | ");
        assert!(
            problems.contains("google_verification is a token") && problems.contains("google_verification_file is named"),
            "{problems}"
        );
        for bad in ["google.html", "googleZZ.html", "google5c05.htm", "x/google5c05.html"] {
            w.site.google_verification = String::new();
            w.site.google_verification_file = bad.into();
            assert_eq!(check(&w).len(), 1, "{bad}");
        }
    }

    #[test]
    fn broken_links_and_missing_pages_are_caught() {
        let w = world(vec![page("work", "See [this](/nowhere) and [that](/work#top).")]);
        let problems = check(&w);
        assert!(problems.iter().any(|p| p.contains("no page with id \"home\"")));
        assert!(problems.iter().any(|p| p.contains("/nowhere")));
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(check(&world(vec![page("home", "x"), page("search", "x")])).iter().any(|p| p.contains("already taken")));
        assert!(check(&world(vec![page("home", "x"), page("home", "y")])).iter().any(|p| p.contains("share an id")));
    }

    #[test]
    fn nothing_unconfirmed_can_be_published() {
        let mut w = world(vec![page("home", "Hi.")]);
        w.open.push(Open { file: "pages/home.md".into(), line: 9, note: String::new(), text: "I swim.".into() });
        assert_eq!(check(&w), Vec::<String>::new(), "a draft may wait");
        w.site.draft = false;
        assert!(check(&w).iter().any(|p| p.contains("still waiting for their author")));
        w.open.clear();
        assert_eq!(check(&w), Vec::<String>::new());
    }
}
