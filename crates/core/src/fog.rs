//! Dry ice in the page.
//!
//! Anyone can drop a pellet of dry ice into the site. While there is any, fog pours along
//! the bottom of every page, for every visitor, and thins as the ice goes. Nothing about
//! who dropped it is kept: the site remembers only when each pellet went in.
//!
//! The physics is the real kind, simplified. A pellet sublimates across its surface, so
//! its radius shrinks at a steady rate and its mass falls with the cube of what is left.
//! That gives a pellet a finite life, most of its fog early, and a long thin tail.

#![warn(clippy::pedantic)]

use crate::html::escape;
use serde_json::{Value, json};

/// The mass of one pellet when it goes in, in grams.
pub const PELLET_G: f64 = 10.0;
/// How long a pellet lasts.
pub const LIFETIME_MS: u64 = 20 * 60 * 1000;
/// The most pellets the page will hold at once.
pub const FULL: usize = 64;

/// The dry ice in the page right now: how long ago each pellet went in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pool {
    pub ages_ms: Vec<u64>,
}

/// What is left of one pellet of a given age, in grams.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "both values are at most 1,200,000 milliseconds, exactly representable in f64")]
pub fn pellet_g(age_ms: u64) -> f64 {
    if age_ms >= LIFETIME_MS {
        return 0.0;
    }
    let radius = 1.0 - age_ms as f64 / LIFETIME_MS as f64;
    PELLET_G * radius * radius * radius
}

impl Pool {
    /// Pellets that have gone in, from when each went in. Ones that are gone are dropped.
    #[must_use]
    pub fn at(now_ms: u64, dropped_at_ms: &[u64]) -> Pool {
        Pool { ages_ms: dropped_at_ms.iter().map(|at| now_ms.saturating_sub(*at)).filter(|age| *age < LIFETIME_MS).collect() }
    }

    #[must_use]
    pub fn pellets(&self) -> usize {
        self.ages_ms.len()
    }

    #[must_use]
    pub fn grams(&self) -> f64 {
        // Start at positive zero. An empty floating-point sum otherwise prints as -0.0 g.
        self.ages_ms.iter().fold(0.0, |grams, age| grams + pellet_g(*age))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ages_ms.is_empty()
    }

    #[must_use]
    pub fn is_full(&self) -> bool {
        self.ages_ms.len() >= FULL
    }

    /// How long until the last of it is gone.
    #[must_use]
    pub fn gone_in_ms(&self) -> u64 {
        self.ages_ms.iter().map(|age| LIFETIME_MS.saturating_sub(*age)).max().unwrap_or(0)
    }

    pub(super) fn after_minutes(&self, minutes: u64) -> f64 {
        self.ages_ms.iter().fold(0.0, |mass, &age| mass + pellet_g(age.saturating_add(60_000 * minutes)))
    }

    /// How thick the fog is, from 0 (none) to 1 (the page is full). One pellet is a wisp
    /// and it takes a great many to fill the place, so this rises quickly and then slowly.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "the maximum pellet count is exactly 64")]
    pub fn thickness(&self) -> f64 {
        let full = FULL as f64 * PELLET_G;
        (self.grams() / full).clamp(0.0, 1.0).powf(0.45)
    }
}

/// "17 minutes", "a minute", "less than a minute".
fn span(ms: u64) -> String {
    match ms.div_ceil(60_000) {
        0 => "no time at all".to_string(),
        1 => "about a minute".to_string(),
        n => format!("about {n} minutes"),
    }
}

/// One sentence on how much there is and how long it will last.
#[must_use]
pub fn says(pool: &Pool) -> String {
    describe(pool, false)
}

// On the instrument the forecast sits beside this sentence. Give both
// to a tenth of a gram even above 10 g. Keep the short summary elsewhere.
fn describe(pool: &Pool, precise: bool) -> String {
    if pool.is_empty() {
        return "There is no dry ice in this site right now.".to_string();
    }
    let grams = pool.grams();
    let shown = if grams < 0.05 {
        "less than 0.1".to_string()
    } else if precise {
        let s = tenths(grams);
        if grams < 10.0 { s } else { s.trim_end_matches(".0").to_owned() }
    } else if grams < 10.0 {
        format!("{grams:.1}")
    } else {
        format!("{grams:.0}")
    };
    format!(
        "There {} {shown} g of dry ice in this site, in {} {}. The fog will be gone in {}.",
        if grams < 0.05 || shown == "1.0" { "is" } else { "are" },
        pool.pellets(),
        if pool.pellets() == 1 { "pellet" } else { "pellets" },
        span(pool.gone_in_ms())
    )
}

