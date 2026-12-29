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
/// The longest a request for dry ice stands, and how often one window may make one. A
/// request ends sooner when it is answered, or when the window that made it closes: a call
/// nobody is waiting on is not left ringing.
pub const JUMP_LASTS_MS: u64 = 600_000;
pub const BETWEEN_ASKS_MS: u64 = 60_000;
/// A page counts as the one that was rescued if it comes back within this long of its
/// request being answered.
pub const BACK_WITHIN_MS: u64 = 300_000;
/// How long that page's own tab has, once the page has loaded, to open its line and show
/// the ticket it was given when it asked.
pub const CLAIM_WITHIN_MS: u64 = 20_000;
/// How long the news that it came back is kept, and how long its visitor may flash the lights.
pub const BACK_SHOWS_MS: u64 = 600_000;

/// What a visitor's browser may say.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// How far down the page they are, from 0 (top) to 1 (bottom).
    At(f32),
    /// They threw a plane: the height it left at (0 top to 1 bottom of their window) and how hard.
    Plane { y: f32, v: f32 },
    /// Their page has shut down for want of dry ice, and they are asking for this many grams.
    Ask(f32),
    /// Their page came back on somebody else's dry ice, and they are flashing the lights.
    Flash,
    /// They are on the roofs and wave to whoever else is. It carries nothing.
    Wave,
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

/// Read one message. Anything that is not exactly one of the four things a visitor may say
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
        "flash" => Some(Said::Flash),
        "wave" => Some(Said::Wave),
        _ => None,
    }
}

/// The page a window says it has open, if there is such a page. Nobody is counted as
/// reading something that does not exist.
#[must_use]
pub fn page_for(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or("");
    // A bookmark in either spelling puts the reader in the same room.
    if matches!(path.trim_end_matches('/'), "/relay" | "/void" | "/relay.html" | "/void.html") {
        return Some("/void".to_string());
    }
    // The roofs have no end, so they are one place: whoever is on any roof is on the roofs.
    if crate::roof::parse(path).is_some() {
        return Some("/roof".to_string());
    }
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
/// when they asked. Nothing about who. It stands until it is answered, until the window that
/// made it closes, or for ten minutes, whichever is first.
#[derive(Debug, Clone, PartialEq)]
pub struct Jump {
    /// How many grams short the page is, as of the last pellet.
    pub g: f32,
    /// How many grams the speed it asked for needs in all, when that is known. Dry ice
    /// disappears while a request stands, so what is short is this less what is in the pot,
    /// and not what was short before less what has been dropped since.
    pub need: Option<f64>,
    pub at: u64,
    /// The ticket given to the tab that asked, so that it can be known again when its page
    /// comes back. Empty when a program asked: it has no tab to keep one in.
    pub ticket: String,
    /// The page the tab that asked has open. A program has no page open, and has none.
    pub page: Option<String>,
    /// How fast the page asked to run. Coming back slower than this is not coming back.
    pub ghz: f32,
    /// Whether the page had shut down when it asked. A program may also ask when its page
    /// has only had to slow down, and nobody is to be told that one has shut down.
    pub down: bool,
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

    /// What is short once the pot holds `pot` grams, by the rule the page itself uses:
    /// nothing only when the pot holds more than the need, and otherwise the next tenth of
    /// a gram up. Without a known need, each pellet counts for what it weighed going in.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, reason = "grams a pot can hold")]
    pub fn short_with(&self, pot: f64, dropped: f32) -> f32 {
        match self.need {
            Some(need) => crate::processor::shortfall(need, pot).map_or(0.0, |g| g as f32),
            None => (self.g - dropped).max(0.0),
        }
    }

    /// As it is kept between messages.
    #[must_use]
    pub fn to_text(&self) -> String {
        json!({
            "g": tenths(self.g), "need": self.need, "at": self.at, "k": self.ticket,
            "p": self.page, "ghz": hundredths(self.ghz), "down": self.down,
        })
        .to_string()
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Jump> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Jump {
            g: grams(v.get("g"))?,
            need: v.get("need").and_then(Value::as_f64).filter(|n| n.is_finite() && *n > 0.0),
            at: v.get("at")?.as_u64()?,
            ticket: v.get("k").and_then(Value::as_str).unwrap_or("").to_string(),
            page: v.get("p").and_then(Value::as_str).map(str::to_string),
            ghz: speed_ghz(v.get("ghz")).unwrap_or(0.0),
            // A request kept before this was recorded came from a page that had shut down.
            down: v.get("down").and_then(Value::as_bool).unwrap_or(true),
        })
    }

    /// What `/here` says of it.
    #[must_use]
    pub fn asked(&self, now: u64) -> Asked {
        Asked { needs_g: self.g, left_s: self.left_s(now) }
    }
}

