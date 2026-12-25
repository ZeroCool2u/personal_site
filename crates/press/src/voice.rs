//! House rules for the words, enforced at build time.
//!
//! The building speaks in plain third person. Theo speaks only in quotations, and every
//! quotation ends with a dated link to where he said it. If a sentence cannot be traced to
//! a source, the site does not get to say it in his voice. These rules came out of reading
//! all 735 of his Hacker News comments: he has used one em dash in 273,500 characters.

/// Phrases that mark machine-written filler. He would spot them in a sentence.
const TELLS: &[&str] = &[
    "delve",
    "tapestry",
    "furthermore",
    "moreover",
    "nevertheless",
    "it's worth noting",
    "it is worth noting",
    "at its core",
    "in today's",
    "at the end of the day",
    "navigate the complexities",
    "game-changer",
    "game changer",
    "isn't just",
    "is not just",
    "not only",
    "more than just",
    "ultimately,",
    "in conclusion",
    "testament to",
    "seamless",
    "leverage",
    "unlock",
    "elevate",
    "passionate",
    "journey",
];

const FIRST_PERSON: &[&str] = &["i", "i'm", "i've", "i'd", "i'll", "my", "me", "mine", "myself", "we", "we're", "we've", "our", "us"];

/// Remove the parts of a line where other voices are allowed: "quoted speech", `code`, and
/// the title of somebody else's work when it is the text of a link to another site.
fn strip_spans(line: &str) -> String {
    let line = strip_titles(line);
    let mut out = String::with_capacity(line.len());
    let mut in_quote = false;
    let mut in_code = false;
    for c in line.chars() {
        match c {
            '`' => in_code = !in_code,
            '"' | '\u{201c}' | '\u{201d}' if !in_code => in_quote = !in_quote,
            _ if in_quote || in_code => {}
            _ => out.push(c),
        }
    }
    out
}

/// Drop the text of links that lead off the site: `[Why I left](https://example.org/)` is
/// the title its author gave it. Links within the building are the building's own words.
fn strip_titles(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|i| open + i) else { break };
        let target = &rest[close + 2..];
        if target.starts_with("https://") || target.starts_with("http://") {
            // The address goes too: a URL is not prose, and its words are not the building's.
            out.push_str(&rest[..open]);
            rest = match target.find(')') {
                Some(end) => &target[end + 1..],
                None => "",
            };
        } else {
            out.push_str(&rest[..close + 2]);
            rest = &rest[close + 2..];
        }
    }
    out.push_str(rest);
    out
}

fn is_source_line(quote_line: &str) -> bool {
    let t = quote_line.trim_start_matches('>').trim();
    // A source line is a dated link, optionally followed by a short editorial note after a
    // middle dot, such as " · a name is removed". The note is the building's, so it is plain.
    let link = match t.split_once(") · ") {
        Some((head, note)) if !note.is_empty() && !note.contains('[') => format!("{head})"),
        _ => t.to_string(),
    };
    link.starts_with('[') && link.ends_with(')') && link.contains("](https://") && link.chars().any(|c| c.is_ascii_digit())
}

pub fn check(markdown: &str, whence: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut in_fence = false;
    let mut quote: Vec<&str> = Vec::new();
    let lines: Vec<&str> = markdown.lines().collect();

    let close_quote = |quote: &mut Vec<&str>, problems: &mut Vec<String>| {
        if quote.is_empty() {
            return;
        }
        let last = quote.iter().rev().find(|l| !l.trim_start_matches('>').trim().is_empty());
        if !last.is_some_and(|l| is_source_line(l)) {
            let start: String = quote[0].chars().take(60).collect();
            problems.push(format!("{whence}: a quotation does not end with a dated source link: {start:?}"));
        }
        quote.clear();
    };

    for line in &lines {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            close_quote(&mut quote, &mut problems);
            continue;
        }
        if in_fence {
            continue;
        }
        if line.trim_start().starts_with('>') {
            quote.push(line);
            continue;
        }
        if line.trim().is_empty() && !quote.is_empty() {
            // A blank line ends the quotation.
            close_quote(&mut quote, &mut problems);
            continue;
        }
        close_quote(&mut quote, &mut problems);

        // From here on the line is the building speaking.
        if line.contains('\u{2014}') || line.contains('\u{2013}') {
            problems.push(format!(
                "{whence}: a dash (\u{2014} or \u{2013}) outside a quotation: {:?}",
                line.chars().take(70).collect::<String>()
            ));
        }
        let own = strip_spans(line);
        let lower = own.to_lowercase();
        for word in lower.split(|c: char| !(c.is_alphanumeric() || c == '\'')) {
            if FIRST_PERSON.contains(&word) {
                problems.push(format!(
                    "{whence}: first person ({word:?}) outside a quotation: {:?}",
                    line.chars().take(70).collect::<String>()
                ));
                break;
            }
        }
        for tell in TELLS {
            if lower.contains(tell) {
                problems.push(format!("{whence}: filler phrase {tell:?}: {:?}", line.chars().take(70).collect::<String>()));
            }
        }
    }
    close_quote(&mut quote, &mut problems);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sourced_quotation_passes() {
        let md = "He grew up on flight sims.\n\n> I grew up on flight sims thanks to my Dad.\n>\n> [Hacker News, 22 June 2022](https://news.ycombinator.com/item?id=31830524)\n\nThe hangar is upstairs.";
        assert_eq!(check(md, "t"), Vec::<String>::new());
    }

    #[test]
    fn a_source_line_may_carry_an_editorial_note() {
        let md = "> hello […]\n>\n> [Hacker News, 1 May 2020](https://example.test/1) · a name is removed\n";
        assert!(check(md, "t").is_empty(), "{:?}", check(md, "t"));
        let bad = "> hello\n>\n> [Hacker News](https://example.test/x) · [more](https://example.test/y)\n";
        assert!(!check(bad, "t").is_empty());
    }

    #[test]
    fn an_unsourced_quotation_fails() {
        let md = "> I grew up on flight sims thanks to my Dad.\n\nNext.";
        assert!(check(md, "t").iter().any(|p| p.contains("dated source link")));
    }

    #[test]
    fn the_title_of_somebody_elses_work_is_theirs() {
        assert!(check("- [Why I left the project](https://example.org/why-i-left-my-job/): 2022", "t").is_empty());
        assert!(check("- [Datasette is my data hammer](https://example.org/d)", "t").is_empty());
        // A link inside the building is the building speaking, and is held to its rules.
        assert!(!check("See [my work](/work).", "t").is_empty());
        assert!(!check("I liked [this](https://example.org/x).", "t").is_empty());
    }

    #[test]
    fn the_building_never_says_i() {
        assert!(check("I built this in Rust.", "t").iter().any(|p| p.contains("first person")));
        assert!(check("This is our lobby.", "t").iter().any(|p| p.contains("first person")));
        // ...but it may report his words inline, in quotation marks, and show code.
        assert_eq!(check("His whole reply was \"Same.\" and then \"I use it with plotly and it's great.\"", "t"), Vec::<String>::new());
        assert_eq!(check("Run `SELECT me FROM us` if you like.", "t"), Vec::<String>::new());
    }

    #[test]
    fn dashes_and_filler_fail() {
        assert!(check("A room \u{2014} with a view.", "t").iter().any(|p| p.contains("dash")));
        assert!(check("Let us delve into the tapestry.", "t").len() >= 2);
    }

    #[test]
    fn code_fences_are_left_alone() {
        assert_eq!(check("```\nSELECT my FROM i \u{2014} me\n```", "t"), Vec::<String>::new());
    }
}