/// The fog itself. It is drawn only while there is dry ice, and it is decoration, so it is
/// hidden from screen readers. Without scripts it is a still haze along the bottom of the
/// window. With them it is a small simulation of a heavy gas (see the `fog` crate): it pours
/// off the line that says how much there is, lands on whatever is below, and pools.
#[must_use]
pub fn layer(pool: &Pool) -> String {
    if pool.is_empty() {
        return String::new();
    }
    let ages: Vec<String> = pool.ages_ms.iter().map(u64::to_string).collect();
    format!(
        "<div class=\"fog\" style=\"--fog:{:.3}\" data-ages=\"{}\" aria-hidden=\"true\"><i></i><i></i><i></i><i></i></div>\n<script type=\"module\" src=\"/static/fog/fog.js?v={}\"></script>\n",
        pool.thickness(),
        ages.join(","),
        env!("SITE_FOG_V")
    )
}

// A full rack and enough ice to hold 3× are independent. The oldest
// pellet frees the next slot, while the last one determines the fog.
fn rack(pool: &Pool) -> String {
    if !pool.is_full() {
        return describe(pool, true);
    }
    let grams = pool.grams();
    let shown = if grams < 0.05 { "less than 0.1".into() } else { tenths(grams) };
    let next = LIFETIME_MS.saturating_sub(pool.ages_ms.iter().copied().max().unwrap_or(0));
    let value = shown.strip_suffix(".0").unwrap_or(&shown);
    format!("All {FULL} pellets are still here. There’s {value}\u{a0}g left between them. Room for another in {}.", span(next))
}

fn invitation(pool: &Pool, requested: f32, back: &str) -> String {
    if requested >= 3.0 || pool.is_empty() {
        return String::new();
    }
    let until = crate::clock::hold_ms(pool, crate::clock::needed_g(3.0).unwrap_or_default());
    if until == 0 {
        return String::new();
    }
    // Keep the page, latch and edition. The pellet form still retries the
    // original request. Only this link changes the multiplier.
    let here = way_back(Some(back));
    let (path, query) = here.split_once('?').unwrap_or((here, ""));
    let mut args: Vec<_> = query.split('&').filter(|s| !s.is_empty() && !s.starts_with("clock=") && !s.starts_with("fresh=")).collect();
    args.push("clock=3");
    let url = escape(&format!("{path}?{}", args.join("&")));
    let minutes = (until + 30_000) / 60_000;
    let time = match minutes {
        0 => "less than half a minute".into(),
        1 => "about a minute".into(),
        n => format!("about {n} minutes"),
    };
    format!(
        r#"<div class="cool-offer" data-until="{until}"><div><strong>Somebody left dry ice in the shared pot.</strong> In dry air, 3× shuts this page down. You’ve got <b>{time}</b>.</div><a href="{url}" rel="nofollow">Try 3×</a></div>"#
    )
}

/// The line a page carries: how much there is, and the button that adds to it. `back` is
/// the page the visitor is sent to afterwards, to stand in what they have done.
#[must_use]
pub fn control_html(pool: &Pool, requested: f32, back: &str) -> String {
    let chip = crate::clock::read(requested, pool.grams());
    let cooling = crate::clock::cooling(chip);
    let drive = crate::switchboard::drive(chip, pool);
    let tank = crate::switchboard::tank(pool);
    let offer = invitation(pool, requested, back);
    let button = if pool.is_full() { String::new() } else { "<button type=\"submit\">Drop a pellet in</button> ".to_string() };
    format!(
        "<form class=\"fog-line\" method=\"post\" action=\"/fog\">{tank}{cooling}{offer}<input type=\"hidden\" name=\"back\" value=\"{}\"><span>{}</span> {button}<a class=\"move quiet\" href=\"/fog\">How</a></form>{drive}",
        escape(back),
        escape(&rack(pool))
    )
}

/// Where a visitor may be sent back to: a page on this site and nowhere else.
#[must_use]
pub fn way_back(asked: Option<&str>) -> &str {
    match asked {
        Some(path) if path.starts_with('/') && !path.starts_with("//") && !path.contains(['\\', '\n', '\r']) => path,
        _ => "/fog",
    }
}

fn tenths(g: f64) -> String {
    format!("{:.1}", (g * 10.0).round() / 10.0)
}

