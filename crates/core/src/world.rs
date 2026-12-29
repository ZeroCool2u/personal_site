//! The site: every page and every list of links.
//!
//! All of it is static data, written by a person in `content/` and compiled in at build time.
//! Nothing in here is computed per request.

#[derive(Debug)]
#[allow(clippy::struct_excessive_bools, reason = "independent switches from site.toml, not states of one thing")]
pub struct Site {
    pub name: &'static str,
    pub tagline: &'static str,
    pub base_url: &'static str,
    pub email: &'static str,
    /// True until the author says the site is ready. A draft says so on every page.
    pub draft: bool,
    pub guestbook: bool,
    /// Whether pages show who else is reading them.
    pub presence: bool,
    /// Whether a reader can turn on small sounds.
    pub sound: bool,
    /// Where the content files can be edited in a browser, or empty.
    pub edit_base: &'static str,
    /// Proof to Google Search Console that the site is its author's: a token for a tag in the
    /// home page's head, and the name of a file at the root. Either may be empty.
    pub google_verification: &'static str,
    pub google_verification_file: &'static str,
    /// How many passages are still waiting for the author to confirm them.
    pub waiting: usize,
    /// The release card, as written. See `live::nfo`.
    pub nfo: &'static str,
    pub links: &'static [Link],
}

#[derive(Debug)]
pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Debug)]
pub struct Page {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub updated: &'static str,
    pub unlisted: bool,
    /// The HTTP status this page is served with.
    pub status: u16,
    /// The file as it was typed, front matter included. This is what "view source" shows.
    pub source: &'static str,
    pub markdown: &'static str,
    pub html: &'static str,
    pub text: &'static str,
    pub checks: &'static [Check],
}

/// A claim with a command that checks it.
#[derive(Debug)]
pub struct Check {
    pub claim: &'static str,
    /// What the control that reveals the command says.
    pub label: &'static str,
    pub run: &'static str,
    pub expect: &'static str,
}

#[derive(Debug)]
pub struct List {
    pub id: &'static str,
    pub title: &'static str,
    pub items: &'static [Item],
}

#[derive(Debug)]
pub struct Item {
    pub name: &'static str,
    pub note: &'static str,
    pub url: &'static str,
    pub date: &'static str,
    pub unconfirmed: bool,
}

/// A passage somebody else drafted that the author has not confirmed yet.
#[derive(Debug)]
pub struct Waiting {
    pub file: &'static str,
    pub line: usize,
    pub note: &'static str,
    pub text: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/world.rs"));

/// The page at `/`.
pub const ENTRANCE: &str = "home";

/// Addresses that are not content files but still come in every format.
pub const NEGOTIATED: &[&str] = &[
    "/all",
    "/search",
    "/todo",
    "/files",
    "/duck",
    "/fog",
    "/here",
    "/plane",
    "/plane/catch",
    "/jump",
    "/guestbook",
    "/guestbook/sign",
    "/route",
    "/race",
    "/roof",
];

#[must_use]
pub fn page(id: &str) -> Option<&'static Page> {
    // Old source URLs and MCP resource links still address this same page.
    let id = if id == "relay" { crate::relay::PAGE } else { id };
    PAGES.iter().find(|p| p.id == id)
}

/// The home page.
///
/// # Panics
///
/// Never in a built site: the press refuses to build one without a home page.
#[must_use]
pub fn entrance() -> &'static Page {
    page(ENTRANCE).expect("the press guarantees a home page")
}

#[must_use]
pub fn list(id: &str) -> Option<&'static List> {
    LISTS.iter().find(|l| l.id == id)
}

impl Page {
    /// Keep the existing count across a change of address.
    #[must_use]
    pub fn counter_id(&self) -> &'static str {
        if self.id == crate::relay::PAGE { "relay" } else { self.id }
    }

    /// Site-relative address. The home page lives at `/`.
    #[must_use]
    pub fn path(&self) -> String {
        if self.id == ENTRANCE { "/".to_string() } else { format!("/{}", self.id) }
    }
}

/// Pages in the menu, in order.
pub fn listed() -> impl Iterator<Item = &'static Page> {
    PAGES.iter().filter(|p| !p.unlisted)
}

/// Resolve a site path (already stripped of any format suffix) to a page.
#[must_use]
pub fn resolve(path: &str) -> Option<&'static Page> {
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() || trimmed == "index" { Some(entrance()) } else { page(trimmed) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_void_has_one_entry_and_one_counter() {
        let new = resolve("/void").unwrap();
        assert_eq!(new.path(), "/void");
        assert_eq!(new.counter_id(), "relay");
        assert!(std::ptr::eq(new, resolve("/relay").unwrap()));
        assert!(std::ptr::eq(new, page("relay").unwrap()));
        assert_eq!(listed().filter(|p| p.counter_id() == "relay").count(), 1);
        for route in ["/relay", "/void", "/void.html", "/relay.html"] {
            assert_eq!(crate::presence::page_for(route).as_deref(), Some("/void"));
            assert_eq!(crate::race::named(route), "/void");
        }
    }

    #[test]
    fn paths_resolve() {
        assert_eq!(resolve("/").unwrap().id, ENTRANCE);
        assert_eq!(resolve("").unwrap().id, ENTRANCE);
        assert!(resolve("/no-such-page").is_none());
        for p in PAGES {
            assert_eq!(resolve(&p.path()).unwrap().id, p.id);
        }
    }

    #[test]
    fn a_site_that_is_not_a_draft_has_nothing_waiting() {
        assert!(SITE.draft || SITE.waiting == 0);
        assert_eq!(SITE.waiting, WAITING.len());
    }
}
