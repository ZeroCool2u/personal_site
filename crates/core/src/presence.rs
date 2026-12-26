//! Who else is here, and paper planes.
//!
//! A page shows how many other windows have it open and how far down it each of them is.
//! That is all it shows: no names, no words, and no way to say anything. The only thing one
//! visitor can send another is a paper plane, which carries nothing.
//!
//! This module is the wire format and the rules. The room, which holds the connections, is
//! in the Worker.

use crate::doc::{Doc, Link};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The most windows the site will hold open at once.
pub const ROOM: usize = 300;
/// The most planes that wait in the air at once. A thirteenth pushes the oldest out.
pub const IN_AIR: usize = 12;
/// How long a plane waits for somebody to catch it before it is gone, in milliseconds.
pub const PLANE_WAITS_MS: u64 = 7 * 24 * 60 * 60 * 1000;
/// One window may throw this often, in milliseconds.
pub const BETWEEN_THROWS_MS: u64 = 1500;
/// How long a request for dry ice is remembered, and how often one window may make one.
pub const JUMP_LASTS_MS: u64 = 60_000;
pub const BETWEEN_ASKS_MS: u64 = 60_000;

/// What a visitor's browser may say.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// How far down the page they are, from 0 (top) to 1 (bottom).
    At(f32),
    /// They threw a plane: the height it left at (0 top to 1 bottom of their window) and how hard.
    Plane { y: f32, v: f32 },
    /// Their page has shut down for want of dry ice, and they are asking for this many grams.
    Ask(f32),
}

#[allow(clippy::cast_possible_truncation, reason = "clamped to what a full pot holds first")]
fn grams(v: Option<&Value>) -> Option<f32> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite() && *n > 0.0).map(|n| n.clamp(0.1, 640.0) as f32)
}

#[allow(clippy::cast_possible_truncation, reason = "clamped to between 0 and 1 first")]
fn unit(v: Option<&Value>) -> Option<f32> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 1.0) as f32)
}

#[allow(clippy::cast_possible_truncation, reason = "clamped to between 0.2 and 3 first")]
fn speed(v: Option<&Value>) -> f32 {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).map_or(1.0, |n| n.clamp(0.2, 3.0) as f32)
}

/// Read one message. Anything that is not exactly one of the three things a visitor may say
/// is nothing, and is dropped without an answer.
pub fn hear(text: &str) -> Option<Said> {
    if text.len() > 120 {
        return None;
    }
    let v: Value = serde_json::from_str(text).ok()?;
    match v.get("t").and_then(Value::as_str)? {
        "at" => Some(Said::At(unit(v.get("y"))?)),
        "plane" => Some(Said::Plane { y: unit(v.get("y"))?, v: speed(v.get("v")) }),
        "ask" => Some(Said::Ask(grams(v.get("g"))?)),
        _ => None,
    }
}

/// The page a window says it has open, if there is such a page. Nobody is counted as
/// reading something that does not exist.
#[must_use]
pub fn page_for(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or("");
    if crate::world::resolve(path).is_some() || crate::world::NEGOTIATED.contains(&path) {
        Some(if path.is_empty() { "/".to_string() } else { path.to_string() })
    } else {
        None
    }
}

/// A page, as a sentence names it.
#[must_use]
pub fn name(page: &str) -> String {
    if page == "/" { "the home page".to_string() } else { page.to_string() }
}

/// A paper plane. It has a height, a speed, the time it was thrown and the page it was
/// thrown from, which is empty when it was thrown by something without a window.
#[derive(Debug, Clone, PartialEq)]
pub struct Plane {
    pub y: f32,
    pub v: f32,
    pub at: u64,
    pub from: String,
}

fn thousandths(v: f32) -> f64 {
    (f64::from(v) * 1000.0).round() / 1000.0
}

impl Plane {
    fn to_json(&self) -> Value {
        json!({ "y": thousandths(self.y), "v": thousandths(self.v), "at": self.at, "from": self.from })
    }

