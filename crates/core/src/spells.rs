//! Cold spells: what the dry ice leaves behind once it has gone.
//!
//! A cold spell is one unbroken stretch with dry ice in the pot. It begins when a pellet goes
//! into a dry pot and ends when the last pellet in it has gone. One line is kept per spell:
//! when it began, when its last pellet went in, how many went in, the most the pot held, and
//! the fastest page served meanwhile. Nothing in a line says who dropped a pellet, who read a
//! page, or how many readers there were.

use crate::doc::{Doc, Line};
use crate::fog::{FULL, LIFETIME_MS, PELLET_G};
use crate::guest;
use serde_json::{Value, json};

/// How many finished spells are listed. The count of all there have been is never bounded.
pub const SHOWN: usize = 48;

/// The fastest page a spell served: its multiplier, its speed, and whether that speed needed
/// the ice. Kept as they were on the day, so a later change to the processor does not rewrite
/// what an old spell did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fastest {
    pub clock: f64,
    pub ghz: f64,
    pub on_ice: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spell {
    /// Its place among all the spells there have been, counting from 1.
    pub number: u64,
    pub began: u64,
    pub last_pellet: u64,
    pub pellets: u64,
    /// The most the pot held during it, in grams.
    pub most_g: f64,
    pub fastest: Option<Fastest>,
}

impl Spell {
    /// When its last pellet has gone, or will have.
    #[must_use]
    pub fn ends(&self) -> u64 {
        self.last_pellet.saturating_add(LIFETIME_MS)
    }

    #[must_use]
    pub fn over(&self, now: u64) -> bool {
        now >= self.ends()
    }

