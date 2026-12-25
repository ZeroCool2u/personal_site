//! What a program is told about a page's processor: the reading the instrument draws,
//! as response headers and as JSON. The arithmetic and the look are in `clock`; this
//! module only repeats the reading in forms a program can use.

use crate::clock::{self, Reading};
use serde_json::{Value, json};

/// A page at stock speed with no dry ice in the site says nothing about its processor.
#[must_use]
pub fn quiet(r: Reading) -> bool {
    r.stock() && r.grams <= 0.0
}

/// Two decimal places, which is as finely as a clock can be asked for.
fn hundredths(clock: f32) -> f64 {
    (f64::from(clock) * 100.0).round() / 100.0
}

/// The headers a program can watch as the ice goes. Plain numbers; the names carry the
/// units. None of them on a quiet page, and no amount of ice named where no amount would do.
#[must_use]
pub fn headers(r: Reading) -> Vec<(&'static str, String)> {
    if quiet(r) {
        return Vec::new();
    }
    let mut h = vec![
        ("x-clock-requested", hundredths(r.requested).to_string()),
        ("x-clock-effective", hundredths(r.effective).to_string()),
        ("x-cpu-temp-c", format!("{:.1}", r.temp_c)),
        ("x-ice-grams", r.grams.to_string()),
    ];
    if let Some(g) = r.minimum_g() {
        h.push(("x-ice-needed-g", g.to_string()));
    }
    h.push(("x-clock-state", r.state.to_string()));
    h
}

/// The same reading for the JSON rendering of a page.
#[must_use]
pub fn json(r: Reading) -> Value {
    json!({
        "requested": hundredths(r.requested),
        "effective": hundredths(r.effective),
        "ghz": (!r.tripped()).then(|| (clock::ghz(r.effective) * 100.0).round() / 100.0),
        "temp_c": r.temp_c,
        "ice_g": r.grams,
        "ice_needed_g": r.minimum_g(),
        "state": r.state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(r: Reading, name: &str) -> Option<String> {
        headers(r).into_iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    #[test]
    fn a_page_at_stock_with_no_ice_says_nothing() {
        let r = clock::read(1.0, 0.0);
        assert!(quiet(r) && headers(r).is_empty());
    }

    #[test]
    fn ice_alone_is_worth_reporting() {
        let r = clock::read(1.0, 60.0);
        assert!(!quiet(r));
        assert_eq!(named(r, "x-clock-state").as_deref(), Some("frosted"));
        assert_eq!(named(r, "x-ice-needed-g").as_deref(), Some("0"));
    }

    #[test]
    fn a_step_down_names_what_was_asked_and_what_runs() {
        let r = clock::read(3.0, 10.0);
        assert_eq!(named(r, "x-clock-requested").as_deref(), Some("3"));
        assert_eq!(named(r, "x-clock-effective").as_deref(), Some("2.5"));
        assert_eq!(named(r, "x-clock-state").as_deref(), Some("step-down"));
        assert_eq!(named(r, "x-ice-needed-g").as_deref(), Some("11.6"));
        assert_eq!(json(r)["ghz"], 5.7);
    }

    #[test]
    fn a_trip_reads_ninety_and_runs_at_nothing() {
        let r = clock::read(3.0, 0.0);
        assert_eq!(named(r, "x-clock-effective").as_deref(), Some("0"));
        assert_eq!(named(r, "x-cpu-temp-c").as_deref(), Some("90.0"));
        assert_eq!(named(r, "x-clock-state").as_deref(), Some("tripped"));
        assert!(json(r)["ghz"].is_null());
    }

    #[test]
    fn what_no_amount_of_ice_can_hold_names_no_amount() {
        let r = clock::read(4.5, 640.0);
        assert!(r.tripped() && named(r, "x-ice-needed-g").is_none());
        assert!(json(r)["ice_needed_g"].is_null());
    }

    #[test]
    fn a_fine_adjustment_keeps_its_two_places() {
        assert_eq!(named(clock::read(2.53, 20.0), "x-clock-requested").as_deref(), Some("2.53"));
    }
}
