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

fn haystack(page: &Page) -> String {
    let h = format!("{}\n{}\n{}\n", page.title, page.summary, page.text);
    // Markers for passages filled in at request time are plumbing, not prose.
    crate::live::fill(&h, |_| Some(String::new()))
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
pub fn search(query: &str) -> Vec<Hit> {
    let terms = terms(query);
    if terms.is_empty() {
        return world::listed().map(|page| Hit { page, score: 0, snippet: page.summary.to_string() }).collect();
    }
    let mut hits: Vec<Hit> = world::listed()
        .filter_map(|page| {
            let text = haystack(page);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_search_returns_every_listed_page() {
        let hits = search("");
        assert_eq!(hits.len(), world::listed().count());
        assert_eq!(search("   ").len(), hits.len());
    }

    #[test]
    fn an_unlisted_page_cannot_be_searched_for() {
        for p in world::PAGES.iter().filter(|p| p.unlisted) {
            assert!(search(&p.title.to_lowercase()).iter().all(|h| !h.page.unlisted));
        }
    }

    #[test]
    fn the_home_page_can_be_found_and_nonsense_cannot() {
        assert!(search("corner").iter().any(|h| h.page.id == world::ENTRANCE));
        assert!(search("zzzzqqqqxxxx").is_empty());
    }

    #[test]
    fn snippets_do_not_split_characters_or_show_plumbing() {
        let text = "é".repeat(200) + " needle " + &"ü".repeat(200);
        let lower = text.to_lowercase();
        let s = snippet(&text, &lower, "needle");
        assert!(s.contains("needle") && s.starts_with('…') && s.ends_with('…'));
        for hit in search("live") {
            assert!(!hit.snippet.contains("{{") && !hit.snippet.contains("}}"), "{}", hit.snippet);
        }
    }
}