    fn from_json(v: &Value) -> Option<Plane> {
        Some(Plane {
            y: unit(v.get("y"))?,
            v: speed(v.get("v")),
            at: v.get("at")?.as_u64()?,
            from: v.get("from").and_then(Value::as_str).filter(|from| !from.is_empty()).and_then(page_for).unwrap_or_default(),
        })
    }
}

/// The planes in the air, as they are kept between visits.
pub fn queue_to_text(queue: &[Plane]) -> String {
    Value::Array(queue.iter().map(Plane::to_json).collect()).to_string()
}

#[must_use]
pub fn queue_from_text(text: &str) -> Vec<Plane> {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v.as_array().map(|a| a.iter().filter_map(Plane::from_json).collect()))
        .unwrap_or_default()
}

fn flying(p: &Plane, now: u64) -> bool {
    now.saturating_sub(p.at) < PLANE_WAITS_MS
}

/// Put a plane in the air to wait. The air holds only so many.
pub fn launch(queue: &mut Vec<Plane>, plane: Plane) {
    queue.push(plane);
    while queue.len() > IN_AIR {
        queue.remove(0);
    }
}

/// Take the plane that has waited longest, if one is still flying. Those that have waited
/// too long are gone.
pub fn land(queue: &mut Vec<Plane>, now: u64) -> Option<Plane> {
    queue.retain(|p| flying(p, now));
    if queue.is_empty() { None } else { Some(queue.remove(0)) }
}

/// How many planes are still in the air.
#[must_use]
pub fn in_air(queue: &[Plane], now: u64) -> usize {
    queue.iter().filter(|p| flying(p, now)).count()
}

/// What one window is told: how far down this page each other window on it is, and how
/// many other windows have the site open at all.
#[must_use]
pub fn here(ys: &[f32], site: usize) -> String {
    json!({ "t": "here", "n": ys.len(), "ys": ys.iter().map(|y| thousandths(*y)).collect::<Vec<_>>(), "site": site }).to_string()
}

/// A plane arriving in a window.
#[must_use]
pub fn plane(p: &Plane, now: u64) -> String {
    json!({ "t": "plane", "y": thousandths(p.y), "v": thousandths(p.v), "waited_s": now.saturating_sub(p.at) / 1000, "from": p.from })
        .to_string()
}

/// A request for dry ice from somebody whose page has shut down: how much they need and
/// when they asked. Nothing about who. It is forgotten a minute after it was made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jump {
    pub g: f32,
    pub at: u64,
}

fn tenths(g: f32) -> f64 {
    (f64::from(g) * 10.0).round() / 10.0
}

impl Jump {
    #[must_use]
    pub fn live(&self, now: u64) -> bool {
        now.saturating_sub(self.at) < JUMP_LASTS_MS
    }

    /// The seconds it has left, rounded up, so that a live request never says zero.
    #[must_use]
    pub fn left_s(&self, now: u64) -> u64 {
        JUMP_LASTS_MS.saturating_sub(now.saturating_sub(self.at)).div_ceil(1000)
    }

    /// As it is kept between messages.
    #[must_use]
    pub fn to_text(&self) -> String {
        json!({ "g": tenths(self.g), "at": self.at }).to_string()
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Jump> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Jump { g: grams(v.get("g"))?, at: v.get("at")?.as_u64()? })
    }

    /// What `/here` says of it.
    #[must_use]
    pub fn asked(&self, now: u64) -> Asked {
        Asked { needs_g: self.g, left_s: self.left_s(now) }
    }
}

/// What every open window is told when a pellet goes in: the age of each pellet now in the
/// pot, in milliseconds, which is all a page needs to draw the fog and work out the rest.
#[must_use]
pub fn ice(ages_ms: &[u64]) -> String {
    json!({ "t": "ice", "ages": ages_ms }).to_string()
}

/// What every other open window is told when somebody asks.
#[must_use]
pub fn jump(j: &Jump, now: u64) -> String {
    json!({ "t": "jump", "g": tenths(j.g), "left_s": j.left_s(now) }).to_string()
}

