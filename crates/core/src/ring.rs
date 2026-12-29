//! The brass ring on the wire, for a reader who is sent text and not a drawing.
//!
//! In a browser a ring hangs from the wire on the home page. Pull it and the skyline folds
//! into a small round city under the lamp's glass, and the page's one bit lights its windows.
//! A reader of text gets the same thing as an address: `?ring=1` is the ring pulled, the
//! bit's history in `?h=` decides what the twelve windows show, and nothing is stored. An
//! address holds a city, and can be sent to somebody.
//!
//! The drawings and every word here are their designer's. They are in `ring/`, copied in
//! unchanged with the manifest they came with, and a test holds them to it. This file only
//! chooses which drawing a reader is owed and puts it on the page.

use crate::latch::Level;
use serde_json::{Value, json};
use std::sync::OnceLock;

const WIRE: &str = include_str!("ring/wire.txt");
const LIT: &str = include_str!("ring/lit.txt");
const DARK: &str = include_str!("ring/dark.txt");
const UNKNOWN: &str = include_str!("ring/unknown.txt");
const WORDS: &str = include_str!("ring/words.json");

fn words(group: &str, key: &str) -> &'static str {
    static WRITTEN: OnceLock<Value> = OnceLock::new();
    WRITTEN.get_or_init(|| serde_json::from_str(WORDS).unwrap_or(Value::Null))[group][key].as_str().unwrap_or("")
}

/// What the windows show: the page's one bit, read as the lamp reads it. A bit that is not
/// settled, for whatever reason the circuit gives, is unknown; the picture never decides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Windows {
    Lit,
    Dark,
    Unknown,
}

impl Windows {
    #[must_use]
    pub fn of(q: Level) -> Windows {
        match q {
            Level::Hi => Windows::Lit,
            Level::Lo => Windows::Dark,
            Level::X => Windows::Unknown,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Windows::Lit => "lit",
            Windows::Dark => "dark",
            Windows::Unknown => "unknown",
        }
    }
}

/// Where the ring is: up on the wire, or pulled down with the city under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ring {
    Up,
    Down(Windows),
}

/// The addresses a ring's block points to, in the edition being read: this page with the
/// ring pulled and let go, keeping the reader's own history of the bit, and the three views
/// of the city that can be handed to somebody else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    pub pull: String,
    pub release: String,
    pub lit: String,
    pub dark: String,
    pub unknown: String,
}

/// One address on a page that may have a ring: `base` is the page's address in the edition
/// being read, `carried` the settings that ride along with any link on the page (each already
/// `key=value`), then the bit's history if there is one, then the ring if it is pulled. The
/// lamp's own links are built with this too, so that the ring stays down while the switches
/// are worked.
#[must_use]
pub fn address(base: &str, carried: &[String], history: &str, pulled: bool) -> String {
    let mut pairs = carried.to_vec();
    if !history.is_empty() {
        pairs.push(format!("h={history}"));
    }
    if pulled {
        pairs.push("ring=1".to_string());
    }
    if pairs.is_empty() { base.to_string() } else { format!("{base}?{}", pairs.join("&")) }
}

/// The addresses a ring's block points to, for a reader whose bit has this history.
#[must_use]
pub fn links(base: &str, carried: &[String], history: &str) -> Links {
    Links {
        pull: address(base, carried, history, true),
        release: address(base, carried, history, false),
        // Set pressed and let go; Reset pressed and let go; nothing touched yet.
        lit: address(base, carried, "Ss", true),
        dark: address(base, carried, "Rr", true),
        unknown: address(base, carried, "", true),
    }
}

impl Ring {
    /// The ring as an address asks for it: `ring=1` is pulled, and anything else is not.
    #[must_use]
    pub fn asked(ring: Option<&str>, q: Level) -> Ring {
        if ring == Some("1") { Ring::Down(Windows::of(q)) } else { Ring::Up }
    }

