//! The roof.
//!
//! A ladder goes up from the wire. On the roofs you are a pair of boots, there is always one
//! more roof, and each has a thing on it. You can carry one thing. Putting it down leaves it
//! where it is put, for whoever comes next: not a copy, the thing itself. So a roof holds what
//! strangers have left there, and a bare patch says that somebody has been.
//!
//! None of that is said on any page a visitor reads, and that is deliberate: a reader finds
//! out they can hold one thing by trying to hold two. This file is where it is written down.
//!
//! The rules:
//! - A thing is known by the roof it began on, and that number fixes what kind of thing it is.
//! - One thing in hand. Taking another puts the first down where you stand.
//! - A thing in hand is on the roof its carrier last stepped to. Reading changes nothing here,
//!   as everywhere on this site, so a carrier crosses with a POST and that is what moves the
//!   thing; arrive anywhere else (by a link, or by typing an address) and it has not come.
//!   When its carrier has not taken a step for half an hour it lies on that roof, as if put
//!   down.
//! - Walking always holds. Running reaches further the more dry ice the site holds; carrying
//!   anything halves the reach; and carrying something heavy, the wire lets go. A fall lands
//!   on the first roof of the district, and the thing stays on the roof that was run from.
//! - A thing struck with something heavy is dented, for everybody, from then on.
//! - A landmark roof's thing is part of the roof and cannot be carried off.
//! - Nothing moves by itself.
//!
//! The words are not in this file. The things, the places and the roof's own sentences are
//! tables written by their author and copied in unchanged (`roof/*.tsv`).

use crate::clock;
use crate::doc::{Act, Doc, Link};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::OnceLock;

const THINGS_TSV: &str = include_str!("roof/things.tsv");
const DISTRICTS_TSV: &str = include_str!("roof/districts.tsv");
const LANDMARKS_TSV: &str = include_str!("roof/landmarks.tsv");
const BARE_TSV: &str = include_str!("roof/bare.tsv");
const SAYS_TSV: &str = include_str!("roof/says.tsv");

/// How long a carrier may go without a step before what they hold is lying where they stood.
pub const IDLE_MS: u64 = 30 * 60 * 1000;

/// The highest roof with an address. Beyond it the arithmetic would still work; the limit
/// only keeps a number in an address from being absurd.
pub const TOP: u64 = 999_999_999;

/// How many of the things strangers have left on one roof are shown: the top of the heap.
pub const HEAP: usize = 12;

/// A kind of thing: what it is called, what can be done to it, and what it says for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    /// Stable and lowercase: what it is drawn from.
    pub key: &'static str,
    /// With its article: "a brass hotel bell".
    pub name: &'static str,
    pub verb: &'static str,
    pub tags: Vec<&'static str>,
    /// What moves on the next roof before a reader knows what it is.
    pub distant: &'static str,
    /// The close-up, on the roof it began on.
    pub revealed: &'static str,
    /// What happens when its verb is done with empty hands.
    pub does: &'static str,
    /// What happens instead when the reader is carrying something with a given tag.
    pub with: Vec<(&'static str, &'static str)>,
    /// What is added to the close-up once it has been hit with something heavy.
    pub dented: &'static str,
}

impl Thing {
    #[must_use]
    pub fn is(&self, tag: &str) -> bool {
        self.tags.contains(&tag)
    }

    fn from(row: &HashMap<&'static str, &'static str>) -> Option<Thing> {
        let cell = |name: &str| row.get(name).copied().unwrap_or("");
        let with: Vec<(&str, &str)> = [("with1_tag", "with1"), ("with2_tag", "with2")]
            .iter()
            .map(|(t, s)| (cell(t), cell(s)))
            .filter(|(t, s)| !t.is_empty() && !s.is_empty())
            .collect();
        (!cell("key").is_empty() && !cell("name").is_empty()).then(|| Thing {
            key: cell("key"),
            name: cell("name"),
            verb: cell("verb"),
            tags: cell("tags").split(',').map(str::trim).filter(|t| !t.is_empty()).collect(),
            distant: cell("distant"),
            revealed: cell("revealed"),
            does: cell("does"),
            with,
            dented: cell("dented"),
        })
    }
}

/// A stretch of roofs with a character of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct District {
    pub name: &'static str,
    pub first: u64,
    pub scenes: Vec<&'static str>,
}

/// A roof written out by hand. Its thing is part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landmark {
    pub roof: u64,
    pub title: &'static str,
    pub scene: &'static str,
    pub thing: Thing,
}

/// What a roof has to poke when its own thing has been carried off. It cannot be carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bare {
    pub key: &'static str,
    pub verb: &'static str,
    pub distant: &'static str,
    pub revealed: &'static str,
    pub does: &'static str,
}

/// One table: the header names the columns, so their order is the author's business.
fn table(tsv: &'static str) -> Vec<HashMap<&'static str, &'static str>> {
    let mut lines = tsv.lines().filter(|l| !l.trim().is_empty());
    let header: Vec<&str> = lines.next().unwrap_or("").split('\t').map(str::trim).collect();
    lines.map(|line| header.iter().copied().zip(line.split('\t').map(str::trim)).collect()).collect()
}

/// Every kind of thing an ordinary roof can begin with, in the order its author wrote them.
#[must_use]
pub fn things() -> &'static [Thing] {
    static THINGS: OnceLock<Vec<Thing>> = OnceLock::new();
    THINGS.get_or_init(|| table(THINGS_TSV).iter().filter_map(Thing::from).collect())
}

/// The districts, lowest first.
#[must_use]
pub fn districts() -> &'static [District] {
    static DISTRICTS: OnceLock<Vec<District>> = OnceLock::new();
    DISTRICTS.get_or_init(|| {
        let mut all: Vec<District> = table(DISTRICTS_TSV)
            .into_iter()
            .filter_map(|row| {
                let cell = |name: &str| row.get(name).copied().unwrap_or("");
                let first = cell("first_roof").parse::<u64>().ok()?;
                let scenes: Vec<&str> = ["scene1", "scene2", "scene3"].iter().map(|s| cell(s)).filter(|s| !s.is_empty()).collect();
                (!cell("name").is_empty() && !scenes.is_empty()).then(|| District { name: cell("name"), first, scenes })
            })
            .collect();
        all.sort_by_key(|d| d.first);
        all
    })
}

