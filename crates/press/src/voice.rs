//! House rules for the words, enforced at build time.
//!
//! This is his site and it speaks as him, in the first person. The rules catch the ways a
//! draft written by somebody else goes wrong: sentences about him from outside, the long
//! dashes he does not use, and the stock phrases of machine-written filler.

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

/// The opening of a sentence written about him, as a profile or a press release would.
const FROM_OUTSIDE: &[&str] =
    &["theo is a ", "theo linnemann is a ", "theo works ", "theo has worked", "theo's work", "theo currently ", "he currently "];

/// Drop what is not his prose: inline code, and the titles of links that lead off the site,
/// which are the words their authors chose.
fn own_words(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|i| open + i) else { break };
        let target = &rest[close + 2..];
        if target.starts_with("https://") || target.starts_with("http://") {
            out.push_str(&rest[..open]);
            rest = target.find(')').map_or("", |end| &target[end + 1..]);
        } else {
            out.push_str(&rest[..close + 2]);
            rest = &rest[close + 2..];
        }
    }
    out.push_str(rest);
    let mut plain = String::with_capacity(out.len());
    let mut in_code = false;
    for c in out.chars() {
        match c {
            '`' => in_code = !in_code,
            _ if in_code => {}
            _ => plain.push(c),
        }
    }
    plain
}

#[must_use]
pub fn check(markdown: &str, whence: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let start: String = line.chars().take(70).collect();
        let own = own_words(line);
        if own.contains('\u{2014}') || own.contains('\u{2013}') {
            problems.push(format!("{whence}: a long dash (\u{2014} or \u{2013}): {start:?}"));
        }
        let lower = own.to_lowercase();
        if let Some(phrase) = FROM_OUTSIDE.iter().find(|p| lower.contains(*p)) {
            problems.push(format!("{whence}: written about him from outside ({:?}); this site speaks as him: {start:?}", phrase.trim()));
        }
        for tell in TELLS {
            if lower.contains(tell) {
                problems.push(format!("{whence}: filler phrase {tell:?}: {start:?}"));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_site_speaks_as_him_and_not_about_him() {
        assert_eq!(check("I built this in Rust, and I would do it again.", "t"), Vec::<String>::new());
        assert_eq!(check("Hi, I'm Theo. Welcome to my corner of our internet.", "t"), Vec::<String>::new());
        assert!(check("Theo is a Senior Product Manager.", "t").iter().any(|p| p.contains("from outside")));
        assert!(
            check("Theo Linnemann is a product manager and he currently lives in New York.", "t")
                .iter()
                .any(|p| p.contains("from outside"))
        );
        // His grandfather had the same name, and may be written about.
        assert_eq!(check("Theo Linnemann was a painter. He was my grandfather.", "t"), Vec::<String>::new());
    }

    #[test]
    fn dashes_and_filler_are_caught() {
        assert!(check("Rust \u{2014} which I like \u{2014} is fast.", "t").iter().any(|p| p.contains("long dash")));
        assert!(check("I am passionate about data.", "t").iter().any(|p| p.contains("filler")));
        assert!(check("This is a seamless journey.", "t").len() >= 2);
    }

    #[test]
    fn code_and_other_peoples_titles_are_left_alone() {
        assert_eq!(check("Run `leverage --unlock` if you must.", "t"), Vec::<String>::new());
        assert_eq!(check("```\nTheo is a teapot \u{2014} delve\n```", "t"), Vec::<String>::new());
        assert_eq!(
            check("- [Theo is a legend \u{2014} a journey](https://example.org/x): somebody else's title", "t"),
            Vec::<String>::new()
        );
        // A link inside the site is his own wording and is held to the rules.
        assert_ne!(check("See [my seamless work](/work).", "t"), [] as [std::string::String; 0]);
    }
}
