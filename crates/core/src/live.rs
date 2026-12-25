//! The few facts on the site that are computed when a page is requested.
//!
//! Content may contain `{{live:name}}` markers. The press leaves them alone and the
//! Worker fills them in. Everything here is a pure function of its inputs.

/// The swimmer on the roof started this length when the site was first deployed.
/// 2026-12-25T00:00:00Z, in milliseconds since the Unix epoch.
pub const LAUNCH_MS: u64 = 1_798_156_800_000;

/// The pool is twenty-five metres long.
pub const POOL_MM: f64 = 25_000.0;

/// One length takes ten years: he swam competitively for a decade. Christmas 2026 to
/// Christmas 2036 is 3,653 days, which is 315,619,200 seconds. See `hunt.rs` for why.
pub const LENGTH_MS: f64 = 315_619_200_000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swimmer {
    /// Which length the swimmer is on, counting from one.
    pub length: u64,
    /// Millimetres covered in the current length.
    pub mm: f64,
    /// Whether the swimmer is heading away from the shallow end.
    pub outbound: bool,
}

pub fn swimmer(now_ms: u64) -> Swimmer {
    let elapsed = now_ms.saturating_sub(LAUNCH_MS) as f64;
    let lengths = elapsed / LENGTH_MS;
    let whole = lengths.floor();
    Swimmer { length: whole as u64 + 1, mm: (lengths - whole) * POOL_MM, outbound: (whole as u64).is_multiple_of(2) }
}

fn ordinal(n: u64) -> &'static str {
    match n {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        _ => "many",
    }
}

/// "length one, 3.142 mm from the shallow end"
pub fn swimmer_line(now_ms: u64) -> String {
    let s = swimmer(now_ms);
    let from = if s.outbound { "shallow" } else { "deep" };
    if s.mm < 1000.0 {
        format!("length {}, {:.3} mm from the {from} end", ordinal(s.length), s.mm)
    } else {
        format!("length {}, {:.4} m from the {from} end", ordinal(s.length), s.mm / 1000.0)
    }
}

/// The poolside scoreboard: the swimmer's position, pace and next turn, all from the clock.
pub fn scoreboard(now_ms: u64) -> String {
    let s = swimmer(now_ms);
    let turn_ms = LAUNCH_MS + (s.length as f64 * LENGTH_MS) as u64;
    let days = turn_ms.saturating_sub(now_ms).div_ceil(86_400_000);
    let from = if s.outbound { "shallow" } else { "deep" };
    let distance = if s.mm < 1000.0 { format!("{:.3} mm", s.mm) } else { format!("{:.4} m", s.mm / 1000.0) };
    format!(
        "LANE 4\n\nLength       {}\nDistance     {distance} from the {from} end\nPool         25 m\nPace         25 m every 10 years\nNext turn    {}\n             in {days} days",
        s.length,
        crate::guest::utc_stamp(turn_ms)
    )
}

/// Replace every `{{live:name}}` marker using `value`. Unknown names are left visible,
/// so a typo in the content shows up on the page instead of vanishing.
pub fn fill(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    if !text.contains("{{live:") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 64);
    let mut rest = text;
    while let Some(start) = rest.find("{{live:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 7..];
        match after.find("}}") {
            Some(end) => {
                let name = &after[..end];
                match value(name) {
                    Some(v) => out.push_str(&v),
                    None => out.push_str(&rest[start..start + 7 + end + 2]),
                }
                rest = &after[end + 2..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_swimmer_starts_at_the_wall() {
        let s = swimmer(LAUNCH_MS);
        assert_eq!((s.length, s.mm, s.outbound), (1, 0.0, true));
        assert_eq!(swimmer(0).mm, 0.0, "before launch the swimmer waits at the wall");
    }

    #[test]
    fn a_day_is_about_seven_millimetres() {
        let s = swimmer(LAUNCH_MS + 86_400_000);
        assert!((s.mm - 6.8437).abs() < 0.001, "{}", s.mm);
        assert_eq!(swimmer_line(LAUNCH_MS + 86_400_000), "length one, 6.844 mm from the shallow end");
    }

    #[test]
    fn the_turn_comes_after_ten_years() {
        let just_before = swimmer(LAUNCH_MS + LENGTH_MS as u64 - 1000);
        assert_eq!(just_before.length, 1);
        assert!(just_before.mm > 24_999.9);
        let just_after = swimmer(LAUNCH_MS + LENGTH_MS as u64 + 1000);
        assert_eq!((just_after.length, just_after.outbound), (2, false));
        assert!(swimmer_line(LAUNCH_MS + LENGTH_MS as u64 / 2).contains("12.5000 m from the shallow end"));
    }

    #[test]
    fn the_scoreboard_counts_down_to_the_turn() {
        let board = scoreboard(LAUNCH_MS + 86_400_000);
        assert!(board.contains("Length       1") && board.contains("6.844 mm from the shallow end"), "{board}");
        assert!(board.contains("in 3652 days"), "{board}");
        assert!(board.contains("2036-12-25"), "{board}");
        assert!(scoreboard(LAUNCH_MS + LENGTH_MS as u64 + 1000).contains("Length       2"));
    }

    #[test]
    fn markers_are_filled_and_typos_stay_visible() {
        let out = fill("a {{live:x}} b {{live:nope}} c", |n| (n == "x").then(|| "1".to_string()));
        assert_eq!(out, "a 1 b {{live:nope}} c");
        assert_eq!(fill("no markers", |_| None), "no markers");
    }
}
