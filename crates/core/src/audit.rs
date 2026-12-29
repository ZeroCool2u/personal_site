//! Small jokes that have to be exactly right to be jokes at all.
//!
//! Every page says what it weighs, and the figure counts the sentence that states it. The
//! page offers to optimise itself by deleting that sentence, and says exactly how much that
//! saves. The teapot holds 418 bytes. All of it is weighed by tests, because a number that
//! is nearly right is not funny, it is only wrong.

use crate::html::{WEIGHT_SLOT, escape, thousands};
use crate::negotiate::Format;

/// The address of the same page without its weight, or with it.
fn with_lean(here: &str, lean: bool) -> String {
    match (lean, here.contains('?')) {
        (false, _) => here.to_string(),
        (true, true) => format!("{here}&lean=1"),
        (true, false) => format!("{here}?lean=1"),
    }
}

/// What the page carries when it states its weight, and what it carries when it has been
/// "optimised". `n` is the difference between the two finished pages. `race` is where the two
/// can be raced against each other, for a page that can be.
fn notes(format: Format, w: usize, n: usize, here: Option<&str>, race: Option<&str>) -> (String, String) {
    let (w, n) = (thousands(w as u64), thousands(n as u64));
    // An answer to something that was sent has no address a link could ask again, so it
    // says what it weighs and offers nothing.
    let Some(here) = here else {
        return match format {
            Format::Html => (format!("<p class=\"weight\">This page weighs <b>{w}</b> bytes, counting this sentence.</p>"), String::new()),
            _ => (format!("\nThis page weighs {w} bytes, counting this sentence.\n"), String::new()),
        };
    };
    match format {
        Format::Html => (
            format!(
                "<p class=\"weight\">This page weighs <b>{w}</b> bytes, counting this sentence. <a href=\"{}\" rel=\"nofollow\">Optimize this page (&minus;{n} bytes)</a>{}</p>",
                escape(&with_lean(here, true)),
                race.map_or_else(String::new, |to| format!(" &middot; <a href=\"{}\" rel=\"nofollow\">Race them</a>", escape(to)))
            ),
            format!("<p class=\"weight\"><a href=\"{}\" rel=\"nofollow\">Reintroduce regression (+{n} bytes)</a></p>", escape(here)),
        ),
        Format::Markdown => (
            format!(
                "\nThis page weighs {w} bytes, counting this sentence. [Optimize this page (-{n} bytes)]({}){}\n",
                with_lean(here, true),
                race.map_or_else(String::new, |to| format!(" · [Race them]({to})"))
            ),
            format!("\n[Reintroduce regression (+{n} bytes)]({here})\n"),
        ),
        _ => (format!("\nThis page weighs {w} bytes, counting this sentence.\n"), String::new()),
    }
}

/// Write the page's weight into a finished page. The figure is the size of the body in bytes
/// as sent, before any compression in transit. `here` is this page's own address, and `lean`
/// says whether the visitor asked for the optimised page. JSON is left alone: it is for
/// programs, and programs can count.
#[must_use]
pub fn weigh(body: &str, format: Format, here: &str, lean: bool) -> String {
    weighed(body, format, Some(here), lean, None)
}

/// The same, for a page that can be raced against its optimised self: beside the offer to
/// optimise it, the page links to where the two race. The link is part of what the page
/// weighs, and part of what optimising it saves.
#[must_use]
pub fn weigh_with_race(body: &str, format: Format, here: &str, lean: bool, race: &str) -> String {
    weighed(body, format, Some(here), lean, Some(race))
}

/// Write its weight into the answer to something that was sent: a POST. It is a page like
/// any other and says what it weighs, but it carries no offer to optimise it, because a
/// link cannot send the question again and would lead to a different page.
#[must_use]
pub fn weigh_answer(body: &str, format: Format) -> String {
    weighed(body, format, None, false, None)
}