/// A window on the roofs may wave at most once in this long, in milliseconds.
pub const BETWEEN_WAVES_MS: u64 = 3000;

/// What the other windows on the roofs are told when somebody up there waves: that somebody
/// did. Not who, not from which roof, and nothing is kept.
#[must_use]
pub fn waved() -> String {
    json!({ "t": "waved" }).to_string()
}

/// What the windows that are on the roofs are told when something on a roof has changed:
/// which roofs, and nothing else. Not what was done, and nothing about who did it. A window
/// that has one of those roofs open can look again; the rest ignore it.
#[must_use]
pub fn roofs(changed: &[u64]) -> String {
    json!({ "t": "roof", "ns": changed }).to_string()
}

/// What every open window is told when a pellet goes in: the age of each pellet now in the
/// pot, in milliseconds, which is all a page needs to draw the fog and work out the rest.
#[must_use]
pub fn ice(ages_ms: &[u64]) -> String {
    json!({ "t": "ice", "ages": ages_ms }).to_string()
}

/// The pot as it is now, given how it was when a pellet last went in and how long ago that
/// was: every pellet is that much older, and one that has lasted its twenty minutes is gone.
#[must_use]
pub fn aged(ages_ms: &[u64], since_ms: u64) -> Vec<u64> {
    ages_ms.iter().map(|a| a.saturating_add(since_ms)).filter(|a| *a < crate::fog::LIFETIME_MS).collect()
}

/// What every other open window is told when somebody asks.
#[must_use]
pub fn jump(j: &Jump, now: u64) -> String {
    json!({ "t": "jump", "g": tenths(j.g), "left_s": j.left_s(now), "down": j.down }).to_string()
}

/// What the windows are told when a request is over, whether it was answered or the window
/// that made it has gone. It is a request with no time left; the amount no longer matters.
#[must_use]
pub fn over() -> String {
    json!({ "t": "jump", "g": 0.1, "left_s": 0 }).to_string()
}

/// A request for dry ice as a reader of `/here` is told it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    pub needs_g: f32,
    pub left_s: u64,
}

/// What the tab that asked is told, and nobody else: a ticket to keep until its page comes
/// back. It is a random number and says nothing about anybody.
#[must_use]
pub fn ticket(k: &str) -> String {
    json!({ "t": "asked", "k": k }).to_string()
}

/// A ticket as a tab hands it back: a short run of hex and nothing else.
#[must_use]
pub fn ticket_from(raw: &str) -> Option<String> {
    ((8..=32).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_hexdigit())).then(|| raw.to_ascii_lowercase())
}

/// A request that has been answered: when, the ticket its tab holds, and, once a page has
/// loaded running on that ice, when and where and how fast. The room waits for the tab with
/// the ticket before it tells anybody that the page is back.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    pub at: u64,
    pub ticket: String,
    /// The page the tab that asked has open; none when a program asked.
    pub page: Option<String>,
    /// How fast it asked to run.
    pub ghz: f32,
    pub loaded: Option<(u64, String, f32)>,
}

impl Answered {
    #[must_use]
    pub fn fresh(&self, now: u64) -> bool {
        now.saturating_sub(self.at) < BACK_WITHIN_MS
    }

    /// Whether a page that has just loaded running at `ghz` could be the one that asked:
    /// the page that asked, if a tab did, and no slower than it asked to run. A helper
    /// looking at another page, or at a gentler speed, is not it.
    #[must_use]
    pub fn could_be(&self, page: &str, ghz: f32) -> bool {
        // Half a hundredth: enough for rounding, too little for the next setting down.
        ghz >= self.ghz - 0.005 && self.page.as_deref().is_none_or(|p| p == page)
    }

