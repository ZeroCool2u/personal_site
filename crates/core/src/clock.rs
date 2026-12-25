//! Overclocking the page.
//!
//! Any page can be run faster than it was built to run: add `?clock=1.5` to its address.
//! Everything on the page that moves, moves that much faster. Push it and it runs hot and
//! spins up the little fan. Push it past its limit and it shuts down to cool, which on the web is
//! spelled `503 Service Unavailable` with a `Retry-After`.

#![warn(clippy::pedantic)]

use crate::html::escape;

/// The speeds on offer, in the order the control steps through them.
pub const STEPS: [f32; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];
/// At and above this the page shuts down.
pub const LIMIT: f32 = 3.0;
/// How long a page that has shut down asks to be left alone, in seconds.
pub const COOL_S: u32 = 20;

/// Read a speed off a query. Anything unreadable is stock speed.
#[must_use]
pub fn parse(raw: Option<&str>) -> f32 {
    raw.and_then(|r| r.trim().trim_end_matches(['x', '×']).parse::<f32>().ok()).filter(|c| c.is_finite()).map_or(1.0, |c| c.clamp(0.5, 9.0))
}

/// A fictional CPU temperature curve for the page. Never reads device sensors.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "rounded simulated temperatures for the supported clock range are 37 to 925 degrees"
)]
pub fn celsius(clock: f32) -> u32 {
    (34.0 + 11.0 * clock * clock).round() as u32
}

#[must_use]
pub fn throttled(clock: f32) -> bool {
    clock >= LIMIT
}

/// "1.5×"
#[must_use]
pub fn label(clock: f32) -> String {
    format!("{clock:.1}×")
}

/// The next speed up from this one.
#[must_use]
pub fn next(clock: f32) -> f32 {
    STEPS.iter().copied().find(|s| *s > clock + 0.01).unwrap_or(LIMIT)
}

pub(crate) fn stock(clock: f32) -> bool {
    (clock - 1.0).abs() < 0.01
}