#[must_use]
pub fn landmarks() -> &'static [Landmark] {
    static LANDMARKS: OnceLock<Vec<Landmark>> = OnceLock::new();
    LANDMARKS.get_or_init(|| {
        table(LANDMARKS_TSV)
            .iter()
            .filter_map(|row| {
                let cell = |name: &str| row.get(name).copied().unwrap_or("");
                let roof = cell("roof").parse::<u64>().ok().filter(|n| (1..=TOP).contains(n))?;
                Some(Landmark { roof, title: cell("title"), scene: cell("scene"), thing: Thing::from(row)? })
            })
            .collect()
    })
}

#[must_use]
pub fn landmark(n: u64) -> Option<&'static Landmark> {
    landmarks().iter().find(|l| l.roof == n)
}

#[must_use]
pub fn bares() -> &'static [Bare] {
    static BARES: OnceLock<Vec<Bare>> = OnceLock::new();
    BARES.get_or_init(|| {
        table(BARE_TSV)
            .iter()
            .filter_map(|row| {
                let cell = |name: &str| row.get(name).copied().unwrap_or("");
                (!cell("key").is_empty() && !cell("revealed").is_empty()).then(|| Bare {
                    key: cell("key"),
                    verb: cell("verb"),
                    distant: cell("distant"),
                    revealed: cell("revealed"),
                    does: cell("does"),
                })
            })
            .collect()
    })
}

/// The roof's own sentences, each with the variants its author wrote.
fn says() -> &'static HashMap<&'static str, Vec<&'static str>> {
    static SAYS: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();
    SAYS.get_or_init(|| {
        let mut all: HashMap<&str, Vec<&str>> = HashMap::new();
        for row in table(SAYS_TSV) {
            if let (Some(key), Some(text)) = (row.get("key").copied(), row.get("text").copied())
                && !key.is_empty()
                && !text.is_empty()
            {
                all.entry(key).or_default().push(text);
            }
        }
        all
    })
}

/// The plain version of each of the roof's sentences, used where its author wrote none.
const PLAIN: &[(&str, &str)] = &[
    ("took", "You pick up {name}."),
    ("swapped", "You put {old} down and pick up {name}."),
    ("put", "You put {the} down. It stays here."),
    ("carrying", "You are carrying {name}."),
    ("left", "Somebody has left {name} here."),
    ("more", "There is more underneath."),
    ("landed", "You come down on roof {n}."),
    ("fell", "The wire let go at roof {n}. Far along, on roof {n}, something of yours catches the light."),
    ("slipped", "The wire lets go before you are off the roof. You are still here, and so is {the}, lying where it fell."),
    ("dented", "It has a dent in it now."),
    ("gone", "It is not here any more. Somebody was quicker."),
    ("empty", "You arrive with nothing in your hands."),
    ("elsewhere", "You arrive with nothing in your hands. What you were carrying is still on roof {n}."),
    ("fixed", "It does not come away."),
    ("busy", "Not just now."),
    ("patch", "There is a clean patch on the tar where something stood."),
    ("bare_next", "The next roof has a bare look about it."),
];

/// One of the roof's sentences for roof `n`, with the names filled in.
fn say(key: &str, n: u64, fill: &[(&str, &str)]) -> String {
    let variants = says().get(key);
    let template = match variants {
        Some(all) if !all.is_empty() => all[pick(n, 0x7361_7973 ^ u64::try_from(key.len()).unwrap_or(0), all.len())],
        _ => PLAIN.iter().find(|(k, _)| *k == key).map_or("", |(_, text)| *text),
    };
    let mut out = template.replace("{n}", &fill.iter().find(|(k, _)| *k == "n").map_or_else(|| n.to_string(), |(_, v)| (*v).to_string()));
    for (name, value) in fill {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// A well-mixed number from a roof's number: the same on every visit, and nothing like its
/// neighbours'. (`SplitMix64`.)
fn mix(n: u64) -> u64 {
    let mut z = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What a roof is drawn from: 32 bits, fixed by its number.
#[must_use]
pub fn seed(n: u64) -> u32 {
    u32::try_from(mix(n ^ 0x526F_6F66) >> 32).unwrap_or(0)
}

fn pick(n: u64, salt: u64, len: usize) -> usize {
    usize::try_from(mix(n ^ salt) % u64::try_from(len.max(1)).unwrap_or(1)).unwrap_or(0)
}

/// The kind of the thing that began on roof `id`. A landmark's is its own. Elsewhere an
/// even roof draws from the even half of the table and an odd roof from the odd half, which
/// is all it takes for two roofs side by side never to begin with the same kind.
#[must_use]
pub fn kind(id: u64) -> &'static Thing {
    if let Some(l) = landmark(id) {
        return &l.thing;
    }
    let all = things();
    let odd = usize::from(id % 2 == 1 && all.len() > 1);
    let half = (all.len() + 1 - odd) / 2;
    let index = 2 * pick(id, 0x7468_696E_6773, half) + odd;
    &all[index.min(all.len().saturating_sub(1))]
}

/// A landmark's thing is part of the roof.
#[must_use]
pub fn fixed(id: u64) -> bool {
    landmark(id).is_some()
}

#[must_use]
pub fn district(n: u64) -> &'static District {
    let all = districts();
    all.iter().rev().find(|d| d.first <= n).unwrap_or(&all[0])
}

/// What a roof looks like on arriving: a landmark's own scene, or one of its district's
/// sentences, always the same one.
#[must_use]
pub fn scene(n: u64) -> &'static str {
    if let Some(l) = landmark(n).filter(|l| !l.scene.is_empty()) {
        return l.scene;
    }
    let d = district(n);
    d.scenes[pick(n, 0x0073_6365_6E65, d.scenes.len()).min(d.scenes.len() - 1)]
}

/// What a stripped roof `n` has to poke, if anything has been written for stripped roofs.
#[must_use]
pub fn bare(n: u64) -> Option<&'static Bare> {
    let all = bares();
    (!all.is_empty()).then(|| &all[pick(n, 0x6261_7265, all.len())])
}

/// How many roofs a run reaches with empty boots. The pot sets it: the stride is the one the
/// chip could hold on the dry ice there is, so in dry air it is six and it grows from there.
#[must_use]
pub fn reach(grams: f64) -> u64 {
    [(4.0_f32, 16), (3.5, 12), (3.0, 9)]
        .into_iter()
        .find(|(pace, _)| clock::needed_g(*pace).is_some_and(|need| grams > need))
        .map_or(6, |(_, roofs)| roofs)
}

/// What a run from a roof comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Lands(u64),
    /// The wire let go: the reader is on this roof now, and what they carried is not.
    Falls(u64),
}

