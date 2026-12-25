//! The duck.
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
    fn the_duck_wants_the_ticket() {
        assert!(!duck(None).0 && !duck(Some("200")).0);
        let (found, text) = duck(Some("206"));
        assert!(found && text.contains("(o )>") && text.contains("206"));
    }
}
