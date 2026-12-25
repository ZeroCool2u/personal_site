//! Small jokes that have to be exactly right to be jokes at all.
//!
//! The night audit is a hotel bill for the page, and it charges for the paper it is printed
//! on. The teapot holds 418 bytes. Both are weighed by tests, because a bill that does not
//! add up is not funny, it is only wrong.

use crate::negotiate::Format;

const HTML_OPEN: &str = "<!doctype html>\n";

fn receipt(format: Format, room: usize, receipt: usize) -> String {
    let lines = format!(
        "      NIGHT AUDIT\nRoom          {room:>9} bytes\nThis receipt  {receipt:>9} bytes\nTotal         {:>9} bytes\nPaid in full with one GET.\n",
        room + receipt
    );
    match format {
        Format::Html => format!("<!--\n{lines}-->\n"),
        Format::Markdown => format!("\n```text\n{lines}```\n"),
        _ => format!("\n{}\n{lines}", "-".repeat(60)),
    }
}

/// Add the bill to a finished page. The figures are in bytes, as sent, before any compression
/// in transit, and the total includes the bill itself. JSON is left alone: it is for programs,
/// and programs do not tip.
pub fn night_audit(body: &str, format: Format) -> String {
    if format == Format::Json || (format == Format::Html && !body.starts_with(HTML_OPEN)) {
        return body.to_string();
    }
    // Every number is printed nine characters wide, so the bill weighs the same whatever it says.
    let weight = receipt(format, 0, 0).len();
    let bill = receipt(format, body.len(), weight);
    debug_assert_eq!(bill.len(), weight);
    match format {
        Format::Html => format!("{HTML_OPEN}{bill}{}", &body[HTML_OPEN.len()..]),
        _ => format!("{body}{bill}"),
    }
}

/// What the page says it weighs, read back off the bill. For tests and for the curious.
pub fn billed_total(page: &str) -> Option<usize> {
    let line = page.lines().find(|l| l.starts_with("Total "))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// The capacity of the teapot, in bytes. See RFC 2324, and then see the Content-Length.
pub const TEAPOT_BYTES: usize = 418;

/// A teapot of exactly [`TEAPOT_BYTES`] bytes, topped up with water until it is full.
pub fn teapot() -> String {
    let pot = "            ___
          _(___)_
    .---./       \\
   (    |  4 1 8  )===>
    `---'\\       /
          `-----'

This building does not have a teapot. It has a way of
not having a teapot, which is the next best thing and
considerably cheaper.

You asked for a teapot and were told 200 OK, which
looks like a missed joke. Weigh the reply.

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

/// 1st, 2nd, 3rd, 4th, 11th, 12th, 13th, 21st.
pub fn ordinal(n: u64) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bill_adds_up_to_the_byte_and_charges_for_itself() {
        let pages = [
            (
                Format::Html,
                "<!doctype html>\n<html lang=\"en\"><body><p>Zero Cool · naïve café · “gg no re”</p></body></html>\n".to_string(),
            ),
            (Format::Markdown, "# Lobby\n\nOne pair of goggles. Still wet.\n".to_string()),
            (Format::Text, "LOBBY\n=====\nOne pair of goggles · still wet.\n".repeat(400)),
        ];
        for (format, body) in pages {
            let page = night_audit(&body, format);
            assert_eq!(billed_total(&page), Some(page.len()), "{format:?}: the total on the bill is not what the page weighs");
            assert!(page.contains(&format!("Room          {:>9} bytes", body.len())));
            assert!(page.contains("Paid in full with one GET."));
            let bill = page.len() - body.len();
            assert!(page.contains(&format!("This receipt  {bill:>9} bytes")), "the bill must charge for its own paper");
        }
    }

    #[test]
    fn the_bill_goes_straight_after_the_doctype_and_never_into_json() {
        let page = night_audit("<!doctype html>\n<html></html>\n", Format::Html);
        assert!(page.starts_with("<!doctype html>\n<!--\n      NIGHT AUDIT\n"));
        assert!(page.ends_with("-->\n<html></html>\n"));
        assert_eq!(night_audit("{\"a\":1}", Format::Json), "{\"a\":1}");
        assert_eq!(night_audit("<p>a fragment</p>", Format::Html), "<p>a fragment</p>");
    }

    #[test]
    fn the_teapot_holds_exactly_418_bytes() {
        let pot = teapot();
        assert_eq!(pot.len(), TEAPOT_BYTES);
        assert!(pot.is_ascii() && pot.ends_with("~\n") && pot.contains("4 1 8"));
        assert!(pot.starts_with("            ___\n          _(___)_\n"), "the lid sits on the pot");
        assert!(pot.lines().all(|l| l.len() <= 56));
    }

    #[test]
    fn ordinals() {
        let got: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 72, 101, 111].into_iter().map(ordinal).collect();
        assert_eq!(got, ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "72nd", "101st", "111th"]);
    }
}