/// Run from `from`. Empty boots always hold and reach furthest. Carrying halves the reach.
/// Carrying something heavy, the wire lets go.
#[must_use]
pub fn run(from: u64, grams: f64, carrying: Option<&Thing>) -> Outcome {
    match carrying {
        Some(thing) if thing.is("heavy") => Outcome::Falls(district(from).first),
        Some(_) => Outcome::Lands((from + reach(grams) / 2).min(TOP)),
        None => Outcome::Lands((from + reach(grams)).min(TOP)),
    }
}

/// A ticket for the one thing a reader holds: sixteen hex digits. It rides in the address,
/// says nothing about anybody, and is worth exactly the thing it is for.
#[must_use]
pub fn ticket(raw: &str) -> Option<&str> {
    (raw.len() == 16 && raw.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(raw)
}

/// One of the things that change something, each a POST.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Take,
    Put,
    Run,
    Hit,
    /// One roof on, bringing what is carried.
    Cross,
    /// One roof back, bringing what is carried.
    Back,
}

/// Read an address: `/roof` is roof 1, `/roof/47` is roof 47, and `/roof/47/take` is a step.
#[must_use]
pub fn parse(path: &str) -> Option<(u64, Option<Step>)> {
    let rest = path.strip_prefix("/roof")?;
    if !rest.is_empty() && !rest.starts_with('/') {
        return None;
    }
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let Some(number) = parts.next() else { return Some((1, None)) };
    let n = number
        .parse::<u64>()
        .ok()
        .filter(|n| (1..=TOP).contains(n) && number.bytes().all(|b| b.is_ascii_digit()) && !number.starts_with('0'))?;
    let step = match parts.next() {
        None => None,
        Some("take") => Some(Step::Take),
        Some("put") => Some(Step::Put),
        Some("run") => Some(Step::Run),
        Some("hit") => Some(Step::Hit),
        Some("cross") => Some(Step::Cross),
        Some("back") => Some(Step::Back),
        Some(_) => return None,
    };
    parts.next().is_none().then_some((n, step))
}

/// Where one thing is, as the record has it. A thing with no line is lying on its own roof,
/// undented. `roof` is where it lies, or where its carrier last stepped to while `hand` holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub origin: u64,
    pub roof: u64,
    pub hand: Option<String>,
    /// When it was last put down, picked up, or carried a step.
    pub at: u64,
    pub dented: bool,
}

impl Row {
    /// In the hands of somebody who has moved lately.
    #[must_use]
    pub fn held(&self, now: u64) -> bool {
        self.hand.is_some() && self.at.saturating_add(IDLE_MS) > now
    }

    fn lies_on(&self, roof: u64, now: u64) -> bool {
        self.roof == roof && !self.held(now)
    }
}

/// A thing lying on a roof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lying {
    pub id: u64,
    /// It began on this roof.
    pub its_own: bool,
    pub dented: bool,
    /// It is part of the roof and cannot be carried.
    pub fixed: bool,
}

/// What a reader can see of the next roof from this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glimpse {
    /// A thing, by the roof it began on.
    Thing(u64),
    Bare,
}

/// What the last step was, said once on the page it led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Just {
    Took,
    /// Put down the thing with this id to take another.
    Swapped(u64),
    Put(u64),
    Landed,
    /// Fell from this roof, leaving the thing with this id on it.
    Fell(u64, u64),
    Dented,
    /// Reached for something that was no longer there.
    Gone,
    /// Tried to take what is part of the roof.
    Fixed,
    /// Too many steps this hour.
    Busy,
}

impl Just {
    /// As it rides in an address.
    #[must_use]
    pub fn word(self) -> String {
        match self {
            Just::Swapped(id) => format!("swapped-{id}"),
            Just::Put(id) => format!("put-{id}"),
            Just::Fell(from, id) => format!("fell-{from}-{id}"),
            other => other.name().to_string(),
        }
    }

    #[must_use]
    pub fn read(raw: &str) -> Option<Just> {
        let mut parts = raw.split('-');
        let number = |p: Option<&str>| p.and_then(|n| n.parse::<u64>().ok()).filter(|n| (1..=TOP).contains(n));
        let just = match parts.next()? {
            "took" => Just::Took,
            "swapped" => Just::Swapped(number(parts.next())?),
            "put" => Just::Put(number(parts.next())?),
            "landed" => Just::Landed,
            "fell" => Just::Fell(number(parts.next())?, number(parts.next())?),
            "dented" => Just::Dented,
            "gone" => Just::Gone,
            "fixed" => Just::Fixed,
            "busy" => Just::Busy,
            _ => return None,
        };
        parts.next().is_none().then_some(just)
    }

    /// The one word a program is given for it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Just::Took => "took",
            Just::Swapped(_) => "swapped",
            Just::Put(_) => "put",
            Just::Landed => "landed",
            Just::Fell(..) => "fell",
            Just::Dented => "dented",
            Just::Gone => "gone",
            Just::Fixed => "fixed",
            Just::Busy => "busy",
        }
    }
}

/// What a reader has just poked: a thing lying here, or the bare roof itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Did {
    Thing(u64),
    Bare,
}

impl Did {
    #[must_use]
    pub fn read(raw: &str) -> Option<Did> {
        if raw == "bare" {
            return Some(Did::Bare);
        }
        raw.parse::<u64>().ok().filter(|n| (1..=TOP).contains(n)).map(Did::Thing)
    }
}

/// One roof as one reader finds it.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub number: u64,
    /// What lies here: the roof's own thing first, then the top of what strangers have left.
    pub here: Vec<Lying>,
    /// Strangers have left more here than is shown.
    pub more: bool,
    /// The roof's own thing is not on it.
    pub bare: bool,
    /// The thing this reader holds, and the ticket for it.
    pub hand: Option<(u64, String)>,
    /// The reader showed a ticket, and it holds nothing here.
    pub empty_handed: bool,
    /// The ticket the reader showed, whatever it holds.
    pub ticket: Option<String>,
    /// The roof that ticket's thing is on instead, if it is still in a hand somewhere else.
    pub elsewhere: Option<u64>,
    /// What can be seen of the next roof. `None` on the last roof there is.
    pub next: Option<Glimpse>,
    /// The dry ice in the site, which sets how far a run reaches.
    pub grams: f64,
    pub just: Option<Just>,
    pub did: Option<Did>,
}

