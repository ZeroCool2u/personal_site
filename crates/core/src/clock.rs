//! The page processor. These are readings of a simulation on one request.
//! Its only inputs are the page multiplier and the site's shared dry ice.

#![warn(clippy::pedantic)]

use crate::fog::{self, Pool};
use crate::html::escape;
use serde_json::json;
use std::fmt::Write as _;

pub const STEPS: [f32; 8] = [1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5];
pub const COOL_S: u32 = 20;
pub const TRIP_C: f64 = 90.0;
const AIR_C: f64 = 26.0;
const ICE_C: f64 = -78.5;
const HALF_G: f64 = 35.0;
const RISE_C: f64 = 10.0;
const STOCK_GHZ: f64 = 3.6;
const STEP_GHZ: f64 = 0.7;
const KEY_LIMIT: f32 = 4.5;

#[must_use]
pub fn parse(raw: Option<&str>) -> f32 {
    let c = raw.and_then(|s| s.trim().trim_end_matches(['x', '×']).parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(1.0);
    // The page's CSS clock has two decimal places. Decide on the same number.
    (c.clamp(0.5, KEY_LIMIT) * 100.0).round() / 100.0
}

#[must_use]
pub fn label(clock: f32) -> String {
    let s = format!("{clock:.2}");
    format!("{}×", s.strip_suffix('0').unwrap_or(&s))
}

#[must_use]
pub fn next(clock: f32) -> f32 {
    STEPS.into_iter().find(|&v| v > clock).unwrap_or(KEY_LIMIT)
}

/// The URL sets the page's animation speed. Each half step adds seven
/// to the simulated 100 MHz bus ratio, starting at 36 at stock.
#[must_use]
pub fn ghz(clock: f32) -> f64 {
    STOCK_GHZ + (f64::from(clock) - 1.0) * 2.0 * STEP_GHZ
}

fn rise(clock: f32) -> f64 {
    RISE_C * f64::from(clock).powi(2)
}

fn pot(g: f64) -> f64 {
    ICE_C + (AIR_C - ICE_C) / (1.0 + g / HALF_G)
}

/// Invert the cooling curve. The die must stay strictly below the cutoff.
/// None means that even 64 fresh pellets cannot sustain this request.
#[must_use]
pub fn needed_g(clock: f32) -> Option<f64> {
    let room = TRIP_C - ICE_C - rise(clock);
    if room <= 0.0 {
        return None;
    }
    let mass = (HALF_G * ((AIR_C - ICE_C) / room - 1.0)).max(0.0);
    (mass < capacity()).then_some(mass)
}

#[expect(clippy::cast_precision_loss, reason = "the pool holds at most 64 pellets")]
fn capacity() -> f64 {
    fog::FULL as f64 * fog::PELLET_G
}

/// Use this same reading for status, headers, links and rendering.
/// The requested multiplier stays in the page context, including on a trip.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub requested: f32,
    /// Zero on a trip. A stopped chip has no effective clock.
    pub effective: f32,
    pub grams: f64,
    /// Boundary for the original request. Compare before rounding.
    pub needed_g: Option<f64>,
    /// Temperature at the effective speed or the exact cutoff on a trip.
    pub temp_c: f64,
    pub state: &'static str,
}

impl Reading {
    #[must_use]
    pub fn tripped(self) -> bool {
        self.effective == 0.0
    }

    #[must_use]
    pub fn stock(self) -> bool {
        (self.effective - 1.0).abs() < f32::EPSILON
    }

    /// Display a sufficient tenth of a gram, never rounding below the line.
    #[must_use]
    pub fn minimum_g(self) -> Option<f64> {
        self.needed_g.map(sufficient)
    }
}

fn sufficient(g: f64) -> f64 {
    if g > 0.0 { ((g * 10.0).floor() + 1.0) / 10.0 } else { 0.0 }
}