pub(super) fn mass_label(g: f64) -> String {
    if g > 0.0 && g < 0.05 { "less than 0.1 g".into() } else { format!("{} g", tenths(g)) }
}

/// The same line for readers of text. `origin` is the address the visitor used.
#[must_use]
pub fn control_text(pool: &Pool, origin: &str, how: &str, markdown: bool) -> String {
    let drop = if pool.is_full() {
        "It is full.".to_string()
    } else if markdown {
        format!("To drop a pellet in: `curl -X POST {origin}/fog`.")
    } else {
        format!("To drop a pellet in: curl -X POST {origin}/fog")
    };
    let how = if markdown { format!("[How]({how})") } else { format!("How: {how}") };
    let key = crate::clock::label(crate::switchboard::ceiling(pool.grams()));
    let projection = if pool.is_empty() {
        String::new()
    } else {
        format!(" Without a refill, {} will remain in five minutes.", mass_label(pool.after_minutes(5)))
    };
    format!("{}{projection} {drop} {how} Fastest safe processor step now is {key}.", describe(pool, true))
}

/// The numbers, for programs.
#[must_use]
pub fn json(pool: &Pool, origin: &str) -> Value {
    json!({
        "grams": (pool.grams() * 10.0).round() / 10.0,
        "pellets": pool.pellets(),
        "full": pool.is_full(),
        "holds_at_most": FULL,
        "grams_without_refill_after_minutes_0_to_20": (0..=20).map(|m| pool.after_minutes(m)).collect::<Vec<_>>(),
        "fastest_safe_clock_key": crate::switchboard::ceiling(pool.grams()),
        "gone_in_ms": pool.gone_in_ms(),
        "gone_in_seconds": pool.gone_in_ms() / 1000,
        "thickness": (pool.thickness() * 1000.0).round() / 1000.0,
        "pellet": { "grams_when_dropped": PELLET_G, "lasts_seconds": LIFETIME_MS / 1000, "rule": "mass left = 10 g x (1 - age / lifetime) cubed" },
        "drop_a_pellet": { "method": "POST", "url": format!("{origin}/fog") },
        "says": says(pool),
    })
}