impl View {
    /// Put a roof together from the lines of the record that touch it: its own thing's, the
    /// next roof's own thing's, the one this reader's ticket is for, and those of the things
    /// lying on either roof.
    #[must_use]
    pub fn from_rows(number: u64, ticket: Option<&str>, rows: &[Row], now: u64, grams: f64) -> View {
        let strangers_on = |roof: u64| {
            let mut found: Vec<&Row> = Vec::new();
            for r in rows.iter().filter(|r| r.origin != roof && r.lies_on(roof, now)) {
                if !found.iter().any(|f| f.origin == r.origin) {
                    found.push(r);
                }
            }
            found.sort_by(|a, b| b.at.cmp(&a.at).then(a.origin.cmp(&b.origin)));
            found
        };
        let own_on = |roof: u64| {
            let own = rows.iter().find(|r| r.origin == roof);
            (own.is_none_or(|r| r.lies_on(roof, now)), own.is_some_and(|r| r.dented))
        };
        let (own_here, own_dented) = own_on(number);
        let strangers = strangers_on(number);
        let mut here = Vec::new();
        if own_here {
            here.push(Lying { id: number, its_own: true, dented: own_dented, fixed: fixed(number) });
        }
        here.extend(strangers.iter().take(HEAP).map(|r| Lying { id: r.origin, its_own: false, dented: r.dented, fixed: false }));
        let ticketed = ticket.and_then(|t| rows.iter().find(|r| r.held(now) && r.hand.as_deref() == Some(t)));
        let held = ticketed.filter(|r| r.roof == number);
        let next = (number < TOP).then(|| {
            let there = number + 1;
            if own_on(there).0 {
                Glimpse::Thing(there)
            } else {
                strangers_on(there).first().map_or(Glimpse::Bare, |r| Glimpse::Thing(r.origin))
            }
        });
        View {
            number,
            here,
            more: strangers.len() > HEAP,
            bare: !own_here,
            hand: held.zip(ticket).map(|(r, t)| (r.origin, t.to_string())),
            empty_handed: ticket.is_some() && held.is_none(),
            ticket: ticket.map(str::to_string),
            elsewhere: ticketed.filter(|r| r.roof != number).map(|r| r.roof),
            next,
            grams,
            just: None,
            did: None,
        }
    }

    /// The kind of thing in hand.
    #[must_use]
    pub fn carried(&self) -> Option<&'static Thing> {
        self.hand.as_ref().map(|(id, _)| kind(*id))
    }

    /// This roof's address, with the ticket for whatever is in hand. A ticket is only any use
    /// on the roof its thing is on, so no link to another roof carries one.
    #[must_use]
    pub fn at(&self, extra: &str) -> String {
        let n = self.number;
        let mut query: Vec<String> = Vec::new();
        if !extra.is_empty() {
            query.push(extra.to_string());
        }
        if let Some((_, ticket)) = &self.hand {
            query.push(format!("hand={ticket}"));
        }
        if query.is_empty() { format!("/roof/{n}") } else { format!("/roof/{n}?{}", query.join("&")) }
    }

    /// The step that carries what is in hand one roof on or back. `None` with empty hands,
    /// which need no step: a link will do.
    fn carry(&self, step: &str, label: String) -> Option<Act> {
        self.hand.as_ref().map(|_| Act::new(label, format!("/roof/{}/{step}", self.number), self.fields(None)))
    }

    fn fields(&self, thing: Option<u64>) -> Vec<(String, String)> {
        let mut fields = Vec::new();
        if let Some(id) = thing {
            fields.push(("thing".to_string(), id.to_string()));
        }
        if let Some((_, ticket)) = &self.hand {
            fields.push(("hand".to_string(), ticket.clone()));
        }
        fields
    }

    /// Where a run from here comes down.
    #[must_use]
    pub fn runs_to(&self) -> Outcome {
        run(self.number, self.grams, self.carried())
    }

    /// What the reader can see of the next roof, in a sentence.
    fn glimpse(&self) -> Option<String> {
        Some(match self.next? {
            Glimpse::Thing(id) => kind(id).distant.to_string(),
            Glimpse::Bare => bare(self.number + 1).map_or_else(|| say("bare_next", self.number, &[]), |b| b.distant.to_string()),
        })
    }

    /// What poking the thing just poked came to.
    fn outcome(&self) -> Option<&'static str> {
        match self.did? {
            Did::Thing(id) => self.here.iter().find(|l| l.id == id).map(|l| outcome_of(kind(l.id), self.carried())),
            Did::Bare => self.bare.then(|| bare(self.number)).flatten().map(|b| b.does),
        }
    }

    /// What the last step was, in a sentence. It says what happened and never why.
    fn said(&self) -> Option<String> {
        let n = self.number;
        let held = self.carried().map(|t| t.name);
        let sentence = match self.just {
            Some(Just::Took) => say("took", n, &[("name", held?), ("the", &the(held?))]),
            Some(Just::Swapped(old)) => say("swapped", n, &[("name", held?), ("the", &the(held?)), ("old", &the(kind(old).name))]),
            Some(Just::Put(id)) => say("put", n, &[("name", kind(id).name), ("the", &the(kind(id).name))]),
            Some(Just::Landed) => say("landed", n, &[]),
            Some(Just::Fell(from, id)) if from == n => say("slipped", n, &[("name", kind(id).name), ("the", &the(kind(id).name))]),
            Some(Just::Fell(from, id)) => {
                say("fell", n, &[("n", &from.to_string()), ("name", kind(id).name), ("the", &the(kind(id).name))])
            }
            Some(Just::Dented) => say("dented", n, &[]),
            Some(Just::Gone) => say("gone", n, &[]),
            Some(Just::Fixed) => say("fixed", n, &[]),
            Some(Just::Busy) => say("busy", n, &[]),
            None if self.empty_handed => match self.elsewhere {
                Some(there) => say("elsewhere", n, &[("n", &there.to_string())]),
                None => say("empty", n, &[]),
            },
            None => return None,
        };
        (!sentence.is_empty()).then_some(sentence)
    }
}

fn capital(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// "a brass hotel bell" as "the brass hotel bell".
fn the(name: &str) -> String {
    let bare = name.strip_prefix("a ").or_else(|| name.strip_prefix("an ")).or_else(|| name.strip_prefix("the ")).unwrap_or(name);
    format!("the {bare}")
}

/// What happens when a thing's verb is done, given what the reader carries.
fn outcome_of(thing: &Thing, carried: Option<&Thing>) -> &'static str {
    carried.and_then(|c| thing.with.iter().find(|(tag, _)| c.is(tag)).map(|(_, text)| *text)).unwrap_or(thing.does)
}

/// What the page says of a thing lying here.
fn close_up(lying: Lying, n: u64) -> String {
    let thing = kind(lying.id);
    let first = if lying.its_own {
        thing.revealed.to_string()
    } else {
        say("left", n ^ lying.id, &[("name", thing.name), ("the", &the(thing.name))])
    };
    if lying.dented && !thing.dented.is_empty() { format!("{first} {}", thing.dented) } else { first }
}