/// A request for dry ice as a reader of `/here` is told it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    pub needs_g: f32,
    pub left_s: u64,
}

/// How many windows have each page open, in the order of the pages' addresses.
pub fn tally<'a>(pages: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for p in pages {
        *count.entry(p).or_default() += 1;
    }
    count.into_iter().map(|(p, n)| (p.to_string(), n)).collect()
}

/// The site at this moment: which pages are open in how many windows, and the planes waiting.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Now {
    pub pages: Vec<(String, usize)>,
    pub planes: usize,
    /// Somebody whose page has shut down is asking for dry ice, if anybody is.
    pub jump: Option<Asked>,
}

impl Now {
    #[must_use]
    pub fn windows(&self) -> usize {
        self.pages.iter().map(|(_, n)| n).sum()
    }

    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "windows": self.windows(),
            "pages": self.pages.iter().map(|(p, n)| json!({ "page": p, "windows": n })).collect::<Vec<_>>(),
            "planes_in_the_air": self.planes,
            "jump": self.jump.map(|j| json!({ "needs_g": tenths(j.needs_g), "left_s": j.left_s })),
        })
    }

    pub fn from_json(v: &Value) -> Now {
        let pages = v.get("pages").and_then(Value::as_array).map(|a| {
            a.iter()
                .filter_map(|e| Some((e.get("page")?.as_str()?.to_string(), usize::try_from(e.get("windows")?.as_u64()?).ok()?)))
                .collect()
        });
        Now {
            pages: pages.unwrap_or_default(),
            planes: v.get("planes_in_the_air").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
            jump: v
                .get("jump")
                .filter(|j| j.is_object())
                .and_then(|j| Some(Asked { needs_g: grams(j.get("needs_g"))?, left_s: j.get("left_s")?.as_u64()? })),
        }
    }
}