fn weighed(body: &str, format: Format, here: Option<&str>, lean: bool, race: Option<&str>) -> String {
    // In the text formats the note goes on the end, one blank line below whatever came last.
    let tidied;
    let body = match format {
        Format::Markdown | Format::Text => {
            tidied = format!("{}\n", body.trim_end());
            tidied.as_str()
        }
        _ => body,
    };
    let base = match format {
        Format::Json => return body.to_string(),
        Format::Html if !body.contains(WEIGHT_SLOT) => return body.to_string(),
        Format::Html => body.len() - WEIGHT_SLOT.len(),
        _ => body.len(),
    };
    // The saving is printed once on each page, so its own digits cancel out. The weight is
    // printed only on the full page, so it has to be found by trying: a longer number makes a
    // heavier page. It settles in two or three goes.
    let mut w = base;
    let (mut full, mut slim) = notes(format, w, 0, here, race);
    for _ in 0..8 {
        let n = full.len() - slim.len();
        (full, slim) = notes(format, w, n, here, race);
        let total = base + full.len();
        if total == w {
            break;
        }
        w = total;
        (full, slim) = notes(format, w, n, here, race);
    }
    let note = if lean { slim } else { full };
    match format {
        Format::Html => body.replacen(WEIGHT_SLOT, &note, 1),
        _ => format!("{body}{note}"),
    }
}

