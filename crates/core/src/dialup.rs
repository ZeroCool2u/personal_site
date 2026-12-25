//! Dial-up mode: any page, delivered at the speed a modem would have managed.
//!
//! He has five gigabits at home and still remembers dial-up. Add `?baud=14.4k` to an
//! address and the Worker sends the same bytes it always would, only slowly. This module
//! does the arithmetic; the Worker does the waiting.

/// The speeds on offer, in bits per second, with the name each was sold under.
pub const SPEEDS: [(u32, &str); 5] = [(56_000, "56k"), (28_800, "28.8k"), (14_400, "14.4k"), (9_600, "9600"), (2_400, "2400")];

/// How often a piece of the page is sent, in milliseconds.
pub const TICK_MS: u64 = 100;

/// Nobody should wait longer than this. Past it, the line "retrains" and the rest arrives at once.
pub const PATIENCE_MS: u64 = 90_000;

/// Read a speed as a person would type it: `56k`, `56000`, `28.8k`, `14.4K`, `2400`.
#[must_use]
pub fn parse(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    let s = s.strip_suffix("baud").or_else(|| s.strip_suffix("bps")).unwrap_or(&s).trim();
    let bits = match s.strip_suffix('k') {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a cast from a float saturates, and anything that is not a real modem speed is refused on the next line"
        )]
        Some(n) => (n.parse::<f64>().ok()? * 1000.0).round() as u32,
        None => s.parse::<u32>().ok()?,
    };
    SPEEDS.iter().map(|(b, _)| *b).find(|b| *b == bits)
}

#[must_use]
pub fn name(baud: u32) -> &'static str {
    SPEEDS.iter().find(|(b, _)| *b == baud).map_or("?", |(_, n)| *n)
}

/// Bytes sent per tick. Eight data bits, a start bit and a stop bit: ten bits to the byte.
#[must_use]
pub fn bytes_per_tick(baud: u32) -> usize {
    ((u64::from(baud) / 10) * TICK_MS / 1000).max(1) as usize
}

/// What the modem says when the other end picks up.
#[must_use]
pub fn connect(baud: u32) -> String {
    match baud {
        56_000 => "CONNECT 56000/ARQ/V90/LAPM/V42BIS".to_string(),
        28_800 => "CONNECT 28800/ARQ/V34/LAPM/V42BIS".to_string(),
        14_400 => "CONNECT 14400/ARQ/V32BIS/LAPM".to_string(),
        other => format!("CONNECT {other}"),
    }
}

/// Cut a page into the pieces that will be sent one per tick. Pieces break between
/// characters, never inside one, so a terminal never shows half a letter.
/// If the whole page would take longer than [`PATIENCE_MS`], the last piece carries the rest.
#[must_use]
pub fn pieces(body: &str, baud: u32) -> Vec<String> {
    let size = bytes_per_tick(baud);
    let most = (PATIENCE_MS / TICK_MS) as usize;
    let mut out: Vec<String> = Vec::new();
    let mut piece = String::with_capacity(size + 4);
    let mut chars = body.chars();
    for c in chars.by_ref() {
        piece.push(c);
        if piece.len() >= size {
            out.push(std::mem::take(&mut piece));
            if out.len() == most {
                break;
            }
        }
    }
    piece.extend(chars);
    if !piece.is_empty() {
        out.push(piece);
    }
    out
}

/// How long the page will take, in seconds, for the notice on the page.
#[must_use]
pub fn seconds(bytes: usize, baud: u32) -> u64 {
    let ticks = bytes.div_ceil(bytes_per_tick(baud)) as u64;
    (ticks * TICK_MS).min(PATIENCE_MS).div_ceil(1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_are_read_the_way_people_write_them() {
        assert_eq!(parse("56k"), Some(56_000));
        assert_eq!(parse("56K"), Some(56_000));
        assert_eq!(parse("28.8k"), Some(28_800));
        assert_eq!(parse("14.4k"), Some(14_400));
        assert_eq!(parse("14400"), Some(14_400));
        assert_eq!(parse("2400 baud"), Some(2_400));
        assert_eq!(parse("9600bps"), Some(9_600));
        assert_eq!(parse("5g"), None);
        assert_eq!(parse("1000000"), None, "only speeds a modem was sold at");
        assert_eq!(parse(""), None);
    }

    #[test]
    fn a_byte_costs_ten_bits() {
        assert_eq!(bytes_per_tick(56_000), 560);
        assert_eq!(bytes_per_tick(14_400), 144);
        assert_eq!(bytes_per_tick(2_400), 24);
        assert_eq!(seconds(14_400, 14_400), 10);
        assert_eq!(seconds(10_000_000, 2_400), 90, "nobody waits longer than the cap");
    }

    #[test]
    fn nothing_is_lost_and_no_letter_is_cut_in_half() {
        let page = "Zero Cool · “gg no re” · 5 Gbps ⟶ naïve café ".repeat(40);
        for (baud, _) in SPEEDS {
            let pieces = pieces(&page, baud);
            assert_eq!(pieces.concat(), page, "{baud}: the page must arrive whole");
            assert!(pieces.len() > 1);
            for p in &pieces[..pieces.len() - 1] {
                assert!(p.len() >= bytes_per_tick(baud) && p.len() < bytes_per_tick(baud) + 4);
            }
        }
        let huge = "x".repeat(400_000);
        let p = pieces(&huge, 2_400);
        assert_eq!(p.len(), (PATIENCE_MS / TICK_MS) as usize + 1, "past the cap the rest arrives in one piece");
        assert_eq!(p.concat().len(), huge.len());
        assert_eq!(pieces("", 2_400).len(), 0);
    }

    #[test]
    fn the_modem_announces_itself() {
        assert!(connect(56_000).starts_with("CONNECT 56000"));
        assert_eq!(connect(2_400), "CONNECT 2400");
        assert_eq!(name(28_800), "28.8k");
    }
}
