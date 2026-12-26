//! The duck.
//!
//! A reader who is stuck may ask for the whole way: `/duck?stuck`. It is given without fuss,
//! with how many had asked before, so that asking looks like the ordinary thing it is.
//!
//! A small hunt for a visitor who reads responses closely. Nothing in it is an instruction and
//! every step only reads. A header on the home page points at robots.txt; a comment there
//! mentions four bytes of the offline edition; fetching those four bytes with an HTTP Range
//! request answers `206 Partial Content` and the word DUCK; and `/duck?ticket=206` is where
//! the duck is.

/// What the home page's response headers say.
pub const NOTICE: &str = "Something in this site is four bytes long. robots.txt knows where.";

/// The status code of a satisfied Range request, which is the ticket.
pub const TICKET: &str = "206";

/// The four bytes at offset 60 of the offline edition: SQLite's `user_version` field.
pub const WORD: &str = "DUCK";

/// The same four bytes as the integer SQLite stores there.
pub const USER_VERSION: u32 = u32::from_be_bytes(*b"DUCK");

/// What robots.txt says about it. Comments only: no crawler rule depends on these lines.
#[must_use]
pub fn robots_note() -> String {
    "# There are four letters at bytes 60 to 63 of /theo.sqlite.\n\
     # A request for just those bytes is answered with a status code.\n\
     # That code is a ticket: /duck?ticket={code}\n"
        .to_string()
}

/// What is at /duck for a visitor holding the ticket, and what is there without it.
#[must_use]
pub fn duck(ticket: Option<&str>) -> (bool, String) {
    if ticket == Some(TICKET) {
        (
            true,
            "             __\n          __(o )>\n          \\ <_. )\n           `---'\n\nYou asked a database for four bytes and it said 206 and DUCK.\nMost people stop at the page. You read the response.\n\nThe duck lives in the user_version field of the SQLite header,\nwhich the format reserves for whoever made the file.\nI made the file."
                .to_string(),
        )
    } else {
        (false, "There is a duck, but not here, and not without a ticket. robots.txt has the directions.".to_string())
    }
}

/// The whole way to the duck, for a reader who asks for it: four steps, each a request the
/// reader can make. `before` is how many readers had asked before this one, when that count
/// could be kept.
#[must_use]
pub fn stuck(origin: &str, before: Option<u64>) -> crate::doc::Doc {
    use crate::doc::{Doc, Link};
    let mut doc = Doc::new("The way to the duck", "/duck");
    doc.description = "The whole way to the duck, for a reader who asked.".into();
    doc = doc
        .para("Asking is allowed. Here is the whole way, in four steps, each one a request you can make yourself.")
        .para("1. The home page answers with a header that a browser does not show.")
        .pre(format!("curl -sI {origin}/ | grep -i x-clue"))
        .para("2. It points at robots.txt, which says where to look, in its comments.")
        .pre(format!("curl -s {origin}/robots.txt | grep '^#'"))
        .para(format!(
            "3. Ask for just those four bytes of the SQLite file. The answer is the word {WORD}, and its status code, {TICKET}, is the ticket."
        ))
        .pre(format!("curl -s -H 'Range: bytes=60-63' -w ' %{{http_code}}\\n' {origin}/theo.sqlite"))
        .para("4. The duck is where the ticket points.")
        .links(vec![Link::new("The duck", format!("/duck?ticket={TICKET}"), "")]);
    match before {
        Some(0) => doc.para("Nobody had asked for this before you. Somebody has to be first."),
        Some(1) => doc.para("One reader had asked for this before you."),
        Some(n) => doc.para(format!("{n} readers had asked for this before you.")),
        None => doc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_duck_is_four_bytes_and_one_integer() {
        assert_eq!(USER_VERSION, 1_146_438_475);
        assert_eq!(&USER_VERSION.to_be_bytes(), b"DUCK");
        assert!(robots_note().lines().all(|l| l.starts_with('#')), "comments only; no rule for crawlers");
    }

    #[test]
    fn a_reader_who_is_stuck_is_given_the_whole_way_and_told_they_are_not_the_first() {
        use crate::negotiate::Format;
        use crate::page::Ctx;
        let ctx = Ctx { origin: "https://example.test".into(), ..Default::default() };
        let text = stuck("https://example.test", Some(12)).render(Format::Text, &ctx);
        assert!(text.contains("curl -sI https://example.test/ | grep -i x-clue"), "{text}");
        assert!(text.contains("curl -s -H 'Range: bytes=60-63' -w ' %{http_code}\\n' https://example.test/theo.sqlite"), "{text}");
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.contains("the word DUCK, and its status code, 206, is the ticket"), "{flat}");
        assert!(text.contains("https://example.test/duck?ticket=206"), "{text}");
        assert!(text.contains("12 readers had asked for this before you."), "{text}");
        let first = stuck("https://example.test", Some(0)).render(Format::Text, &ctx);
        assert!(first.contains("Nobody had asked for this before you."), "{first}");
        let uncounted = stuck("https://example.test", None).render(Format::Text, &ctx);
        assert!(!uncounted.contains("before you"), "a count that could not be kept is not invented: {uncounted}");
    }

    #[test]
    fn the_duck_wants_the_ticket() {
        assert!(!duck(None).0 && !duck(Some("200")).0);
        let (found, text) = duck(Some("206"));
        assert!(found && text.contains("(o )>") && text.contains("206"));
    }
}