/// What a roof is called at the top of its page.
#[must_use]
pub fn title(n: u64) -> String {
    match landmark(n).map(|l| l.title).filter(|t| !t.is_empty()) {
        Some(title) => format!("Roof {n} · {title}"),
        None => format!("Roof {n}"),
    }
}

/// The roof, in every rendering. Nothing here explains anything.
#[must_use]
pub fn doc(view: &View) -> Doc {
    let n = view.number;
    let mut doc = Doc::new(title(n), format!("/roof/{n}"));
    doc.description = "A roof.".into();
    doc = doc.para(scene(n));
    if let Some(sentence) = view.said() {
        doc = doc.para(sentence);
    }
    let carried = view.carried();
    let did_thing = match view.did {
        Some(Did::Thing(id)) => Some(id),
        _ => None,
    };
    for lying in &view.here {
        let thing = kind(lying.id);
        doc = doc.para(close_up(*lying, n));
        if did_thing == Some(lying.id) {
            doc = doc.para(outcome_of(thing, carried));
        }
        if !thing.verb.is_empty() {
            doc = doc.links(vec![Link::new(
                format!("{} {}", capital(thing.verb), the(thing.name)),
                view.at(&format!("do={}", lying.id)),
                "",
            )]);
        }
        let mut acts = Vec::new();
        if !lying.fixed {
            acts.push(Act::new(format!("Take {}", the(thing.name)), format!("/roof/{n}/take"), view.fields(Some(lying.id))));
        }
        if let Some(held) = carried.filter(|c| c.is("heavy") && !lying.dented) {
            acts.push(Act::new(
                format!("Hit {} with {}", the(thing.name), the(held.name)),
                format!("/roof/{n}/hit"),
                view.fields(Some(lying.id)),
            ));
        }
        if !acts.is_empty() {
            doc = doc.acts(acts);
        }
    }
    if view.more {
        doc = doc.para(say("more", n, &[]));
    }
    if view.bare {
        match bare(n) {
            Some(b) => {
                doc = doc.para(b.revealed);
                if view.did == Some(Did::Bare) {
                    doc = doc.para(b.does);
                }
                if !b.verb.is_empty() {
                    doc = doc.links(vec![Link::new(format!("{} it", capital(b.verb)), view.at("do=bare"), "")]);
                }
            }
            None => doc = doc.para(say("patch", n, &[])),
        }
    }
    if let Some(held) = carried {
        doc = doc.para(say("carrying", n, &[("name", held.name), ("the", &the(held.name))])).acts(vec![Act::new(
            format!("Put {} down", the(held.name)),
            format!("/roof/{n}/put"),
            view.fields(None),
        )]);
    }
    // Empty boots go by links. Boots that carry something take a step, which is what brings
    // the thing along; the words on the page are the same either way.
    let (mut ways, mut steps) = (Vec::new(), Vec::new());
    if let Some(glimpse) = view.glimpse() {
        doc = doc.para(glimpse);
        let label = format!("Cross to roof {}", n + 1);
        match view.carry("cross", label.clone()) {
            Some(step) => steps.push(step),
            None => ways.push(Link::new(label, format!("/roof/{}", n + 1), "")),
        }
    }
    if n > 1 {
        let label = format!("Back to roof {}", n - 1);
        match view.carry("back", label.clone()) {
            Some(step) => steps.push(step),
            None => ways.push(Link::new(label, format!("/roof/{}", n - 1), "")),
        }
    }
    if let Some(there) = view.elsewhere.filter(|_| view.hand.is_none()) {
        ways.push(Link::new(format!("Roof {there}"), format!("/roof/{there}?hand={}", view.ticket.as_deref().unwrap_or_default()), ""));
    }
    ways.push(Link::new("Climb down", "/", ""));
    if n < TOP {
        steps.push(Act::new("Run", format!("/roof/{n}/run"), view.fields(None)));
    }
    doc = doc.links(ways);
    if steps.is_empty() { doc } else { doc.acts(steps) }
}

fn form(fields: &[(String, String)]) -> String {
    fields.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&")
}

/// One snapshot for the drawing and the page. Only the real controls carry the ticket.
#[must_use]
pub fn drawing(view: &View, lamp: &str) -> String {
    let n = view.number;
    let carried = view.carried();
    let here: Vec<Value> = view
        .here
        .iter()
        .map(|l| {
            let t = kind(l.id);
            json!({ "id": l.id, "key": t.key, "verb": t.verb, "dented": l.dented,
                "its_own": l.its_own, "does": outcome_of(t, carried) })
        })
        .collect();
    let stripped = view.bare.then(|| bare(n)).flatten().map(|b| json!({ "key": b.key, "verb": b.verb, "does": b.does }));
    let next = view.next.map(|glimpse| {
        let key = match glimpse {
            Glimpse::Thing(id) => Some(kind(id).key),
            Glimpse::Bare => bare(n + 1).map(|b| b.key),
        };
        json!({ "number": n + 1, "seed": seed(n + 1), "key": key })
    });
    let lost = match view.just {
        Some(Just::Fell(from, id)) => json!({ "on": from, "key": kind(id).key }),
        _ => Value::Null,
    };
    let scene = json!({
        "number": n, "seed": seed(n), "bare": view.bare, "here": here, "stripped": stripped,
        "hand": carried.map(|t| json!({ "key": t.key, "tags": t.tags })), "next": next,
        "lamp": lamp, "just": view.just.map(Just::name), "lost": lost,
    });
    format!("<div id=\"roof\" data-roof=\"{}\"></div>\n", crate::html::escape(&scene.to_string()))
}