    fn view(self) -> &'static str {
        match self {
            Ring::Up => "wire",
            Ring::Down(windows) => windows.word(),
        }
    }

    /// The drawing, exactly as it was drawn, without the line break that ends its file.
    #[must_use]
    pub fn drawing(self) -> &'static str {
        let drawn = match self {
            Ring::Up => WIRE,
            Ring::Down(Windows::Lit) => LIT,
            Ring::Down(Windows::Dark) => DARK,
            Ring::Down(Windows::Unknown) => UNKNOWN,
        };
        drawn.strip_suffix('\n').unwrap_or(drawn)
    }

    #[must_use]
    pub fn caption(self) -> &'static str {
        words("captions", self.view())
    }

    /// The words of the one link: pull it when it is up, let go of it when it is down.
    #[must_use]
    pub fn label(self) -> &'static str {
        words("links", if self == Ring::Up { "pull" } else { "release" })
    }

    fn link(self, links: &Links) -> &str {
        if self == Ring::Up { &links.pull } else { &links.release }
    }

    /// What stands where a browser draws the skyline: the drawing as it is, its caption under
    /// it, and the one link on the next line. In Markdown the drawing is fenced, so that
    /// nothing reflows it.
    #[must_use]
    pub fn block(self, markdown: bool, links: &Links) -> String {
        let (drawing, caption, label, to) = (self.drawing(), self.caption(), self.label(), self.link(links));
        if markdown {
            format!("```text\n{drawing}\n```\n{caption}\n[{label}]({to})")
        } else {
            format!("{drawing}\n{caption}\n{label} <{to}>")
        }
    }

    /// The same for a program: the drawing word for word, and each window by its place in it,
    /// so that nobody has to draw a second city from a description of the first.
    #[must_use]
    pub fn json(self, links: &Links) -> Value {
        let mut addresses = json!({ "pull": links.pull, "release": links.release });
        let (state, windows) = match self {
            Ring::Up => (Value::Null, Value::Null),
            Ring::Down(windows) => {
                addresses["lit"] = json!(links.lit);
                addresses["dark"] = json!(links.dark);
                addresses["unknown"] = json!(links.unknown);
                (json!(windows.word()), self.grid(windows))
            }
        };
        json!({
            "pulled": self != Ring::Up,
            "drawing": self.drawing(),
            "caption": self.caption(),
            "label": self.label(),
            "windowState": state,
            "windows": windows,
            "links": addresses,
        })
    }

    /// Where the windows are in the drawing, found by looking at it: every place its mark for
    /// this state stands. Rows and columns count from the upper left, from nothing.
    fn grid(self, windows: Windows) -> Value {
        let mark = words("marks", windows.word()).chars().next().unwrap_or('X');
        let places: Vec<(usize, usize)> = self
            .drawing()
            .lines()
            .enumerate()
            .flat_map(|(row, line)| line.chars().enumerate().filter(move |(_, c)| *c == mark).map(move |(column, _)| (row, column)))
            .collect();
        let mut rows: Vec<usize> = places.iter().map(|(row, _)| *row).collect();
        let mut columns: Vec<usize> = places.iter().map(|(_, column)| *column).collect();
        rows.sort_unstable();
        rows.dedup();
        columns.sort_unstable();
        columns.dedup();
        let cells: Vec<Vec<Value>> = rows
            .iter()
            .map(|row| {
                columns.iter().map(|column| if places.contains(&(*row, *column)) { json!(windows.word()) } else { Value::Null }).collect()
            })
            .collect();
        json!({ "rows": rows, "columns": columns, "cells": cells })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::latch;
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;

    /// Everything that was delivered, by name.
    const DELIVERED: [(&str, &[u8]); 8] = [
        ("README.md", include_bytes!("ring/README.md")),
        ("check.py", include_bytes!("ring/check.py")),
        ("dark.txt", include_bytes!("ring/dark.txt")),
        ("examples.json", include_bytes!("ring/examples.json")),
        ("lit.txt", include_bytes!("ring/lit.txt")),
        ("unknown.txt", include_bytes!("ring/unknown.txt")),
        ("wire.txt", include_bytes!("ring/wire.txt")),
        ("words.json", include_bytes!("ring/words.json")),
    ];

    fn ring_at(address: &str) -> (Ring, Links) {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let value = |key: &str| query.split('&').filter_map(|pair| pair.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v);
        let (run, problem) = latch::play(value("h").unwrap_or(""));
        assert!(problem.is_none(), "{address}");
        (Ring::asked(value("ring"), run.latch.q), links(path, &[], &run.history))
    }

    #[test]
    fn the_drawings_and_words_are_their_designers_unchanged() {
        let manifest = include_str!("ring/SHA256SUMS");
        let listed: Vec<(&str, &str)> = manifest.lines().filter_map(|line| line.split_once("  ")).collect();
        assert_eq!(listed.len(), DELIVERED.len(), "{manifest}");
        for (name, bytes) in DELIVERED {
            let digest = Sha256::digest(bytes).iter().fold(String::new(), |mut hex, byte| {
                _ = write!(hex, "{byte:02x}");
                hex
            });
            let expected = listed.iter().find(|(_, file)| *file == name).map(|(hash, _)| *hash);
            assert_eq!(Some(digest.as_str()), expected, "{name} is not the file that was delivered");
        }
    }

    #[test]
    fn every_view_is_the_one_its_designer_specified() {
        let examples: Value = serde_json::from_str(include_str!("ring/examples.json")).unwrap();
        let examples = examples.as_object().unwrap();
        assert_eq!(examples.len(), 4);
        for (address, expected) in examples {
            let (ring, links) = ring_at(address);
            assert_eq!(ring.json(&links), expected["ring"], "{address}");
        }
    }

    #[test]
    fn the_bit_decides_the_windows_and_the_picture_never_decides_the_bit() {
        for (history, windows) in
            [("", Windows::Unknown), ("Ss", Windows::Lit), ("Rr", Windows::Dark), ("SsRr", Windows::Dark), ("S", Windows::Lit)]
        {
            let (run, _) = latch::play(history);
            assert_eq!(Ring::asked(Some("1"), run.latch.q), Ring::Down(windows), "{history}");
            // Up, the ring shows the wire whatever the bit holds.
            assert_eq!(Ring::asked(None, run.latch.q), Ring::Up);
        }
        // Both switches let go at once: the circuit never settles, and says so in its own
        // place. The windows say only that the bit is not known.
        let (run, problem) = latch::play("SRB");
        assert!(problem.is_none() && run.steps.iter().any(|step| step.flickered));
        assert_eq!(Ring::asked(Some("1"), run.latch.q), Ring::Down(Windows::Unknown));
        // Pulled is `ring=1` and nothing else.
        for not_pulled in [None, Some(""), Some("0"), Some("true"), Some("11"), Some("1 ")] {
            assert_eq!(Ring::asked(not_pulled, Level::Hi), Ring::Up, "{not_pulled:?}");
        }
    }

    #[test]
    fn the_block_is_the_drawing_untouched_then_its_caption_then_one_link() {
        for address in ["/index.txt", "/index.txt?ring=1", "/index.txt?h=Ss&ring=1", "/index.txt?h=Rr&ring=1"] {
            let (ring, links) = ring_at(address);
            let drawing = ring.drawing();
            assert!(!drawing.ends_with('\n') && drawing.lines().all(|line| line.len() <= 72 && line == line.trim_end()), "{address}");
            // Plain text: flush left, nothing added to a line of the drawing.
            let text = ring.block(false, &links);
            let to = if ring == Ring::Up { &links.pull } else { &links.release };
            assert_eq!(text, format!("{drawing}\n{}\n{} <{to}>", ring.caption(), ring.label()), "{address}");
            // Markdown: the same drawing inside a fence, the caption and the link outside it.
            let markdown = ring.block(true, &links);
            assert_eq!(markdown, format!("```text\n{drawing}\n```\n{}\n[{}]({to})", ring.caption(), ring.label()), "{address}");
            assert!(!ring.caption().is_empty() && !ring.label().is_empty());
        }
        // Up, the page shows a ring on a wire and no city: the city is found by pulling.
        assert_eq!(Ring::Up.drawing().lines().count(), 6);
        assert!(!Ring::Up.block(false, &ring_at("/index.txt").1).contains("city"));
    }

    #[test]
    fn letting_go_and_pulling_again_brings_back_the_same_city() {
        let carried = vec!["clock=3".to_string()];
        let down = links("https://example.test/index.md", &carried, "Rr");
        assert_eq!(down.pull, "https://example.test/index.md?clock=3&h=Rr&ring=1");
        assert_eq!(down.release, "https://example.test/index.md?clock=3&h=Rr");
        // The three views to hand on keep the other settings and replace only the history.
        assert_eq!(down.lit, "https://example.test/index.md?clock=3&h=Ss&ring=1");
        assert_eq!(down.dark, "https://example.test/index.md?clock=3&h=Rr&ring=1");
        assert_eq!(down.unknown, "https://example.test/index.md?clock=3&ring=1");
        assert_eq!(links("/index.json", &[], "").release, "/index.json");
    }
}
