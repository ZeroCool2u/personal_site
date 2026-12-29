//! The photo finish: a page raced against its optimised self at the speed of a modem.
//!
//! Every page says what it weighs and offers to optimise itself by not saying it. Here the
//! two race, as plain text, at a speed slow enough to watch. A modem carried a tenth as many
//! bytes a second as its speed in baud, so the margin between them is the bytes the
//! optimised page saved divided by that, and in plain text those bytes are one line: the
//! sentence in which the page says how much it weighs.
//!
//! Nothing here goes down a modem. The two editions are what a reader would be sent now, and
//! the arithmetic is exact. In a browser they are fetched as they are and played into two
//! lanes at that speed.

use crate::dialup;
use crate::doc::{Doc, Line, Link};
use serde_json::{Value, json};

/// The speed the race is run at when none is asked for. Slow enough to watch the gap open.
pub const DEFAULT_BAUD: u32 = 2_400;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Race {
    /// The page racing: its title and its path.
    pub title: String,
    pub path: String,
    pub baud: u32,
    /// The plain-text edition as it is, and optimised, in bytes.
    pub full: usize,
    pub lean: usize,
    /// The line the optimised page left out, when what it saved is exactly one line.
    pub line: Option<String>,
}

/// The line that an optimised page leaves out, if the difference between the two editions is
/// that line and the blank line above it and nothing else.
#[must_use]
pub fn left_out(full: &str, lean: &str) -> Option<String> {
    let last = full.trim_end().lines().last()?.to_string();
    (last.starts_with("This page weighs ") && full.len() == lean.len() + last.len() + 2).then_some(last)
}

impl Race {
    /// Bytes a second at this speed: eight data bits, a start bit and a stop bit to the byte.
    #[must_use]
    pub fn rate(&self) -> u32 {
        self.baud / 10
    }

    /// How long an edition of this many bytes takes, to the nearest thousandth of a second.
    #[must_use]
    pub fn millis(&self, bytes: usize) -> u64 {
        let rate = u64::from(self.rate().max(1));
        (u64::try_from(bytes).unwrap_or(u64::MAX).saturating_mul(1000) + rate / 2) / rate
    }

    #[must_use]
    pub fn saved(&self) -> usize {
        self.full.saturating_sub(self.lean)
    }

    /// The gap at the line, in thousandths of a second: the difference between the two times
    /// as the page prints them, so that a reader who subtracts gets the same figure.
    #[must_use]
    pub fn margin_ms(&self) -> u64 {
        self.millis(self.full).saturating_sub(self.millis(self.lean))
    }

    /// Where the two editions are fetched from.
    #[must_use]
    pub fn sources(&self) -> (String, String) {
        let file = if self.path == "/" { "/index.txt".to_string() } else { format!("{}.txt", self.path) };
        (file.clone(), format!("{file}?lean=1"))
    }
}

/// The page a reader named, as a path: `/colophon` for `colophon`, `/colophon.md` or
/// `/colophon/`, and `/` for `index`, `/index.txt` or nothing at all. A page is raced under
/// whatever name the site itself gives it.
#[must_use]
pub fn named(asked: &str) -> String {
    let asked = asked.trim().trim_matches('/');
    let bare = [".md", ".txt", ".json", ".html", ".src"].iter().find_map(|suffix| asked.strip_suffix(suffix)).unwrap_or(asked);
    match bare {
        "" | "index" => "/".to_string(),
        "relay" => "/void".to_string(),
        _ => format!("/{bare}"),
    }
}

/// 31467 as "31.467".
fn seconds(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}

fn bytes(n: usize) -> String {
    crate::html::thousands(u64::try_from(n).unwrap_or(u64::MAX))
}

fn name(r: &Race) -> String {
    if r.path == "/" { "the home page".to_string() } else { format!("the page called {}", r.title) }
}

/// What the photograph shows.
#[must_use]
pub fn result(r: &Race) -> String {
    if r.saved() == 0 {
        return "A dead heat: the two are the same size.".to_string();
    }
    let what = match &r.line {
        Some(line) => format!("It saved {} bytes: a blank line, and this one: \"{line}\"", bytes(r.saved())),
        None => format!("It saved {} bytes by not saying how much it weighs.", bytes(r.saved())),
    };
    // A gap nobody could see is the reason a finish is photographed.
    let unseen = if r.margin_ms() < 50 { " Nobody could see that by eye, which is what the photograph is for." } else { "" };
    format!("The optimised page finishes {} s ahead.{unseen} {what}", seconds(r.margin_ms()))
}