/// What a page says it weighs, read back off the page. For tests and for the curious.
pub fn stated_weight(page: &str) -> Option<usize> {
    let after = page.split("This page weighs ").nth(1)?;
    let digits: String = after
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .filter(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// What a page says optimising it saves (or what bringing the regression back costs).
pub fn stated_saving(page: &str) -> Option<usize> {
    let after = page.split("Optimize this page (").nth(1).or_else(|| page.split("Reintroduce regression (").nth(1))?;
    let digits: String = after.chars().take_while(|c| *c != ')').filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The capacity of the teapot, in bytes. See RFC 2324, and then see the Content-Length.
pub const TEAPOT_BYTES: usize = 418;

/// A teapot of exactly [`TEAPOT_BYTES`] bytes, topped up with water until it is full.
#[must_use]
pub fn teapot() -> String {
    let pot = "            ___
          _(___)_
    .---./       \\
   (    |  4 1 8  )===>
    `---'\\       /
          `-----'

This server is not a teapot and will not pretend to
be one. It says 200 OK, which looks like a missed
joke. Weigh the reply.

Water level:
";
    let room = TEAPOT_BYTES.saturating_sub(pot.len() + 1);
    let mut water = String::new();
    while water.len() < room {
        if water.len() % 55 == 54 {
            water.push('\n');
        } else {
            water.push('~');
        }
    }
    format!("{pot}{water}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies() -> Vec<(Format, String)> {
        vec![
            (
                Format::Html,
                format!(
                    "<!doctype html>\n<html lang=\"en\"><body><p>Zero Cool · naïve café</p><footer>{WEIGHT_SLOT}</footer></body></html>\n"
                ),
            ),
            (Format::Html, format!("<!doctype html>\n<html><body>{}{WEIGHT_SLOT}</body></html>\n", "<p>padding</p>".repeat(700))),
            (Format::Markdown, "# Home\n\nWelcome to my corner of our internet.\n".to_string()),
            (Format::Markdown, "x".repeat(99_950)),
            (Format::Text, "HOME\n====\nWelcome.\n".repeat(400)),
        ]
    }

    #[test]
    fn the_weight_on_the_page_is_what_the_page_weighs() {
        for (format, body) in bodies() {
            for here in ["https://example.test/work", "/work?theme=2001"] {
                let page = weigh(&body, format, here, false);
                assert_eq!(stated_weight(&page), Some(page.len()), "{format:?}: the page misstates its own weight");
                assert!(!page.contains(WEIGHT_SLOT));
            }
        }
    }

    #[test]
    fn an_answer_says_what_it_weighs_and_offers_nothing() {
        for (format, body) in bodies() {
            let page = weigh_answer(&body, format);
            assert_eq!(stated_weight(&page), Some(page.len()), "{format:?}: the answer misstates its own weight");
            assert!(!page.contains(WEIGHT_SLOT));
            assert!(!page.contains("Optimize this page"), "{format:?}: a link cannot ask the question again");
        }
        // JSON is for programs, and a fragment has no place to say it.
        assert_eq!(weigh_answer("{\"a\":1}", Format::Json), "{\"a\":1}");
        assert_eq!(weigh_answer("<p>a fragment</p>", Format::Html), "<p>a fragment</p>");
    }

    #[test]
    fn optimising_the_page_saves_exactly_what_it_says() {
        for (format, body) in bodies().into_iter().filter(|(f, _)| *f != Format::Text) {
            let full = weigh(&body, format, "/work", false);
            let lean = weigh(&body, format, "/work", true);
            let saving = full.len() - lean.len();
            assert_eq!(stated_saving(&full), Some(saving), "{format:?}: the offer");
            assert_eq!(stated_saving(&lean), Some(saving), "{format:?}: the regression");
            assert!(full.contains("lean=1") && !lean.contains("lean=1"));
            assert!(lean.contains("Reintroduce regression") && !lean.contains("This page weighs"));
        }
    }

    #[test]
    fn the_optimised_page_keeps_the_rest_of_its_address() {
        let page = weigh(&format!("<!doctype html>\n{WEIGHT_SLOT}"), Format::Html, "/work?theme=2001", false);
        assert!(page.contains("href=\"/work?theme=2001&amp;lean=1\""), "{page}");
        assert!(
            weigh(&format!("<!doctype html>\n{WEIGHT_SLOT}"), Format::Html, "/work?theme=2001", true).contains("href=\"/work?theme=2001\"")
        );
    }

    #[test]
    fn a_page_that_can_race_says_where_and_still_weighs_what_it_says() {
        for format in [Format::Html, Format::Markdown, Format::Text] {
            let body = if format == Format::Html {
                format!("<!doctype html>\n<p>words</p>\n{WEIGHT_SLOT}")
            } else {
                "# Work\n\nwords\n".to_string()
            };
            let full = weigh_with_race(&body, format, "/work", false, "/race?page=/work");
            let lean = weigh_with_race(&body, format, "/work", true, "/race?page=/work");
            assert_eq!(stated_weight(&full), Some(full.len()), "{format:?}: the weight counts the link to the race");
            assert_eq!(full.len() - lean.len(), stated_saving(&full).unwrap_or(full.len() - lean.len()), "{format:?}");
            assert!(!lean.contains("Race them"), "{format:?}: the optimised page has nothing to race");
            // Plain text has no links, so its note is the sentence and nothing else.
            assert_eq!(full.contains("Race them"), format != Format::Text, "{format:?}");
        }
        let html = weigh_with_race(&format!("<!doctype html>\n{WEIGHT_SLOT}"), Format::Html, "/work", false, "/race?page=/work&x=<y>");
        assert!(html.contains("href=\"/race?page=/work&amp;x=&lt;y&gt;\" rel=\"nofollow\">Race them</a>"), "{html}");
    }

    #[test]
    fn json_and_fragments_are_left_alone() {
        assert_eq!(weigh("{\"a\":1}", Format::Json, "/x", false), "{\"a\":1}");
        assert_eq!(weigh("<p>a fragment</p>", Format::Html, "/x", false), "<p>a fragment</p>");
    }

    #[test]
    fn the_teapot_holds_exactly_418_bytes() {
        let pot = teapot();
        assert_eq!(pot.len(), TEAPOT_BYTES);
        assert!(pot.is_ascii() && pot.ends_with("~\n") && pot.contains("4 1 8"));
        assert!(pot.starts_with("            ___\n          _(___)_\n"), "the lid sits on the pot");
        assert!(pot.lines().all(|l| l.len() <= 56));
    }
}
