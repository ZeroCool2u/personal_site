//! Incident 206: a member of Engineering is missing.
//!
//! A small hunt for a visitor who reads responses closely. Nothing in it is an instruction
//! and every step only reads. It goes: a header on the lobby, a comment in robots.txt, four
//! bytes of the offline edition fetched with an HTTP Range request (which answers
//! `206 Partial Content`, and that number is the ticket), a docket in the lift, and a
//! report on the roof. All of the incident is building fiction. None of it quotes him.

use crate::fixtures::LIFT;
use crate::live::LENGTH_MS;
use crate::world;

/// What the lobby's response headers say.
pub const INCIDENT: &str = "A member of Engineering is missing. Last seen listening.";

/// The status code of a satisfied Range request, which is the lost-property ticket.
pub const TICKET: &str = "206";

/// The four bytes at offset 60 of the offline edition: SQLite's `user_version` field.
pub const SENDER: &str = "DUCK";

/// The same four bytes as the integer SQLite stores there.
pub const USER_VERSION: u32 = u32::from_be_bytes(*b"DUCK");

/// The statement the night vacuum left in robots.txt. Comments only: no crawler rule depends on it.
pub fn vacuum_statement() -> String {
    "# Statement of the night vacuum, re: incident 206\n\
     # Four damp letters in /theo.sqlite\n\
     # Range: bytes=60-63\n\
     # Lift docket: /lift?ticket={status}&sender={letters}\n\
     # The roof is outside the jurisdiction of this appliance.\n"
        .to_string()
}

/// The room the lift was last sent from that no door leads into, as a path.
fn origin_path() -> Option<String> {
    world::ROOMS
        .iter()
        .find(|r| r.doors.iter().any(|d| d.to == LIFT) && !world::ROOMS.iter().any(|o| o.doors.iter().any(|d| d.to == r.id)))
        .map(|r| r.path())
}

/// The lift's carbon copy, shown only to a visitor holding the ticket and the sender's name.
pub fn docket(ticket: Option<&str>, sender: Option<&str>) -> Option<String> {
    if ticket != Some(TICKET) || sender.map(|s| s.trim().to_ascii_uppercase()).as_deref() != Some(SENDER) {
        return None;
    }
    let origin = origin_path()?;
    Some(format!(
        "LIFT DOCKET {TICKET}\n\nSender       {SENDER}\nOrigin       {origin}?ticket={TICKET}\nCargo        One pair of swimming goggles\nPassengers   0\n\nThe sender remained at the origin\non engineering business."
    ))
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The recovered incident report, shown on the roof to a visitor holding the ticket.
pub fn report(ticket: Option<&str>) -> Option<String> {
    if ticket != Some(TICKET) {
        return None;
    }
    let seconds = (LENGTH_MS / 1000.0) as u64;
    let intended = seconds as f64 / 1_000_000.0;
    Some(format!(
        "             __\n          __(o )>\n          \\ <_. )\n           `---'\n\nENGINEERING TICKET {TICKET}\n\nOne rubber duck. One swimmer. One booking.\n\nDuration entered           {:>13}\nSwimmer's units             microseconds\nReservation system's units       seconds\n\nThe swimmer meant {intended:.4} seconds a length\nand stopped halfway through explaining\nthe problem to the duck.\n\nThe duck has been promoted.\n\nNext turn: 25 December 2036.",
        thousands(seconds)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::LAUNCH_MS;

    #[test]
    fn the_duck_is_four_bytes_and_one_integer() {
        assert_eq!(USER_VERSION, 1_146_438_475);
        assert_eq!(&USER_VERSION.to_be_bytes(), b"DUCK");
        assert!(vacuum_statement().lines().all(|l| l.starts_with('#')), "the vacuum only comments; it sets no rule for crawlers");
        assert!(vacuum_statement().contains("bytes=60-63"));
    }

    #[test]
    fn the_docket_needs_both_the_ticket_and_the_sender() {
        assert!(docket(None, None).is_none());
        assert!(docket(Some("206"), None).is_none());
        assert!(docket(Some("200"), Some("DUCK")).is_none());
        assert!(docket(Some("206"), Some("GOOSE")).is_none());
        let d = docket(Some("206"), Some("duck")).unwrap();
        let hidden = world::ROOMS.iter().find(|r| r.hidden).unwrap();
        assert!(d.contains(&format!("Origin       {}?ticket=206", hidden.path())), "{d}");
    }

    #[test]
    fn the_arithmetic_in_the_report_is_real() {
        assert!(report(None).is_none() && report(Some("418")).is_none());
        let r = report(Some("206")).unwrap();
        // Christmas 2026 to Christmas 2036 is 3,653 days.
        assert_eq!(LENGTH_MS as u64, 3_653 * 86_400_000);
        assert!(r.contains("315,619,200"), "{r}");
        assert!(r.contains("315.6192 seconds"));
        // 2036-12-25T00:00:00Z
        assert_eq!(LAUNCH_MS + LENGTH_MS as u64, 2_113_776_000_000);
        assert_eq!(thousands(1_000), "1,000");
        assert_eq!(thousands(999), "999");
    }
}