    /// Whether a tab opening `page` at `ghz` with `ticket` now is the page that asked, back
    /// again: the right ticket, on the page that was seen to load running, itself asking
    /// for no less than the speed that was wanted, and soon after it loaded.
    #[must_use]
    pub fn is(&self, ticket: &str, page: &str, ghz: f32, now: u64) -> Option<f32> {
        let (at, loaded, running) = self.loaded.as_ref()?;
        let same = !self.ticket.is_empty() && self.ticket == ticket && loaded == page && self.could_be(page, ghz);
        (same && now.saturating_sub(*at) < CLAIM_WITHIN_MS).then_some(*running)
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        let loaded = self.loaded.as_ref().map(|(at, p, ghz)| json!({ "at": at, "p": p, "ghz": hundredths(*ghz) }));
        json!({ "at": self.at, "k": self.ticket, "p": self.page, "ghz": hundredths(self.ghz), "loaded": loaded }).to_string()
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Answered> {
        let v: Value = serde_json::from_str(text).ok()?;
        let loaded = v
            .get("loaded")
            .filter(|l| l.is_object())
            .and_then(|l| Some((l.get("at")?.as_u64()?, l.get("p")?.as_str()?.to_string(), speed_ghz(l.get("ghz"))?)));
        Some(Answered {
            at: v.get("at")?.as_u64()?,
            ticket: v.get("k")?.as_str()?.to_string(),
            page: v.get("p").and_then(Value::as_str).map(str::to_string),
            ghz: speed_ghz(v.get("ghz")).unwrap_or(0.0),
            loaded,
        })
    }
}

#[allow(clippy::cast_possible_truncation, reason = "a clock speed, checked to be a small finite number first")]
fn speed_ghz(v: Option<&Value>) -> Option<f32> {
    v.and_then(Value::as_f64).filter(|g| g.is_finite() && (0.0..100.0).contains(g)).map(|g| g as f32)
}

/// A page that asked for dry ice and came back on it: when, which page, how fast it is
/// running, and when its visitor flashed the lights, if they did. Nothing about who.
#[derive(Debug, Clone, PartialEq)]
pub struct Back {
    pub at: u64,
    pub page: String,
    pub ghz: f32,
    pub flashed: Option<u64>,
}

fn hundredths(ghz: f32) -> f64 {
    (f64::from(ghz) * 100.0).round() / 100.0
}

impl Back {
    /// Whether the news is still worth telling.
    #[must_use]
    pub fn shows(&self, now: u64) -> bool {
        now.saturating_sub(self.at) < BACK_SHOWS_MS
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        json!({ "at": self.at, "p": self.page, "ghz": hundredths(self.ghz), "flashed": self.flashed }).to_string()
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Back> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Back {
            at: v.get("at")?.as_u64()?,
            page: v.get("p")?.as_str()?.to_string(),
            ghz: speed_ghz(v.get("ghz"))?,
            flashed: v.get("flashed").and_then(Value::as_u64),
        })
    }

    /// What `/here` says of it.
    #[must_use]
    pub fn returned(&self, now: u64) -> Returned {
        Returned { ghz: self.ghz, ago_s: now.saturating_sub(self.at) / 1000, flashed: self.flashed.is_some() }
    }
}

/// What every window is told when the page that asked comes back. `mine` is true only in
/// the message to that page's own window, which may then flash the lights.
#[must_use]
pub fn back(ghz: f32, mine: bool) -> String {
    json!({ "t": "back", "ghz": hundredths(ghz), "mine": mine }).to_string()
}

/// What every other window is told when its visitor flashes the lights.
#[must_use]
pub fn flashed() -> String {
    json!({ "t": "flashed" }).to_string()
}

