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

/// The clock that was asked for, as it is written in an address.
#[must_use]
pub fn asked(clock: f32) -> String {
    hundredths(clock).to_string()
}

/// The ice there is, to four places and never rounded up: whatever is shown is there.
/// The last fraction of a gram still shows, because any ice at all changes what happens.
fn there(grams: f64) -> f64 {
    if grams > 0.0 { ((grams * 10_000.0).floor() / 10_000.0).max(0.0001) } else { 0.0 }
}

/// The ice a request needs, to four places and never rounded down. Rounded the other way
/// from `there`, so that the two numbers disagree with the state by a ten-thousandth of a
/// gram at most. (The instrument says "needs 11.6 g"; a program is owed the boundary.)
fn needed(r: Reading) -> Option<f64> {
    r.needed_g.map(|g| (g * 10_000.0).ceil() / 10_000.0)
}

/// The headers a program can watch as the ice goes. Plain numbers; the names carry the
/// units. None of them on a quiet page, and no amount of ice named where no amount would do.
#[must_use]
pub fn headers(r: Reading) -> Vec<(&'static str, String)> {
    if quiet(r) {
        return Vec::new();
    }
    let mut h = vec![
        ("x-clock-requested", asked(r.requested)),
        ("x-clock-effective", asked(r.effective)),
        ("x-cpu-temp-c", format!("{:.1}", r.temp_c)),
        ("x-ice-grams", there(r.grams).to_string()),
    ];
    if let Some(g) = needed(r) {
        h.push(("x-ice-needed-g", g.to_string()));
    }
    h.push(("x-clock-state", r.state.to_string()));
    h
}

/// What a request for a speed is short of, given the dry ice there is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Short {
    /// Nothing: it would run right now.
    Runs,
    /// No amount of dry ice holds it.
    Never,
    /// This many grams, to the tenth and never under.
    By(f64),
}

/// How much more dry ice a speed needs than the site has.
#[must_use]
pub fn short(wanted: f32, have: f64) -> Short {
    match clock::needed_g(wanted) {
        None => Short::Never,
        Some(need) if need <= 0.0 => Short::Runs,
        Some(need) => shortfall(need, have).map_or(Short::Runs, Short::By),
    }
}

/// How many grams short `have` is of `need`, or nothing when it is enough. Enough means
/// more than the need, as the clock itself reads it; and what is short is rounded up to
/// the next tenth of a gram, so that it is never said to be nothing while it is something.
#[must_use]
pub fn shortfall(need: f64, have: f64) -> Option<f64> {
    (have <= need).then(|| (((need - have) * 10.0).floor() + 1.0) / 10.0)
}

/// The fastest a page runs in dry air, found by asking the clock itself.
#[must_use]
pub fn dry_ceiling() -> f32 {
    (100_u16..=450).rev().map(|h| f32::from(h) / 100.0).find(|c| clock::needed_g(*c).is_some_and(|g| g <= 0.0)).unwrap_or(1.0)
}

/// The reading in a sentence or two, for a reader with no instrument to look at.
/// Where the signed receipt for this reading is, if the page has earned one: it is holding
/// a speed that dry air could not, on dry ice that is there.
#[must_use]
pub fn receipt(r: Reading) -> Option<String> {
    crate::receipt::earned(r).is_ok().then(|| format!("/receipt?clock={}", asked(r.requested)))
}

#[must_use]
pub fn says(r: Reading, markdown: bool) -> String {
    let code = |s: &str| if markdown { format!("`{s}`") } else { s.to_string() };
    let now = if r.tripped() {
        "This page's processor has shut down.".to_string()
    } else {
        format!("This page has a processor, running at {:.2} GHz and {:.1} °C.", clock::ghz(r.effective), r.temp_c)
    };
    let stepped = if r.state == "step-down" {
        let short = r.minimum_g().map_or_else(String::new, |g| {
            format!(" {} needs {g} g of dry ice and there are {:.1} g.", clock::label(r.requested), there(r.grams))
        });
        format!(" It was asked for {} and has stepped down to {}.{short}", clock::label(r.requested), clock::label(r.effective))
    } else {
        String::new()
    };
    let slip = receipt(r).map_or_else(String::new, |at| {
        format!(" It is holding a speed it could not hold dry, and the site will sign a receipt saying so, at {}.", code(&at))
    });
    format!(
        "{now}{stepped}{slip} Add {} to the address to run it faster. In dry air it shuts down past {}; dry ice in the site lets it go further.",
        code("?clock=1.5"),
        code(&format!("?clock={}", asked(dry_ceiling())))
    )
}