fn listed(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// The moment in a sentence or two.
#[must_use]
pub fn says(now: &Now) -> String {
    let mut s = match now.windows() {
        0 => "This site is not open in anybody's window right now.".to_string(),
        1 => format!("This site is open in one window right now, on {}.", name(&now.pages[0].0)),
        n => {
            let places: Vec<String> = now.pages.iter().map(|(p, k)| format!("{k} on {}", name(p))).collect();
            format!("This site is open in {n} windows right now: {}.", listed(&places))
        }
    };
    match now.planes {
        0 => s.push_str(" No paper planes are in the air."),
        1 => s.push_str(" One paper plane is in the air, waiting for somebody to catch it."),
        k => _ = write!(s, " {k} paper planes are in the air, waiting for somebody to catch them."),
    }
    if let Some(j) = now.jump {
        _ = write!(
            s,
            " Somebody is {:.1} g of dry ice short of the speed they asked for. They asked less than a minute ago, and a pellet is 10 g.",
            tenths(j.needs_g)
        );
    }
    s
}

/// How long a plane flew, in the largest unit that fits.
#[must_use]
pub fn flown(ms: u64) -> String {
    let s = ms / 1000;
    let (n, unit) = match s {
        0..60 => (s, "second"),
        60..3600 => (s / 60, "minute"),
        3600..86_400 => (s / 3600, "hour"),
        _ => (s / 86_400, "day"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

pub const HOW: [&str; 3] = [
    "In a browser, each page has a wire strung between two rooftops. Every swallow on it is another window that has the page open. The wire runs from the top of the page at its left end to the bottom at its right, so a bird sits where its reader is, and birds can share a perch. Windows open elsewhere on the site light up the skyline behind. That is all it shows. There are no names, there is nothing to type, and nothing is kept once a window closes. A program that fetches a page and leaves is not counted, because it never stays.",
    "The one thing a visitor can send is a paper plane, and a plane carries nothing. Thrown while the site is open somewhere else, it lands in one of those windows. Thrown when it is not, it stays in the air until somebody opens a page, or until somebody catches it. Twelve can wait at once, and one that has waited a week is gone. One that waited a day or more arrives with a flower on it for each day.",
    "A page whose processor has shut down for want of dry ice can ask for some. For a minute every open window is told how many grams are needed, and nobody is told who asked. Anyone can answer by dropping a pellet in, a program included; so can whoever asked, from another window. A program can ask too, when its page has shut down or has had to slow down, with a POST to /jump and the clock it wanted.",
];

/// The page that says who is here.
#[must_use]
pub fn doc(now: &Now) -> Doc {
    let mut doc = Doc::new("Who is here", "/here");
    doc.description = "How many windows have this site open right now, and the paper planes in the air.".into();
    doc = doc.para(says(now));
    if now.jump.is_some() {
        doc = doc.action("Drop a pellet of dry ice in", "/fog", Vec::new());
    }
    doc = doc.action("Throw a paper plane", "/plane", Vec::new());
    if now.planes > 0 {
        doc = doc.action("Catch one", "/plane/catch", Vec::new());
    }
    doc.heading("How this works").para(HOW[0]).para(HOW[1]).para(HOW[2]).links(vec![Link::new("Home", "/", "")])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> Plane {
        Plane { y: 0.5, v: 1.0, at: ms, from: "/bit".into() }
    }

    #[test]
    fn a_visitor_can_say_two_things_and_nothing_else() {
        assert_eq!(hear(r#"{"t":"at","y":0.42}"#), Some(Said::At(0.42)));
        assert_eq!(hear(r#"{"t":"at","y":7}"#), Some(Said::At(1.0)), "positions are kept on the page");
        assert_eq!(hear(r#"{"t":"plane","y":0.3,"v":1.5}"#), Some(Said::Plane { y: 0.3, v: 1.5 }));
        assert_eq!(hear(r#"{"t":"plane","y":0.3,"v":900}"#), Some(Said::Plane { y: 0.3, v: 3.0 }));
        for junk in ["", "hello", r#"{"t":"say","text":"hi"}"#, r#"{"t":"at"}"#, r#"{"t":"at","y":"top"}"#, r#"{"t":"at","y":null}"#] {
            assert_eq!(hear(junk), None, "{junk}");
        }
        assert_eq!(hear(&format!(r#"{{"t":"at","y":0.5,"pad":"{}"}}"#, "x".repeat(200))), None, "nothing long gets in");
    }

    #[test]
    fn what_is_sent_back_carries_positions_and_planes_only() {
        assert_eq!(here(&[], 0), r#"{"n":0,"site":0,"t":"here","ys":[]}"#);
        assert_eq!(here(&[0.12345, 1.0], 5), r#"{"n":2,"site":5,"t":"here","ys":[0.123,1.0]}"#);
        assert_eq!(plane(&at(1000), 66_000), r#"{"from":"/bit","t":"plane","v":1.0,"waited_s":65,"y":0.5}"#);
    }

    #[test]
    fn only_real_pages_can_be_open() {
        assert_eq!(page_for("/").as_deref(), Some("/"));
        assert_eq!(page_for("/bit?h=Ss").as_deref(), Some("/bit"));
        assert_eq!(page_for("/guestbook").as_deref(), Some("/guestbook"));
        assert_eq!(page_for("/here").as_deref(), Some("/here"));
        assert_eq!(page_for("/no-such-page"), None);
        assert_eq!(page_for("/../etc"), None);
    }

    #[test]
    fn planes_wait_in_order_and_not_for_ever() {
        let mut air = Vec::new();
        for i in 0..(IN_AIR as u64 + 3) {
            launch(&mut air, at(i));
        }
        assert_eq!(air.len(), IN_AIR, "the air holds only so many");
        assert_eq!(air[0].at, 3, "and the oldest make room");
        assert_eq!(land(&mut air, 10).map(|p| p.at), Some(3), "the one that waited longest lands first");
        assert_eq!(in_air(&air, 10), IN_AIR - 1);
        // A week on, the early ones are gone and a late one is still flying.
        launch(&mut air, at(PLANE_WAITS_MS));
        assert_eq!(in_air(&air, PLANE_WAITS_MS + 100), 1);
        assert_eq!(land(&mut air, PLANE_WAITS_MS + 100).map(|p| p.at), Some(PLANE_WAITS_MS));
        assert_eq!(land(&mut air, PLANE_WAITS_MS + 100), None);
        assert_eq!(air.len(), 0);
    }

    #[test]
    fn the_air_survives_being_written_down() {
        let air = vec![at(5), Plane { y: 0.25, v: 2.0, at: 9, from: String::new() }];
        assert_eq!(queue_from_text(&queue_to_text(&air)), air);
        assert_eq!(queue_from_text("not json"), Vec::new());
        assert_eq!(
            queue_from_text(r#"[{"y":0.5,"v":1,"at":1,"from":"/no-such-page"}]"#)[0].from,
            "",
            "a page that is not one is forgotten"
        );
    }

    #[test]
    fn the_moment_reads_as_a_sentence() {
        let none = Now::default();
        assert_eq!(says(&none), "This site is not open in anybody's window right now. No paper planes are in the air.");
        let one = Now { pages: tally(["/bit"].into_iter()), planes: 1, jump: None };
        assert_eq!(
            says(&one),
            "This site is open in one window right now, on /bit. One paper plane is in the air, waiting for somebody to catch it."
        );
        let some = Now { pages: tally(["/bit", "/", "/", "/colophon"].into_iter()), planes: 0, jump: None };
        assert_eq!(
            says(&some),
            "This site is open in 4 windows right now: 2 on the home page, 1 on /bit and 1 on /colophon. No paper planes are in the air."
        );
        assert_eq!(Now::from_json(&some.to_json()), some);
        assert_eq!(some.windows(), 4);
    }

    #[test]
    fn a_request_for_ice_lasts_a_minute_and_names_nobody() {
        assert_eq!(hear(r#"{"t":"ask","g":11.6}"#), Some(Said::Ask(11.6)));
        assert_eq!(hear(r#"{"t":"ask","g":99999}"#), Some(Said::Ask(640.0)));
        assert_eq!(hear(r#"{"t":"ask","g":0}"#), None);
        assert_eq!(hear(r#"{"t":"ask"}"#), None);
        let j = Jump { g: 11.6, at: 1_000 };
        assert!(j.live(1_000) && j.live(60_999) && !j.live(61_000));
        assert_eq!((j.left_s(1_000), j.left_s(1_001), j.left_s(60_999)), (60, 60, 1));
        assert_eq!(jump(&j, 31_000), r#"{"g":11.6,"left_s":30,"t":"jump"}"#);
        assert_eq!(Jump::from_text(&j.to_text()), Some(j));
        let now = Now { pages: tally(["/"].into_iter()), planes: 0, jump: Some(j.asked(31_000)) };
        assert!(says(&now).ends_with(
            "Somebody is 11.6 g of dry ice short of the speed they asked for. They asked less than a minute ago, and a pellet is 10 g."
        ));
        assert_eq!(Now::from_json(&now.to_json()), now);
        assert_eq!(Now::from_json(&Now::default().to_json()), Now::default());
    }

    #[test]
    fn a_pellet_is_told_to_the_windows_as_the_ages_of_what_is_in_the_pot() {
        assert_eq!(ice(&[185_161, 0]), r#"{"ages":[185161,0],"t":"ice"}"#);
        assert_eq!(ice(&[]), r#"{"ages":[],"t":"ice"}"#);
    }

    #[test]
    fn a_flight_is_told_in_its_largest_unit() {
        assert_eq!(flown(900), "0 seconds");
        assert_eq!(flown(1000), "1 second");
        assert_eq!(flown(59_000), "59 seconds");
        assert_eq!(flown(60_000), "1 minute");
        assert_eq!(flown(3 * 3_600_000 + 5), "3 hours");
        assert_eq!(flown(2 * 86_400_000), "2 days");
    }
}
