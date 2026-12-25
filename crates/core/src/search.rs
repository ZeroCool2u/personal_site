//! Search over the listed rooms. An empty query returns the whole directory and tells
//! the visitor how to take the entire building home.

use crate::world::{self, Room};

#[derive(Debug, Clone)]
pub struct Hit {
    pub room: &'static Room,
    /// How many times the query's terms occur in the room.
    pub score: usize,
    /// A short passage around the first match, or the room's blurb for an empty query.
    pub snippet: String,
}

fn terms(query: &str) -> Vec<String> {
    query.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).map(str::to_lowercase).collect()
}

fn haystack(room: &Room) -> String {
    let mut h = format!("{}\n{}\n{}\n", room.title, room.blurb, room.text);
    for t in room.things {
        h.push_str(t.name);
        h.push('\n');
        h.push_str(t.text);
        h.push('\n');
    }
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
    let mut s: String = chars[start..end].iter().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    if start > 0 {
        s.insert(0, '…');
    }
    if end < chars.len() {
        s.push('…');
    }
    s
}

/// Search the listed rooms. The unlisted room is never returned: search is not a way in.
pub fn search(query: &str) -> Vec<Hit> {
    let terms = terms(query);
    if terms.is_empty() {
        return world::listed().map(|room| Hit { room, score: 0, snippet: room.blurb.to_string() }).collect();
    }
    let mut hits: Vec<Hit> = world::listed()
        .filter_map(|room| {
            let text = haystack(room);
            let lower = text.to_lowercase();
            // Every term has to appear somewhere in the room.
            let counts: Vec<usize> = terms.iter().map(|t| lower.matches(t.as_str()).count()).collect();
            if counts.contains(&0) {
                return None;
            }
            Some(Hit { room, score: counts.iter().sum(), snippet: snippet(&text, &lower, &terms[0]) })
        })
        .collect();
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.room.id.cmp(b.room.id)));
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_search_returns_every_listed_room() {
        let hits = search("");
        assert_eq!(hits.len(), world::listed().count());
        assert_eq!(search("   ").len(), hits.len());
    }

    #[test]
    fn the_unlisted_room_cannot_be_searched_for() {
        for r in world::ROOMS.iter().filter(|r| r.hidden) {
            let word = r.title.to_lowercase();
            assert!(search(&word).iter().all(|h| !h.room.hidden), "search for {word:?} found a hidden room");
        }
        assert_eq!(world::ROOMS.len(), world::listed().count() + 1);
    }

    #[test]
    fn nonsense_finds_nothing() {
        assert!(search("zzzzqqqqxxxx").is_empty());
    }

    #[test]
    fn snippets_do_not_split_characters() {
        let text = "é".repeat(200) + " needle " + &"ü".repeat(200);
        let lower = text.to_lowercase();
        let s = snippet(&text, &lower, "needle");
        assert!(s.contains("needle") && s.starts_with('…') && s.ends_with('…'));
    }

    #[test]
    fn the_plumbing_is_not_searchable() {
        for word in ["live", "docket", "incident", "colophon"] {
            for hit in search(word) {
                assert!(!hit.snippet.contains("{{") && !hit.snippet.contains("}}"), "{word}: {}", hit.snippet);
            }
        }
        assert!(search("map").iter().all(|h| !h.snippet.contains("live:")));
    }

    #[test]
    fn the_front_desk_states_the_right_number_of_rooms() {
        // desk.md says "the seventeen listed rooms". If the building grows, the sentence has to.
        let desk = world::room("desk").unwrap();
        let claim = desk.things.iter().any(|t| t.text.contains("seventeen listed rooms"));
        assert_eq!(claim, world::listed().count() == 17, "the front desk's count of rooms no longer matches the directory");
        assert_eq!(search("").len(), world::listed().count());
    }
}