fn lanes(r: &Race) -> Vec<Line> {
    let (full, lean) = r.sources();
    let lane = |name: &str, label: &str, src: String, size: usize| Line {
        text: format!("{label} · {} bytes · {} s", bytes(size), seconds(r.millis(size))),
        data: [("lane", name.to_string()), ("src", src), ("bytes", size.to_string()), ("ms", r.millis(size).to_string())]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    };
    vec![lane("full", "The page as it is", full, r.full), lane("lean", "The same page, optimised", lean, r.lean)]
}

/// The page, in every rendering.
#[must_use]
pub fn doc(r: &Race) -> Doc {
    let mut doc = Doc::new("Photo finish", "/race");
    doc.description = "A page raced against its optimised self at the speed of a modem.".into();
    doc = doc
        .para(format!(
            "Two copies of {} race here as plain text at {}, which carried {} bytes a second. One is the page as it is. The other is the same page optimised: add `?lean=1` to its address, or use the link at the foot of its HTML and Markdown editions.",
            name(r),
            speed(r.baud),
            r.rate()
        ))
        .record("race", 1, vec![("rate".to_string(), r.rate().to_string()), ("baud".to_string(), r.baud.to_string())], lanes(r))
        .para(result(r))
        .para("The sizes above are of the two as the next reader of the page would be sent them, and weighing them did not count as reading them. In a browser the same two are sent with the numbers, in one answer, and played into two lanes at that speed, so the race can be watched.");
    let mut links: Vec<Link> = dialup::SPEEDS
        .iter()
        .filter(|(baud, _)| *baud != r.baud)
        .map(|(baud, _)| {
            Link::new(format!("Run it at {}", speed(*baud)), format!("/race?page={}&speed={}", r.path, dialup::name(*baud)), "")
        })
        .collect();
    links.push(Link::new(format!("Back to {}", name(r)), r.path.clone(), ""));
    doc.links(links)
}

/// "2,400 baud", "14.4k".
fn speed(baud: u32) -> String {
    match baud {
        2_400 | 9_600 => format!("{} baud", crate::html::thousands(u64::from(baud))),
        other => dialup::name(other).to_string(),
    }
}

/// What a reader is told when the page asked for cannot race.
#[must_use]
pub fn no_such(pages: &[(String, String)]) -> Doc {
    Doc::new("Photo finish", "/race")
        .para("Only a page in the menu can race. Pick one.")
        .links(pages.iter().map(|(title, path)| Link::new(format!("Race {title}"), format!("/race?page={path}"), "")).collect())
}

/// The same race as numbers, for a program. With `texts`, each lane also carries the edition
/// that was weighed, which is how a browser plays exactly what the numbers are of.
#[must_use]
pub fn json(r: &Race, origin: &str, texts: Option<(&str, &str)>) -> Value {
    let (full, lean) = r.sources();
    let mut value = numbers(r, origin, &full, &lean);
    if let Some((as_it_is, optimised)) = texts {
        value["lanes"][0]["text"] = json!(as_it_is);
        value["lanes"][1]["text"] = json!(optimised);
    }
    value
}