/// A page that came back, as a reader of `/here` is told it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Returned {
    pub ghz: f32,
    pub ago_s: u64,
    pub flashed: bool,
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
    /// A page that asked lately has come back on what it was given, if one has.
    pub back: Option<Returned>,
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
            "back": self.back.map(|b| json!({ "ghz": hundredths(b.ghz), "ago_s": b.ago_s, "flashed": b.flashed })),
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
            back: v.get("back").filter(|b| b.is_object()).and_then(|b| {
                Some(Returned { ghz: speed_ghz(b.get("ghz"))?, ago_s: b.get("ago_s")?.as_u64()?, flashed: b.get("flashed")?.as_bool()? })
            }),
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
            " Somebody is {:.1} g of dry ice short of the speed they asked for. They are still waiting, and a pellet is 10 g.",
            tenths(j.needs_g)
        );
    }
    if let Some(b) = now.back {
        _ = write!(
            s,
            " A page that asked for dry ice came back {} ago and is running at {:.2} GHz.{}",
            flown(b.ago_s * 1000),
            hundredths(b.ghz),
            if b.flashed { " Its visitor flashed the lights." } else { "" }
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
    "A page whose processor has shut down for want of dry ice can ask for some. Every open window is told how many grams are needed, for as long as that page is still waiting and for ten minutes at most, and nobody is told who asked. Anyone can answer by dropping a pellet in, a program included; so can whoever asked, from another window. If you ask for a jump, this tab keeps a temporary ticket so the site can recognise your page when it comes back; it is a random number, it is sent only to this site, and it goes when the tab does. When the page comes back, a window lights across the river in every other window, and its visitor can flash that light twice by way of thanks. A program can ask too, when its page has shut down or has had to slow down, with a POST to /jump and the clock it wanted.",
];

/// The visual tally ahead of the room's own description.
#[must_use]
pub fn lookout(now: &Now) -> String {
    crate::switchboard::lookout(now)
}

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
        let one = Now { pages: tally(["/bit"].into_iter()), planes: 1, ..Now::default() };
        assert_eq!(
            says(&one),
            "This site is open in one window right now, on /bit. One paper plane is in the air, waiting for somebody to catch it."
        );
        let some = Now { pages: tally(["/bit", "/", "/", "/colophon"].into_iter()), planes: 0, ..Now::default() };
        assert_eq!(
            says(&some),
            "This site is open in 4 windows right now: 2 on the home page, 1 on /bit and 1 on /colophon. No paper planes are in the air."
        );
        assert_eq!(Now::from_json(&some.to_json()), some);
        assert_eq!(some.windows(), 4);
    }

    #[test]
    fn a_request_for_ice_stands_while_somebody_waits_and_names_nobody() {
        assert_eq!(hear(r#"{"t":"ask","g":11.6}"#), Some(Said::Ask(11.6)));
        assert_eq!(hear(r#"{"t":"ask","g":99999}"#), Some(Said::Ask(640.0)));
        assert_eq!(hear(r#"{"t":"ask","g":0}"#), None);
        assert_eq!(hear(r#"{"t":"ask"}"#), None);
        let j = Jump {
            g: 11.6,
            need: Some(11.5924),
            at: 1_000,
            ticket: "0123abcd4567ef89".into(),
            page: Some("/".into()),
            ghz: 6.4,
            down: true,
        };
        assert!(j.live(1_000) && j.live(600_999) && !j.live(601_000));
        assert_eq!((j.left_s(1_000), j.left_s(1_001), j.left_s(600_999)), (600, 600, 1));
        assert_eq!(jump(&j, 31_000), r#"{"down":true,"g":11.6,"left_s":570,"t":"jump"}"#);
        // A program whose page has only slowed down may ask, and the windows are told which.
        assert!(jump(&Jump { down: false, ..j.clone() }, 31_000).contains(r#""down":false"#));
        // Over is the same message with no time left, which is what puts a notice out.
        assert_eq!(over(), r#"{"g":0.1,"left_s":0,"t":"jump"}"#);
        assert_eq!(Jump::from_text(&j.to_text()), Some(j.clone()));
        // A request made before the need was recorded is still read, and counts pellets flat.
        let old = Jump::from_text(r#"{"g":11.6,"at":1000}"#).unwrap();
        assert_eq!((old.need, old.ticket.as_str(), old.page.as_deref(), old.down), (None, "", None, true));
        assert!((old.short_with(99.0, 10.0) - 1.6).abs() < 1e-3);
        let now = Now { pages: tally(["/"].into_iter()), planes: 0, jump: Some(j.asked(31_000)), back: None };
        assert!(
            says(&now).ends_with(
                "Somebody is 11.6 g of dry ice short of the speed they asked for. They are still waiting, and a pellet is 10 g."
            )
        );
        assert_eq!(Now::from_json(&now.to_json()), now);
        assert_eq!(Now::from_json(&Now::default().to_json()), Now::default());
    }

    #[test]
    fn a_pellet_is_told_to_the_windows_as_the_ages_of_what_is_in_the_pot() {
        assert_eq!(ice(&[185_161, 0]), r#"{"ages":[185161,0],"t":"ice"}"#);
        assert_eq!(ice(&[]), r#"{"ages":[],"t":"ice"}"#);
        assert_eq!(roofs(&[12, 16]), r#"{"ns":[12,16],"t":"roof"}"#);
        // A window that opens later is told the pot as it is by then: each pellet older,
        // and the ones that have had their twenty minutes left out.
        assert_eq!(aged(&[185_161, 0], 60_000), [245_161, 60_000]);
        assert_eq!(aged(&[1_150_000, 0], 60_000), [60_000]);
        assert_eq!(aged(&[0], crate::fog::LIFETIME_MS), Vec::<u64>::new());
        assert_eq!(aged(&[u64::MAX], 5), Vec::<u64>::new());
    }

    #[test]
    fn what_is_short_is_what_the_speed_needs_less_what_the_pot_holds() {
        // Found in review: over ten minutes the ice already dropped has been disappearing, so
        // counting ten grams off for each pellet calls a request answered when it is not.
        // 3.5x needs 44.5109 g. Two pellets go in, five minutes pass and they weigh 8.44 g
        // between them; three more make 38.44 g in the pot, which is still 6.1 g short.
        let j = Jump { g: 44.6, need: Some(44.5109), at: 0, ticket: String::new(), page: None, ghz: 7.1, down: true };
        assert!((j.short_with(20.0, 20.0) - 24.6).abs() < 1e-3);
        assert!((j.short_with(38.44, 30.0) - 6.1).abs() < 1e-3, "not answered: {}", j.short_with(38.44, 30.0));
        // And found in the review of that fix: enough means more than the need, as the page
        // reads it, and a little short is never rounded down to nothing. A request that
        // stored 0.0 g would be dropped without anybody being told it was over.
        let need = crate::clock::needed_g(3.0).unwrap();
        let j = Jump { g: 11.6, need: Some(need), at: 0, ticket: String::new(), page: None, ghz: 6.4, down: true };
        assert!((j.short_with(need, 10.0) - 0.1).abs() < 1e-6, "exactly the need is not enough");
        assert!((j.short_with(need - 0.03, 10.0) - 0.1).abs() < 1e-6, "0.03 g short is 0.1 g short, not nothing");
        assert!((j.short_with(need - 1.54, 10.0) - 1.6).abs() < 1e-6, "1.54 g short is shown as 1.6");
        assert!(j.short_with(need + 0.001, 10.0).abs() < f32::EPSILON && j.short_with(60.0, 10.0).abs() < f32::EPSILON);
        // The same figure the page shows for the same pot.
        for pot in [0.0, 5.0, 9.9466, need - 0.03, need, need + 0.001, 20.0] {
            let page = match crate::processor::short(3.0, pot) {
                crate::processor::Short::By(g) => g,
                _ => 0.0,
            };
            assert!((f64::from(j.short_with(pot, 10.0)) - page).abs() < 1e-6, "{pot}");
        }
        // Whatever is still short survives being kept and read back.
        let kept = Jump { g: j.short_with(need - 0.03, 10.0), ..j.clone() };
        assert!(Jump::from_text(&kept.to_text()).is_some_and(|k| (k.g - 0.1).abs() < 1e-6));
    }

    #[test]
    fn only_the_tab_with_the_ticket_is_the_page_that_came_back() {
        assert_eq!(hear(r#"{"t":"flash"}"#), Some(Said::Flash));
        assert_eq!(hear(r#"{"t":"wave"}"#), Some(Said::Wave));
        assert_eq!(
            hear(r#"{"t":"wave","to":"anybody","text":"hello"}"#),
            Some(Said::Wave),
            "a wave carries nothing, whatever is sent with it"
        );
        assert_eq!(waved(), r#"{"t":"waved"}"#);
        assert_eq!(ticket("0123abcd4567ef89"), r#"{"k":"0123abcd4567ef89","t":"asked"}"#);
        assert_eq!(ticket_from("0123ABCD4567ef89").as_deref(), Some("0123abcd4567ef89"));
        for bad in ["", "abc", "0123abcd4567ef8g", "../../etc", &"a".repeat(33)] {
            assert_eq!(ticket_from(bad), None, "{bad}");
        }
        let mut a = Answered { at: 10_000, ticket: "0123abcd4567ef89".into(), page: Some("/bit".into()), ghz: 6.4, loaded: None };
        assert_eq!(Answered::from_text(&a.to_text()), Some(a.clone()));
        assert!(a.fresh(10_000 + BACK_WITHIN_MS - 1) && !a.fresh(10_000 + BACK_WITHIN_MS));
        // Found in review: a load only counts if it is the page that asked, running no
        // slower than it asked to. A helper on another page, or at a gentler speed, is not it.
        assert!(a.could_be("/bit", 6.4) && a.could_be("/bit", 7.1));
        assert!(!a.could_be("/", 6.4), "another page must not take the asker's place");
        assert!(!a.could_be("/bit", 5.74), "2.53x does not answer for 3x");
        // Nor does one fine setting answer for the next: 2.54x is 5.76 GHz and 2.55x is 5.77.
        let fine = Answered { ghz: 5.77, ..a.clone() };
        assert!(fine.could_be("/bit", 5.77) && !fine.could_be("/bit", 5.76));
        let program = Answered { ticket: String::new(), page: None, ..a.clone() };
        assert!(program.could_be("/", 6.4) && program.could_be("/relay", 6.4) && !program.could_be("/", 5.74));
        // Until its page has been seen to load running, nobody is the page that came back.
        assert_eq!(a.is("0123abcd4567ef89", "/bit", 6.4, 12_000), None);
        a.loaded = Some((11_000, "/bit".into(), 6.4));
        assert_eq!(Answered::from_text(&a.to_text()), Some(a.clone()));
        assert_eq!(a.is("0123abcd4567ef89", "/bit", 6.4, 12_000), Some(6.4));
        // Not a helper reloading the same page, not another page, not late; not the asking
        // tab itself gone back to stock, which its speed gives away; and not a program's
        // request, which has no ticket for anybody to guess.
        assert_eq!(a.is("ffffffffffffffff", "/bit", 6.4, 12_000), None);
        assert_eq!(a.is("0123abcd4567ef89", "/", 6.4, 12_000), None);
        assert_eq!(a.is("0123abcd4567ef89", "/bit", 6.4, 11_000 + CLAIM_WITHIN_MS), None);
        assert_eq!(a.is("0123abcd4567ef89", "/bit", 3.6, 12_000), None, "restarted at stock");
        assert_eq!(program.is("", "/", 6.4, 12_000), None);

        let mut b = Back { at: 10_000, page: "/".into(), ghz: 6.4, flashed: None };
        assert_eq!(Back::from_text(&b.to_text()), Some(b.clone()));
        assert!(b.shows(10_000 + BACK_SHOWS_MS - 1) && !b.shows(10_000 + BACK_SHOWS_MS));
        assert_eq!(back(6.4, true), r#"{"ghz":6.4,"mine":true,"t":"back"}"#);
        assert_eq!(flashed(), r#"{"t":"flashed"}"#);
        let now = Now { pages: tally(["/"].into_iter()), planes: 0, jump: None, back: Some(b.returned(75_000)) };
        assert!(says(&now).ends_with("A page that asked for dry ice came back 1 minute ago and is running at 6.40 GHz."), "{}", says(&now));
        b.flashed = Some(80_000);
        let now = Now { back: Some(b.returned(90_000)), ..now };
        assert!(says(&now).ends_with("is running at 6.40 GHz. Its visitor flashed the lights."));
        assert_eq!(Now::from_json(&now.to_json()), now);
        assert_eq!(Back::from_text(&b.to_text()), Some(b));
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