    /// How long it lasted, or has lasted so far.
    #[must_use]
    pub fn lasted_ms(&self, now: u64) -> u64 {
        self.ends().min(now).saturating_sub(self.began)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// When the record began to be kept. Pellets before it left nothing behind.
    pub since: Option<u64>,
    pub now: u64,
    pub under_way: Option<Spell>,
    /// Oldest first, and no more than `SHOWN` of them.
    pub finished: Vec<Spell>,
    /// How many have finished in all, listed here or not.
    pub finished_in_all: u64,
}

impl Record {
    /// From the newest lines as they are stored, newest first. Only the newest can still be
    /// under way: a new line is begun only once the one before it is over.
    #[must_use]
    pub fn from_newest(since: Option<u64>, now: u64, newest_first: &[Spell]) -> Record {
        let under_way = newest_first.first().copied().filter(|s| !s.over(now));
        let mut finished: Vec<Spell> = newest_first.iter().skip(usize::from(under_way.is_some())).copied().collect();
        let finished_in_all = finished.first().map_or(0, |s| s.number);
        finished.truncate(SHOWN);
        finished.reverse();
        Record { since, now, under_way, finished, finished_in_all }
    }
}

const WORDS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// 1247 as "1,247".
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "three pellets", "one pellet", "13 pellets": a word up to twelve, as prose has it.
fn so_many(n: u64, thing: &str) -> String {
    let number = usize::try_from(n).ok().and_then(|i| WORDS.get(i)).map_or_else(|| grouped(n), |w| (*w).to_string());
    format!("{number} {thing}{}", if n == 1 { "" } else { "s" })
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// "24 minutes", "1 hour 5 minutes", "2 days 3 hours": to the nearest minute, and anything
/// shorter than half of one is said to be that.
fn span(ms: u64) -> String {
    if ms < 30_000 {
        return "under a minute".to_string();
    }
    let minutes = (ms + 30_000) / 60_000;
    let (days, hours, mins) = (minutes / 1440, (minutes % 1440) / 60, minutes % 60);
    let part = |n: u64, unit: &str| format!("{n} {unit}{}", if n == 1 { "" } else { "s" });
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(part(days, "day"));
    }
    if hours > 0 {
        parts.push(part(hours, "hour"));
    }
    if mins > 0 && days == 0 {
        parts.push(part(mins, "minute"));
    }
    parts.join(" ")
}

/// Year, month name, day and "04:12" of a moment, in UTC.
fn pieces(ms: u64) -> (String, &'static str, u32, String) {
    let stamp = guest::utc_stamp(ms);
    let mut it = stamp.split(['-', ' ']);
    let year = it.next().unwrap_or("").to_string();
    let month = it.next().and_then(|m| m.parse::<usize>().ok()).and_then(|m| MONTHS.get(m.wrapping_sub(1))).copied().unwrap_or("");
    let day = it.next().and_then(|d| d.parse().ok()).unwrap_or(0);
    (year, month, day, it.next().unwrap_or("").to_string())
}

/// "26 December 2026".
fn day(ms: u64) -> String {
    let (year, month, day, _) = pieces(ms);
    format!("{day} {month} {year}")
}

/// "26 Dec 2026, 04:12 UTC".
fn minute(ms: u64) -> String {
    let (year, month, day, time) = pieces(ms);
    format!("{day} {} {year}, {time} UTC", month.get(..3).unwrap_or(month))
}

/// The fastest page, as a sentence. It says what ran, never that it ran for the whole spell.
fn fastest_sentence(fastest: Option<Fastest>, so_far: bool) -> String {
    match fastest {
        None if so_far => "No page has been served during it yet.".to_string(),
        None => "No page was served during it.".to_string(),
        Some(f) if f.clock <= 1.0 && so_far => "No page served during it has run faster than stock speed.".to_string(),
        Some(f) if f.clock <= 1.0 => "No page served during it ran faster than stock speed.".to_string(),
        Some(f) => format!(
            "The fastest page served during it{} ran at {:.2} GHz{}.",
            if so_far { " so far" } else { "" },
            f.ghz,
            if f.on_ice { ", faster than dry air allows" } else { "" }
        ),
    }
}

/// The same, short enough for one line of the list.
fn fastest_note(fastest: Option<Fastest>, so_far: bool) -> String {
    match fastest {
        None if so_far => "no page served yet".to_string(),
        None => "no page served".to_string(),
        Some(f) if f.clock <= 1.0 => "no page faster than stock".to_string(),
        Some(f) => format!(
            "fastest page{} {:.2} GHz{}",
            if so_far { " so far" } else { "" },
            f.ghz,
            if f.on_ice { ", which needed the ice" } else { "" }
        ),
    }
}

/// The record in a sentence or three: the spell under way if there is one, and otherwise
/// the last one to end.
#[must_use]
pub fn says(r: &Record) -> String {
    if let Some(s) = r.under_way {
        return format!(
            "A cold spell is under way. It began {} ago and {} {} gone in so far. {}",
            // The same count of minutes as the spell's own line gives, so the two never differ.
            span(s.lasted_ms(r.now)),
            so_many(s.pellets, "pellet"),
            if s.pellets == 1 { "has" } else { "have" },
            fastest_sentence(s.fastest, true)
        );
    }
    match r.finished.last() {
        Some(s) => format!(
            "The last cold spell lasted {}. {} went in. {}",
            span(s.lasted_ms(r.now)),
            capital(&so_many(s.pellets, "pellet")),
            fastest_sentence(s.fastest, false)
        ),
        None => "No cold spell has been recorded yet. Drop a pellet in to start the first one.".to_string(),
    }
}

/// When the record began and how much of it is listed, and what it does not hold.
#[must_use]
pub fn about(r: &Record) -> String {
    let since = r.since.map_or_else(String::new, |at| format!("Recorded since {}; earlier pellets left no record. ", day(at)));
    let listed = u64::try_from(r.finished.len()).unwrap_or(u64::MAX);
    let how_many = if r.finished_in_all > listed {
        format!(
            "{} cold spells have ended; these are the last {listed}, oldest first{}. ",
            grouped(r.finished_in_all),
            if r.under_way.is_some() { ", and the one under way" } else { "" }
        )
    } else if listed > 1 {
        "Each line is one spell, oldest first. ".to_string()
    } else {
        String::new()
    };
    format!("{since}{how_many}A line is all that is kept: nothing about who dropped a pellet, or who read a page.")
}

fn one_line(s: &Spell, now: u64, open: bool) -> Line {
    let pellets = format!("{} pellet{}", grouped(s.pellets), if s.pellets == 1 { "" } else { "s" });
    let text = if open {
        format!(
            "Under way since {} · {} so far · {pellets} · {:.1} g at most · {}",
            minute(s.began),
            span(s.lasted_ms(now)),
            s.most_g,
            fastest_note(s.fastest, true)
        )
    } else {
        format!(
            "{} · {} · {pellets} · {:.1} g at most · {}",
            minute(s.began),
            span(s.lasted_ms(now)),
            s.most_g,
            fastest_note(s.fastest, false)
        )
    };
    let mut data = vec![
        ("n", s.number.to_string()),
        ("began", s.began.to_string()),
        ("last", s.last_pellet.to_string()),
        ("ends", s.ends().to_string()),
        ("pellets", s.pellets.to_string()),
        ("most-g", format!("{:.1}", s.most_g)),
    ];
    if let Some(f) = s.fastest {
        data.push(("clock", format!("{:.2}", f.clock)));
        data.push(("ghz", format!("{:.2}", f.ghz)));
        data.push(("ice", u8::from(f.on_ice).to_string()));
    }
    if open {
        data.push(("open", "1".to_string()));
    }
    Line { text, data: data.into_iter().map(|(k, v)| (k.to_string(), v)).collect() }
}

/// The section of the dry-ice page: what the record says, the lines themselves, and what the
/// record is. `None` is a record that could not be read, which is said rather than passed
/// off as an empty one.
#[must_use]
pub fn add_to(doc: Doc, record: Option<&Record>) -> Doc {
    let doc = doc.heading("Cold spells");
    let Some(r) = record else {
        return doc.para("The record of cold spells could not be read just now.");
    };
    let mut lines: Vec<Line> = r.finished.iter().map(|s| one_line(s, r.now, false)).collect();
    lines.extend(r.under_way.iter().map(|s| one_line(s, r.now, true)));
    let doc = doc.para(says(r));
    let doc = if lines.is_empty() {
        doc
    } else {
        let first = r.finished.first().or(r.under_way.as_ref()).map_or(1, |s| s.number);
        let facts = [
            ("since", r.since.map_or_else(String::new, |at| at.to_string())),
            ("now", r.now.to_string()),
            ("life", LIFETIME_MS.to_string()),
            ("pellet-g", format!("{PELLET_G:.0}")),
            ("full", FULL.to_string()),
            ("in-all", r.finished_in_all.to_string()),
        ];
        doc.record("spells", first, facts.into_iter().map(|(k, v)| (k.to_string(), v)).collect(), lines)
    };
    doc.para(about(r))
}

fn spell_json(s: &Spell, now: u64) -> Value {
    json!({
        "number": s.number,
        "began": guest::utc_stamp(s.began),
        "began_ms": s.began,
        "last_pellet_ms": s.last_pellet,
        "ends_ms": s.ends(),
        "lasted_seconds": s.lasted_ms(now) / 1000,
        "pellets": s.pellets,
        "most_grams": (s.most_g * 10.0).round() / 10.0,
        "fastest_page": s.fastest.map(|f| json!({
            "clock": (f.clock * 100.0).round() / 100.0,
            "ghz": (f.ghz * 100.0).round() / 100.0,
            "needed_the_ice": f.on_ice,
        })),
    })
}

/// The record as numbers, for a program and for anything that draws it.
#[must_use]
pub fn json(record: Option<&Record>) -> Value {
    let Some(r) = record else {
        return json!({ "readable": false, "says": "The record of cold spells could not be read just now." });
    };
    json!({
        "readable": true,
        "what": "A cold spell begins when a pellet goes into a dry pot and ends when the last pellet in it has gone. One line is kept per spell, and nothing about who dropped a pellet or who read a page.",
        "recorded_since": r.since.map(guest::utc_stamp),
        "recorded_since_ms": r.since,
        "now_ms": r.now,
        "a_pellet_lasts_ms": LIFETIME_MS,
        "under_way": r.under_way.map(|s| spell_json(&s, r.now)),
        "finished": r.finished.iter().map(|s| spell_json(s, r.now)).collect::<Vec<_>>(),
        "finished_in_all": r.finished_in_all,
        "lists_at_most": SHOWN,
        "says": says(r),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    const MIN: u64 = 60_000;
    /// 26 December 2026, 04:12 UTC.
    const T0: u64 = 1_798_258_320_000;

    fn spell(number: u64, began: u64, lasts_min: u64, pellets: u64, fastest: Option<Fastest>) -> Spell {
        // A spell that lasts n minutes had its last pellet twenty minutes before its end.
        Spell { number, began, last_pellet: began + lasts_min * MIN - LIFETIME_MS, pellets, most_g: 29.44, fastest }
    }

    fn iced() -> Fastest {
        Fastest { clock: 3.0, ghz: 6.4, on_ice: true }
    }

    #[test]
    fn a_spell_ends_when_its_last_pellet_has_gone() {
        let s = Spell { number: 1, began: T0, last_pellet: T0 + 4 * MIN, pellets: 3, most_g: 24.0, fastest: None };
        assert_eq!(s.ends(), T0 + 24 * MIN);
        assert!(!s.over(T0 + 24 * MIN - 1) && s.over(T0 + 24 * MIN));
        assert_eq!(s.lasted_ms(T0 + 5 * MIN), 5 * MIN, "so far");
        assert_eq!(s.lasted_ms(T0 + 90 * MIN), 24 * MIN, "and never longer than it was");
    }

    #[test]
    fn only_the_newest_line_can_be_under_way_and_the_rest_are_listed_oldest_first() {
        let rows = [spell(3, T0 + 200 * MIN, 30, 2, None), spell(2, T0 + 100 * MIN, 20, 1, None), spell(1, T0, 24, 3, Some(iced()))];
        let during = Record::from_newest(Some(T0), T0 + 210 * MIN, &rows);
        assert_eq!(during.under_way.map(|s| s.number), Some(3));
        assert_eq!(during.finished.iter().map(|s| s.number).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(during.finished_in_all, 2);
        let after = Record::from_newest(Some(T0), T0 + 230 * MIN, &rows);
        assert_eq!(after.under_way, None);
        assert_eq!(after.finished.iter().map(|s| s.number).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(after.finished_in_all, 3);
        let nothing = Record::from_newest(Some(T0), T0, &[]);
        assert!(nothing.under_way.is_none() && nothing.finished.is_empty() && nothing.finished_in_all == 0);
    }

    #[test]
    fn the_last_spell_is_said_in_three_plain_sentences() {
        let r = Record::from_newest(Some(T0), T0 + 300 * MIN, &[spell(1, T0, 24, 3, Some(iced()))]);
        assert_eq!(
            says(&r),
            "The last cold spell lasted 24 minutes. Three pellets went in. The fastest page served during it ran at 6.40 GHz, faster than dry air allows."
        );
        let dry = Some(Fastest { clock: 2.0, ghz: 5.0, on_ice: false });
        let r = Record::from_newest(Some(T0), T0 + 300 * MIN, &[spell(1, T0, 20, 1, dry)]);
        assert_eq!(
            says(&r),
            "The last cold spell lasted 20 minutes. One pellet went in. The fastest page served during it ran at 5.00 GHz."
        );
        let stock = Some(Fastest { clock: 1.0, ghz: 3.6, on_ice: false });
        let r = Record::from_newest(Some(T0), T0 + 300 * MIN, &[spell(1, T0, 65, 13, stock)]);
        assert_eq!(
            says(&r),
            "The last cold spell lasted 1 hour 5 minutes. 13 pellets went in. No page served during it ran faster than stock speed."
        );
        let r = Record::from_newest(Some(T0), T0 + 300 * MIN, &[spell(1, T0, 20, 1, None)]);
        assert!(says(&r).ends_with("One pellet went in. No page was served during it."), "{}", says(&r));
    }

    #[test]
    fn a_spell_under_way_is_said_as_it_stands() {
        let now = T0 + 11 * MIN;
        let s = Spell { number: 4, began: T0, last_pellet: T0 + 9 * MIN, pellets: 4, most_g: 31.2, fastest: Some(iced()) };
        let r = Record::from_newest(Some(T0), now, &[s, spell(3, T0 - 100 * MIN, 20, 1, None)]);
        assert_eq!(
            says(&r),
            "A cold spell is under way. It began 11 minutes ago and four pellets have gone in so far. The fastest page served during it so far ran at 6.40 GHz, faster than dry air allows."
        );
        let fresh = Spell { number: 1, began: now - 2000, last_pellet: now - 2000, pellets: 1, most_g: 10.0, fastest: None };
        assert_eq!(
            says(&Record::from_newest(Some(T0), now, &[fresh])),
            "A cold spell is under way. It began under a minute ago and one pellet has gone in so far. No page has been served during it yet."
        );
        assert_eq!(
            says(&Record::from_newest(Some(T0), now, &[])),
            "No cold spell has been recorded yet. Drop a pellet in to start the first one."
        );
    }

    #[test]
    fn the_sentence_and_the_line_count_a_spell_under_way_the_same() {
        let now = T0 + 11 * MIN + 40_000;
        let s = Spell { number: 1, began: T0, last_pellet: T0 + 2 * MIN, pellets: 2, most_g: 17.9, fastest: None };
        let r = Record::from_newest(Some(T0), now, &[s]);
        assert!(says(&r).contains("It began 12 minutes ago"), "{}", says(&r));
        assert!(one_line(&s, now, true).text.contains("· 12 minutes so far ·"));
    }

    #[test]
    fn each_line_says_one_spell_and_carries_its_numbers() {
        let now = T0 + 300 * MIN;
        let open = Spell { number: 2, began: now - 5 * MIN, last_pellet: now - MIN, pellets: 2, most_g: 19.87, fastest: None };
        let r = Record::from_newest(Some(T0), now, &[open, spell(1, T0, 24, 3, Some(iced()))]);
        let doc = add_to(Doc::new("Dry ice", "/fog"), Some(&r));
        let ctx = Ctx { origin: "https://example.test".into(), ..Default::default() };
        let text = doc.render(Format::Text, &ctx);
        assert!(text.contains("Cold spells\n-----------"), "{text}");
        assert!(text.contains("  1. 26 Dec 2026, 04:12 UTC · 24 minutes · 3 pellets · 29.4 g at most ·"), "{text}");
        assert!(text.contains("fastest page 6.40 GHz, which needed the ice"), "{text}");
        assert!(text.contains("  2. Under way since 26 Dec 2026, 09:07 UTC · 5 minutes so far · 2 pellets"), "{text}");
        assert!(text.contains("no page served yet"), "{text}");
        assert!(text.contains("Recorded since 26 December 2026; earlier pellets left no record."), "{text}");
        assert!(text.contains("nothing about who dropped a pellet, or who read a page."), "{text}");
        let html = doc.html_fragment(&ctx);
        assert!(html.contains(&format!(
            "<ol class=\"record\" id=\"spells\" data-since=\"{T0}\" data-now=\"{now}\" data-life=\"1200000\" data-pellet-g=\"10\" data-full=\"64\" data-in-all=\"1\">"
        )), "{html}");
        assert!(html.contains(&format!(
            "<li data-n=\"1\" data-began=\"{T0}\" data-last=\"{}\" data-ends=\"{}\" data-pellets=\"3\" data-most-g=\"29.4\" data-clock=\"3.00\" data-ghz=\"6.40\" data-ice=\"1\">",
            T0 + 4 * MIN,
            T0 + 24 * MIN
        )), "{html}");
        assert!(html.contains("data-pellets=\"2\" data-most-g=\"19.9\" data-open=\"1\">Under way since"), "{html}");
    }

    #[test]
    fn the_count_is_never_bounded_though_the_list_is() {
        let now = T0 + 5000 * 30 * MIN;
        let rows: Vec<Spell> = (1..=1247_u64).rev().take(SHOWN + 1).map(|n| spell(n, T0 + n * 30 * MIN, 20, 1, None)).collect();
        let r = Record::from_newest(Some(T0), now, &rows);
        assert_eq!(r.finished.len(), SHOWN);
        assert_eq!(r.finished_in_all, 1247);
        assert_eq!((r.finished[0].number, r.finished[SHOWN - 1].number), (1200, 1247));
        assert!(about(&r).contains("1,247 cold spells have ended; these are the last 48, oldest first."), "{}", about(&r));
        let open = Spell { number: 1248, began: now - MIN, last_pellet: now - MIN, pellets: 1, most_g: 10.0, fastest: None };
        let with_one_open: Vec<Spell> = std::iter::once(open).chain(rows.iter().copied()).collect();
        let going = Record::from_newest(Some(T0), now, &with_one_open);
        assert!(about(&going).contains("these are the last 48, oldest first, and the one under way."), "{}", about(&going));
        let doc = add_to(Doc::new("Dry ice", "/fog"), Some(&r));
        let ctx = Ctx::default();
        assert!(doc.markdown_fragment(&ctx).contains("\n1200. "), "numbered as they happened");
        assert!(doc.html_fragment(&ctx).contains("start=\"1200\""));
        let few = Record::from_newest(Some(T0), now, &[spell(2, T0 + 60 * MIN, 20, 1, None), spell(1, T0, 20, 1, None)]);
        assert!(about(&few).contains("Each line is one spell, oldest first."), "{}", about(&few));
        assert!(!about(&few).contains("the last"), "nothing is said to be left out when nothing is: {}", about(&few));
    }

    #[test]
    fn a_record_that_cannot_be_read_says_so_and_is_not_passed_off_as_empty() {
        let doc = add_to(Doc::new("Dry ice", "/fog"), None);
        let text = doc.text_fragment(&Ctx::default());
        assert!(text.contains("could not be read just now") && !text.contains("No cold spell"), "{text}");
        assert_eq!(json(None)["readable"], false);
    }

    #[test]
    fn a_program_gets_the_same_record_as_numbers() {
        let now = T0 + 300 * MIN;
        let r = Record::from_newest(Some(T0), now, &[spell(1, T0, 24, 3, Some(iced()))]);
        let j = json(Some(&r));
        assert_eq!(j["recorded_since"], "2026-12-26 04:12 UTC");
        assert_eq!(j["under_way"], Value::Null);
        assert_eq!(j["finished"][0]["lasted_seconds"], 24 * 60);
        assert_eq!(j["finished"][0]["most_grams"], 29.4);
        assert_eq!(j["finished"][0]["fastest_page"]["ghz"], 6.4);
        assert_eq!(j["finished"][0]["fastest_page"]["needed_the_ice"], true);
        assert_eq!(j["finished_in_all"], 1);
        assert_eq!(j["says"], says(&r));
    }

    #[test]
    fn spans_and_counts_read_as_prose() {
        assert_eq!(span(20 * MIN), "20 minutes");
        assert_eq!(span(59 * MIN + 29_000), "59 minutes");
        assert_eq!(span(60 * MIN), "1 hour");
        assert_eq!(span(26 * 60 * MIN + 5 * MIN), "1 day 2 hours");
        assert_eq!(span(4_000), "under a minute");
        assert_eq!(span(31_000), "1 minute");
        assert_eq!(so_many(12, "pellet"), "twelve pellets");
        assert_eq!(so_many(1300, "pellet"), "1,300 pellets");
        assert_eq!(grouped(1_000_000), "1,000,000");
        assert_eq!(day(T0), "26 December 2026");
        assert_eq!(minute(T0), "26 Dec 2026, 04:12 UTC");
    }
}