/// The class and the speed the page's body carries, or nothing at stock speed.
#[must_use]
pub fn body_attrs(clock: f32) -> String {
    if throttled(clock) {
        // The dial remembers the trip. Nothing runs at that speed.
        return r#" class="oc-trip""#.into();
    }
    if stock(clock) {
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

/// Small brass hub, six swept blades and the four mounting screws of a CPU fan.
const FAN: &str = r##"<svg class="cpu-fan" aria-hidden="true" focusable="false" viewBox="0 0 40 40">
<rect x="1" y="1" width="38" height="38" rx="5" fill="#263432" stroke="#64746d"/>
<path d="M5 5h.1M35 5h.1M35 35h.1M5 35h.1" stroke="#d6b174" stroke-width="2.5" stroke-linecap="round"/>
<circle cx="20" cy="20" r="16" fill="#0e1819" stroke="#71827a"/>
<g class="rotor" fill="#bbc9b9">
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z"/>
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z" transform="rotate(60 20 20)"/>
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z" transform="rotate(120 20 20)"/>
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z" transform="rotate(180 20 20)"/>
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z" transform="rotate(240 20 20)"/>
<path d="M18 18 Q12 10 17 7 Q21 5 25 7 Q20 9 22 18Z" transform="rotate(300 20 20)"/>
<circle cx="20" cy="20" r="5" fill="#cb853e" stroke="#132420"/><path d="M18 20h4" stroke="#492a14" stroke-width="1.5"/>
</g></svg>"##;

/// The simulated processor has a 100 MHz bus and a stock ratio of 20.
#[must_use]
pub fn control(clock: f32, here: &str) -> String {
    let temp = celsius(clock);
    if throttled(clock) {
        return format!(
            r#"<div class="cpu cpu-trip" role="group" aria-label="Simulated page processor at shutdown">
{FAN}<span class="cpu-spec"><b>CPU OFF</b><span>Thermal trip</span></span>
<span class="cpu-rate"><b>{} · {temp}&nbsp;&deg;C</b><span>At shutdown</span></span>
<a class="cpu-reset" href="{}" rel="nofollow">Restart at stock</a>
</div>"#,
            label(clock),
            escape(here)
        );
    }
    let join = if here.contains('?') { '&' } else { '?' };
    let up = escape(&format!("{here}{join}clock={:.1}", next(clock)));
    if stock(clock) {
        return format!(
            r#"<a class="cpu-up cpu-idle" href="{up}" rel="nofollow" title="Overclock the simulated CPU from 1.0× to {}">{FAN}<b>CPU</b> 2.00 GHz <span>{temp} °C</span><strong>Overclock +</strong></a>"#,
            label(next(clock))
        );
    }
    let back = format!(r#" <a class="cpu-reset" href="{}" rel="nofollow" title="Restore stock CPU clock">stock</a>"#, escape(here));
    let level = (temp.saturating_sub(20).saturating_mul(10) / 83).clamp(1, 10);
    let leds = (0..10).map(|n| if n < level { "<i class=on></i>" } else { "<i></i>" }).collect::<String>();
    let hint = if next(clock) >= LIMIT { "Thermal trip at 3.0×" } else { "Overclock the simulated CPU" };
    format!(
        r#"<div class="cpu" role="group" aria-label="Simulated page processor">
{FAN}<span class="cpu-spec"><b>PAGE CPU</b><span>100 MHz × {}</span></span>
<span class="cpu-rate"><b>{:.2} GHz</b><span>{} nominal</span></span>
<span class="cpu-temp"><b>{temp}&nbsp;&deg;C</b><span aria-hidden="true">{leds}</span></span>
<span class="cpu-actions"><a class="cpu-up" href="{up}" rel="nofollow" title="{hint}" aria-label="Overclock + to {}. {hint}.">Overclock +</a>{back}</span>
</div>"#,
        format!("{:.2}", clock * 20.0).trim_end_matches('0').trim_end_matches('.'),
        clock * 2.0,
        label(clock),
        label(next(clock))
    )
}

/// What a page says when it has been pushed too far.
#[must_use]
pub fn shutdown(clock: f32) -> [String; 2] {
    [
        format!(
            "Thermal trip. The simulated page CPU reached {} and {} °C. Its fan has requested a transfer.",
            label(clock),
            celsius(clock)
        ),
        format!("The page is cooling for {COOL_S} seconds. Returning to the factory clock also works."),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chip_is_a_simulation_and_warns_before_it_trips() {
        let c = control(2.5, "/?h=Ss&mode=wet");
        assert!(c.contains("5.00 GHz") && c.contains("100 MHz × 50"));
        assert!(c.contains("Thermal trip") && c.contains("Simulated page processor"));
        assert_eq!(c.matches("<i class=on>").count(), 10);
    }

    #[test]
    fn the_trip_latches_the_last_reading_and_only_offers_a_restart() {
        for clock in [LIMIT, 4.5, 9.0] {
            let c = control(clock, "/?h=Ss&theme=2001");
            assert!(c.contains("CPU OFF") && c.contains(&label(clock)));
            assert!(c.contains(&format!("{}&nbsp;&deg;C", celsius(clock))));
            assert!(c.contains("href=\"/?h=Ss&amp;theme=2001\""));
            assert!(!c.contains("cpu-up") && !c.contains("GHz"));
            assert_eq!(body_attrs(clock), " class=\"oc-trip\"");
        }
    }

    #[test]
    fn stock_is_one_step_and_underclock_keeps_its_reset() {
        let idle = control(1.0, "/?h=Ss&theme=2001");
        assert!(idle.contains("cpu-idle") && idle.contains("45 °C") && idle.contains("theme=2001&amp;clock=1.5"));
        assert!(!idle.contains("cpu-spec") && !idle.contains("cpu-reset"));
        let slow = control(0.5, "/");
        assert!(slow.contains("1.00 GHz") && slow.contains("cpu-reset") && !slow.contains("cpu-idle"));
    }

    #[test]
    fn speeds_are_read_and_bounded() {
        assert_eq!(parse(None), 1.0);
        assert_eq!(parse(Some("1.5")), 1.5);
        assert_eq!(parse(Some("2x")), 2.0);
        assert_eq!(parse(Some("fast")), 1.0);
        assert_eq!(parse(Some("NaN")), 1.0);
        assert_eq!(parse(Some("inf")), 1.0);
        assert_eq!(parse(Some(" 1.5× ")), 1.5);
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
