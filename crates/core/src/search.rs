//! Search over the listed pages. An empty query returns all of them.

use crate::world::{self, Page};

#[derive(Debug, Clone)]
pub struct Hit {
    pub page: &'static Page,
    /// How many times the query's terms occur on the page.
    pub score: usize,
    /// A short passage around the first match, or the page's summary for an empty query.
    pub snippet: String,
}

fn terms(query: &str) -> Vec<String> {
    query.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).map(str::to_lowercase).collect()
}

/// In a page's plain text a link is its words and then, in angle brackets, where it leads
/// (`a guestbook </guestbook>`). The address is not something the page says, so it is left
/// out of what is searched, and so out of what a search shows. The press
/// has the same function, for the search index inside the file of the whole site.
fn without_addresses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let (before, from) = rest.split_at(open);
        // An address follows a space and runs to its closing bracket with no space in it.
        let inside = from[1..]
            .find(|c: char| c == '>' || c.is_whitespace())
            .filter(|end| from[1 + end..].starts_with('>'))
            .map(|end| &from[1..=end]);
        match inside {
            Some(address)
                if before.ends_with(char::is_whitespace)
                    && (address.starts_with('/') || address.contains("://") || address.starts_with("mailto:")) =>
            {
                out.push_str(before.trim_end());
                rest = &from[address.len() + 2..];
            }
            _ => {
                out.push_str(before);
                out.push('<');
                rest = &from[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn haystack(page: &Page, facts: &crate::live::Facts) -> String {
    let h = format!("{}\n{}\n{}\n", page.title, page.summary, without_addresses(page.text));
    // What a page fills in when it is asked for is part of what it says: a passage found
    // by searching reads as it does on the page, numbers included. A marker that stands
    // for something to play with leaves nothing behind, as it does in a page's own text.
    crate::live::fill(&h, |name| Some(crate::live::value(name, facts).unwrap_or_default()))
}

fn snippet(text: &str, lower: &str, term: &str) -> String {
    let Some(at) = lower.find(term) else {
        return String::new();
    };
    // Work in characters so a multi-byte character is never split.
    let before = lower[..at].chars().count();
    let chars: Vec<char> = text.chars().collect();
    let start = before.saturating_sub(70);
    let end = (before + term.chars().count() + 90).min(chars.len());
    // Rules under headings are drawn with dashes in plain text. They are not words.
    let mut s: String = chars[start..end]
        .iter()
        .collect::<String>()
        .split_whitespace()
        .filter(|w| w.len() < 3 || !w.chars().all(|c| c == '-' || c == '='))
        .collect::<Vec<_>>()
        .join(" ");
    if start > 0 {
        s.insert(0, '…');
    }
    if end < chars.len() {
        s.push('…');
    }
    s
}

/// Search the listed pages. An unlisted page is never returned: search is not a way in.
#[must_use]
pub fn search(query: &str, facts: &crate::live::Facts) -> Vec<Hit> {
    let terms = terms(query);
    if terms.is_empty() {
        return world::listed().map(|page| Hit { page, score: 0, snippet: page.summary.to_string() }).collect();
    }
    let mut hits: Vec<Hit> = world::listed()
        .filter_map(|page| {
            let text = haystack(page, facts);
            let lower = text.to_lowercase();
            // Every term has to appear somewhere on the page.
            let counts: Vec<usize> = terms.iter().map(|t| lower.matches(t.as_str()).count()).collect();
            if counts.contains(&0) {
                return None;
            }
            Some(Hit { page, score: counts.iter().sum(), snippet: snippet(&text, &lower, &terms[0]) })
        })
        .collect();
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.page.id.cmp(b.page.id)));
    hits
}

/// An address that is not a page, but that somebody may well be searching for: most of
/// what a visitor can do on this site happens at one of these.
#[derive(Debug, PartialEq)]
pub struct Place {
    pub title: &'static str,
    pub path: &'static str,
    pub about: &'static str,
    /// Other words a search for it might use. Never shown.
    words: &'static str,
}

pub const PLACES: &[Place] = &[
    Place {
        title: "Dry ice",
        path: "/fog",
        about: "how much is in the site and how long it will last; a POST here drops a pellet in",
        words: "pellet pellets fog pot cool cooling cold soap bubble bubbles pour",
    },
    Place {
        title: "Who is here",
        path: "/here",
        about: "how many windows have the site open, the paper planes in the air, and anybody asking for dry ice",
        words: "windows wire swallow swallows bird birds presence visitors plane planes jump",
    },
    Place { title: "Throw a paper plane", path: "/plane", about: "a POST; a plane carries nothing", words: "planes throw catch fly" },
    Place {
        title: "Photo finish",
        path: "/race",
        about: "a page raced against its optimised self as plain text, at the speed of a modem; the margin is the time it takes to say what it weighs",
        words: "race races racing modem baud 2400 lean optimise optimize optimised weight weighs bytes finish photograph lanes",
    },
    Place {
        title: "The route",
        path: "/route",
        about: "how the request you just made reached this site: which data centre answered, and how long the database and the room took",
        words: "hop hops traceroute trace ping latency edge cloudflare data centre center datacenter connection tls http network plug",
    },
    Place {
        title: "Ask for a jump",
        path: "/jump",
        about: "a POST from a page whose processor has shut down, asking the open windows for dry ice",
        words: "shutdown shut down tripped 503 help rescue dry ice overclock processor",
    },
    Place {
        title: "An overclock receipt",
        path: "/receipt?clock=3",
        about: "a signed slip for holding a speed on dry ice, to check with ssh-keygen",
        words: "receipts signature signed sign key ssh proof overclocking processor cpu",
    },
    Place {
        title: "Guestbook",
        path: "/guestbook",
        about: "sign it; people and programs are both welcome",
        words: "sign visitors book entry entries",
    },
    Place {
        title: "The site as tools",
        path: "/mcp",
        about: "for a program, over the Model Context Protocol; it answers POST",
        words: "mcp model context protocol agent agents program programs tool",
    },
    Place { title: "llms.txt", path: "/llms.txt", about: "a short map for programs", words: "llm map agent agents program programs" },
    Place {
        title: "theo.sqlite",
        path: "/theo.sqlite",
        about: "the whole site as one SQLite file, to keep",
        words: "database offline download everything one file",
    },
    Place { title: "A ladder", path: "/roof", about: "it goes up from the wire", words: "roof roofs rooftop ladder boots climb wire" },
    Place { title: "site.nfo", path: "/site.nfo", about: "a release card", words: "nfo release card bytes javascript" },
    Place {
        title: "Files",
        path: "/files",
        about: "every file served from storage, and what each one weighs",
        words: "files file size sizes bytes weigh weighs weight download downloads storage static images recordings",
    },
    Place { title: "Feed", path: "/feed.xml", about: "new links and changed pages, as Atom", words: "atom rss subscribe" },
];

/// The addresses that are not pages and answer to every word of the query. An empty query
/// names none of them: that is what `/all` is for.
#[must_use]
pub fn places(query: &str) -> Vec<&'static Place> {
    let terms = terms(query);
    if terms.is_empty() {
        return Vec::new();
    }
    PLACES
        .iter()
        .filter(|p| world::SITE.guestbook || p.path != "/guestbook")
        .filter(|p| {
            let text = format!("{} {} {} {}", p.title, p.path, p.about, p.words).to_lowercase();
            terms.iter().all(|t| text.contains(t.as_str()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> crate::live::Facts {
        crate::live::Facts { origin: "https://example.test".into(), sqlite_bytes: Some(110_592) }
    }

    #[test]
    fn a_passage_found_by_searching_reads_as_it_does_on_the_page() {
        // Found by a visitor: the snippet for "SQLite" read "one SQLite file of bytes",
        // because what the page fills in when it is asked for had been cut out.
        let hits = search("sqlite", &facts());
        let said = hits.iter().map(|h| h.snippet.as_str()).collect::<Vec<_>>().join(" | ");
        assert!(said.contains("110,592 bytes"), "{said}");
        assert!(!said.contains("{{live:") && !said.contains("file of bytes"), "{said}");
    }

    #[test]
    fn the_things_a_visitor_can_do_are_found_though_they_are_not_pages() {
        let found = |q: &str| places(q).iter().map(|p| p.path).collect::<Vec<_>>();
        assert_eq!(found("dry ice"), ["/fog", "/here", "/jump", "/receipt?clock=3"]);
        assert_eq!(found("plane"), ["/here", "/plane"]);
        assert_eq!(found("receipt"), ["/receipt?clock=3"]);
        assert_eq!(found("jump"), ["/here", "/jump"]);
        assert!(found("").is_empty() && found("zebra crossing").is_empty());
        // Every one of them is a real address on this site, and none repeats a page.
        for p in PLACES {
            assert!(p.path.starts_with('/'), "{}", p.path);
            assert!(world::listed().all(|page| page.path() != p.path), "{} is a page already", p.path);
        }
    }

    #[test]
    fn an_empty_search_returns_every_listed_page() {
        let hits = search("", &facts());
        assert_eq!(hits.len(), world::listed().count());
        assert_eq!(search("   ", &facts()).len(), hits.len());
    }

    #[test]
    fn an_unlisted_page_cannot_be_searched_for() {
        for p in world::PAGES.iter().filter(|p| p.unlisted) {
            assert!(search(&p.title.to_lowercase(), &facts()).iter().all(|h| !h.page.unlisted));
        }
    }

    #[test]
    fn the_home_page_can_be_found_and_nonsense_cannot() {
        assert!(search("corner", &facts()).iter().any(|h| h.page.id == world::ENTRANCE));
        assert!(search("zzzzqqqqxxxx", &facts()).is_empty());
    }

    #[test]
    fn where_a_link_leads_is_not_searched_or_shown() {
        // The address goes, with the space before it, and the punctuation after it closes up.
        assert_eq!(
            without_addresses("There's a guestbook </guestbook>, a release\n  card </site.nfo>, and one bit </bit>."),
            "There's a guestbook, a release\n  card, and one bit."
        );
        assert_eq!(
            without_addresses("Made with Rust <https://www.rust-lang.org> and\n  <https://example.org/a?b=c>."),
            "Made with Rust and."
        );
        assert_eq!(without_addresses("Write to me <mailto:me@example.org>"), "Write to me");
        // What is not an address stays: a comparison, a piece of code, a tag with no space before it.
        for kept in ["a < b and c > d", "grep -c '<script' page.html", "x<y>z", "<b>bold</b>", "ends with <", "<"] {
            assert_eq!(without_addresses(kept), kept);
        }
        // Found by a visitor: a search for "guestbook" showed "a guestbook </guestbook>, a hit counter".
        let facts = crate::live::Facts::default();
        for page in world::listed() {
            let text = haystack(page, &facts);
            assert!(!text.contains(" </") && !text.contains("<http"), "{}: an address is left in what is searched", page.id);
        }
        for query in ["guestbook", "dry ice", "rust", "sqlite"] {
            for hit in search(query, &facts) {
                assert!(!hit.snippet.contains('<'), "{query}: {}", hit.snippet);
            }
        }
    }

    #[test]
    fn snippets_do_not_split_characters_or_show_plumbing() {
        let text = "é".repeat(200) + " needle " + &"ü".repeat(200);
        let lower = text.to_lowercase();
        let s = snippet(&text, &lower, "needle");
        assert!(s.contains("needle") && s.starts_with('…') && s.ends_with('…'));
        for hit in search("live", &facts()) {
            assert!(!hit.snippet.contains("{{") && !hit.snippet.contains("}}"), "{}", hit.snippet);
        }
    }
}