/// Allow a requested fine adjustment if safe, otherwise find the highest
/// safe key. An empty pot or an impossible request trips instead.
#[must_use]
pub fn read(clock: f32, grams: f64) -> Reading {
    let requested = if clock.is_finite() && clock > 0.0 { clock.clamp(0.5, KEY_LIMIT) } else { 1.0 };
    let grams = if grams.is_finite() && grams > 0.0 { grams.min(capacity()) } else { 0.0 };
    let needed_g = needed_g(requested);
    let safe = |g: f64| g == 0.0 || grams > g;
    let effective = if needed_g.is_some_and(safe) {
        requested
    } else if grams == 0.0 || needed_g.is_none() {
        0.0
    } else {
        STEPS.into_iter().rev().find(|&c| c < requested && self::needed_g(c).is_some_and(safe)).unwrap_or(1.0)
    };
    let temp = pot(grams) + rise(effective);
    // Reserve the literal 90.0 reading for the cutout. Never display -0.0.
    let temp_c = if effective == 0.0 {
        TRIP_C
    } else if temp.abs() < 0.05 {
        0.0
    } else {
        ((temp * 10.0).round() / 10.0).min(TRIP_C - 0.1)
    };
    let state = if effective == 0.0 {
        "tripped"
    } else if effective < requested {
        "step-down"
    } else if needed_g.is_some_and(|g| g > 0.0) {
        "overclocked"
    } else if temp_c < 0.0 {
        "frosted"
    } else {
        "nominal"
    };
    Reading { requested, effective, grams, needed_g, temp_c, state }
}

#[must_use]
pub fn body_attrs(r: Reading) -> String {
    if r.tripped() {
        return r#" class="oc-trip""#.into();
    }
    if r.stock() {
        return String::new();
    }
    let heat = if r.effective >= 2.5 {
        " oc-hot"
    } else if r.effective >= 2.0 {
        " oc-warm"
    } else {
        ""
    };
    format!(" class=\"oc{heat}\" style=\"--clock:{:.2}\"", r.effective)
}

/// First millisecond at which the pot can no longer hold this speed.
/// Pass the unrounded threshold from [`needed_g`]. Returns zero for a
/// dry-air speed or a pot that is already short of ice.
#[must_use]
pub fn hold_ms(pool: &Pool, need: f64) -> u64 {
    if need <= 0.0 {
        return 0;
    }
    let (mut lo, mut hi) = (0, pool.gone_in_ms());
    while lo < hi {
        let mid = lo.midpoint(hi);
        let g = pool.ages_ms.iter().map(|age| fog::pellet_g(age.saturating_add(mid))).sum::<f64>();
        if g > need { lo = mid + 1 } else { hi = mid }
    }
    lo
}

fn hint(c: f32) -> String {
    let up = next(c);
    let speed = ghz(up);
    match needed_g(up) {
        None => format!("{speed:.2} GHz always trips"),
        Some(g) if g > 0.0 => format!("{speed:.2} GHz needs {:.1} g", sufficient(g)),
        _ => format!("{speed:.2} GHz runs dry"),
    }
}

fn hold_text(c: f32, ms: u64) -> String {
    let sec = ms.div_ceil(1000);
    format!("{}:{:02} to {:.2} GHz", sec / 60, sec % 60, ghz(lower(c)))
}

fn lower(c: f32) -> f32 {
    STEPS.into_iter().rev().find(|&v| v < c).unwrap_or(1.0)
}

fn speed_label(c: f32) -> String {
    format!("{:.2} GHz", ghz(c))
}

fn href(here: &str, c: f32) -> String {
    let join = if here.contains('?') { '&' } else { '?' };
    let key = label(c);
    escape(&format!("{here}{join}clock={}", key.trim_end_matches('×')))
}

fn ratio(r: Reading, c: f32) -> String {
    if c < r.requested { format!("{} → {}", label(r.requested), label(c)) } else { format!("{} page", label(c)) }
}