/// Why it behaves the way it does, in plain words.
pub const HOW: &str = "Here a pellet starts at 10 grams and lasts 20 minutes. In this model the radius of a sphere shrinks steadily. Its remaining mass falls with the cube of its radius, so half the ice is gone just over four minutes in. Dry ice turns directly into gas. What you see in real fog is water condensing in the cold air. Here the air spills off the page and a little buoy rides the surface. The one-bit lamp powers its lantern.";

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    #[test]
    fn the_ice_makes_the_offer_and_the_oldest_pellet_frees_a_slot() {
        let mut pot = Pool { ages_ms: vec![0; 2] };
        let page = control_html(&pot, 1.5, "/?h=Ss&theme=2001&clock=1.5");
        assert!(page.contains("about 3 minutes"));
        assert!(page.contains(r#"href="/?h=Ss&amp;theme=2001&amp;clock=3""#));
        assert!(!control_html(&pot, 3.0, "/").contains("Try 3×"));
        let hold = crate::clock::hold_ms(&pot, crate::clock::needed_g(3.0).unwrap());
        pot.ages_ms.fill(hold - 1);
        assert!(control_html(&pot, 1.0, "/").contains(r#"data-until="1""#));
        pot.ages_ms.fill(hold);
        assert!(!control_html(&pot, 1.0, "/").contains("Try 3×"));
        pot.ages_ms = vec![15 * MIN; FULL];
        let old = control_html(&pot, 1.0, "/");
        assert!(old.contains("10\u{a0}g left between them. Room for another in about 5 minutes"));
        assert!(!old.contains("Try 3×"));
        pot.ages_ms[0] = 0;
        let mixed = control_html(&pot, 1.0, "/");
        assert!(mixed.contains("Try 3×") && mixed.contains("Room for another in about 5 minutes"));
    }

    #[test]
    fn a_pellet_shrinks_by_the_cube_and_then_it_is_gone() {
        assert_eq!(pellet_g(0), 10.0);
        // Half the lifetime leaves half the radius and an eighth of the mass.
        assert!((pellet_g(10 * MIN) - 1.25).abs() < 1e-9);
        // Half the mass is gone a little after four minutes.
        assert!(pellet_g(4 * MIN) > 5.0 && pellet_g(5 * MIN) < 5.0);
        assert_eq!(pellet_g(20 * MIN), 0.0);
        assert_eq!(pellet_g(21 * MIN), 0.0);
    }

    #[test]
    fn the_pool_forgets_pellets_that_are_gone() {
        let now = 100 * MIN;
        let pool = Pool::at(now, &[now, now - 10 * MIN, now - 20 * MIN, now - 45 * MIN]);
        assert_eq!(pool.pellets(), 2);
        assert_eq!(Pool { ages_ms: vec![u64::MAX] }.gone_in_ms(), 0);
        assert!((pool.grams() - 11.25).abs() < 1e-9);
        assert_eq!(pool.gone_in_ms(), 20 * MIN, "the youngest pellet decides when the fog ends");
        assert!(Pool::at(now, &[]).is_empty() && Pool::at(now, &[now - 20 * MIN]).is_empty());
    }

    #[test]
    fn fog_thickens_fast_at_first_and_never_passes_full() {
        let now = 100 * MIN;
        let of = |n: usize| Pool::at(now, &vec![now; n]).thickness();
        assert_eq!(of(0), 0.0);
        assert!(of(1) > 0.1 && of(1) < 0.2, "one pellet is a wisp: {}", of(1));
        assert!(of(8) > 0.35 && of(8) < 0.45);
        assert!((of(64) - 1.0).abs() < 1e-9);
        assert_eq!(of(200), 1.0);
        assert!(of(2) > of(1) && of(32) > of(16));
        assert!(Pool::at(now, &vec![now; 64]).is_full() && !Pool::at(now, &vec![now; 63]).is_full());
    }

    #[test]
    fn a_dry_pot_reads_positive_zero_in_the_pool_and_on_the_wire() {
        for pool in [Pool::default(), Pool::at(LIFETIME_MS, &[0])] {
            let reading = json(&pool, "https://example.test");
            assert_eq!(reading["grams"].to_string(), "0.0");
            assert_eq!(pool.grams().to_bits(), 0.0_f64.to_bits());
        }
        let wet = Pool::at(10 * MIN, &[0, 10 * MIN]);
        assert_eq!(json(&wet, "https://example.test")["grams"].to_string(), "11.3");
    }

    #[test]
    fn it_says_how_much_and_for_how_long() {
        let now = 100 * MIN;
        assert_eq!(says(&Pool::default()), "There is no dry ice in this site right now.");
        assert_eq!(
            says(&Pool::at(now, &[now])),
            "There are 10 g of dry ice in this site, in 1 pellet. The fog will be gone in about 20 minutes."
        );
        assert_eq!(
            says(&Pool::at(now, &[now, now - 10 * MIN])),
            "There are 11 g of dry ice in this site, in 2 pellets. The fog will be gone in about 20 minutes."
        );
        assert!(says(&Pool::at(now, &[now - 19 * MIN - 30_000])).ends_with("gone in about a minute."));
    }

    #[test]
    fn the_fog_is_only_drawn_while_there_is_ice_and_stays_out_of_the_way() {
        assert_eq!(layer(&Pool::default()), "");
        let pool = Pool::at(1000, &[1000]);
        let l = layer(&pool);
        assert!(l.starts_with("<div class=\"fog\" style=\"--fog:0.1") && l.contains("aria-hidden=\"true\""), "{l}");
        assert!(l.contains("data-ages=\"0\"") && l.contains("<script type=\"module\" src=\"/static/fog/fog.js?v="), "{l}");
        assert!(!layer(&Pool::default()).contains("script"), "no ice, no script");
        let c = control_html(&pool, 1.0, "/");
        assert!(c.contains("method=\"post\" action=\"/fog\"") && c.contains("Drop a pellet in") && c.contains("10 g of dry ice"));
        let full = Pool { ages_ms: vec![0; FULL] };
        assert!(!control_html(&full, 1.0, "/").contains("<button"), "a full page takes no more");
        assert!(c.contains("name=\"back\" value=\"/\""));
        // Nobody is sent anywhere but back into this site.
        assert_eq!(way_back(Some("/?h=Ss")), "/?h=Ss");
        for bad in ["https://evil.example", "//evil.example", "evil", ""] {
            assert_eq!(way_back(Some(bad)), "/fog", "{bad}");
        }
        assert_eq!(way_back(None), "/fog");
        assert!(
            control_text(&pool, "https://example.test", "https://example.test/fog.md", true)
                .contains("`curl -X POST https://example.test/fog`")
        );
        assert_eq!(json(&pool, "https://example.test")["pellets"], 1);
        assert!(HOW.len() < 700);
    }
}
