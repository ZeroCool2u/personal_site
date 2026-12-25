//! The bowl of fortune cookies on the front desk.
//!
//! Nothing in the bowl is written for the bowl. Each slip is one of the shortest quotations
//! already printed somewhere in the building, with the same dated link, so a fortune can
//! never say something he did not say. The lucky number is the number of the comment.

use crate::world::{self, Room};

#[derive(Debug, Clone)]
pub struct Fortune {
    pub text: String,
    pub label: String,
    pub url: String,
    pub room: &'static Room,
}

/// A slip has to fit in a cookie.
pub const LONGEST: usize = 110;

/// Every quotation in one room: the words, and the source line under them.
pub fn quotations(room: &'static Room) -> Vec<Fortune> {
    let mut out = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    for line in room.markdown.lines().chain(std::iter::once("")) {
        if let Some(rest) = line.strip_prefix('>') {
            block.push(rest.trim());
            continue;
        }
        if block.is_empty() {
            continue;
        }
        let lines: Vec<&str> = block.drain(..).filter(|l| !l.is_empty()).collect();
        let Some((source, words)) = lines.split_last() else { continue };
        // "[Hacker News, 22 July 2017](https://...)" possibly followed by " · a note"
        let (Some(open), Some(mid)) = (source.find('['), source.find("](")) else { continue };
        let Some(close) = source[mid..].find(')') else { continue };
        if words.is_empty() {
            continue;
        }
        out.push(Fortune {
            text: words.join(" "),
            label: source[open + 1..mid].to_string(),
            url: source[mid + 2..mid + close].to_string(),
            room,
        });
    }
    out
}

/// What is in the bowl: short quotations from rooms in the directory, each once.
pub fn bowl() -> Vec<Fortune> {
    let mut all: Vec<Fortune> = world::listed().flat_map(quotations).filter(|f| f.text.chars().count() <= LONGEST).collect();
    all.sort_by(|a, b| a.text.cmp(&b.text));
    all.dedup_by(|a, b| a.text == b.text);
    all
}

/// Take the slip a number points at. Any number will do; the bowl wraps around.
pub fn take(n: u64) -> Option<Fortune> {
    let bowl = bowl();
    if bowl.is_empty() {
        return None;
    }
    let i = (n % bowl.len() as u64) as usize;
    bowl.into_iter().nth(i)
}

/// The number on the back of the slip: the id of the comment it came from, when it has one.
pub fn lucky_number(f: &Fortune) -> Option<&str> {
    f.url.rsplit_once("id=").map(|(_, id)| id).filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slip_is_already_printed_in_a_room_with_its_link() {
        let bowl = bowl();
        assert!(bowl.len() >= 10, "only {} slips", bowl.len());
        for f in &bowl {
            assert!(f.room.markdown.contains(&f.url), "{:?} cites a link its room does not", f.text);
            assert!(f.url.starts_with("https://"));
            assert!(f.text.chars().count() <= LONGEST);
            assert!(!f.room.hidden, "the unlisted room keeps its own lines");
            // The words are in the room exactly as they are on the slip.
            let first = f.text.split(' ').take(4).collect::<Vec<_>>().join(" ");
            assert!(f.room.markdown.contains(&first), "{first:?} is not in {}", f.room.id);
        }
    }

    #[test]
    fn the_three_shortest_comments_are_in_the_bowl() {
        let texts: Vec<String> = bowl().into_iter().map(|f| f.text).collect();
        for want in ["gg no re", "The cabbage is subpar.", "Your linter remembers for you."] {
            assert!(texts.iter().any(|t| t == want), "{want:?} is missing");
        }
    }

    #[test]
    fn any_number_takes_a_slip_and_the_lucky_number_is_the_comment() {
        let n = bowl().len() as u64;
        assert_eq!(take(0).map(|f| f.text), take(n).map(|f| f.text));
        assert!(take(u64::MAX).is_some());
        let slip = bowl().into_iter().find(|f| f.text == "gg no re").unwrap();
        assert_eq!(lucky_number(&slip), Some("14829667"));
    }

    #[test]
    fn every_room_quotation_is_found() {
        let total: usize = world::ROOMS.iter().map(|r| quotations(r).len()).sum();
        let figures: usize = world::ROOMS.iter().map(|r| r.html.matches("<figure class=\"quote\">").count()).sum();
        assert_eq!(total, figures, "the reader and the renderer disagree about what a quotation is");
    }
}