fn numbers(r: &Race, origin: &str, full: &str, lean: &str) -> Value {
    json!({
        "page": r.path,
        "baud": r.baud,
        "bytes_per_second": r.rate(),
        "lanes": [
            { "lane": "as it is", "url": format!("{origin}{full}"), "bytes": r.full, "milliseconds": r.millis(r.full) },
            { "lane": "optimised", "url": format!("{origin}{lean}"), "bytes": r.lean, "milliseconds": r.millis(r.lean) },
        ],
        "margin_milliseconds": r.margin_ms(),
        "saved_bytes": r.saved(),
        "saved_line": r.line,
        "result": result(r),
        "how": "Each edition is weighed as it would be sent now. A modem carried a tenth as many bytes a second as its speed in baud. Fetch the two addresses and count them to check.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    fn colophon(baud: u32) -> Race {
        Race {
            title: "How this was made".into(),
            path: "/colophon".into(),
            baud,
            full: 7552,
            lean: 7497,
            line: Some("This page weighs 7,552 bytes, counting this sentence.".into()),
        }
    }

    fn text(r: &Race) -> String {
        let page = doc(r).render(Format::Text, &Ctx { origin: "https://example.test".into(), ..Default::default() });
        page.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_margin_is_the_time_it_takes_a_page_to_say_what_it_weighs() {
        let r = colophon(2_400);
        assert_eq!(r.rate(), 240);
        assert_eq!((r.millis(7552), r.millis(7497)), (31_467, 31_238));
        assert_eq!(r.saved(), 55);
        assert_eq!(r.margin_ms(), 229);
        let t = text(&r);
        assert!(
            t.contains(
                "Two copies of the page called How this was made race here as plain text at 2,400 baud, which carried 240 bytes a second."
            ),
            "{t}"
        );
        assert!(t.contains("1. The page as it is · 7,552 bytes · 31.467 s 2. The same page, optimised · 7,497 bytes · 31.238 s"), "{t}");
        assert!(
            t.contains("The optimised page finishes 0.229 s ahead. It saved 55 bytes: a blank line, and this one: \"This page weighs 7,552 bytes, counting this sentence.\""),
            "{t}"
        );
    }

    #[test]
    fn a_gap_nobody_could_see_is_what_the_photograph_is_for() {
        let r = colophon(56_000);
        assert_eq!(r.margin_ms(), 10);
        assert!(
            result(&r).contains("finishes 0.010 s ahead. Nobody could see that by eye, which is what the photograph is for."),
            "{}",
            result(&r)
        );
        assert!(!result(&colophon(2_400)).contains("by eye"));
        let even = Race { lean: 7552, line: None, ..colophon(2_400) };
        assert_eq!(result(&even), "A dead heat: the two are the same size.");
    }

    #[test]
    fn the_line_left_out_is_named_only_when_it_is_exactly_what_was_saved() {
        let lean = "words\n\nThe whole site as one file: /theo.sqlite\n";
        let full = format!("{lean}\nThis page weighs 7,552 bytes, counting this sentence.\n");
        assert_eq!(left_out(&full, lean).as_deref(), Some("This page weighs 7,552 bytes, counting this sentence."));
        assert_eq!(left_out(&full, "something else entirely\n"), None);
        assert_eq!(left_out(lean, lean), None);
        let other = Race { line: None, ..colophon(2_400) };
        assert!(result(&other).ends_with("It saved 55 bytes by not saying how much it weighs."), "{}", result(&other));
    }

    #[test]
    fn the_lanes_say_where_each_edition_is_fetched_from_and_the_home_page_has_a_file_name() {
        let html = doc(&colophon(2_400)).html_fragment(&Ctx::default());
        assert!(html.contains("<ol class=\"record\" id=\"race\" data-rate=\"240\" data-baud=\"2400\">"), "{html}");
        assert!(html.contains("<li data-lane=\"full\" data-src=\"/colophon.txt\" data-bytes=\"7552\" data-ms=\"31467\">"), "{html}");
        assert!(html.contains("<li data-lane=\"lean\" data-src=\"/colophon.txt?lean=1\" data-bytes=\"7497\" data-ms=\"31238\">"), "{html}");
        let home = Race { title: "Theo Linnemann".into(), path: "/".into(), ..colophon(2_400) };
        assert_eq!(home.sources(), ("/index.txt".to_string(), "/index.txt?lean=1".to_string()));
        assert!(text(&home).contains("Two copies of the home page race"), "{}", text(&home));
    }

    #[test]
    fn every_other_speed_is_offered_and_a_program_gets_the_arithmetic() {
        let r = colophon(2_400);
        let html = doc(&r).html_fragment(&Ctx::default());
        for speed in ["56k", "28.8k", "14.4k", "9600"] {
            assert!(html.contains(&format!("href=\"/race?page=/colophon&amp;speed={speed}\"")), "{speed}: {html}");
        }
        assert!(!html.contains("speed=2400"), "the speed it is running at is not offered again");
        let j = json(&r, "https://example.test", None);
        assert_eq!(j["lanes"][0]["text"], Value::Null, "the editions are sent only when asked for");
        let with = json(&r, "https://example.test", Some(("as it is\n", "optimised\n")));
        assert_eq!((&with["lanes"][0]["text"], &with["lanes"][1]["text"]), (&json!("as it is\n"), &json!("optimised\n")));
        assert_eq!(j["lanes"][1]["url"], "https://example.test/colophon.txt?lean=1");
        assert_eq!(j["margin_milliseconds"], 229);
        assert_eq!(j["saved_line"], "This page weighs 7,552 bytes, counting this sentence.");
        assert_eq!(j["bytes_per_second"], 240);
    }

    #[test]
    fn a_page_is_raced_under_any_name_the_site_gives_it() {
        for home in ["", "/", "index", "/index", "/index.md", "/index.txt", "index.json"] {
            assert_eq!(named(home), "/", "{home:?}");
        }
        for colophon in ["colophon", "/colophon", "/colophon.md", "/colophon.txt", "/colophon/", " /colophon.json "] {
            assert_eq!(named(colophon), "/colophon", "{colophon:?}");
        }
        assert_eq!(named("/guestbook/sign"), "/guestbook/sign");
    }

    #[test]
    fn a_page_that_cannot_race_is_answered_with_the_ones_that_can() {
        let d = no_such(&[("How this was made".to_string(), "/colophon".to_string())]);
        let html = d.html_fragment(&Ctx::default());
        assert!(
            html.contains("Only a page in the menu can race.") && html.contains("href=\"/race?page=/colophon\">Race How this was made</a>"),
            "{html}"
        );
    }
}
