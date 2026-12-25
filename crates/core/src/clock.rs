//! Overclocking the page.
//!
//! Any page can be run faster than it was built to run: add `?clock=1.5` to its address.
//! Everything on the page that moves, moves that much faster. Push it and it runs hot and
//! starts to shake. Push it past its limit and it shuts down to cool, which on the web is
//! spelled `503 Service Unavailable` with a `Retry-After`.

use crate::html::escape;

/// The speeds on offer, in the order the control steps through them.
pub const STEPS: [f32; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];
/// At and above this the page shuts down.
pub const LIMIT: f32 = 3.0;
/// How long a page that has shut down asks to be left alone, in seconds.
pub const COOL_S: u32 = 20;

/// Read a speed off a query. Anything unreadable is stock speed.
pub fn parse(raw: Option<&str>) -> f32 {
    raw.and_then(|r| r.trim().trim_end_matches(['x', '×']).parse::<f32>().ok())
        .filter(|c| c.is_finite())
        .map(|c| c.clamp(0.5, 9.0))
        .unwrap_or(1.0)
}

/// How hot the page runs at a speed, in degrees Celsius. Power goes with the square of the
/// clock, near enough, and so does this.
pub fn celsius(clock: f32) -> u32 {
    (34.0 + 11.0 * clock * clock).round() as u32
}

pub fn throttled(clock: f32) -> bool {
    clock >= LIMIT
}

/// "1.5×"
pub fn label(clock: f32) -> String {
    format!("{clock:.1}×")
}

/// The next speed up from this one.
pub fn next(clock: f32) -> f32 {
    STEPS.iter().copied().find(|s| *s > clock + 0.01).unwrap_or(LIMIT)
}

/// The class and the speed the page's body carries, or nothing at stock speed.
pub fn body_attrs(clock: f32) -> String {
    if (clock - 1.0).abs() < 0.01 {
        return String::new();
    }
    let heat = if clock >= 2.5 {
        " oc-hot"
    } else if clock >= 2.0 {
        " oc-warm"
    } else {
        ""
    };
    format!(" class=\"oc{heat}\" style=\"--clock:{clock:.2}\"")
}

/// The control in the strip at the top: the speed now, and a link to the next one.
/// `here` is the page's own address without a speed on it.
pub fn control(clock: f32, here: &str) -> String {
    let join = if here.contains('?') { '&' } else { '?' };
    let up = format!("{here}{join}clock={:.1}", next(clock));
    let temp = if clock > 1.01 { format!(" {}&nbsp;&deg;C", celsius(clock)) } else { String::new() };
    let back = if clock > 1.01 {
        format!(" <a href=\"{}\" rel=\"nofollow\" title=\"Back to stock speed\">stock</a>", escape(here))
    } else {
        String::new()
    };
    format!(" &middot; <a href=\"{}\" rel=\"nofollow\" title=\"Overclock this page\">{}</a>{temp}{back}", escape(&up), label(clock))
}

/// What a page says when it has been pushed too far.
pub fn shutdown(clock: f32) -> [String; 2] {
    [
        format!(
            "This page was clocked at {}. It reached {} °C, which is past what it was built for, and it has shut itself down to cool. Nothing was damaged.",
            label(clock),
            celsius(clock)
        ),
        format!("It asks to be left alone for {COOL_S} seconds. Or it can be cooled now."),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_are_read_and_bounded() {
        assert_eq!(parse(None), 1.0);
        assert_eq!(parse(Some("1.5")), 1.5);
        assert_eq!(parse(Some("2x")), 2.0);
        assert_eq!(parse(Some("fast")), 1.0);
        assert_eq!(parse(Some("NaN")), 1.0);
        assert_eq!(parse(Some("99")), 9.0);
        assert_eq!(parse(Some("0")), 0.5);
    }

    #[test]
    fn it_runs_hotter_with_the_square_of_the_clock_and_then_shuts_down() {
        assert_eq!((celsius(1.0), celsius(1.5), celsius(2.0), celsius(2.5), celsius(3.0)), (45, 59, 78, 103, 133));
        assert!(!throttled(2.5) && throttled(3.0) && throttled(9.0));
        assert_eq!((next(1.0), next(1.5), next(2.5), next(3.0)), (1.5, 2.0, 3.0, 3.0));
        assert!(shutdown(3.0)[0].contains("3.0×") && shutdown(3.0)[0].contains("133 °C"));
    }

    #[test]
    fn the_page_carries_its_speed_only_when_it_is_not_stock() {
        assert_eq!(body_attrs(1.0), "");
        assert_eq!(body_attrs(1.5), " class=\"oc\" style=\"--clock:1.50\"");
        assert!(body_attrs(2.0).contains("oc-warm") && body_attrs(2.5).contains("oc-hot"));
        let c = control(1.0, "/");
        assert!(c.contains("href=\"/?clock=1.5\"") && c.contains("1.0×") && !c.contains("stock"));
        let c = control(2.0, "/bit?h=Ss");
        assert!(c.contains("href=\"/bit?h=Ss&amp;clock=2.5\"") && c.contains("78&nbsp;&deg;C") && c.contains("href=\"/bit?h=Ss\""));
    }
}