/// The same reading for the JSON rendering of a page.
#[must_use]
pub fn json(r: Reading) -> Value {
    json!({
        "requested": hundredths(r.requested),
        "effective": hundredths(r.effective),
        "ghz": (!r.tripped()).then(|| (clock::ghz(r.effective) * 100.0).round() / 100.0),
        "temp_c": r.temp_c,
        "ice_g": there(r.grams),
        "ice_needed_g": needed(r),
        "state": r.state,
        "receipt": receipt(r),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(r: Reading, name: &str) -> Option<String> {
        headers(r).into_iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    #[test]
    fn a_request_is_short_only_of_what_is_missing() {
        assert_eq!(short(2.0, 0.0), Short::Runs, "dry air holds it, so there is nobody to rescue");
        assert_eq!(short(3.0, 20.0), Short::Runs);
        assert_eq!(short(4.5, 640.0), Short::Never);
        let Short::By(g) = short(3.0, 0.0) else { panic!("an empty pot is short at 3") };
        assert!((g - 11.6).abs() < 1e-9, "{g}");
        let Short::By(g) = short(3.0, 10.0) else { panic!("one pellet is short at 3") };
        assert!((g - 1.6).abs() < 1e-9, "{g}");
        // And it is a tenth of a gram exactly, not a sum of two floats.
        assert_eq!(short(3.0, 11.3), Short::By(0.3));
        assert_eq!(short(3.0, 0.3), Short::By(11.3));
        // What is asked for is always enough: with it added, the speed runs.
        assert_eq!(short(3.0, 10.0 + g), Short::Runs);
    }

    #[test]
    fn dry_air_holds_what_the_clock_says_it_holds() {
        let top = dry_ceiling();
        assert!(!clock::read(top, 0.0).tripped() && clock::read(top + 0.01, 0.0).tripped(), "{top}");
    }

    #[test]
    fn a_reader_without_an_instrument_is_told_in_words() {
        let stock = says(clock::read(1.0, 0.0), true);
        assert!(
            stock.starts_with("This page has a processor, running at 3.60 GHz and 36.0 °C.") && stock.contains("`?clock=1.5`"),
            "{stock}"
        );
        let stepped = says(clock::read(3.0, 10.0), false);
        assert!(
            stepped.contains("asked for 3.0× and has stepped down to 2.5×. 3.0× needs 11.6 g of dry ice and there are 10.0 g."),
            "{stepped}"
        );
        assert!(!stepped.contains('`'));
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
        assert_eq!(named(r, "x-ice-needed-g").as_deref(), Some("11.5924"));
        assert_eq!(named(r, "x-ice-grams").as_deref(), Some("10"));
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
    fn the_two_amounts_of_ice_never_contradict_the_state_by_more_than_a_hair() {
        // Just enough ice for 3.0: it runs, and the ice shown is not less than the ice needed.
        let r = clock::read(3.0, 11.5925);
        assert_eq!(r.state, "overclocked");
        let (have, need): (f64, f64) =
            (named(r, "x-ice-grams").unwrap().parse().unwrap(), named(r, "x-ice-needed-g").unwrap().parse().unwrap());
        assert!(have >= need, "{have} >= {need}");
        // Just short of it: it steps down, and the ice shown is less than the ice needed.
        let r = clock::read(3.0, 11.5922);
        assert_eq!(r.state, "step-down");
        let (have, need): (f64, f64) =
            (named(r, "x-ice-grams").unwrap().parse().unwrap(), named(r, "x-ice-needed-g").unwrap().parse().unwrap());
        assert!(have < need, "{have} < {need}");
    }

    #[test]
    fn the_last_of_the_ice_still_shows_and_is_never_written_with_an_exponent() {
        let r = clock::read(3.0, 5.8e-18);
        assert_eq!(r.state, "step-down");
        assert_eq!(named(r, "x-ice-grams").as_deref(), Some("0.0001"));
        assert_eq!(json(r)["ice_g"], 0.0001);
    }

    #[test]
    fn a_fine_adjustment_keeps_its_two_places() {
        assert_eq!(named(clock::read(2.53, 20.0), "x-clock-requested").as_deref(), Some("2.53"));
    }
}