/// The same roof as numbers and words, for a program and for whatever draws it.
#[must_use]
pub fn json(view: &View) -> Value {
    let n = view.number;
    let thing_json = |id: u64| {
        let t = kind(id);
        json!({ "id": id, "key": t.key, "name": t.name, "verb": t.verb, "tags": t.tags })
    };
    let here: Vec<Value> = view
        .here
        .iter()
        .map(|l| {
            let mut v = thing_json(l.id);
            v["revealed"] = json!(close_up(*l, n));
            v["its_own"] = json!(l.its_own);
            v["dented"] = json!(l.dented);
            v["fixed"] = json!(l.fixed);
            v["do"] = json!(view.at(&format!("do={}", l.id)));
            v["take"] = if l.fixed {
                Value::Null
            } else {
                json!({ "method": "POST", "url": format!("/roof/{n}/take"), "body": form(&view.fields(Some(l.id))) })
            };
            v
        })
        .collect();
    // With something in hand, the way to the next roof or the last is a step and not a link.
    let carry = |step: &str| {
        view.hand.as_ref().map(|_| json!({ "method": "POST", "url": format!("/roof/{n}/{step}"), "body": form(&view.fields(None)) }))
    };
    let lost = match view.just {
        Some(Just::Fell(from, id)) => json!({ "on": from, "key": kind(id).key }),
        _ => Value::Null,
    };
    let next = view.next.map(|glimpse| {
        let there = n + 1;
        let (key, its_own) = match glimpse {
            Glimpse::Thing(id) => (Some(kind(id).key), id == there),
            Glimpse::Bare => (bare(there).map(|b| b.key), false),
        };
        json!({ "number": there, "seed": seed(there), "district": district(there).name, "key": key, "its_own": its_own,
                "bare": glimpse == Glimpse::Bare, "distant": view.glimpse(), "href": format!("/roof/{there}"), "cross": carry("cross") })
    });
    let stripped = view
        .bare
        .then(|| bare(n))
        .flatten()
        .map(|b| json!({ "key": b.key, "verb": b.verb, "revealed": b.revealed, "do": view.at("do=bare") }));
    json!({
        "number": n,
        "seed": seed(n),
        "district": district(n).name,
        "landmark": landmark(n).map(|l| l.title),
        "scene": scene(n),
        "here": here,
        "more": view.more,
        "bare": view.bare,
        "stripped": stripped,
        "hand": view.hand.as_ref().map(|(id, _)| thing_json(*id)),
        "next": next,
        "back": (n > 1).then(|| json!({ "number": n - 1, "href": format!("/roof/{}", n - 1), "cross": carry("back") })),
        "elsewhere": view.elsewhere.filter(|_| view.hand.is_none()).map(|there| json!({ "number": there, "href": format!("/roof/{there}?hand={}", view.ticket.as_deref().unwrap_or_default()) })),
        "down": "/",
        "put": view.hand.as_ref().map(|_| json!({ "method": "POST", "url": format!("/roof/{n}/put"), "body": form(&view.fields(None)) })),
        "run": (n < TOP).then(|| json!({ "method": "POST", "url": format!("/roof/{n}/run"), "body": form(&view.fields(None)) })),
        "just": view.just.map(Just::name),
        "said": view.said(),
        "did": view.outcome(),
        "lost": lost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    const NOW: u64 = 1_800_000_000_000;
    const MINE: &str = "4f1c9a2e7b6d0a13";

    fn row(origin: u64, roof: u64, hand: Option<&str>, age_ms: u64) -> Row {
        Row { origin, roof, hand: hand.map(str::to_string), at: NOW - age_ms, dented: false }
    }

    fn text(view: &View) -> String {
        let page = doc(view).render(Format::Text, &Ctx { origin: "https://example.test".into(), ..Default::default() });
        page.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// An ordinary roof well away from any landmark, with a light thing or a heavy one.
    fn ordinary(heavy: bool) -> u64 {
        (600..900).find(|n| !fixed(*n) && !fixed(n + 1) && kind(*n).is("heavy") == heavy).expect("such a roof")
    }

    #[test]
    fn drawing_uses_the_same_hand_and_hides_the_ticket() {
        let mut view = View::from_rows(1, None, &[], NOW, 0.0);
        let heavy = (2..1000).find(|id| kind(*id).is("heavy")).unwrap();
        view.hand = Some((heavy, MINE.into()));
        let image = drawing(&view, "on");
        assert!(!image.contains(MINE));
        assert!(image.contains(&crate::html::escape(outcome_of(kind(1), Some(kind(heavy))))));
        assert!(image.contains(kind(2).key));
        let top = View::from_rows(TOP, None, &[], NOW, 0.0);
        assert!(drawing(&top, "off").contains("&quot;next&quot;:null"));
    }

    #[test]
    fn the_tables_are_whole_and_every_thing_can_be_drawn_and_poked() {
        let all = things();
        assert!(all.len() >= 16, "{}", all.len());
        let landmark_things = landmarks().iter().map(|l| &l.thing);
        let mut keys: Vec<&str> = all.iter().chain(landmark_things.clone()).map(|t| t.key).collect();
        let before = keys.len();
        keys.sort_unstable();
        keys.dedup();
        // A landmark may be built around a thing that ordinary roofs have too.
        assert!(before - keys.len() <= landmarks().len(), "a key is what a thing is drawn from, so no two kinds share one");
        for t in all.iter().chain(landmark_things) {
            assert!(t.key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'), "{}", t.key);
            assert!(
                !t.name.is_empty() && !t.verb.is_empty() && !t.distant.is_empty() && !t.revealed.is_empty() && !t.does.is_empty(),
                "{}",
                t.key
            );
            assert!(
                t.name.starts_with("a ") || t.name.starts_with("an ") || t.name.starts_with("the "),
                "{} comes with its article",
                t.name
            );
            assert!(!t.tags.is_empty(), "{}", t.key);
            for cell in [t.name, t.distant, t.revealed, t.does, t.dented].into_iter().chain(t.with.iter().map(|(_, s)| *s)) {
                assert!(!cell.contains('{') && !cell.contains('<'), "{}: {cell}", t.key);
            }
        }
        assert!(all.iter().any(|t| t.is("heavy")) && all.iter().any(|t| !t.is("heavy")));
        let d = districts();
        assert_eq!(d[0].first, 1, "the first district begins at the ladder");
        assert!(d.windows(2).all(|w| w[0].first < w[1].first));
        let mut roofs: Vec<u64> = landmarks().iter().map(|l| l.roof).collect();
        roofs.dedup();
        assert_eq!(roofs.len(), landmarks().len(), "one landmark to a roof");
    }

    #[test]
    fn a_roof_is_the_same_on_every_visit_and_unlike_its_neighbour() {
        assert_eq!(seed(47), seed(47));
        assert_ne!(seed(47), seed(48));
        assert_eq!(kind(47), kind(47));
        assert!((1..3000).all(|n| kind(n).key != kind(n + 1).key), "two roofs side by side never begin with the same thing");
        let seen: std::collections::HashSet<&str> = (1..3000).map(|n| kind(n).key).collect();
        assert!(seen.len() >= things().len(), "every kind of thing turns up somewhere: {} of {}", seen.len(), things().len());
        assert_eq!(district(1).first, 1);
        assert_eq!(scene(47), scene(47));
        assert_eq!(district(TOP).first, districts().last().expect("a district").first);
    }

    #[test]
    fn an_address_is_a_roof_or_a_step_on_one() {
        assert_eq!(parse("/roof"), Some((1, None)));
        assert_eq!(parse("/roof/"), Some((1, None)));
        assert_eq!(parse("/roof/47"), Some((47, None)));
        assert_eq!(parse("/roof/47/"), Some((47, None)));
        assert_eq!(parse("/roof/47/take"), Some((47, Some(Step::Take))));
        assert_eq!(parse("/roof/47/put"), Some((47, Some(Step::Put))));
        assert_eq!(parse("/roof/47/run"), Some((47, Some(Step::Run))));
        assert_eq!(parse("/roof/47/hit"), Some((47, Some(Step::Hit))));
        assert_eq!(parse("/roof/47/cross"), Some((47, Some(Step::Cross))));
        assert_eq!(parse("/roof/47/back"), Some((47, Some(Step::Back))));
        assert_eq!(parse("/roof/999999999"), Some((TOP, None)));
        for bad in [
            "/roof/0",
            "/roof/-1",
            "/roof/+1",
            "/roof/047",
            "/roof/1000000000",
            "/roof/x",
            "/roof/47/fly",
            "/roof/47/take/now",
            "/roofs",
            "/roof47",
            "/roo",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
        assert_eq!(ticket(MINE), Some(MINE));
        for bad in ["", "4F1C9A2E7B6D0A13", "4f1c9a2e7b6d0a1", "4f1c9a2e7b6d0a13 ", "zzzzzzzzzzzzzzzz", "4f1c9a2e7b6d0a13&"] {
            assert_eq!(ticket(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn an_untouched_roof_holds_its_own_thing_and_a_touched_one_shows_it() {
        let n = ordinary(false);
        let fresh = View::from_rows(n, None, &[], NOW, 0.0);
        assert_eq!(fresh.here, [Lying { id: n, its_own: true, dented: false, fixed: false }]);
        assert!(!fresh.bare && fresh.hand.is_none() && !fresh.more && fresh.next == Some(Glimpse::Thing(n + 1)));
        assert!(text(&fresh).contains(kind(n).revealed), "{}", text(&fresh));
        assert!(text(&fresh).contains(kind(n + 1).distant), "the next roof's thing is seen moving: {}", text(&fresh));
        // Its own thing was carried off and put down far away; two strangers' things lie here,
        // and the next roof has been stripped and left with somebody's thing on it.
        let rows =
            [row(n, n + 40, None, 5000), row(12, n, None, 9000), row(13, n, None, 100), row(n + 1, 3, None, 100), row(20, n + 1, None, 50)];
        let v = View::from_rows(n, None, &rows, NOW, 0.0);
        assert!(v.bare);
        assert_eq!(v.here.iter().map(|l| (l.id, l.its_own)).collect::<Vec<_>>(), [(13, false), (12, false)], "the newest is on top");
        assert_eq!(v.next, Some(Glimpse::Thing(20)), "what is seen on the next roof is what is really there");
        assert!(text(&v).contains(kind(20).distant), "{}", text(&v));
        let left: u64 = 12;
        assert!(text(&v).contains(&say("left", n ^ left, &[("name", kind(left).name)])), "{}", text(&v));
        assert!(!text(&v).contains(kind(n).revealed));
        // A roof with nothing on it at all.
        let stripped = View::from_rows(n, None, &[row(n, 7, None, 5), row(n + 1, 7, None, 5)], NOW, 0.0);
        assert!(stripped.bare && stripped.here.is_empty());
        assert_eq!(stripped.next, Some(Glimpse::Bare));
    }

    #[test]
    fn only_the_top_of_a_heap_is_shown() {
        let n = ordinary(false);
        let rows: Vec<Row> = (1..=20).map(|i| row(2000 + i, n, None, i * 1000)).collect();
        let v = View::from_rows(n, None, &rows, NOW, 0.0);
        assert_eq!(v.here.len(), 1 + HEAP);
        assert!(v.more);
        assert_eq!(v.here[1].id, 2001, "the most recently left is on top");
        assert!(text(&v).contains(&say("more", n, &[])), "{}", text(&v));
    }

    #[test]
    fn a_thing_in_hand_is_where_its_carrier_is_and_lies_there_when_they_stop() {
        let n = ordinary(false);
        // Picked up on roof n and carried one roof on.
        let rows = [row(n, n + 1, Some(MINE), 60_000)];
        let mine = View::from_rows(n + 1, Some(MINE), &rows, NOW, 0.0);
        assert_eq!(mine.hand, Some((n, MINE.to_string())));
        assert!(!mine.empty_handed);
        assert!(text(&mine).contains(&say("carrying", n + 1, &[("name", kind(n).name)])), "{}", text(&mine));
        // Somebody else sees neither the thing nor a hand.
        let another = View::from_rows(n + 1, Some("0000000000000000"), &rows, NOW, 0.0);
        assert!(another.hand.is_none() && another.empty_handed && !another.here.iter().any(|l| l.id == n));
        assert!(View::from_rows(n, None, &rows, NOW, 0.0).bare, "its own roof is bare while it is carried");
        // With something in hand the way on and the way back are steps, and no link to
        // another roof carries the ticket: reading a roof moves nothing.
        let page = text(&mine);
        assert!(page.contains(&format!("curl -X POST https://example.test/roof/{}/cross -d 'hand={MINE}'", n + 1)), "{page}");
        assert!(page.contains(&format!("curl -X POST https://example.test/roof/{}/back -d 'hand={MINE}'", n + 1)), "{page}");
        assert!(!page.contains(&format!("/roof/{}.txt", n + 2)) && !page.contains(&format!("/roof/{n}.txt")), "{page}");
        // Its carrier turns up one roof on by following a link, or twenty roofs away by typing
        // an address: either way the thing has not come, and the page says where it still is.
        for there in [n + 2, n + 21] {
            let far = View::from_rows(there, Some(MINE), &rows, NOW, 0.0);
            assert!(far.hand.is_none() && far.empty_handed);
            assert_eq!(far.elsewhere, Some(n + 1));
            assert!(text(&far).contains(&say("elsewhere", there, &[("n", &(n + 1).to_string())])), "{}", text(&far));
            assert!(text(&far).contains(&format!("/roof/{}?hand={MINE}", n + 1)), "the way back to it: {}", text(&far));
        }
        // Empty boots go by plain links.
        let empty = text(&View::from_rows(n + 1, None, &rows, NOW, 0.0));
        assert!(empty.contains(&format!("/roof/{}.txt", n + 2)) && !empty.contains("/cross"), "{empty}");
        // Half an hour without a step, and it lies where its carrier last stood.
        let stale = [row(n, n + 1, Some(MINE), IDLE_MS + 1)];
        let later = View::from_rows(n + 1, Some(MINE), &stale, NOW, 0.0);
        assert!(later.hand.is_none());
        assert!(later.here.iter().any(|l| l.id == n && !l.its_own), "{:?}", later.here);
        assert!(View::from_rows(n, None, &stale, NOW, 0.0).bare, "nothing goes home by itself");
    }

    #[test]
    fn ice_makes_a_run_reach_further_and_what_is_carried_decides_the_rest() {
        assert_eq!((reach(0.0), reach(11.0), reach(12.0), reach(45.0), reach(400.0)), (6, 6, 9, 12, 16));
        let light = things().iter().find(|t| !t.is("heavy")).expect("something light");
        let heavy = things().iter().find(|t| t.is("heavy")).expect("something heavy");
        assert_eq!(run(47, 0.0, None), Outcome::Lands(53));
        assert_eq!(run(47, 12.0, None), Outcome::Lands(56));
        assert_eq!(run(47, 12.0, Some(light)), Outcome::Lands(51), "carrying halves the reach");
        assert_eq!(run(47, 400.0, Some(heavy)), Outcome::Falls(district(47).first), "the wire lets go, whatever the pot holds");
        assert_eq!(run(TOP - 2, 0.0, None), Outcome::Lands(TOP));
    }

    #[test]
    fn the_roof_says_what_happened_and_never_why() {
        // Every sentence the roof can say for itself, plain or as its author wrote it.
        let written = says().values().flatten().copied();
        for sentence in PLAIN.iter().map(|(_, text)| *text).chain(written) {
            let lower = sentence.to_lowercase();
            for word in [
                "only one",
                "one thing at a time",
                "rule",
                "because",
                "too heavy",
                "dry ice",
                "you can only",
                "you may",
                "you must",
                "visitors",
                "people have",
                "allowed",
            ] {
                assert!(!lower.contains(word), "the roof explains nothing, and it says {word:?}: {sentence}");
            }
        }
        for (key, variants) in says() {
            assert!(PLAIN.iter().any(|(k, _)| k == key), "{key} is not a sentence the roof says");
            assert!(variants.iter().all(|v| !v.contains('<')), "{key}");
        }
        let (a, b) = (ordinary(false), ordinary(true));
        let rows = [row(a, b, None, 10), row(b, b, Some(MINE), 5)];
        let mut v = View::from_rows(b, Some(MINE), &rows, NOW, 0.0);
        v.just = Some(Just::Swapped(a));
        let t = text(&v);
        assert!(t.contains(&say("swapped", b, &[("name", kind(b).name), ("old", &the(kind(a).name))])), "{t}");
        assert!(!t.contains('{'), "every name is filled in: {t}");
        for just in [
            Just::Took,
            Just::Swapped(7),
            Just::Put(7),
            Just::Landed,
            Just::Fell(47, 12),
            Just::Dented,
            Just::Gone,
            Just::Fixed,
            Just::Busy,
        ] {
            assert_eq!(Just::read(&just.word()), Some(just));
        }
        for bad in ["fell-47", "fell-47-0", "put-0", "took-1", "anything", ""] {
            assert_eq!(Just::read(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn something_heavy_in_hand_can_dent_what_lies_here_once() {
        let (light, heavy) = (ordinary(false), ordinary(true));
        let carrying_heavy = [row(heavy, light, Some(MINE), 5)];
        let v = View::from_rows(light, Some(MINE), &carrying_heavy, NOW, 0.0);
        assert!(text(&v).contains(&format!("Hit {} with {}", the(kind(light).name), the(kind(heavy).name))), "{}", text(&v));
        let mut dented = row(light, light, None, 5);
        dented.dented = true;
        let after = View::from_rows(light, Some(MINE), &[carrying_heavy[0].clone(), dented], NOW, 0.0);
        assert!(after.here[0].dented);
        assert!(!text(&after).contains("Hit "), "a thing is dented once: {}", text(&after));
        let carrying_light = [row(light, heavy, Some(MINE), 5)];
        assert!(!text(&View::from_rows(heavy, Some(MINE), &carrying_light, NOW, 0.0)).contains("Hit "));
    }

    #[test]
    fn a_landmark_keeps_its_thing() {
        let Some(l) = landmarks().first() else { return };
        let v = View::from_rows(l.roof, None, &[], NOW, 0.0);
        assert!(v.here[0].fixed && v.here[0].its_own);
        assert!(!text(&v).contains("Take "), "{}", text(&v));
        assert!(text(&v).contains(l.thing.revealed));
        assert_eq!(json(&v)["here"][0]["take"], Value::Null);
        assert!(title(l.roof).contains(l.title));
    }

    #[test]
    fn a_program_gets_the_roof_and_the_next_one_together() {
        let n = ordinary(false);
        let rows = [row(n, n + 1, Some(MINE), 5)];
        let v = View::from_rows(n + 1, Some(MINE), &rows, NOW, 0.0);
        let j = json(&v);
        assert_eq!(j["number"], n + 1);
        assert_eq!(j["seed"], seed(n + 1));
        assert_eq!(j["hand"]["id"], n);
        assert_eq!(j["hand"]["key"], kind(n).key);
        assert_eq!(j["here"][0]["take"]["body"], format!("thing={}&hand={MINE}", n + 1));
        assert_eq!(j["next"]["number"], n + 2);
        assert_eq!(j["next"]["key"], kind(n + 2).key);
        assert_eq!(j["next"]["href"], format!("/roof/{}", n + 2));
        assert_eq!(j["next"]["cross"]["url"], format!("/roof/{}/cross", n + 1));
        assert_eq!(j["next"]["cross"]["body"], format!("hand={MINE}"));
        assert_eq!(j["back"]["href"], format!("/roof/{n}"));
        assert_eq!(j["back"]["cross"]["url"], format!("/roof/{}/back", n + 1));
        assert_eq!(json(&View::from_rows(n + 1, None, &rows, NOW, 0.0))["next"]["cross"], Value::Null);
        assert_eq!(json(&View::from_rows(n + 9, Some(MINE), &rows, NOW, 0.0))["elsewhere"]["number"], n + 1);
        assert_eq!(j["put"]["body"], format!("hand={MINE}"));
        assert_eq!(j["run"]["url"], format!("/roof/{}/run", n + 1));
        assert!(j["run"].get("to").is_none(), "where a run comes down is found out by running");
        assert_eq!(View::from_rows(1, None, &[], NOW, 0.0).runs_to(), Outcome::Lands(7));
        assert_eq!(json(&View::from_rows(1, None, &[], NOW, 0.0))["back"], Value::Null);
        let top = View::from_rows(TOP, None, &[], NOW, 0.0);
        assert_eq!(json(&top)["next"], Value::Null);
        assert_eq!(json(&top)["run"], Value::Null);
    }
}