// The browser advances this finite list using actual elapsed time. The
// physics, copy and thresholds stay here. Start at the request so a new
// pellet in another window can restore a faster key without a reload.
fn plan(r: Reading, pool: &Pool) -> String {
    let mut c = r.requested;
    let mut rows = Vec::new();
    loop {
        let need = needed_g(c).unwrap_or_default();
        rows.push(json!({
            "c": c, "rise": rise(c), "until": hold_ms(pool,need), "ratio": ratio(r,c),
            "speed": speed_label(c), "dry": dry_cpu(c), "held": label(c), "short": c < r.requested, "need": need, "next": label(next(c)),
            "hint": hint(c), "down": speed_label(lower(c)),
            "dryTrip": read(next(c), 0.0).tripped(), "alwaysTrip": needed_g(next(c)).is_none()
        }));
        if need <= 0.0 {
            break;
        }
        c = lower(c);
    }
    let config = json!({"asked":label(r.requested),"target":r.needed_g,"steps":rows,"air":AIR_C,"ice":ICE_C,"half":HALF_G,"limit":TRIP_C,"full":fog::FULL,"trial":needed_g(3.0)});
    // Only numeric constants and labels above, no caller-provided text or paths.
    let attr = if r.grams > 0.0 { "pot" } else { "ready" };
    format!(" data-{attr}='{config}'")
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

// A deposit starts on the rim of the cold pot. The branches stay clear
// of the numerals and recede as the metal warms.
const RIME: &str = r##"<svg class="cpu-rime" viewBox="0 0 102 82" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-linecap="round">
<defs><g id="fin" stroke-width=".78"><path d="M0 0L29-16M4-2l3-8m-1 7l7-1m-4-1l4-9m-2 8l11-1m-8-1l4-10m-1 9l8-.5m-4-2l2-6m0 4h5M4-7l-1-3m8 1v-4m-1 8l4 2m4-7l3-4m-5 7l4 2"/>
<path stroke-width=".4" d="M2-2l2-9m3 7l5-9m-2 7l4-2m2-5l1-5m1 6l2-4m-2 8l9-2m-6-1l7-2"/></g>
<g id="rim"><use href="#fin" transform="rotate(90)"/><use href="#fin" transform="rotate(47) scale(.8)"/><use href="#fin" transform="rotate(114) scale(.5)"/><use href="#fin" transform="rotate(65) scale(.45)"/></g></defs>
<use href="#rim" x="1" y="1"/><use href="#rim" transform="translate(17 0) scale(.63)"/><use href="#rim" transform="translate(32 0) scale(.4)"/>
<use href="#rim" transform="translate(1 31) scale(.46)"/><use href="#rim" transform="translate(0 57) rotate(-16) scale(.74)"/>
<use href="#rim" transform="translate(0 81) rotate(-87) scale(1.3)"/><use href="#rim" transform="translate(21 82) scale(.7 -.7)"/>
<use href="#rim" transform="translate(48 82) scale(.46 -.46)"/><use href="#rim" transform="translate(67 82) scale(.32 -.32)"/></svg>"##;

fn level(grams: f64) -> f64 {
    grams / (grams + HALF_G)
}

fn cooling_strength(grams: f64) -> f64 {
    (level(grams) * 3.0).min(1.0)
}

fn skin(r: Reading) -> String {
    let fill = level(r.grams);
    // Decorative frost tracks the cooling supplied by the pot. The band
    // and the number still follow the actual die temperature.
    let frost = cooling_strength(r.grams);
    let need = needed_g(r.effective).unwrap_or(0.0);
    let mark = level(need);
    let heat = if r.temp_c < 0.0 { r.temp_c / ICE_C } else { r.temp_c / TRIP_C };
    let band = if r.temp_c < 0.0 {
        "cold"
    } else if r.temp_c >= 80.0 {
        "hot"
    } else if r.temp_c >= 60.0 {
        "warm"
    } else {
        "normal"
    };
    format!(
        r#"data-band="{band}" style="--frost:{frost:.3};--fill:{:.3}%;--mark:{:.3}%;--heat:{:.3}%""#,
        fill * 100.0,
        mark * 100.0,
        heat * 100.0
    )
}

fn key_title(r: Reading) -> String {
    let up = next(r.effective);
    let warning = if read(up, r.grams).tripped() { "Thermal trip. " } else { "" };
    format!("Overclock + to {}. {warning}{}.", label(up), hint(r.effective))
}

fn dry_hint(c: f32, grams: f64) -> String {
    if c < 2.5 {
        let metal = pot(grams);
        let metal = if metal.abs() < 0.05 { 0.0 } else { metal };
        format!("Pot at {metal:.1} °C")
    } else {
        format!("{TRIP_C:.0} °C trip limit")
    }
}

fn shortfall(r: Reading) -> Option<String> {
    if let crate::processor::Short::By(g) = crate::processor::short(r.requested, r.grams) { Some(format!("{g:.1} g short")) } else { None }
}

fn dry_cpu(c: f32) -> String {
    let dry = read(c, 0.0);
    if dry.tripped() { "Trips".into() } else { format!("{:.1} °C", dry.temp_c) }
}

// A second face of the same instrument, next to the pellet button.
// Compare the same running speed with and without ice. Nothing here
// assumes a previous visit, a previous temperature or a private pot.
pub(crate) fn cooling(r: Reading) -> String {
    if r.tripped() || r.grams <= 0.0 {
        return String::new();
    }
    let drop = cooling_strength(r.grams);
    let dry = dry_cpu(r.effective);
    let now = r.temp_c;
    let held = label(r.effective);
    let miss = if let Some(gap) = shortfall(r) {
        format!(r#"<div class="cool-miss">Asked {} · Holding {held} · <b>{gap}</b></div>"#, label(r.requested))
    } else {
        r#"<div class="cool-miss" hidden></div>"#.to_string()
    };
    format!(
        r##"<div class="cool-strip" style="--drop:{drop:.3}">
<div class="cool-read">{FAN}<div>CPU<b class="cool-rate">{held}</b></div>
<div>Dry<b class="cool-dry">{dry}</b></div>
<svg class="cool-path" aria-hidden="true" focusable="false" viewBox="0 0 200 26" preserveAspectRatio="none">
<defs><linearGradient id="cpu-drop"><stop stop-color="#ffcc89"/><stop offset=".64" stop-color="#94edff"/></linearGradient></defs>
<path d="M2 4H43C82 4 72 22 123 22H198"/></svg>
<div>On ice<b class="cool-now">{now:.1} °C</b></div></div>{miss}</div>"##
    )
}

fn charge(r: Reading, pool: &Pool, here: &str) -> String {
    let c = r.effective;
    let (lock, button) = if pool.is_full() { (" disabled", "Pot full") } else { ("", "Add 10 g") };
    let time = hold_ms(pool, needed_g(c).unwrap_or_default());
    let hold = if time > 0 {
        hold_text(c, time)
    } else if r.state == "step-down" {
        format!("Holding {}", label(c))
    } else {
        dry_hint(c, r.grams)
    };
    let grams = if r.grams > 0.0 && r.grams < 0.05 { "&lt;0.1".into() } else { format!("{:.1}", r.grams) };
    let goal = level(r.needed_g.unwrap_or_default()) * 100.0;
    let mark = if time == 0 { " hidden" } else { "" };
    // A fresh pellet can restore the requested speed.
    let back = href(here, r.requested);
    let hint = if let Some(gap) = shortfall(r) { format!("{gap} for {}", label(r.requested)) } else { hint(c) };
    format!(
        r#"<div class="cpu-pot">
<div class="cpu-ice"><div>Dry ice <b>{grams} g</b></div>
<div class="cpu-sight" aria-hidden="true" style="--goal:{goal:.3}%"><i></i><em{mark}></em></div></div>
<div class="cpu-notes"><b class="cpu-hold">{hold}</b><span class="cpu-hint">{hint}</span></div>
<form class="cpu-feed" method="post" action="/fog"><input type="hidden" name="back" value="{back}"><button type="submit"{lock} title="Drop one dry ice pellet into the shared pot">{button}</button></form>
</div>"#
    )
}

// After a step down, a slower speed can still qualify in its own right.
fn receipt_link(c: f32) -> String {
    if !needed_g(c).is_some_and(|g| g > 0.0) {
        return String::new();
    }
    let clock = crate::processor::asked(c);
    let speed = speed_label(c);
    format!(
        r#"<a class="cpu-receipt" href="/receipt?clock={clock}" rel="nofollow" aria-label="Receipt for {speed}" title="Signed receipt for {speed}"><svg aria-hidden="true" viewBox="0 0 16 18" width="16" height="18" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"><path d="M2 16V2h12v14l-3-2-3 2-3-2zM5 6h6M5 9h4"/></svg>Receipt</a>"#
    )
}

fn trip_panel(r: Reading, here: &str) -> String {
    let target = label(r.requested);
    let back = escape(here);
    if let Some(g) = r.minimum_g().filter(|_| crate::world::SITE.presence) {
        return format!(
            r#"<div class="cpu cpu-trip cpu-jump" role="group" aria-label="Simulated page processor at shutdown" data-need="{g:.1}" data-target="{:.2}" data-retry="{COOL_S}">
<button class="cpu-ask" type="button" disabled aria-describedby="cpu-report">{FAN}<span><b>Ask for a jump</b><span>{g:.1} g needed</span></span></button>
<span class="cpu-spec"><b>CPU OFF · {target}</b><span>Trip at {TRIP_C:.0} °C</span></span>
<a class="cpu-reset" href="{back}" rel="nofollow">Restart at stock</a>
<div class="cpu-wait"><span id="cpu-report" role="status">You can add dry ice below.</span><span class="cpu-tick" aria-hidden="true"></span></div>
</div>"#,
            r.requested
        );
    }
    format!(
        r#"<div class="cpu cpu-trip" role="group" aria-label="Simulated page processor at shutdown">
{FAN}<span class="cpu-spec"><b>CPU OFF</b><span>Thermal trip</span></span>
<span class="cpu-rate"><b>{target} · {TRIP_C:.0} °C</b><span>At shutdown</span></span>
<a class="cpu-reset" href="{back}" rel="nofollow">Restart at stock</a>
</div>"#
    )
}

/// Render with the same pool that supplied the reading. The clock-free
/// relative address keeps the latch history and edition on every key.
#[must_use]
pub fn control(r: Reading, pool: &Pool, here: &str) -> String {
    if r.tripped() {
        return trip_panel(r, here);
    }
    let c = r.effective;
    let back = escape(here);
    let up = href(here, next(c));
    let hint = key_title(r);
    let speed = speed_label(c);
    let temp = r.temp_c;
    let skin = skin(r);
    let data = plan(r, pool);
    let frost = if r.grams > 0.0 { RIME } else { "" };
    if r.stock() {
        let speed = if r.grams > 0.0 { format!("<i>{speed}</i>") } else { speed };
        return format!(
            r#"<a class="cpu-up cpu-idle" {skin}{data} href="{up}" rel="nofollow" title="Simulated CPU. {hint}">{FAN}{frost}<b>CPU</b> {speed} <span>{temp:.1} °C</span><strong>Overclock +</strong></a>"#
        );
    }
    let ratio = ratio(r, c);
    let charge = charge(r, pool, here);
    let receipt = receipt_link(c);
    let state = r.state;
    format!(
        r#"<div class="cpu cpu-live" data-mode="{state}" {skin}{data} role="group" aria-label="Simulated page processor">
<div class="cpu-top">
<div class="cpu-hub">{FAN}{frost}</div>
<span class="cpu-rate"><b>{speed}</b><span>{ratio}</span></span>
<span class="cpu-temp"><b>{temp:.1} °C</b><span aria-hidden="true"><i></i></span></span>
<span class="cpu-actions"><a class="cpu-reset" href="{back}" rel="nofollow" title="Restore stock clock">stock</a>{receipt}<a class="cpu-up" href="{up}" rel="nofollow" title="{hint}" aria-label="{hint}">Overclock +</a></span>
</div>{charge}
</div>"#
    )
}

/// The chip trips at the limit, before it reaches the hypothetical equilibrium.
#[must_use]
pub fn shutdown(r: Reading) -> [String; 2] {
    let mut what = format!("Thermal trip. The simulated page CPU cut out at {TRIP_C:.0} °C. Its fan has requested a transfer.");
    let target = speed_label(r.requested);
    match r.minimum_g() {
        Some(g) => {
            let _ = write!(what, " {target} needs {g:.1} g of dry ice.");
        }
        None => {
            let _ = write!(what, " Even a full pot of dry ice cannot hold {target}.");
        }
    }
    let then = if r.needed_g.is_some() && crate::world::SITE.presence {
        let duration = crate::presence::flown(crate::presence::JUMP_LASTS_MS);
        format!(
            "Ask for a jump and the fan will check for ice every {COOL_S} seconds for up to {duration}. You can also add a 10 g pellet yourself."
        )
    } else {
        format!("The page asks for {COOL_S} seconds to cool. Restart at stock to run it again.")
    };
    [what, then]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(n: usize) -> Pool {
        Pool { ages_ms: vec![0; n] }
    }

    #[test]
    fn the_dial_and_custom_urls() {
        for value in [None, Some("fast"), Some("NaN"), Some("-inf"), Some("inf")] {
            assert_eq!(parse(value), 1.0);
        }
        assert_eq!(parse(Some("1.5×")), 1.5);
        assert_eq!(parse(Some(" 2x ")), 2.0);
        assert_eq!(parse(Some("0")), 0.5);
        assert_eq!(parse(Some("9")), 4.5);
        assert_eq!(label(parse(Some("2.252"))), "2.25×");
        assert_eq!(next(2.25), 2.5);
        for pair in STEPS.windows(2) {
            assert_eq!(next(pair[0]), pair[1]);
        }
        assert_eq!(next(4.5), 4.5);
        assert!(read(0.0, 0.0).stock());
    }

    #[test]
    fn the_thermal_fuse_opens_at_ninety() {
        let temps = STEPS.map(|c| read(c, 0.0).temp_c);
        assert_eq!(temps, [36.0, 48.5, 66.0, 88.5, 90.0, 90.0, 90.0, 90.0]);
        assert_eq!(
            STEPS.map(speed_label),
            ["3.60 GHz", "4.30 GHz", "5.00 GHz", "5.70 GHz", "6.40 GHz", "7.10 GHz", "7.80 GHz", "8.50 GHz"]
        );
        assert_eq!(read(3.0, 0.0).state, "tripped");
        assert_eq!(read(4.0, 640.0).state, "overclocked");
        assert_eq!(read(4.5, 640.0).state, "tripped");
        assert_eq!(read(4.5, 640.0).needed_g, None);
        assert_eq!(read(3.0, 10.0).state, "step-down");
        assert_eq!(read(1.0, 20.0).state, "frosted");
        assert_eq!(read(1.0, 10.0).state, "nominal");
        assert_eq!(read(1.5, 640.0).temp_c, -50.6);
    }

    #[test]
    fn a_fine_clock_held_by_ice_is_overclocked_even_below_zero() {
        assert_eq!(read(2.52, 10.0).state, "nominal");
        for r in [read(2.6, 10.0), read(2.53, 640.0)] {
            assert_eq!(r.state, "overclocked");
            assert!(crate::processor::headers(r).contains(&("x-clock-state", "overclocked".to_string())));
            assert!(crate::receipt::earned(r).is_ok());
        }
        assert!(skin(read(2.53, 640.0)).contains(r#"data-band="cold""#));
        assert_eq!(read(2.6, 1.0).state, "step-down");
        assert_eq!(read(2.6, 0.0).state, "tripped");
    }

    #[test]
    fn the_inverse_curve_agrees_on_both_sides_of_every_cut() {
        for (c, display) in [(3.0, 11.6), (3.5, 44.6), (4.0, 395.3)] {
            let g = needed_g(c).unwrap();
            assert!((pot(g) + rise(c) - TRIP_C).abs() < 1e-10);
            assert_eq!(read(c, g).effective, c - 0.5);
            assert_eq!(read(c, g - 1e-7).effective, c - 0.5);
            assert_eq!(read(c, g + 1e-7).effective, c);
            assert_eq!(read(c, g).minimum_g(), Some(display));
            assert_eq!(read(c, display).effective, c);
            assert!(read(c, g + 1e-7).temp_c < TRIP_C);
        }
    }

    #[test]
    fn a_burst_and_the_first_two_steps() {
        assert_eq!(read(3.0, 10.0).effective, 2.5);
        assert_eq!(read(3.0, 20.0).effective, 3.0);
        assert_eq!(read(3.5, 50.0).effective, 3.5);
        assert_eq!(read(4.0, 160.0).effective, 3.5);
        assert_eq!(read(4.0, 390.0).effective, 3.5);
        assert_eq!(read(4.0, 400.0).effective, 4.0);
        assert!((175_000..181_000).contains(&hold_ms(&fresh(64), needed_g(4.0).unwrap())));
        for (mass, c) in [(640.0, 4.0), (90.0, 3.5), (15.0, 3.0), (0.000_001, 2.5), (0.0, 0.0)] {
            assert_eq!(read(4.0, mass).effective, c);
        }
    }

    #[test]
    fn mixed_age_timer_is_first_unsafe_millisecond() {
        let pool = Pool { ages_ms: vec![0, 54_000, 120_000, 345_000, 800_000, 1_199_999] };
        let grams = |t| pool.ages_ms.iter().map(|&a| fog::pellet_g(a + t)).sum();
        let end = hold_ms(&pool, needed_g(3.0).unwrap());
        assert_eq!(read(3.0, grams(end - 1)).effective, 3.0);
        assert_eq!(read(3.0, grams(end)).effective, 2.5);
        assert_eq!(hold_ms(&pool, 0.0), 0);
        let p = plan(read(4.0, pool.grams()), &pool);
        assert!(p.contains(&format!(r#""until":{end}"#)));
    }

    #[test]
    fn only_safe_clocks_run_and_more_ice_never_slows_a_live_clock() {
        for i in 5_u16..=45 {
            let c = f32::from(i) / 10.0;
            let mut last = 0.0;
            for grams in 0..=640 {
                let r = read(c, f64::from(grams));
                assert!(r.effective <= c && r.effective >= last);
                assert!(r.temp_c >= ICE_C && r.temp_c <= TRIP_C);
                if !r.tripped() {
                    assert!(pot(r.grams) + rise(r.effective) < TRIP_C);
                }
                last = r.effective;
            }
        }
    }

    #[test]
    fn frost_follows_the_displayed_temperature() {
        for (clock, grams) in [(1.0, 18.41), (1.5, 30.34)] {
            let r = read(clock, grams);
            assert!(pot(grams) + rise(clock) < 0.0);
            assert_eq!(r.temp_c, 0.0);
            assert_eq!(r.state, "nominal");
            assert!(skin(r).contains(r#"data-band="normal""#));
            assert_eq!(read(clock, grams + 0.1).state, "frosted");
        }
    }

    #[test]
    fn the_feed_retries_the_request_while_the_page_runs_at_the_safe_step() {
        let pool = fresh(6);
        let r = read(4.0, pool.grams());
        assert_eq!(body_attrs(r), r#" class="oc oc-hot" style="--clock:3.50""#);
        let s = control(r, &pool, "/bit?h=Ss&theme=2001");
        assert!(s.contains("4.0× → 3.5×") && s.contains("7.10 GHz"));
        assert!(s.contains("href=\"/bit?h=Ss&amp;theme=2001&amp;clock=4.0\""));
        assert!(s.contains("value=\"/bit?h=Ss&amp;theme=2001&amp;clock=4.0\""));
        assert!(s.contains("href=\"/bit?h=Ss&amp;theme=2001\""));
        assert!(s.contains("data-pot=") && s.contains("395.3 g"));
        assert!(!control(r, &pool, "/x?foo=<i>").contains("foo=<i>"));
        assert!(control(read(4.0, 640.0), &fresh(64), "/").contains("Pot full"));
    }

    #[test]
    fn open_windows_keep_the_steps_they_can_gain() {
        let ready = plan(read(1.0, 0.0), &fresh(0));
        assert!(ready.starts_with(" data-ready="));
        let pool = fresh(1);
        let attr = plan(read(3.0, pool.grams()), &pool);
        let cfg: serde_json::Value = serde_json::from_str(attr.split('\'').nth(1).unwrap()).unwrap();
        let rows = &cfg["steps"];
        assert_eq!(rows[0]["c"], 3.0);
        assert_eq!(rows[0]["need"], cfg["trial"]);
        assert_eq!(rows[0]["until"], 0);
        assert_eq!(rows[1]["c"], 2.5);
        assert_eq!(rows[1]["need"], 0.0);
    }

    #[test]
    fn both_ends_of_the_pellet_line_compare_the_same_clock() {
        assert_eq!(cooling(read(1.0, 0.0)), "");
        assert_eq!(cooling(read(4.5, 10.0)), "");
        let stock = cooling(read(1.0, 10.0));
        assert!(stock.contains("36.0 °C") && stock.contains("12.8 °C"));
        let cold = cooling(read(3.0, 20.0));
        assert!(cold.contains("Trips") && cold.contains("78.0 °C") && !cold.contains("short"));
        let miss = read(3.0, 10.0);
        let face = cooling(miss);
        assert!(face.contains("88.5 °C") && face.contains("65.3 °C"));
        assert!(face.contains("Asked 3.0× · Holding 2.5×") && face.contains("1.6 g short"));
        let panel = control(miss, &fresh(1), "/");
        assert!(panel.contains("Holding 2.5×") && panel.contains("1.6 g short for 3.0×"));
    }

    #[test]
    fn the_gap_is_to_the_request_even_several_steps_down() {
        let r = read(4.0, 10.0);
        assert!(cooling(r).contains("385.3 g short"));
        let s = control(r, &fresh(1), "/");
        assert!(s.contains("385.3 g short for 4.0×") && s.contains("Holding 2.5×"));
        let edge = needed_g(3.0).unwrap();
        assert_eq!(shortfall(read(3.0, edge)).as_deref(), Some("0.1 g short"));
        assert_eq!(shortfall(read(3.0, edge + 1e-7)), None);
    }

    #[test]
    fn a_receipt_is_for_the_speed_the_ice_is_holding() {
        for (asked, pellets, expected) in [
            (1.0, 6, None),
            (2.52, 6, None),
            (2.53, 1, Some("2.53")),
            (3.0, 0, None),
            (3.0, 1, None),
            (3.0, 2, Some("3")),
            (4.0, 6, Some("3.5")),
            (4.0, 64, Some("4")),
            (4.03, 64, Some("4.03")),
            (4.5, 64, None),
        ] {
            let pool = fresh(pellets);
            let r = read(asked, pool.grams());
            let s = control(r, &pool, "/bit?h=Ss&theme=2001");
            assert_eq!(s.matches("/receipt").count(), usize::from(expected.is_some()), "{asked} on {pellets}");
            if let Some(c) = expected {
                assert!(s.contains(&format!(r#"href="/receipt?clock={c}""#)));
                assert!(s.contains(&format!(r#"aria-label="Receipt for {}""#, speed_label(r.effective))));
            }
        }
    }

    #[test]
    fn a_trip_offers_a_jump_only_if_ice_can_help() {
        for r in [read(3.0, 0.0), read(4.5, 640.0)] {
            let s = control(r, &fresh(64), "/?h=Ss&theme=2001");
            assert!(s.contains("CPU OFF") && s.contains("90 °C"));
            assert!(s.contains("href=\"/?h=Ss&amp;theme=2001\""));
            assert!(!s.contains("cpu-up") && !s.contains("<form") && !s.contains("data-pot"));
            let can_ask = crate::world::SITE.presence && r.minimum_g().is_some();
            assert_eq!(s.contains("Ask for a jump"), can_ask);
            assert_eq!(s.contains(r#"data-need="11.6" data-target="3.00" data-retry="20""#), can_ask);
            assert!(shutdown(r)[0].contains("90 °C"));
            assert_eq!(body_attrs(r), r#" class="oc-trip""#);
        }
        assert!(shutdown(read(4.5, 640.0))[0].contains("cannot hold"));
        assert!(shutdown(read(3.0, 0.0))[0].contains("11.6 g"));
    }

    #[test]
    fn stock_stays_small_even_when_frozen() {
        let r = read(1.0, 0.0);
        assert_eq!(body_attrs(r), "");
        let idle = control(r, &fresh(0), "/");
        assert!(idle.contains("cpu-idle") && idle.contains("36.0 °C") && idle.contains("/?clock=1.5"));
        assert!(!idle.contains("cpu-feed") && !idle.contains("data-pot"));
        let cold = control(read(1.0, 30.0), &fresh(3), "/");
        assert!(cold.contains("cpu-idle") && cold.contains("data-pot") && cold.contains("-12.2 °C"));
        let dry = control(read(2.5, fresh(0).grams()), &fresh(0), "/");
        assert!(!dry.contains("-0.0 g"));
        assert!(dry.contains("Thermal trip") && dry.contains("6.40 GHz needs 11.6 g"));
        assert!(control(read(0.5, 0.0), &fresh(0), "/").contains("cpu-reset"));
    }
}
