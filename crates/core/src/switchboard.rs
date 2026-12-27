//! Switchboard. A set of faces for the same readings as the page controls.
//! All snapshots work on their own. When ice is present the existing fog
//! clock advances the needles, telltales, pellet rack and countdown together.

use crate::clock::{self, Reading};
use crate::fog::{FULL, Pool};
use crate::latch::{Latch, Level, Run};
use std::fmt::Write as _;

// Only phrasing content here: the lamp is a paragraph, also used by the globe.
pub(super) fn rail(id: &str, name: &str, legend: &str) -> String {
    let [id, name, legend] = [id, name, legend].map(crate::html::escape);
    format!(r#"<b class="sb-rail"><i aria-hidden="true">{id}</i>{name}<small>{legend}</small></b>"#)
}

pub(super) fn memory(l: &Latch) -> String {
    let mut out = rail("02", "Memory", "NOR latch");
    out.push_str(r#"<b class="sb-lines">"#);
    for (name, value) in [
        ("Set", if l.set { "down" } else { "up" }),
        ("Reset", if l.reset { "down" } else { "up" }),
        ("Q", l.q.digit()),
        ("not-Q", l.not_q.digit()),
    ] {
        _ = write!(out, r#"<i>{name} <strong data-level="{value}">{value}</strong></i>"#);
    }
    out.push_str("</b>");
    out
}

// Four rows of sixteen slots, in reading order. Fill is occupancy, never mass.
// The last pellet sets the time, rounded up to keep 00:00 for an empty pot.
pub(super) fn tank(pool: &Pool) -> String {
    let mut out = rail("03", "Dry ice", "Shared pot");
    let n = pool.pellets();
    let seconds = pool.gone_in_ms().div_ceil(1000);
    let time = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    _ = write!(
        out,
        r#"<div class="sb-tank"><div>Pellets <b class="sb-count">{n} / {FULL}</b><div class="sb-rack" aria-hidden="true" style="--slots:{n}"><i></i><i></i><i></i><i></i></div></div>
<div>Clear in <small>mm:ss</small><div class="sb-time"><b class="sb-text">{time}</b><div class="sb-glass" aria-hidden="true">"#
    );
    for digit in time.chars() {
        if digit == ':' {
            out.push_str("<b>:</b>");
        } else {
            _ = write!(out, r#"<i data-d="{digit}"><i></i><i></i><i></i><i></i><i></i><i></i><i></i></i>"#);
        }
    }
    out.push_str("</div></div></div></div>");
    out
}

pub(super) fn ceiling(grams: f64) -> f32 {
    clock::STEPS.into_iter().rev().find(|&c| clock::needed_g(c).is_some_and(|g| g == 0.0 || grams > g)).unwrap_or(1.0)
}

// Zero degrees points up. A pair of concentric broken strokes share their
// endpoints with the pointer at both stops. The markings carry no information
// that isn't also set in type.
fn dial(v: f64, marks: &[i32], unit: &str, number: &str, class: &str) -> String {
    let mut out = format!(
        r#"<div class="sb-dial sb-{class}"><svg aria-hidden="true" viewBox="-80 -78 160 130" fill="none">
<circle r="75" cy="0" class="sb-bezel"/>
<path class="sb-rim" d="M-58.89 34A68 68 0 1 1 58.89 34" pathLength="240"/>
<path class="sb-ticks" d="M-51.96 30A60 60 0 1 1 51.96 30" pathLength="240"/>"#
    );
    let angle = (v - f64::from(marks[0])) * 240.0 / f64::from(marks[marks.len() - 1] - marks[0]) - 120.0;
    _ = write!(out, r#"<path class="sb-needle" transform="rotate({angle:.2})" d="M0 -65L3 10H-3Z"/>"#);
    let divisions = f64::from(u8::try_from(marks.len() - 1).unwrap());
    for (i, mark) in (0_u8..).zip(marks) {
        let a = 240.0 * f64::from(i) / divisions - 120.0;
        let (sin, cos) = a.to_radians().sin_cos();
        let (x, y) = (sin * 45.0, 4.0 - cos * 45.0);
        _ = write!(
            out,
            r#"<path transform="rotate({a})" stroke="currentColor" stroke-width="2" d="M0 -54v-10"/><text x="{x:.1}" y="{y:.1}">{mark}</text>"#
        );
    }
    _ = write!(
        out,
        r#"<circle r="6" class="sb-pin"/><circle r="2" fill="currentColor"/></svg>
<div><b>{number}</b> {unit}</div></div>"#
    );
    out
}

// A projection, not a history. Sample the same shrinking pellets at one
// minute intervals, relative to their current combined mass.
fn projection(pool: &Pool) -> String {
    let grams = pool.grams();
    let mut path = String::new();
    let hidden = if grams > 0.0 {
        for minute in 0..=20 {
            let left = pool.after_minutes(minute);
            _ = write!(path, " {} {:.2}", minute * 10, 40.0 * (1.0 - left / grams));
        }
        ""
    } else {
        " hidden"
    };
    format!(
        r#"<div class="sb-forecast"{hidden}>
<div>Ice without a refill<b>Now <strong>{}</strong></b><b>In 5 min <strong>{}</strong></b></div>
<div aria-hidden="true"><svg viewBox="0 -2 200 44" preserveAspectRatio="none"><polyline points="{path}"/></svg>
<div>Now<i>5</i><i>10</i><i>15</i><i>20 min</i></div></div></div>"#,
        crate::fog::mass_label(grams),
        crate::fog::mass_label(pool.after_minutes(5))
    )
}

pub(super) fn drive(r: Reading, pool: &Pool) -> String {
    if r.tripped() {
        return String::new();
    }
    let ghz = clock::ghz(r.effective);
    let speed = dial(ghz, &[0, 2, 4, 6, 8, 10], "GHz", &format!("{ghz:.2}"), "speed");
    let heat = dial(r.temp_c, &[-90, -45, 0, 45, 90], "°C", &format!("{:.1}", r.temp_c), "heat");
    let title = rail("01", "Switchboard", "Simulated CPU");
    let top = ceiling(r.grams);
    let mut out = format!(
        r#"<div class="sb-bay sb-drive">{title}<div class="sb-panel">{speed}{heat}<div class="sb-scale">
<div>Page clock <b class="sb-current">{}</b></div><div>Fastest safe step <b class="sb-max">{}</b></div>
<div class="sb-keys" aria-hidden="true">"#,
        clock::label(r.effective),
        clock::label(top)
    );
    for step in clock::STEPS {
        let need = clock::needed_g(step).map_or_else(|| "never".into(), |g| g.to_string());
        let label = clock::label(step);
        _ = write!(out, r#"<i data-need="{need}" data-key="{label}" data-holds="{}">{step}</i>"#, step <= top);
    }
    out.push_str("</div></div></div>");
    out.push_str(&projection(pool));
    out.push_str("</div>");
    out
}

// Each column is one *recorded* pair after a gate delay. No row is
// invented for a release with no changes or for a switch at power on.
// Break the trace after an unsettled step. X at its end is a verdict,
// not a ninth measurement.
pub(super) fn scope(run: &Run) -> String {
    const WIDTH: usize = 16;
    let mut points = Vec::new();
    let mut new_segment = true;
    for step in &run.steps {
        for sample in &step.trace {
            points.push((new_segment, sample));
            new_segment = false;
        }
        new_segment |= step.flickered;
    }
    let (n, skip) = (points.len(), points.len().saturating_sub(WIDTH));
    let mut out = String::from(r#"<div class="sb-bay sb-scope">"#);
    out.push_str(&rail("04", "Gate delays", &format!("{} of {n} changes", n - skip)));
    for (track, name) in ["Q", "not-Q"].into_iter().enumerate() {
        let mut path = String::new();
        for (i, (start, pair)) in (0..).zip(points.iter().skip(skip)) {
            let y = match if track == 0 { pair.0 } else { pair.1 } {
                Level::Hi => 4,
                Level::Lo => 24,
                Level::X => 14,
            };
            if *start || i == 0 {
                _ = write!(path, "M{} {y}", i * 20);
            } else {
                _ = write!(path, "V{y}");
            }
            _ = write!(path, "h20");
        }
        _ = write!(
            out,
            r#"<div class="sb-track" aria-hidden="true">{name}<svg viewBox="0 0 320 28" preserveAspectRatio="none"><path d="{path}"/></svg><small>1<br>0</small></div>"#
        );
    }
    out.push_str(if n == 0 {
        "<small>No output changes yet.</small>"
    } else {
        "<small>Latest changes, left to right. Midline is X.</small>"
    });
    out.push_str("</div>");
    out
}

/// Occupancy of the whole site, from the same aggregate as the adjacent
/// paragraph. Use no positions, identities, polling or remembered visits.
pub(super) fn lookout(now: &crate::presence::Now) -> String {
    use crate::presence::IN_AIR;
    let total = now.windows();
    let places = now.pages.len();
    let waiting = now.planes;
    let title = rail("05", "Lookout", "Last count");
    let mut out = format!(
        r#"<div class="sb-bay sb-watch" aria-hidden="true">{title}
<div class="sb-counts"><div>Windows<b>{total:02}</b></div><div>Pages<b>{places:02}</b></div>
<div>Planes in the air <strong>{waiting} / {IN_AIR}</strong><div class="sb-flock">"#
    );
    for i in 0..IN_AIR {
        _ = write!(
            out,
            r#"<svg viewBox="0 0 24 24" data-air="{}"><path d="M1 9L23 2L15 22L10 14L5 18V12ZM6 16L10 13L20 5L6 12Z"/></svg>"#,
            i < waiting
        );
    }
    out.push_str("</div></div></div>");
    for (path, n) in &now.pages {
        let label = crate::html::escape(path);
        _ = write!(out, r#"<div class="sb-place"><b>{label}</b><i style="--share:{n}/{total}"></i>{n}</div>"#);
    }
    out.push_str("</div>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fog, latch, presence};

    #[test]
    fn every_lit_key_really_runs_and_equality_is_not_enough() {
        let near = clock::needed_g(3.0).unwrap();
        for grams in [0.0, 5.0, near, near.next_up(), 50.0, 640.0] {
            let top = ceiling(grams);
            for key in clock::STEPS {
                let r = clock::read(key, grams);
                assert_eq!(key <= top, r.effective.to_bits() == key.to_bits());
            }
        }
        let pool = Pool::at(0, &[0, 0, 0]);
        let face = drive(clock::read(3.5, pool.grams()), &pool);
        assert!(face.contains(r#"class="sb-current">3.0×"#) && face.contains("<b>6.40</b> GHz"));
        assert!(face.contains(r#"data-key="3.5×" data-holds="false""#));
        assert_eq!(drive(clock::read(4.5, 0.0), &Pool::default()), "");
    }

    #[test]
    fn forecast_measures_pellet_ages_not_an_average_pellet() {
        let pool = Pool::at(600_000, &[0, 600_000]);
        let report = fog::json(&pool, "");
        let points = report["grams_without_refill_after_minutes_0_to_20"].as_array().unwrap();
        assert_eq!(points.len(), 21);
        assert_eq!(points[0], 11.25);
        assert_eq!(points[5], 4.375);
        assert_eq!(points[20], 0.0);
        assert!(points.windows(2).all(|pair| pair[0].as_f64() >= pair[1].as_f64()));
        assert!(projection(&pool).contains("In 5 min <strong>4.4 g"));
        assert!(fog::control_html(&pool, 1.0, "/").contains("11.3 g of dry ice"));
        assert!(fog::control_text(&pool, "", "/fog", false).contains("4.4 g will remain"));
        assert!(projection(&Pool::default()).contains(" hidden"));
    }

    #[test]
    fn count_slots_and_clear_at_the_last_expiry() {
        for (ms, n, time) in [(0, 64, "20:00"), (1, 64, "20:00"), (60_000, 64, "19:00"), (1_199_999, 64, "00:01"), (1_200_000, 0, "00:00")]
        {
            let face = tank(&Pool::at(ms, &[0; 64]));
            assert!(face.contains(&format!(">{time}</b>")));
            assert!(face.contains(&format!("--slots:{n}")));
            assert_eq!(face.matches("data-d=").count(), 4);
        }
        let mixed = Pool::at(1_200_000, &[0, 10, 800_000]);
        assert!(tank(&mixed).contains(">13:20</b>"));
        assert!(tank(&mixed).contains(">2 / 64</b>"));
    }

    #[test]
    fn switches_and_trace_match_the_simulator() {
        let display = |h: &str| scope(&latch::run(h).unwrap());
        assert!(display("").contains("No output changes"));
        assert_eq!(display("S"), display("Ss"));
        assert!(display("Ss").contains("M0 14h20V4h20"));
        assert!(display("Ss").contains("M0 24h20V24h20"));
        let conflict = latch::run("SR").unwrap();
        assert_eq!(memory(&conflict.latch).matches(r#"data-level="0""#).count(), 2);
        let chase = latch::run("SRB").unwrap();
        assert_eq!(memory(&chase.latch).matches(r#"data-level="X""#).count(), 2);
        assert_eq!(display("SRBS").matches("M220 ").count(), 2);
        let long = display(&"SsRr".repeat(16));
        assert!(long.contains("16 of 64 changes"));
        assert_eq!(long.matches("h20").count(), 32);
    }

    #[test]
    fn lookout_uses_only_the_roll_call() {
        let now = presence::Now { pages: presence::tally(["/", "/", "/bit"].into_iter()), planes: 2, ..Default::default() };
        let html = lookout(&now);
        assert!(html.contains("Windows<b>03</b>") && html.contains("Pages<b>02</b>"));
        assert!(html.contains("--share:2/3") && html.contains("--share:1/3"));
        assert_eq!(html.matches("data-air=").count(), presence::IN_AIR);
        assert_eq!(html.matches(r#"data-air="true""#).count(), 2);
        assert!(!lookout(&presence::Now::default()).contains("--share:"));
        let untrusted = presence::Now { pages: vec![("<script>".into(), 1)], ..Default::default() };
        assert!(!lookout(&untrusted).contains("<script>"));
    }
}
