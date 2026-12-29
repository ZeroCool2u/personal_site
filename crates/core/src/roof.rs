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
//!   A kind has a district it is first found in: it turns up there and further out, never
//!   nearer, so going further finds things that nothing nearer has.
//! - One thing in hand. Taking another lets go of the first: it lies where it is.
//! - A thing in hand is on the roof its carrier last stepped to. Reading changes nothing here,
//!   as everywhere on this site, so a carrier crosses with a POST and that is what moves the
//!   thing; arrive anywhere else (by a link, or by typing an address) and it has not come.
//!   When its carrier has not taken a step for half an hour it lies on that roof, as if put
//!   down.
//! - Walking always holds. Running on reaches further the more dry ice the site holds, and
//!   carrying anything halves the reach. About one gap in five is a wide one: in dry air a
//!   run stops at its near lip, and it takes a walk, or any ice at all in the pot, to cross
//!   it. One pellet is enough: the roofs are the one place two visitors make better than one. Running back comes down at the start of the stage (a
//!   district; far out, a thousand roofs), so home is a few strides away however far out it
//!   began. Carrying something heavy, the wire lets go either way: a fall lands six roofs
//!   back, and the thing stays on the roof that was run from. Heavy things are walked.
//! - What is carried can be thrown on: something heavy comes down on the next roof, anything
//!   else four roofs off, and it lies where it lands. So things move outward without a carrier.
//! - A thing struck with something heavy is dented, for everybody, from then on.
//! - Somebody standing on the far side of a wide gap can pin a carpet down across it. It
//!   carries the next dry run over, once, and rolls up behind the runner. It costs the one
//!   who pins it nothing: it is the one thing up here that is only a kindness.
//! - A landmark roof's thing is part of the roof and cannot be carried off. One landmark has
//!   nothing on it at all, and never had.
//! - A thing lying on a roof it did not begin on says which roof it began on. On roof 1,
//!   where the ladder is, such things hang, and what hangs there stays: to hang a thing is to
//!   give it to the roof. So what is there is what somebody carried back, and nobody can undo
//!   a stranger's walk. The few that came furthest hang first, and then the latest.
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
/// Only those can be taken.
pub const HEAP: usize = 12;

/// How many of roof 1's hooks go to the things that came furthest.
pub const FURTHEST: usize = 4;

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
    /// The district it is first found in, counted from 1. `None` if its author did not say.
    pub home: Option<usize>,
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
            home: cell("district").parse::<usize>().ok().filter(|d| *d >= 1),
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
    /// What stands on it. `None` for a roof with nothing on it, and nothing ever on it.
    pub thing: Option<Thing>,
    /// What is seen of it from the roof before, when nothing stands on it.
    pub distant: &'static str,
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

/// The districts, lowest first. A district has as many scenes as its author wrote
/// (`scene1`, `scene2`, and on).
#[must_use]
pub fn districts() -> &'static [District] {
    static DISTRICTS: OnceLock<Vec<District>> = OnceLock::new();
    DISTRICTS.get_or_init(|| {
        let mut all: Vec<District> = table(DISTRICTS_TSV)
            .into_iter()
            .filter_map(|row| {
                let cell = |name: &str| row.get(name).copied().unwrap_or("");
                let first = cell("first_roof").parse::<u64>().ok()?;
                let scenes: Vec<&str> = (1..=16).map(|i| cell(&format!("scene{i}"))).filter(|s| !s.is_empty()).collect();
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
                Some(Landmark { roof, title: cell("title"), scene: cell("scene"), thing: Thing::from(row), distant: cell("distant") })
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
    ("stayed", "What you were carrying before stays on roof {n}."),
    ("swapped", "You put {old} down and pick up {name}."),
    ("put", "You put {the} down. It stays here."),
    ("carrying", "You are carrying {name}."),
    ("left", "Somebody has left {name} here. It began on roof {from}."),
    ("hung", "Hanging here: {name}, from roof {from}."),
    ("more", "There is more underneath."),
    ("landed", "You come down on roof {n}."),
    ("fell", "You come down hard on this roof, carrying nothing. Far along, on roof {n}, something of yours catches the light."),
    ("slipped", "You come down where you started, and so does {the}, a little way off."),
    ("dented", "It has a dent in it now."),
    ("balked", "You pull up at the edge."),
    ("short", "You pull up short on roof {n}."),
    ("carpet", "A narrow crimson carpet lies pinned across it."),
    ("loose", "A narrow crimson carpet trails back across the gap behind you, curling at the edges."),
    ("laid", "Behind you a narrow crimson carpet lies pinned across the gap."),
    ("trodden", "Chalky sole prints mark the coping where somebody stood to pin it."),
    ("worn", "The coping is white with sole prints."),
    ("stamped", "Two brass tacks go in under your heels. The carpet lies flat across the gap."),
    ("rolled", "You come down on roof {n}. A carpet rolls itself up behind you."),
    ("edge", "You come down on roof {n}, where {district} begins."),
    ("threw", "You throw {the}. It comes down on roof {n}."),
    ("wide", "The next roof is a long way off."),
    ("gone", "It is not here any more. Somebody was quicker."),
    ("empty", "You arrive carrying nothing."),
    ("elsewhere", "You arrive carrying nothing. What you were carrying is still on roof {n}."),
    ("fixed", "It does not come away."),
    ("busy", "Not just now."),
    ("past", "There is no roof here."),
    ("past_title", "No roof"),
    ("patch", "There is a clean patch on the tar where something stood."),
    ("bare_next", "The next roof has a bare look about it."),
];

/// One of the roof's sentences, with the names filled in. `variant` picks among the ways its
/// author wrote it, the same way every time for the same number.
fn say(key: &str, variant: u64, fill: &[(&str, &str)]) -> String {
    let template = match says().get(key) {
        Some(all) if !all.is_empty() => all[pick(variant, 0x7361_7973 ^ u64::try_from(key.len()).unwrap_or(0), all.len())],
        _ => PLAIN.iter().find(|(k, _)| *k == key).map_or("", |(_, text)| *text),
    };
    let mut out = template.to_string();
    for (name, value) in fill {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// One of the roof's sentences by its place in a row of them: each of the ways its author
/// wrote it comes up in turn.
fn say_nth(key: &str, place: usize, fill: &[(&str, &str)]) -> String {
    let template = match says().get(key) {
        Some(all) if !all.is_empty() => all[place % all.len()],
        _ => PLAIN.iter().find(|(k, _)| *k == key).map_or("", |(_, text)| *text),
    };
    let mut out = template.to_string();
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

/// Which kinds each district draws from: those first found in it, and those first found
/// nearer the ladder. `None` when no kind says where it is first found: then every roof
/// draws from the whole table.
struct Habitats {
    own: Vec<Vec<usize>>,
    older: Vec<Vec<usize>>,
    whole: Vec<usize>,
}

fn habitats() -> &'static Habitats {
    static HABITATS: OnceLock<Habitats> = OnceLock::new();
    HABITATS.get_or_init(|| {
        let all = things();
        let count = districts().len();
        // A kind with no home, or one further out than the last district, is found everywhere.
        let home = |t: &Thing| t.home.filter(|d| *d <= count).unwrap_or(1);
        let homed = all.iter().any(|t| t.home.is_some());
        let of = |keep: &dyn Fn(usize) -> bool| -> Vec<usize> {
            all.iter().enumerate().filter(|(_, t)| keep(home(t))).map(|(i, _)| i).collect()
        };
        Habitats {
            own: (1..=count).map(|d| if homed { of(&|h| h == d) } else { Vec::new() }).collect(),
            older: (1..=count).map(|d| if homed { of(&|h| h < d) } else { Vec::new() }).collect(),
            whole: (0..all.len()).collect(),
        }
    })
}

fn district_index(n: u64) -> usize {
    districts().iter().rposition(|d| d.first <= n).unwrap_or(0)
}

/// The `m`-th turn through a list of `len` places: every place comes up once, in a shuffled
/// order, before any comes up again, and each time round the order is shuffled afresh. So a
/// short list is used up evenly instead of repeating itself by chance.
fn in_turn(m: u64, len: usize, salt: u64) -> usize {
    let size = u64::try_from(len.max(1)).unwrap_or(1);
    let place = usize::try_from(m % size).unwrap_or(0);
    if len <= 2 {
        // Two places can only alternate, and one can only repeat.
        return (place + pick(salt, 0x7475_726E, len.max(1))) % len.max(1);
    }
    let order = |round: u64| -> Vec<usize> {
        let mut places: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            places.swap(i, pick(round.wrapping_mul(0x9E37_79B9).wrapping_add(u64::try_from(i).unwrap_or(0)), salt, i + 1));
        }
        places
    };
    let round = m / size;
    let mut this = order(round);
    // The first of a round is never the last of the round before it.
    if round > 0 && this[0] == order(round - 1)[len - 1] {
        this.swap(0, 1);
    }
    this[place]
}

/// The first street, as its designer storyboarded it: what the three roofs after the ladder
/// begin with. They are ordinary things and can be carried off like any other.
const FIRST_STREET: &[(u64, &str)] = &[(2, "dish"), (3, "water_valve"), (4, "piano")];

/// The thing a roof begins with if it is not left to the draw: a landmark's own, or one of
/// the first street's.
fn appointed(id: u64) -> Option<&'static Thing> {
    if let Some(l) = landmark(id) {
        return l.thing.as_ref();
    }
    let (_, key) = FIRST_STREET.iter().find(|(roof, _)| *roof == id)?;
    things().iter().find(|t| t.key == *key)
}

/// The roofs with an appointed thing, in no particular order.
fn appointed_roofs() -> impl Iterator<Item = u64> {
    landmarks().iter().map(|l| l.roof).chain(FIRST_STREET.iter().map(|(roof, _)| *roof))
}

/// The `turn`-th of a district's own kinds. They come up in turn, every one before any comes
/// up again; and the first time round passes over the kinds the district's appointed roofs
/// already show, so that a walk does not meet the first street's things again at once.
fn own_in_turn(own: &[usize], district: usize, turn: u64, salt: u64) -> usize {
    let all = things();
    let (from, to) = (districts()[district].first, districts().get(district + 1).map_or(TOP, |d| d.first));
    let shown: Vec<&str> = appointed_roofs().filter(|r| (from..to).contains(r)).filter_map(appointed).map(|t| t.key).collect();
    let mut fresh: Vec<usize> = own.iter().copied().filter(|i| !shown.contains(&all[*i].key)).collect();
    for i in (1..fresh.len()).rev() {
        fresh.swap(i, pick(u64::try_from(i).unwrap_or(0), salt ^ 0x0066_7265_7368, i + 1));
    }
    let first_after = own[in_turn(0, own.len(), salt)];
    // The last of the first time round is not the first of the next.
    if fresh.len() >= 2 && fresh[fresh.len() - 1] == first_after {
        let last = fresh.len() - 1;
        fresh.swap(last, last - 1);
    } else if fresh.len() == 1 && fresh[0] == first_after {
        fresh.clear();
    }
    let passed = u64::try_from(fresh.len()).unwrap_or(0);
    if turn < passed { fresh[usize::try_from(turn).unwrap_or(0)] } else { own[in_turn(turn - passed, own.len(), salt)] }
}

/// The kind of the thing that began on roof `id`. A landmark's is its own, and the first
/// street's are appointed. Elsewhere it is drawn from the kinds the roof's district has: two
/// roofs in three get one first found there, the third gets one from nearer the ladder, and
/// a district's first roof always gets one of its own. Each list is gone through in turn, so
/// that a walk along a district meets all of its kinds before it meets one twice, and two
/// roofs side by side never begin with the same kind.
#[must_use]
pub fn kind(id: u64) -> &'static Thing {
    if let Some(thing) = appointed(id) {
        return thing;
    }
    let all = things();
    let h = habitats();
    let d = district_index(id);
    let (own, older) = (&h.own[d], &h.older[d]);
    let first = districts()[d].first;
    let salt = 0x7468_696E_6773 ^ u64::try_from(d).unwrap_or(0) << 8;
    // How many roofs the district has left to the draw before this one. An appointed roof
    // takes no turn.
    let turn = (id - first) - u64::try_from(appointed_roofs().filter(|r| (first..id).contains(r)).count()).unwrap_or(0);
    let draw = |turn: u64| -> usize {
        if own.is_empty() && older.is_empty() {
            h.whole[in_turn(turn, h.whole.len(), salt)]
        } else if older.is_empty() {
            own_in_turn(own, d, turn, salt)
        } else if own.is_empty() {
            older[in_turn(turn, older.len(), salt)]
        } else if turn % 3 != 2 {
            own_in_turn(own, d, turn - turn / 3, salt)
        } else {
            older[in_turn(turn / 3, older.len(), salt ^ 0x006F_6C64_6572)]
        }
    };
    // Should the draw come up with what an appointed roof next door shows, it draws again,
    // and then it must not come up with what the roofs on either side draw: the next draw
    // is the next roof's own.
    let beside = |key: &str| [id.checked_sub(1), id.checked_add(1)].into_iter().flatten().filter_map(appointed).any(|t| t.key == key);
    let first = draw(turn);
    if !beside(all[first].key) {
        return &all[first];
    }
    let neighbours = [turn.checked_sub(1), turn.checked_add(1)].into_iter().flatten().map(|t| all[draw(t)].key).collect::<Vec<_>>();
    // A district's first roof still gets one of the district's own: it draws again only from
    // the turns that draw from that list.
    let fits = |t: u64| turn > 0 || older.is_empty() || own.is_empty() || t % 3 != 2;
    let again = (2..12)
        .filter(|more| fits(turn + more))
        .map(|more| draw(turn + more))
        .find(|i| !beside(all[*i].key) && !neighbours.contains(&all[*i].key));
    &all[again.unwrap_or(first)]
}

/// The kind with this key, among every kind there is.
#[must_use]
pub fn kind_named(key: &str) -> Option<&'static Thing> {
    things().iter().chain(landmarks().iter().filter_map(|l| l.thing.as_ref())).find(|t| t.key == key)
}

/// A landmark's thing is part of the roof.
#[must_use]
pub fn fixed(id: u64) -> bool {
    landmark(id).is_some_and(|l| l.thing.is_some())
}

/// A roof with nothing of its own on it, and nothing ever on it: no thing began here.
#[must_use]
pub fn empty(n: u64) -> bool {
    landmark(n).is_some_and(|l| l.thing.is_none())
}

#[must_use]
pub fn district(n: u64) -> &'static District {
    &districts()[district_index(n)]
}

/// What a roof looks like on arriving: a landmark's own scene, or one of its district's
/// sentences, always the same one, gone through in turn like the kinds, so that no roof
/// looks like the one before it.
#[must_use]
pub fn scene(n: u64) -> &'static str {
    if let Some(l) = landmark(n).filter(|l| !l.scene.is_empty()) {
        return l.scene;
    }
    let d = district(n);
    d.scenes[in_turn(n - d.first, d.scenes.len(), 0x0073_6365_6E65 ^ d.first << 8).min(d.scenes.len() - 1)]
}

/// What a stripped roof `n` has to poke, if anything has been written for stripped roofs.
#[must_use]
pub fn bare(n: u64) -> Option<&'static Bare> {
    let all = bares();
    (!all.is_empty()).then(|| &all[pick(n, 0x6261_7265, all.len())])
}

/// The least dry ice the roofs feel: what is left of one pellet for the first ten minutes or
/// so of its twenty. One visitor dropping one pellet changes what a run can do.
pub const SOME_ICE_G: f64 = 1.0;

/// How many roofs a run reaches with empty boots. The pot sets it: six in dry air, nine with
/// any ice at all, and twelve and sixteen once there is enough to hold the chip at the two
/// speeds above stock that need ice.
#[must_use]
pub fn reach(grams: f64) -> u64 {
    let holds = |pace: f32| clock::needed_g(pace).is_some_and(|need| grams > need);
    if holds(3.5) {
        16
    } else if holds(3.0) {
        12
    } else if grams >= SOME_ICE_G {
        9
    } else {
        6
    }
}

/// What a run from a roof comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Lands(u64),
    /// Pulled up at the near lip of a wide gap, on this roof: short of the stride, or, if it
    /// is the roof the run began on, nowhere at all.
    Stops(u64),
    /// The wire let go: the reader is on this roof now, and what they carried is not.
    Falls(u64),
}

/// The roofs are in stages: each district is one, and past the last district's first roof a
/// stage is a thousand roofs. This is the first roof of the stage roof `n` is in.
#[must_use]
pub fn stage_start(n: u64) -> u64 {
    let last = districts().last().map_or(1, |d| d.first);
    if n >= last + STAGE { n - (n - last) % STAGE } else { district(n).first }
}

/// How long a stage is beyond the last district's first roof.
pub const STAGE: u64 = 1000;

/// Where a run back from roof `n` comes down: the first roof of its stage, or of the stage
/// before if it is on that roof already. So the way home is a few strides however far out
/// it began, and a district is something a reader has crossed and not only a name.
#[must_use]
pub fn back_to(n: u64) -> u64 {
    let start = stage_start(n);
    if start < n { start } else { stage_start(n.saturating_sub(1).max(1)) }
}

/// Whether the gap from roof `n` to the next is a wide one: about one in five is, always the
/// same ones, and none on the first street.
#[must_use]
pub fn wide(n: u64) -> bool {
    (5..TOP).contains(&n) && mix(n ^ 0x0077_6964_6500) % 5 == 0
}

/// Whether the pot holds enough dry ice to carry a run over a wide gap: any at all.
#[must_use]
pub fn clears_wide(grams: f64) -> bool {
    grams >= SOME_ICE_G
}

/// How far back a fall lands: the same everywhere, so that the same mistake costs the same.
pub const FALL: u64 = 6;

/// Where a fall from roof `from` lands.
#[must_use]
pub fn fall_to(from: u64) -> u64 {
    from.saturating_sub(FALL).max(1)
}

/// How many roofs on a thrown thing comes down: a heavy one on the next roof, anything else
/// four roofs off. The opposite of running, where it is the light thing that goes far with you.
#[must_use]
pub fn throw_to(from: u64, thing: &Thing) -> u64 {
    from.saturating_add(if thing.is("heavy") { 1 } else { 4 }).min(TOP)
}

/// Run from `from`, on or back. Empty boots always hold. On, they reach six roofs in dry air
/// and further with ice, and half as far carrying; and in dry air a run stops at the near
/// lip of a wide gap, which only a walk, ice, or a carpet somebody has pinned across it will
/// cross. Back, they come down at the start of the stage, and nothing stops them. Carrying
/// something heavy, the wire lets go either way: the reader lands six roofs back and the
/// thing stays where it was.
#[must_use]
pub fn run(from: u64, grams: f64, carrying: Option<&Thing>, back: bool) -> Outcome {
    run_over(from, grams, carrying, back, &[]).0
}

/// How far a run goes in one stride: its whole reach with empty boots, half carrying. `None`
/// carrying something heavy, which goes nowhere.
fn stride(grams: f64, carrying: Option<&Thing>) -> Option<u64> {
    match carrying {
        Some(thing) if thing.is("heavy") => None,
        Some(_) => Some(reach(grams) / 2),
        None => Some(reach(grams)),
    }
}

/// The wide gaps a dry run on from `from` meets within its stride, nearest first: the ones a
/// carpet could carry it over. None when the run has no use for a carpet: with ice in the
/// pot, on the way back, or carrying something heavy.
#[must_use]
pub fn lips(from: u64, grams: f64, carrying: Option<&Thing>, back: bool) -> Vec<u64> {
    match stride(grams, carrying) {
        Some(stride) if !back && !clears_wide(grams) => (from..from.saturating_add(stride).min(TOP)).filter(|n| wide(*n)).collect(),
        _ => Vec::new(),
    }
}

/// The same run, given the wide gaps that have a carpet across them. It says which of those
/// carpets the run rode over: each carries one runner and rolls up behind them. A run with
/// ice in the pot clears a wide gap by itself and leaves the carpet for somebody who needs it.
#[must_use]
pub fn run_over(from: u64, grams: f64, carrying: Option<&Thing>, back: bool, carpets: &[u64]) -> (Outcome, Vec<u64>) {
    let Some(stride) = stride(grams, carrying) else {
        return (Outcome::Falls(fall_to(from)), Vec::new());
    };
    if back {
        return (Outcome::Lands(back_to(from)), Vec::new());
    }
    let far = from.saturating_add(stride).min(TOP);
    let mut ridden = Vec::new();
    for lip in lips(from, grams, carrying, back) {
        if carpets.contains(&lip) {
            ridden.push(lip);
        } else {
            return (Outcome::Stops(lip), ridden);
        }
    }
    (Outcome::Lands(far), ridden)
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
    RunBack,
    Hit,
    /// Throw what is carried on ahead.
    Throw,
    /// Pin down the carpet across the wide gap just behind.
    Stamp,
    /// One roof on, bringing what is carried.
    Cross,
    /// One roof back, bringing what is carried.
    Back,
}
/// Whether an address names a roof past the last one: a number written the way the roofs
/// are numbered, and too large to be one. The roofs end; an address one past the end is not
/// a mistyped address, and is not answered like one. Anything else that is not a roof is.
#[must_use]
pub fn past_the_last(path: &str) -> bool {
    let Some(number) = path.strip_prefix("/roof/") else { return false };
    let number = number.strip_suffix('/').unwrap_or(number);
    !number.is_empty()
        && !number.starts_with('0')
        && number.bytes().all(|b| b.is_ascii_digit())
        // A number too long to be read at all is further past the end, not less so.
        && number.parse::<u64>().map_or(true, |n| n > TOP)
}

/// What is past the last roof: no roof, said in the roofs' own words, and the two ways back.
/// Nothing can be done there, because there is nothing there.
#[must_use]
pub fn open_air(path: &str) -> Doc {
    Doc::new(say("past_title", TOP, &[]), path.to_string()).para(say("past", TOP, &[])).links(vec![
        Link::new(format!("Back to roof {TOP}"), format!("/roof/{TOP}"), ""),
        Link::new("Roof 1", "/roof/1", ""),
        Link::new("Climb down", "/", ""),
    ])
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
        Some("runback") => Some(Step::RunBack),
        Some("hit") => Some(Step::Hit),
        Some("throw") => Some(Step::Throw),
        Some("stamp") => Some(Step::Stamp),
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
    /// What kind of thing it is, as its line says. A line is written the first time a thing
    /// is touched and names its kind then, so that a thing somebody has carried stays what it
    /// was whatever is later done to the tables or to the draw. `None` for a line that names
    /// none, or a kind that no longer exists: then it is what its roof would begin with now.
    pub kind: Option<&'static Thing>,
}

impl Row {
    /// In the hands of somebody who has taken a step lately.
    #[must_use]
    pub fn held(&self, now: u64) -> bool {
        self.hand.is_some() && self.at.saturating_add(IDLE_MS) > now
    }

    fn lies_on(&self, roof: u64, now: u64) -> bool {
        self.roof == roof && !self.held(now)
    }

    /// What kind of thing it is.
    #[must_use]
    pub fn thing(&self) -> &'static Thing {
        self.kind.unwrap_or_else(|| kind(self.origin))
    }

    /// Since when it has been lying: since it was put down, or since its carrier's half hour
    /// ran out.
    fn lying_since(&self) -> u64 {
        if self.hand.is_some() { self.at.saturating_add(IDLE_MS) } else { self.at }
    }
}

/// A thing lying on a roof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lying {
    /// The roof it began on, which is also what it is known by.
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
    /// Its own thing is gone and nobody has left another.
    Bare,
    /// Nothing began there and nobody has left anything.
    Empty,
}

impl Glimpse {
    fn id(self) -> Option<u64> {
        match self {
            Self::Thing(id) => Some(id),
            Self::Bare | Self::Empty => None,
        }
    }
}

/// What the last step was, said once on the page it led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Just {
    Took,
    /// Took something while what was carried before stayed behind: that thing, and the roof
    /// it is lying on.
    TookLeaving(u64, u64),
    /// Put down the thing with this id to take another.
    Swapped(u64),
    Put(u64),
    Landed,
    /// Fell from this roof, leaving the thing with this id on it.
    Fell(u64, u64),
    Dented,
    /// Ran, and went nowhere: the gap ahead is a wide one.
    Balked,
    /// Ran, and pulled up short of the stride, at the near lip of a wide gap.
    Short,
    /// Ran, and came down having crossed a wide gap on a carpet, which rolled up behind.
    Rolled,
    /// Pinned the carpet down across the wide gap behind.
    Stamped,
    /// Threw the thing with this id, which came down on this roof.
    Threw(u64, u64),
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
            Just::TookLeaving(old, roof) => format!("took-{old}-{roof}"),
            Just::Swapped(id) => format!("swapped-{id}"),
            Just::Put(id) => format!("put-{id}"),
            Just::Fell(from, id) => format!("fell-{from}-{id}"),
            Just::Threw(id, to) => format!("threw-{id}-{to}"),
            other => other.name().to_string(),
        }
    }

    #[must_use]
    pub fn read(raw: &str) -> Option<Just> {
        let mut parts = raw.split('-');
        let number = |p: Option<&str>| p.and_then(|n| n.parse::<u64>().ok()).filter(|n| (1..=TOP).contains(n));
        let just = match parts.next()? {
            "took" => match number(parts.next()) {
                Some(old) => Just::TookLeaving(old, number(parts.next())?),
                None => return (raw == "took").then_some(Just::Took),
            },
            "swapped" => Just::Swapped(number(parts.next())?),
            "put" => Just::Put(number(parts.next())?),
            "landed" => Just::Landed,
            "fell" => Just::Fell(number(parts.next())?, number(parts.next())?),
            "dented" => Just::Dented,
            "balked" => Just::Balked,
            "short" => Just::Short,
            "rolled" => Just::Rolled,
            "stamped" => Just::Stamped,
            "threw" => Just::Threw(number(parts.next())?, number(parts.next())?),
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
            Just::Took | Just::TookLeaving(..) => "took",
            Just::Swapped(_) => "swapped",
            Just::Put(_) => "put",
            Just::Landed => "landed",
            Just::Fell(..) => "fell",
            Just::Dented => "dented",
            Just::Balked => "balked",
            Just::Short => "short",
            Just::Rolled => "rolled",
            Just::Stamped => "stamped",
            Just::Threw(..) => "threw",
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

/// The carpet across one wide gap: whether one lies pinned there now, and how many times
/// somebody has pinned one. The count only ever grows; it is what the far lip keeps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Carpet {
    pub down: bool,
    pub times: u32,
}

/// The carpets across the gap to the next roof and across the gap just crossed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Carpets {
    pub ahead: Carpet,
    pub behind: Carpet,
}

/// A far lip where a carpet has been pinned this many times is worn white with it.
pub const WORN: u32 = 5;

/// The most roofs one step can change what lies or is pinned on: a dry stride of six that
/// rolls up a carpet at every gap touches seven, and a throw touches two.
pub const TOLD: usize = 8;

/// The most prints a lip ever shows. The record keeps counting; what leaves it stops here,
/// so a lip says that people have been kind there and never how busy the place is.
pub const PRINTS: u32 = 12;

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
    /// The thing this reader holds here, and the ticket for it.
    pub hand: Option<(u64, String)>,
    /// The ticket the reader showed, if it holds something, here or on another roof.
    pub ticket: Option<String>,
    /// The reader showed a ticket, and it holds nothing here.
    pub empty_handed: bool,
    /// The roof that ticket's thing is on instead, if it is still in a hand somewhere else.
    pub elsewhere: Option<u64>,
    /// What can be seen of the next roof. `None` on the last roof there is.
    pub next: Option<Glimpse>,
    /// The dry ice in the site, which sets how far a run reaches.
    pub grams: f64,
    pub just: Option<Just>,
    pub did: Option<Did>,
    /// The carpets pinned across the gaps either side of this roof.
    pub carpets: Carpets,
    /// What is lying, where, and whether it has a dent. The same lines are what an
    /// address's claim about another roof is checked against.
    lies: Vec<(u64, u64, bool)>,
    /// Every thing the record has a line for among those read. One that was asked after and
    /// has no line is lying on its own roof.
    lined: Vec<u64>,
    /// The kind each of those lines names.
    kinds: Vec<(u64, &'static Thing)>,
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
            // The most lately left is on top. The record orders them the same way.
            found.sort_by(|a, b| b.lying_since().cmp(&a.lying_since()).then(a.origin.cmp(&b.origin)));
            found
        };
        let own_on = |roof: u64| {
            // A roof where nothing began has no thing of its own to be there or not.
            if empty(roof) {
                return (false, false);
            }
            let own = rows.iter().find(|r| r.origin == roof);
            (own.is_none_or(|r| r.lies_on(roof, now)), own.is_some_and(|r| r.dented))
        };
        let (own_here, own_dented) = own_on(number);
        let strangers = strangers_on(number);
        let mut here = Vec::new();
        if own_here {
            here.push(Lying { id: number, its_own: true, dented: own_dented, fixed: fixed(number) });
        }
        // What hangs on roof 1 has been given to the roof, and stays. The few that came
        // furthest hang first, and after them the latest: the first hook is always the record,
        // and somebody who has just hung something can see it.
        let shown: Vec<&Row> = if number == 1 {
            let mut far = strangers.clone();
            far.sort_by_key(|r| std::cmp::Reverse(r.origin));
            far.truncate(FURTHEST);
            let latest: Vec<&Row> =
                strangers.iter().copied().filter(|r| !far.iter().any(|f| f.origin == r.origin)).take(HEAP - far.len()).collect();
            far.into_iter().chain(latest).collect()
        } else {
            strangers.iter().copied().take(HEAP).collect()
        };
        here.extend(shown.iter().map(|r| Lying { id: r.origin, its_own: false, dented: r.dented, fixed: number == 1 }));
        let ticketed = ticket.and_then(|t| rows.iter().find(|r| r.held(now) && r.hand.as_deref() == Some(t)));
        let held = ticketed.filter(|r| r.roof == number);
        let next = (number < TOP).then(|| {
            let there = number + 1;
            if own_on(there).0 {
                Glimpse::Thing(there)
            } else {
                let unoccupied = if empty(there) { Glimpse::Empty } else { Glimpse::Bare };
                strangers_on(there).first().map_or(unoccupied, |r| Glimpse::Thing(r.origin))
            }
        });
        View {
            number,
            here,
            more: strangers.len() > HEAP,
            // A stripped roof shows where its thing stood. A roof where nothing began has no such place.
            bare: !own_here && !empty(number),
            hand: held.zip(ticket).map(|(r, t)| (r.origin, t.to_string())),
            // A ticket that holds nothing anywhere is not passed on.
            ticket: ticketed.and(ticket).map(str::to_string),
            empty_handed: ticket.is_some() && held.is_none(),
            elsewhere: ticketed.filter(|r| r.roof != number).map(|r| r.roof),
            next,
            grams,
            just: None,
            did: None,
            carpets: Carpets::default(),
            lies: rows.iter().filter(|r| !r.held(now)).map(|r| (r.origin, r.roof, r.dented)).collect(),
            lined: rows.iter().map(|r| r.origin).collect(),
            kinds: rows.iter().filter_map(|r| r.kind.map(|k| (r.origin, k))).collect(),
        }
    }

    /// Take the word an address gives for what just happened, if the roof bears it out. An
    /// address can be typed or passed on, and the page says nothing that is not so.
    pub fn settle(&mut self, just: Option<Just>) {
        // Lying here, and not part of the roof: something a reader could have put down.
        let lying = |id: u64| self.here.iter().any(|l| l.id == id && (!l.fixed || !l.its_own));
        // Lying on another roof: its own line says so, or it has no line and that is the
        // roof it began on.
        let lies_on = |id: u64, roof: u64| {
            !empty(id)
                && (self.lies.iter().any(|(origin, on, _)| *origin == id && *on == roof) || (id == roof && !self.lined.contains(&id)))
        };
        // A carpet is ridden on a dry run, which goes no further than a dry stride. If the gap
        // just crossed is wide, a carpet was once pinned across it; if not, a wide gap lies
        // within a stride behind.
        let rode = || {
            let n = self.number;
            if n > 1 && wide(n - 1) { self.carpets.behind.times > 0 } else { (n.saturating_sub(reach(0.0))..n).any(wide) }
        };
        self.just = just.filter(|j| match *j {
            Just::Took => self.hand.is_some(),
            Just::TookLeaving(old, roof) => self.hand.is_some() && roof != self.number && !fixed(old) && lies_on(old, roof),
            // What is put down on roof 1 hangs, and what hangs is not taken: nothing is swapped there.
            Just::Swapped(old) => self.hand.is_some() && self.number != 1 && lying(old),
            Just::Put(id) => lying(id),
            Just::Landed | Just::Gone | Just::Busy => true,
            Just::Rolled => rode(),
            Just::Stamped => self.carpets.behind.down,
            Just::Balked | Just::Short => wide(self.number),
            // It came down exactly where a thing of its kind comes down when thrown from here.
            Just::Threw(id, to) => to > self.number && to == throw_to(self.number, self.thing(id)) && !fixed(id) && lies_on(id, to),
            Just::Fell(from, id) => fall_to(from) == self.number && !fixed(id) && self.thing(id).is("heavy") && lies_on(id, from),
            Just::Dented => self.here.iter().any(|l| l.dented),
            Just::Fixed => self.here.iter().any(|l| l.fixed),
        });
    }

    /// What kind the thing that began on roof `id` is: what its line says, or, for a thing
    /// nobody has touched, what its roof begins with.
    #[must_use]
    pub fn thing(&self, id: u64) -> &'static Thing {
        self.kinds.iter().find(|(origin, _)| *origin == id).map_or_else(|| kind(id), |(_, thing)| *thing)
    }

    /// The kind of thing in hand.
    #[must_use]
    pub fn carried(&self) -> Option<&'static Thing> {
        self.hand.as_ref().map(|(id, _)| self.thing(*id))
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

    /// What a step from this page carries: the thing it is about, and the ticket the reader
    /// showed. The ticket goes along even when it holds nothing here, so that taking
    /// something lets go of whatever that ticket holds, wherever it is.
    fn fields(&self, thing: Option<u64>) -> Vec<(String, String)> {
        let mut fields = Vec::new();
        if let Some(id) = thing {
            fields.push(("thing".to_string(), id.to_string()));
        }
        if let Some(ticket) = &self.ticket {
            fields.push(("hand".to_string(), ticket.clone()));
        }
        fields
    }

    /// Where a run from here comes down.
    #[must_use]
    pub fn runs_to(&self, back: bool) -> Outcome {
        run(self.number, self.grams, self.carried(), back)
    }

    fn next_dented(&self) -> bool {
        self.next.and_then(Glimpse::id).is_some_and(|id| self.lies.iter().any(|&(origin, _, dented)| origin == id && dented))
    }

    /// What the reader can see of the next roof, in a sentence.
    fn glimpse(&self) -> Option<String> {
        Some(match self.next? {
            Glimpse::Thing(id) => self.thing(id).distant.to_string(),
            Glimpse::Empty => landmark(self.number + 1).map_or("", |l| l.distant).to_string(),
            Glimpse::Bare => bare(self.number + 1).map_or_else(|| say("bare_next", self.number, &[]), |b| b.distant.to_string()),
        })
    }

    /// What poking the thing just poked came to.
    fn outcome(&self) -> Option<&'static str> {
        match self.did? {
            Did::Thing(id) => self.here.iter().find(|l| l.id == id).map(|l| outcome_of(self.thing(l.id), self.carried())),
            Did::Bare => self.bare.then(|| bare(self.number)).flatten().map(|b| b.does),
        }
    }

    /// What the last step was, in a sentence. It says what happened and never why.
    fn said(&self) -> Option<String> {
        let n = self.number;
        let here = n.to_string();
        let held = self.carried().map(|t| t.name);
        let sentence = match self.just {
            Some(Just::Took) => say("took", n, &[("name", held?), ("the", &the(held?))]),
            Some(Just::TookLeaving(old, roof)) => format!(
                "{} {}",
                say("took", n, &[("name", held?), ("the", &the(held?))]),
                say("stayed", n, &[("n", &roof.to_string()), ("old", &the(self.thing(old).name)), ("name", self.thing(old).name)])
            ),
            Some(Just::Swapped(old)) => say("swapped", n, &[("name", held?), ("the", &the(held?)), ("old", &the(self.thing(old).name))]),
            Some(Just::Put(id)) => say("put", n, &[("name", self.thing(id).name), ("the", &the(self.thing(id).name))]),
            // Coming down on the first roof of a district is arriving somewhere with a name.
            Some(Just::Landed) if n > 1 && district(n).first == n => say("edge", n, &[("n", &here), ("district", district(n).name)]),
            Some(Just::Landed) => say("landed", n, &[("n", &here)]),
            Some(Just::Short) => say("short", n, &[("n", &here)]),
            Some(Just::Rolled) => say("rolled", n, &[("n", &here)]),
            Some(Just::Stamped) => say("stamped", n, &[]),
            Some(Just::Threw(id, to)) => {
                say("threw", n, &[("n", &to.to_string()), ("name", self.thing(id).name), ("the", &the(self.thing(id).name))])
            }
            Some(Just::Fell(from, id)) if from == n => {
                say("slipped", n, &[("n", &here), ("name", self.thing(id).name), ("the", &the(self.thing(id).name))])
            }
            Some(Just::Fell(from, id)) => {
                say("fell", n, &[("n", &from.to_string()), ("name", self.thing(id).name), ("the", &the(self.thing(id).name))])
            }
            Some(Just::Dented) => say("dented", n, &[]),
            Some(Just::Balked) => say("balked", n, &[]),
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

/// What the page says of a thing lying here. One that began on another roof says which; on
/// roof 1, where the ladder is, it hangs.
fn close_up(view: &View, lying: Lying) -> String {
    let n = view.number;
    let thing = view.thing(lying.id);
    let first = if lying.its_own {
        thing.revealed.to_string()
    } else {
        let fill = [("name", thing.name), ("the", &the(thing.name)), ("from", &lying.id.to_string())];
        if n == 1 {
            // Along the batten each hook is said a different way from the one before it.
            let hook = view.here.iter().filter(|l| !l.its_own).position(|l| l.id == lying.id).unwrap_or(0);
            say_nth("hung", hook, &fill)
        } else {
            say("left", n ^ lying.id, &fill)
        }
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

/// One thing lying on a roof, as the page shows it: what it looks like, what poking it came
/// to if it was just poked, its verb, and what can be done with it.
fn shown(mut doc: Doc, view: &View, lying: Lying) -> Doc {
    let n = view.number;
    let thing = view.thing(lying.id);
    let carried = view.carried();
    doc = doc.para(close_up(view, lying));
    if view.did == Some(Did::Thing(lying.id)) {
        doc = doc.para(outcome_of(thing, carried));
    }
    if !thing.verb.is_empty() {
        doc = doc.links(vec![Link::new(format!("{} {}", capital(thing.verb), the(thing.name)), view.at(&format!("do={}", lying.id)), "")]);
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
    if acts.is_empty() { doc } else { doc.acts(acts) }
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
    // What hangs on the hooks of roof 1 comes last: the roof and the way on come first, as
    // they do for somebody who has only just climbed up.
    let hung = |l: &Lying| n == 1 && !l.its_own;
    for lying in view.here.iter().filter(|l| !hung(l)) {
        doc = shown(doc, view, *lying);
    }
    if view.more && n != 1 {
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
        let mut acts = vec![Act::new(format!("Put {} down", the(held.name)), format!("/roof/{n}/put"), view.fields(None))];
        if n < TOP {
            acts.push(Act::new(format!("Throw {}", the(held.name)), format!("/roof/{n}/throw"), view.fields(None)));
        }
        doc = doc.para(say("carrying", n, &[("name", held.name), ("the", &the(held.name))])).acts(acts);
    }
    // On the far side of a wide gap there is a carpet: pinned across it, or still loose, with
    // the one step that pins it.
    if n > 1 && wide(n - 1) {
        let behind = view.carpets.behind;
        if behind.down {
            doc = doc.para(say("laid", n, &[]));
        } else {
            // What the lip keeps of everybody who has pinned one here before.
            let loose = match behind.times {
                0 => say("loose", n, &[]),
                t if t < WORN => format!("{} {}", say("loose", n, &[]), say("trodden", n, &[])),
                _ => format!("{} {}", say("loose", n, &[]), say("worn", n, &[])),
            };
            doc = doc.para(loose).acts(vec![Act::new("Stamp", format!("/roof/{n}/stamp"), view.fields(None))]);
        }
    }
    // Empty boots go by links. Boots that carry something take a step, which is what brings
    // the thing along; the words on the page are the same either way.
    let (mut ways, mut steps) = (Vec::new(), Vec::new());
    if let Some(glimpse) = view.glimpse() {
        let ahead = match (wide(n), view.carpets.ahead.down) {
            (true, true) => format!("{glimpse} {} {}", say("wide", n, &[]), say("carpet", n, &[])),
            (true, false) => format!("{glimpse} {}", say("wide", n, &[])),
            (false, _) => glimpse,
        };
        doc = doc.para(ahead);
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
    if n > 1 {
        steps.push(Act::new("Run back", format!("/roof/{n}/runback"), view.fields(None)));
    }
    doc = doc.links(ways);
    if !steps.is_empty() {
        doc = doc.acts(steps);
    }
    for lying in view.here.iter().filter(|l| hung(l)) {
        doc = shown(doc, view, *lying);
    }
    if view.more && n == 1 { doc.para(say("more", n, &[])) } else { doc }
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
            let t = view.thing(l.id);
            json!({ "id": l.id, "from": l.id, "key": t.key, "verb": t.verb, "dented": l.dented,
                "its_own": l.its_own, "hung": n == 1 && !l.its_own, "does": outcome_of(t, carried) })
        })
        .collect();
    let stripped = view.bare.then(|| bare(n)).flatten().map(|b| json!({ "key": b.key, "verb": b.verb, "does": b.does }));
    let next = view.next.map(|glimpse| {
        let key = match glimpse {
                        Glimpse::Thing(id) => Some(view.thing(id).key),
            Glimpse::Bare => bare(n + 1).map(|b| b.key),
            Glimpse::Empty => None,
        };
        json!({ "number": n + 1, "seed": seed(n + 1), "key": key, "wide": wide(n), "carpet": view.carpets.ahead.down, "pinned": view.carpets.ahead.times,
            "id": glimpse.id(), "dented": view.next_dented(), "empty": glimpse == Glimpse::Empty })
    });
    let lost = match view.just {
        Some(Just::Fell(from, id)) => json!({ "on": from, "key": view.thing(id).key }),
        _ => Value::Null,
    };
    let mut scene = json!({
                "back": (n > 1).then(|| json!({ "number": n - 1, "wide": wide(n - 1), "carpet": view.carpets.behind.down, "pinned": view.carpets.behind.times })),
        "number": n, "seed": seed(n), "district": district_index(n) + 1, "bare": view.bare, "more": view.more, "here": here, "stripped": stripped,
        "hand": view.hand.as_ref().map(|(id, _)| json!({ "id": id, "key": view.thing(*id).key, "tags": view.thing(*id).tags })), "next": next,
        "lamp": lamp, "just": view.just.map(Just::name), "lost": lost,
    });
    // Only a settled throw gets a landing. The next glimpse can already be
    // the thrown thing. Draw it once, even if two things share a kind.
    if let Some(Just::Threw(id, on)) = view.just {
        scene["thrown"] = json!({ "key": view.thing(id).key, "on": on, "in_view": view.next == Some(Glimpse::Thing(id)) });
    }
    // Let the first layout wrap the hooks in the same grid as the drawing.
    let rail = if n == 1 {
        let hooks = view.here.iter().filter(|l| !l.its_own);
        let digits = hooks.clone().map(|l| l.id.to_string().len()).max().unwrap_or(1);
        let slots = "<i></i>".repeat(hooks.count());
        format!("<div class=\"r-slots\" aria-hidden=\"true\" style=\"--digits:{digits}\">{slots}</div>")
    } else {
        String::new()
    };
    format!("<div id=\"roof\" data-roof=\"{}\">{rail}</div>\n", crate::html::escape(&scene.to_string()))
}

/// The same roof as numbers and words, for a program and for whatever draws it.
#[must_use]
pub fn json(view: &View) -> Value {
    let n = view.number;
    let thing_json = |id: u64| {
        let t = view.thing(id);
        json!({ "id": id, "key": t.key, "name": t.name, "verb": t.verb, "tags": t.tags })
    };
    let step =
        |name: &str, thing: Option<u64>| json!({ "method": "POST", "url": format!("/roof/{n}/{name}"), "body": form(&view.fields(thing)) });
    let here: Vec<Value> = view
        .here
        .iter()
        .map(|l| {
            let mut v = thing_json(l.id);
            v["from"] = json!(l.id);
            v["revealed"] = json!(close_up(view, *l));
            v["does"] = json!(outcome_of(view.thing(l.id), view.carried()));
            v["its_own"] = json!(l.its_own);
            v["dented"] = json!(l.dented);
            v["fixed"] = json!(l.fixed);
            v["hung"] = json!(n == 1 && !l.its_own);
            v["do"] = json!(view.at(&format!("do={}", l.id)));
            v["take"] = if l.fixed { Value::Null } else { step("take", Some(l.id)) };
            v["hit"] = if view.carried().is_some_and(|c| c.is("heavy")) && !l.dented { step("hit", Some(l.id)) } else { Value::Null };
            v
        })
        .collect();
    // With something in hand, the way to the next roof or the last is a step and not a link.
    let carry = |name: &str| view.hand.as_ref().map(|_| step(name, None));
    let lost = match view.just {
        Some(Just::Fell(from, id)) => json!({ "on": from, "key": view.thing(id).key }),
        _ => Value::Null,
    };
    let next = view.next.map(|glimpse| {
        let there = n + 1;
        let (key, its_own) = match glimpse {
                        Glimpse::Thing(id) => (Some(view.thing(id).key), id == there),
            Glimpse::Bare => (bare(there).map(|b| b.key), false),
            Glimpse::Empty => (None, false),
        };
        json!({ "number": there, "seed": seed(there), "district": district(there).name, "key": key, "its_own": its_own,
                "id": glimpse.id(), "dented": view.next_dented(),
                "bare": glimpse == Glimpse::Bare, "empty": glimpse == Glimpse::Empty, "distant": view.glimpse(), "wide": wide(n), "carpet": view.carpets.ahead.down, "pinned": view.carpets.ahead.times, "href": format!("/roof/{there}"), "cross": carry("cross") })
    });
    let stripped = view
        .bare
        .then(|| bare(n))
        .flatten()
        .map(|b| json!({ "key": b.key, "verb": b.verb, "revealed": b.revealed, "does": b.does, "do": view.at("do=bare") }));
    json!({
        "number": n,
        "seed": seed(n),
        "district": district(n).name,
                "landmark": landmark(n).map(|l| l.title),
        "empty": empty(n),
        "scene": scene(n),
        "here": here,
        "more": view.more,
        "bare": view.bare,
        "stripped": stripped,
        "hand": view.hand.as_ref().map(|(id, _)| thing_json(*id)),
        "next": next,
        "back": (n > 1).then(|| json!({ "number": n - 1, "wide": wide(n - 1), "carpet": view.carpets.behind.down, "pinned": view.carpets.behind.times, "href": format!("/roof/{}", n - 1), "cross": carry("back") })),
        "stamp": (n > 1 && wide(n - 1) && !view.carpets.behind.down).then(|| step("stamp", None)),
        "elsewhere": view.elsewhere.filter(|_| view.hand.is_none()).map(|there| json!({ "number": there, "href": format!("/roof/{there}?hand={}", view.ticket.as_deref().unwrap_or_default()) })),
        "down": "/",
        "put": view.hand.as_ref().map(|_| step("put", None)),
        "throw": view.hand.as_ref().filter(|_| n < TOP).map(|_| step("throw", None)),
        "run": (n < TOP).then(|| step("run", None)),
        "run_back": (n > 1).then(|| step("runback", None)),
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
        Row { origin, roof, hand: hand.map(str::to_string), at: NOW - age_ms, dented: false, kind: None }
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
        view.ticket = Some(MINE.into());
        let image = drawing(&view, "on");
        assert!(!image.contains(MINE));
        assert!(image.contains(&crate::html::escape(outcome_of(kind(1), Some(kind(heavy))))));
        assert!(image.contains(kind(2).key));
        let top = View::from_rows(TOP, None, &[], NOW, 0.0);
        assert!(drawing(&top, "off").contains("&quot;next&quot;:null"));
    }

    #[test]
    fn the_drawing_gets_the_landing_and_the_actual_kind_only_after_a_throw() {
        // A piano from an older draw. It lands on a stripped neighbour.
        let mut piano = row(12, 4, None, 5);
        piano.kind = Some(kind(4));
        let mut view = View::from_rows(3, None, &[piano, row(4, 6, None, 10)], NOW, 0.0);
        view.settle(Some(Just::Threw(12, 7)));
        assert!(!drawing(&view, "off").contains("thrown"));
        view.settle(Some(Just::Threw(12, 4)));
        let landing = json!({ "key": "piano", "on": 4, "in_view": true });
        assert!(drawing(&view, "off").contains(&crate::html::escape(&landing.to_string())));
    }

    #[test]
    fn a_second_look_keeps_the_verbs_and_the_identity_of_the_distant_thing() {
        let mut left = row(6, 4, None, 9);
        left.dented = true;
        let view = View::from_rows(3, Some(MINE), &[row(3, 3, Some(MINE), 2), row(4, 8, None, 5), left, row(5, 3, None, 9)], NOW, 0.0);
        let answer = json(&view);
        assert_eq!(answer["next"]["id"], 6);
        assert_eq!(answer["next"]["dented"], true);
        assert_eq!(answer["here"][0]["does"], outcome_of(kind(5), Some(kind(3))));
        assert_eq!(answer["stripped"]["does"], bare(3).unwrap().does);
        let image = drawing(&view, "on");
        assert!(image.contains("&quot;id&quot;:6"));
        assert!(image.contains("&quot;dented&quot;:true"));
        assert!(!image.contains(MINE));
    }

    #[test]
    fn the_tables_are_whole_and_every_thing_can_be_drawn_and_poked() {
        let all = things();
        assert!(all.len() >= 16, "{}", all.len());
        let landmark_things = landmarks().iter().filter_map(|l| l.thing.as_ref());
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
        assert!(d.iter().all(|d| d.scenes.len() >= 2), "a district has at least two ways to look");
        let mut roofs: Vec<u64> = landmarks().iter().map(|l| l.roof).collect();
        roofs.dedup();
        assert_eq!(roofs.len(), landmarks().len(), "one landmark to a roof");
    }

    #[test]
    fn a_roof_is_the_same_on_every_visit_and_unlike_its_neighbour() {
        assert_eq!(seed(47), seed(47));
        assert_ne!(seed(47), seed(48));
        assert_eq!(kind(47), kind(47));
        assert!(
            (1..5000).all(|n| empty(n) || empty(n + 1) || kind(n).key != kind(n + 1).key),
            "two roofs side by side never begin with the same thing"
        );
        assert!(
            (1..5000).all(|n| landmark(n).is_some() || landmark(n + 1).is_some() || scene(n) != scene(n + 1)),
            "nor look the same on arriving"
        );
        let seen: std::collections::HashSet<&str> = (1..5000).map(|n| kind(n).key).collect();
        assert!(seen.len() >= things().len(), "every kind of thing turns up somewhere: {} of {}", seen.len(), things().len());
        assert_eq!(district(1).first, 1);
        assert_eq!(scene(47), scene(47));
        assert_eq!(district(TOP).first, districts().last().expect("a district").first);
    }

    #[test]
    fn a_kind_is_found_in_its_own_district_and_further_out_and_never_nearer() {
        if things().iter().all(|t| t.home.is_none()) {
            return;
        }
        let count = districts().len();
        for d in 1..=count {
            let own = things().iter().filter(|t| t.home == Some(d)).count();
            assert!(own >= 2, "district {d} has {own} kinds of its own, and needs two for its neighbours to differ");
        }
        for n in (1..2500).filter(|n| !fixed(*n)) {
            let home = kind(n).home.unwrap_or(1);
            assert!(
                home <= district_index(n) + 1,
                "roof {n} is in district {} and has a thing first found in district {home}",
                district_index(n) + 1
            );
        }
        for d in districts() {
            if !fixed(d.first) {
                assert_eq!(kind(d.first).home.unwrap_or(1), district_index(d.first) + 1, "a district greets with one of its own");
            }
        }
        // Most roofs have one of their district's own, and some have one from nearer the ladder.
        let second = (districts()[1].first..districts()[2].first).filter(|n| !fixed(*n));
        let (own, older): (Vec<u64>, Vec<u64>) = second.partition(|n| kind(*n).home == Some(2));
        assert!(own.len() > older.len() && !older.is_empty(), "{} own, {} older", own.len(), older.len());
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
        assert_eq!(parse("/roof/47/runback"), Some((47, Some(Step::RunBack))));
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
        let says = say("left", n ^ left, &[("name", kind(left).name), ("the", &the(kind(left).name)), ("from", "12")]);
        assert!(text(&v).contains(&says) && !says.contains('{'), "a left thing is said to be left, and where it began: {}", text(&v));
        assert!(!text(&v).contains(kind(n).revealed));
        // A roof with nothing on it at all.
        let stripped = View::from_rows(n, None, &[row(n, 7, None, 5), row(n + 1, 7, None, 5)], NOW, 0.0);
        assert!(stripped.bare && stripped.here.is_empty());
        assert_eq!(stripped.next, Some(Glimpse::Bare));
    }

    #[test]
    fn what_is_carried_back_to_the_ladder_hangs_there_and_says_where_it_came_from() {
        let far = ordinary(false);
        let v = View::from_rows(1, None, &[row(far, 1, None, 60_000)], NOW, 0.0);
        let hung = say_nth("hung", 0, &[("name", kind(far).name), ("the", &the(kind(far).name)), ("from", &far.to_string())]);
        let page = text(&v);
        assert!(page.contains(&hung) && !hung.contains('{'), "{page}");
        assert_eq!(json(&v)["here"][1]["from"], far);
        // To hang a thing is to give it to the roof: it keeps its verb and cannot be taken.
        assert!(v.here[1].fixed && json(&v)["here"][1]["take"].is_null() && json(&v)["here"][1]["hung"] == true);
        assert!(!page.contains("Take ") && page.contains(&format!("{} {}", capital(kind(far).verb), the(kind(far).name))), "{page}");
        // The roof and the way on come first, as they do for somebody who has only just climbed up.
        assert!(page.find("Cross to roof 2").expect("a way on") < page.find(&hung).expect("the hook"), "{page}");
        // On any other roof a left thing is there for the taking.
        let elsewhere = View::from_rows(far + 5, None, &[row(far, far + 5, None, 60_000)], NOW, 0.0);
        assert!(!elsewhere.here[1].fixed && text(&elsewhere).contains(&format!("Take {}", the(kind(far).name))));
    }

    #[test]
    fn a_thing_somebody_has_touched_stays_the_kind_its_line_says() {
        let n = ordinary(false);
        // Whatever roof 9000 would begin with today, the thing carried from it was a skillet
        // when it was picked up, and a skillet it stays: on the roof, in a hand, in a sentence.
        let skillet = kind_named("skillet").expect("a skillet");
        assert_ne!(kind(9000).key, "skillet");
        let mut lying = row(9000, n, None, 5);
        lying.kind = Some(skillet);
        let v = View::from_rows(n, None, std::slice::from_ref(&lying), NOW, 0.0);
        assert!(text(&v).contains("a cast-iron skillet") && !text(&v).contains(kind(9000).name), "{}", text(&v));
        assert_eq!(json(&v)["here"][1]["key"], "skillet");
        let mut held = row(9000, n, Some(MINE), 5);
        held.kind = Some(skillet);
        let carrying = View::from_rows(n, Some(MINE), &[held], NOW, 0.0);
        assert_eq!(carrying.carried().map(|t| t.key), Some("skillet"));
        assert_eq!(carrying.runs_to(false), Outcome::Falls(fall_to(n)), "and it is as heavy as a skillet");
        assert_eq!(kind_named("no-such-thing"), None);
        assert_eq!(row(9000, n, None, 5).thing(), kind(9000), "a line that names no kind is what its roof begins with");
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
        // A thing whose carrier walked off has been lying since their half hour ran out, which
        // is later than anything put down while they still had it.
        let abandoned = row(3000, n, Some(MINE), IDLE_MS + 500);
        let put_meanwhile = row(3001, n, None, 5 * 60 * 1000);
        let v = View::from_rows(n, None, &[put_meanwhile, abandoned], NOW, 0.0);
        assert_eq!(v.here.iter().map(|l| l.id).collect::<Vec<_>>(), [n, 3000, 3001]);
    }

    #[test]
    fn a_thing_in_hand_is_where_its_carrier_is_and_lies_there_when_they_stop() {
        let n = ordinary(false);
        // Picked up on roof n and carried one roof on.
        let rows = [row(n, n + 1, Some(MINE), 60_000)];
        let mine = View::from_rows(n + 1, Some(MINE), &rows, NOW, 0.0);
        assert_eq!(mine.hand, Some((n, MINE.to_string())));
        assert!(!mine.empty_handed);
        assert!(text(&mine).contains(&say("carrying", n + 1, &[("name", kind(n).name), ("the", &the(kind(n).name))])), "{}", text(&mine));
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
            // What they do there carries the ticket, so that taking something lets go of it.
            assert_eq!(json(&far)["here"][0]["take"]["body"], format!("thing={there}&hand={MINE}"));
            assert!(!json(&far)["here"][0]["do"].as_str().unwrap_or_default().contains("hand="), "but no link does");
        }
        // Empty boots go by plain links.
        let empty = text(&View::from_rows(n + 1, None, &rows, NOW, 0.0));
        assert!(empty.contains(&format!("/roof/{}.txt", n + 2)) && !empty.contains("/cross"), "{empty}");
        // Half an hour without a step, and it lies where its carrier last stood.
        let stale = [row(n, n + 1, Some(MINE), IDLE_MS + 1)];
        let later = View::from_rows(n + 1, Some(MINE), &stale, NOW, 0.0);
        assert!(later.hand.is_none() && later.elsewhere.is_none());
        assert!(later.here.iter().any(|l| l.id == n && !l.its_own), "{:?}", later.here);
        assert!(View::from_rows(n, None, &stale, NOW, 0.0).bare, "nothing goes home by itself");
    }

    #[test]
    fn ice_makes_a_run_reach_further_and_what_is_carried_decides_the_rest() {
        // One pellet is ten grams and most of it is gone in ten minutes: what is left is enough.
        assert_eq!((reach(0.0), reach(0.9), reach(1.0), reach(11.0), reach(12.0), reach(45.0), reach(400.0)), (6, 6, 9, 9, 12, 16, 16));
        assert!(!clears_wide(0.9) && clears_wide(1.0));
        let light = things().iter().find(|t| !t.is("heavy")).expect("something light");
        let heavy = things().iter().find(|t| t.is("heavy")).expect("something heavy");
        // With ice, a run goes its whole stride whatever the gaps are.
        assert_eq!(run(47, 12.0, None, false), Outcome::Lands(59));
        assert_eq!(run(47, 12.0, Some(light), false), Outcome::Lands(53), "carrying halves the reach");
        assert_eq!(
            run(47, 400.0, Some(heavy), false),
            Outcome::Falls(41),
            "the wire lets go, whatever the pot holds, and a fall is six roofs"
        );
        assert_eq!(run(TOP - 2, 12.0, None, false), Outcome::Lands(TOP));
        // In dry air it goes six roofs, or as far as the near lip of the first wide gap.
        let clear = (100..2000).find(|n| (*n..n + 6).all(|g| !wide(g))).expect("six ordinary gaps in a row");
        assert_eq!(run(clear, 0.0, None, false), Outcome::Lands(clear + 6));
        let lip = (100..2000).find(|n| wide(*n)).expect("a wide gap");
        assert_eq!(run(lip, 0.0, None, false), Outcome::Stops(lip), "a dry run from the lip goes nowhere");
        assert_eq!(run(lip, 1.0, None, false), Outcome::Lands(lip + 9), "what is left of one pellet carries it over");
        let before = (lip.saturating_sub(5)..lip).rev().take_while(|n| !wide(*n)).last().unwrap_or(lip);
        assert_eq!(run(before, 0.0, None, false), Outcome::Stops(lip), "a dry run towards it stops at the lip");
        assert_eq!(run(lip, 0.0, Some(heavy), false), Outcome::Falls(fall_to(lip)), "something heavy falls all the same");
        assert!((1..5).all(|n| !wide(n)), "the first street has no wide gap");
        let share = (5..10_005).filter(|n| wide(*n)).count();
        assert!((1700..2300).contains(&share), "about one gap in five is wide: {share} of 10,000");
        // The way back goes by stages, whatever the pot holds and whatever light thing is carried.
        let second = districts()[1].first;
        assert_eq!(run(second + 31, 0.0, None, true), Outcome::Lands(second));
        assert_eq!(run(second + 31, 400.0, Some(light), true), Outcome::Lands(second));
        assert_eq!(
            run(second, 0.0, Some(light), true),
            Outcome::Lands(1),
            "from the first roof of a stage, to the first of the one before"
        );
        assert_eq!(run(second + 31, 0.0, Some(heavy), true), Outcome::Falls(second + 25), "but something heavy is walked");
        assert_eq!(run(4, 0.0, None, true), Outcome::Lands(1));
        assert_eq!(back_to(1), 1);
        // A fall costs the same wherever it happens, and never goes below the ladder.
        assert_eq!((fall_to(999), fall_to(18), fall_to(7), fall_to(4), fall_to(1)), (993, 12, 1, 1, 1));
        // Past the last district's first roof a stage is a thousand roofs.
        let last = districts().last().expect("a district").first;
        assert_eq!((stage_start(last + 999), stage_start(last + 1000), stage_start(last + 4300)), (last, last + 1000, last + 4000));
        assert_eq!(
            (back_to(last + 4300), back_to(last + 4000), back_to(last + 1000), back_to(last)),
            (last + 4000, last + 3000, last, districts()[districts().len() - 2].first)
        );
        // However far out, home is a walk of strides and not of roofs.
        let mut at = last + 20_000;
        let mut strides = 0;
        while at > 1 {
            at = back_to(at);
            strides += 1;
        }
        assert_eq!(strides, 20 + districts().len() - 1);
    }

    #[test]
    fn what_is_carried_can_be_thrown_on_and_lies_where_it_lands() {
        let light = things().iter().find(|t| !t.is("heavy")).expect("something light");
        let heavy = things().iter().find(|t| t.is("heavy")).expect("something heavy");
        assert_eq!(
            (throw_to(47, light), throw_to(47, heavy), throw_to(TOP - 1, light)),
            (51, 48, TOP),
            "the heavy thing lands next door, the light one four roofs off"
        );
        let (n, id) = (ordinary(false), ordinary(true));
        let carrying = View::from_rows(n, Some(MINE), &[row(id, n, Some(MINE), 5)], NOW, 0.0);
        assert!(
            text(&carrying).contains(&format!("curl -X POST https://example.test/roof/{n}/throw -d 'hand={MINE}'")),
            "{}",
            text(&carrying)
        );
        assert_eq!(json(&carrying)["throw"]["url"], format!("/roof/{n}/throw"));
        assert!(json(&View::from_rows(n, None, &[], NOW, 0.0))["throw"].is_null(), "empty boots have nothing to throw");
        // Afterwards the thrower is told where it came down, if it is lying there.
        let mut after = View::from_rows(n, None, &[row(id, n + 1, None, 5)], NOW, 0.0);
        after.settle(Some(Just::Threw(id, n + 1)));
        assert_eq!(after.just, Some(Just::Threw(id, n + 1)));
        assert!(
            text(&after).contains(&say("threw", n, &[("n", &(n + 1).to_string()), ("the", &the(kind(id).name)), ("name", kind(id).name)])),
            "{}",
            text(&after)
        );
        for (rows, just) in [
            (vec![], Just::Threw(id, n + 1)),
            (vec![row(id, n + 2, None, 5)], Just::Threw(id, n + 1)),
            (vec![row(id, n + 9, None, 5)], Just::Threw(id, n + 9)),
            (vec![row(id, n, None, 5)], Just::Threw(id, n)),
        ] {
            let mut forged = View::from_rows(n, None, &rows, NOW, 0.0);
            forged.settle(Some(just));
            assert!(forged.just.is_none(), "{just:?} with {rows:?}");
        }
        assert_eq!(Just::read("threw-12-16"), Some(Just::Threw(12, 16)));
        // A thing lying untouched on its own roof was not thrown there from a roof it could
        // not have been thrown from: a light thing goes four roofs, a heavy one goes one.
        let (light_roof, heavy_roof) = (ordinary(false), ordinary(true));
        for (from, id) in
            [(light_roof - 1, light_roof), (light_roof - 2, light_roof), (heavy_roof - 2, heavy_roof), (heavy_roof - 4, heavy_roof)]
        {
            let mut forged = View::from_rows(from, None, &[], NOW, 0.0);
            forged.settle(Some(Just::Threw(id, id)));
            assert!(forged.just.is_none(), "from {from} to {id}");
        }
        let mut true_light = View::from_rows(light_roof - 4, None, &[], NOW, 0.0);
        true_light.settle(Some(Just::Threw(light_roof, light_roof)));
        assert_eq!(
            true_light.just,
            Some(Just::Threw(light_roof, light_roof)),
            "a light thing thrown home from four roofs back did come down there"
        );
    }

    #[test]
    fn a_carpet_carries_the_next_dry_run_over_a_wide_gap_once() {
        let lip = (100..2000).find(|n| wide(*n) && (n + 1..n + 6).all(|g| !wide(g))).expect("a wide gap with ordinary ones after it");
        // Without a carpet a dry run from the lip goes nowhere; with one it goes its whole stride and says which carpet it rode.
        assert_eq!(run_over(lip, 0.0, None, false, &[]), (Outcome::Stops(lip), vec![]));
        assert_eq!(run_over(lip, 0.0, None, false, &[lip]), (Outcome::Lands(lip + 6), vec![lip]));
        // With ice the run clears the gap by itself and leaves the carpet for somebody who needs it.
        assert_eq!(run_over(lip, 1.0, None, false, &[lip]), (Outcome::Lands(lip + 9), vec![]));
        // Something heavy falls, carpet or no carpet, and the way back needs none.
        let heavy = things().iter().find(|t| t.is("heavy")).expect("something heavy");
        assert_eq!(run_over(lip, 0.0, Some(heavy), false, &[lip]), (Outcome::Falls(fall_to(lip)), vec![]));
        assert_eq!(run_over(lip, 0.0, None, true, &[lip]).1, Vec::<u64>::new());
        // On the far side the carpet is loose, with the one step that pins it; once pinned it is seen from both sides.
        let mut far = View::from_rows(lip + 1, None, &[], NOW, 0.0);
        assert!(
            text(&far).contains(&say("loose", lip + 1, &[]))
                && text(&far).contains(&format!("curl -X POST https://example.test/roof/{}/stamp", lip + 1)),
            "{}",
            text(&far)
        );
        assert_eq!(json(&far)["stamp"]["url"], format!("/roof/{}/stamp", lip + 1));
        far.settle(Some(Just::Stamped));
        assert!(far.just.is_none(), "nothing is pinned yet, whatever the address says");
        // Nor can an address claim a ride over a carpet nobody ever pinned, or where no wide gap lies behind.
        far.settle(Some(Just::Rolled));
        assert!(far.just.is_none(), "no carpet was ever pinned across the gap just crossed");
        let mut ladder = View::from_rows(1, None, &[], NOW, 0.0);
        ladder.settle(Some(Just::Rolled));
        assert!(ladder.just.is_none(), "there is no gap behind the first roof");
        let mut beyond = View::from_rows(lip + 3, None, &[], NOW, 0.0);
        beyond.settle(Some(Just::Rolled));
        assert_eq!(beyond.just, Some(Just::Rolled), "a run that rode a carpet can come down past it");
        // The step carries the ticket of whoever takes it, so stamping drops nothing from a hand.
        let carrying = [row(lip, lip + 1, Some(MINE), 5)];
        let with = View::from_rows(lip + 1, Some(MINE), &carrying, NOW, 0.0);
        assert!(json(&with)["stamp"]["body"].as_str().is_some_and(|b| b.contains(MINE)), "{}", json(&with)["stamp"]);
        assert_eq!(lips(lip, 0.0, None, false), vec![lip]);
        assert!(lips(lip, 1.0, None, false).is_empty() && lips(lip, 0.0, None, true).is_empty());
        far.carpets.behind = Carpet { down: true, times: 1 };
        far.settle(Some(Just::Stamped));
        assert_eq!(far.just, Some(Just::Stamped));
        assert!(text(&far).contains(&say("laid", lip + 1, &[])) && !text(&far).contains("/stamp"), "{}", text(&far));
        assert!(json(&far)["stamp"].is_null() && json(&far)["back"]["carpet"] == true);
        let mut near = View::from_rows(lip, None, &[], NOW, 0.0);
        near.carpets.ahead = Carpet { down: true, times: 1 };
        assert!(text(&near).contains(&say("carpet", lip, &[])), "{}", text(&near));
        assert_eq!(json(&near)["next"]["carpet"], true);
        // Once the carpet has rolled up behind a runner, the lip keeps the prints of whoever pinned it.
        let mut after = View::from_rows(lip + 1, None, &[], NOW, 0.0);
        after.carpets.behind = Carpet { down: false, times: 1 };
        assert!(text(&after).contains(&say("trodden", lip + 1, &[])) && text(&after).contains("/stamp"), "{}", text(&after));
        after.carpets.behind = Carpet { down: false, times: WORN };
        assert!(
            text(&after).contains(&say("worn", lip + 1, &[])) && !text(&after).contains(&say("trodden", lip + 1, &[])),
            "{}",
            text(&after)
        );
        assert_eq!(json(&after)["back"]["pinned"], WORN);
        // A roof that is not past a wide gap has no carpet and no step.
        let plain = (100..2000).find(|n| !wide(n - 1)).expect("an ordinary gap");
        assert!(!text(&View::from_rows(plain, None, &[], NOW, 0.0)).contains("/stamp"));
    }

    #[test]
    fn a_roof_where_nothing_began_has_nothing_and_is_not_bare() {
        let Some(l) = landmarks().iter().find(|l| l.thing.is_none()) else { return };
        assert!(empty(l.roof) && !fixed(l.roof));
        let v = View::from_rows(l.roof, None, &[], NOW, 0.0);
        assert!(v.here.is_empty() && !v.bare, "nothing stands here, and nothing ever stood here to be missed");
        let page = text(&v);
        assert!(page.contains(l.scene) && !page.contains("Take ") && !page.contains("do=bare"), "{page}");
        assert!(json(&v)["here"].as_array().is_some_and(Vec::is_empty) && json(&v)["stripped"].is_null());
        // What a stranger leaves there lies there like anywhere else.
        let left = View::from_rows(l.roof, None, &[row(12, l.roof, None, 5)], NOW, 0.0);
        assert_eq!(left.here.len(), 1);
        // From the roof before, what is seen of it is what its author wrote, and a program
        // and the drawing are told it is not a stripped roof.
        let mut before = View::from_rows(l.roof - 1, None, &[], NOW, 0.0);
        assert_eq!(before.next, Some(Glimpse::Empty));
        assert!(l.distant.is_empty() || text(&before).contains(l.distant), "{}", text(&before));
        let next = &json(&before)["next"];
        assert!(next["key"].is_null() && next["bare"] == false && next["empty"] == true, "{next}");
        assert_eq!(json(&v)["empty"], true);
        // An address cannot conjure a thing from a roof where nothing began.
        for claim in [Just::Threw(l.roof, l.roof), Just::Fell(l.roof, l.roof)] {
            let mut from = View::from_rows(l.roof - 4, None, &[], NOW, 0.0);
            from.settle(Some(claim));
            assert!(from.just.is_none(), "{claim:?}");
            before.settle(Some(claim));
            assert!(before.just.is_none(), "{claim:?}");
        }
        let held = [row(12, 2, Some(MINE), 5)];
        let mut elsewhere = View::from_rows(2, Some(MINE), &held, NOW, 0.0);
        elsewhere.settle(Some(Just::TookLeaving(l.roof, l.roof)));
        assert!(elsewhere.just.is_none(), "nothing was left on a roof where nothing began");
    }

    #[test]
    fn a_run_that_stops_short_says_so_and_an_arrival_at_a_district_names_it() {
        let lip = (100..2000).find(|n| wide(*n)).expect("a wide gap");
        let mut short = View::from_rows(lip, None, &[], NOW, 0.0);
        short.settle(Some(Just::Short));
        assert!(text(&short).contains(&say("short", lip, &[("n", &lip.to_string())])), "{}", text(&short));
        let ordinary_gap = (100..2000).find(|n| !wide(*n)).expect("an ordinary gap");
        let mut not_short = View::from_rows(ordinary_gap, None, &[], NOW, 0.0);
        not_short.settle(Some(Just::Short));
        assert!(not_short.just.is_none(), "a run only stops short at a wide gap");
        let second = &districts()[1];
        let mut arrived = View::from_rows(second.first, None, &[], NOW, 0.0);
        arrived.settle(Some(Just::Landed));
        assert!(
            text(&arrived).contains(&say("edge", second.first, &[("n", &second.first.to_string()), ("district", second.name)])),
            "{}",
            text(&arrived)
        );
        assert!(text(&arrived).contains(second.name));
    }

    #[test]
    fn the_hooks_show_what_came_furthest_first_and_then_the_latest() {
        // Twenty things hung over time: the earliest came from furthest away.
        let rows: Vec<Row> = (0..20).map(|i| row(9000 - i * 100, 1, None, (20 - i) * 1000)).collect();
        let v = View::from_rows(1, None, &rows, NOW, 0.0);
        let hung: Vec<u64> = v.here.iter().filter(|l| !l.its_own).map(|l| l.id).collect();
        assert_eq!(hung.len(), HEAP);
        assert_eq!(&hung[..FURTHEST], &[9000, 8900, 8800, 8700], "the first hooks are the record");
        assert_eq!(&hung[FURTHEST..FURTHEST + 3], &[7100, 7200, 7300], "then the latest, newest first");
        assert!(v.more);
        // Along the batten the sentences take turns.
        let said: Vec<String> = v.here.iter().filter(|l| !l.its_own).take(3).map(|l| close_up(&v, *l)).collect();
        let shapes: std::collections::HashSet<String> = said.iter().map(|s| s.chars().filter(|c| !c.is_ascii_digit()).collect()).collect();
        assert_eq!(shapes.len(), says().get("hung").map_or(1, |all| all.len().min(3)), "{said:?}");
        // On any other roof the latest is simply on top.
        let elsewhere: Vec<Row> = (0..5).map(|i| row(9000 - i * 100, 77, None, (20 - i) * 1000)).collect();
        assert_eq!(View::from_rows(77, None, &elsewhere, NOW, 0.0).here[1].id, 8600);
    }

    #[test]
    fn past_the_last_roof_is_open_air_and_not_a_mistyped_address() {
        for path in
            ["/roof/1000000000", "/roof/1000000000/", "/roof/4294967296", "/roof/18446744073709551616", "/roof/99999999999999999999999999"]
        {
            assert!(past_the_last(path), "{path}");
        }
        for path in [
            "/roof/999999999",
            "/roof/1",
            "/roof",
            "/roof/",
            "/roof/0",
            "/roof/01000000000",
            "/roof/abc",
            "/roof/1e12",
            "/roof/-1",
            "/roof/1000000000/take",
            "/roofs/1000000000",
            "/roof/1000000000x",
        ] {
            assert!(!past_the_last(path), "{path}");
        }
        // The last roof itself is still a roof, and one past it is not.
        assert_eq!(parse("/roof/999999999"), Some((TOP, None)));
        assert_eq!(parse("/roof/1000000000"), None);

        let page = open_air("/roof/1000000000").render(Format::Text, &Ctx { origin: "https://example.test".into(), ..Default::default() });
        let said = page.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(said.contains(&say("past", TOP, &[])), "{page}");
        // The way back to the last roof, the first roof, and the ladder down. Nothing to do.
        assert!(said.contains("https://example.test/roof/999999999") && said.contains("https://example.test/roof/1"), "{page}");
        assert!(!said.contains("POST") && !said.contains("Run"), "{page}");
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
        v.settle(Some(Just::Swapped(a)));
        let t = text(&v);
        assert!(t.contains(&say("swapped", b, &[("name", kind(b).name), ("the", &the(kind(b).name)), ("old", &the(kind(a).name))])), "{t}");
        assert!(!t.contains('{'), "every name is filled in: {t}");
        for just in [
            Just::Took,
            Just::Balked,
            Just::Short,
            Just::Rolled,
            Just::Stamped,
            Just::Threw(7, 9),
            Just::TookLeaving(7, 9),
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
    fn an_address_cannot_make_a_roof_say_what_did_not_happen() {
        let (light, heavy) = (ordinary(false), ordinary(true));
        // Where a fall from three roofs past the heavy thing's roof lands.
        let first = fall_to(heavy + 3);
        let says_nothing = |n: u64, rows: &[Row], ticket: Option<&str>, just: Just| {
            let mut v = View::from_rows(n, ticket, rows, NOW, 0.0);
            v.settle(Some(just));
            v.just.is_none() && json(&v)["just"].is_null() && json(&v)["lost"].is_null()
        };
        assert!(says_nothing(light, &[], None, Just::Took), "nothing is in hand");
        assert!(says_nothing(light, &[], None, Just::Swapped(12)));
        assert!(says_nothing(light, &[], None, Just::Put(12)), "thing 12 is not lying here");
        assert!(says_nothing(light, &[], None, Just::Dented), "nothing here is dented");
        assert!(says_nothing(light, &[], None, Just::Fixed), "nothing here is fixed");
        assert!(says_nothing(47, &[row(heavy, 2, None, 5)], None, Just::Fell(2, heavy)), "a fall lands six roofs back from where it began");
        assert!(
            says_nothing(first, &[row(light, heavy + 3, None, 5)], None, Just::Fell(heavy + 3, light)),
            "and only something heavy falls"
        );
        assert!(says_nothing(first, &[], None, Just::Fell(heavy + 3, heavy)), "and the thing must be lying where the address says it fell");
        // A thing dropped on the roof it began on has no line, and is lying there all the same.
        let mut home = View::from_rows(fall_to(heavy), None, &[], NOW, 0.0);
        home.settle(Some(Just::Fell(heavy, heavy)));
        assert_eq!(home.just, Some(Just::Fell(heavy, heavy)));
        assert!(
            says_nothing(fall_to(heavy), &[row(heavy, heavy, Some(MINE), 5)], None, Just::Fell(heavy, heavy)),
            "unless somebody has picked it up since"
        );
        assert!(
            says_nothing(first, &[row(heavy, heavy + 3, Some(MINE), 5)], None, Just::Fell(heavy + 3, heavy)),
            "lying, not in somebody's hand"
        );
        assert!(says_nothing(first, &[], None, Just::Fell(first, heavy)), "a fall on the spot leaves the thing on the spot");
        if let Some(l) = landmarks().first() {
            assert!(says_nothing(l.roof, &[], None, Just::Put(l.roof)), "nobody put a landmark's thing down");
        }
        for l in landmarks().iter().filter(|l| l.thing.as_ref().is_some_and(|t| t.is("heavy"))) {
            assert!(
                says_nothing(fall_to(l.roof), &[], None, Just::Fell(l.roof, l.roof)),
                "a landmark's thing never fell: it never left its roof"
            );
        }
        if let Some(l) = landmarks().first() {
            let holding = row(light, light, Some(MINE), 5);
            assert!(
                says_nothing(light, std::slice::from_ref(&holding), Some(MINE), Just::TookLeaving(l.roof, l.roof)),
                "nor was it ever left behind"
            );
        }
        let on_the_hooks = [row(light, 1, Some(MINE), 5), row(heavy, 1, None, 9)];
        assert!(says_nothing(1, &on_the_hooks, Some(MINE), Just::Swapped(heavy)), "nothing is swapped for what hangs on roof 1");
        // Taking something while the old thing stays on another roof: said only if it is there.
        let carrying = row(light, light, Some(MINE), 5);
        assert!(says_nothing(light, std::slice::from_ref(&carrying), Some(MINE), Just::TookLeaving(heavy, 40)));
        assert!(
            says_nothing(light, &[carrying.clone(), row(heavy, light, None, 5)], Some(MINE), Just::TookLeaving(heavy, light)),
            "this roof is not another roof"
        );
        let mut left = View::from_rows(light, Some(MINE), &[carrying, row(heavy, 40, None, 5)], NOW, 0.0);
        left.settle(Some(Just::TookLeaving(heavy, 40)));
        assert_eq!(left.just, Some(Just::TookLeaving(heavy, 40)));
        assert!(
            text(&left).contains(&say("stayed", light, &[("n", "40"), ("old", &the(kind(heavy).name)), ("name", kind(heavy).name)])),
            "{}",
            text(&left)
        );
        assert_eq!(Just::read("took-12-40"), Some(Just::TookLeaving(12, 40)));
        assert_eq!(Just::read("took-12"), None);
        // The real thing is borne out.
        let mut fell = View::from_rows(first, None, &[row(heavy, heavy + 3, None, 5)], NOW, 0.0);
        fell.settle(Some(Just::Fell(heavy + 3, heavy)));
        assert_eq!(fell.just, Some(Just::Fell(heavy + 3, heavy)));
        assert_eq!(json(&fell)["lost"]["on"], heavy + 3);
        let mut put = View::from_rows(light, None, &[row(12, light, None, 5)], NOW, 0.0);
        put.settle(Some(Just::Put(12)));
        assert_eq!(put.just, Some(Just::Put(12)));
        // An arrival with a dead ticket and a false word falls through to the plain truth,
        // and the dead ticket goes no further.
        let mut dead = View::from_rows(light, Some(MINE), &[], NOW, 0.0);
        dead.settle(Some(Just::Took));
        assert!(text(&dead).contains(&say("empty", light, &[])), "{}", text(&dead));
        assert!(!text(&dead).contains(MINE) && !json(&dead).to_string().contains(MINE), "{}", text(&dead));
    }

    #[test]
    fn something_heavy_in_hand_can_dent_what_lies_here_once() {
        let (light, heavy) = (ordinary(false), ordinary(true));
        let carrying_heavy = [row(heavy, light, Some(MINE), 5)];
        let v = View::from_rows(light, Some(MINE), &carrying_heavy, NOW, 0.0);
        assert!(text(&v).contains(&format!("Hit {} with {}", the(kind(light).name), the(kind(heavy).name))), "{}", text(&v));
        assert_eq!(json(&v)["here"][0]["hit"]["url"], format!("/roof/{light}/hit"));
        let mut dented = row(light, light, None, 5);
        dented.dented = true;
        let after = View::from_rows(light, Some(MINE), &[carrying_heavy[0].clone(), dented], NOW, 0.0);
        assert!(after.here[0].dented);
        assert!(!text(&after).contains("Hit "), "a thing is dented once: {}", text(&after));
        assert!(json(&after)["here"][0]["hit"].is_null());
        let carrying_light = [row(light, heavy, Some(MINE), 5)];
        assert!(!text(&View::from_rows(heavy, Some(MINE), &carrying_light, NOW, 0.0)).contains("Hit "));
    }

    #[test]
    fn a_landmark_keeps_its_thing() {
        let Some((l, thing)) = landmarks().iter().find_map(|l| l.thing.as_ref().map(|t| (l, t))) else { return };
        let v = View::from_rows(l.roof, None, &[], NOW, 0.0);
        assert!(v.here[0].fixed && v.here[0].its_own);
        assert!(!text(&v).contains("Take "), "{}", text(&v));
        assert!(text(&v).contains(thing.revealed));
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
        assert_eq!(j["run_back"]["url"], format!("/roof/{}/runback", n + 1));
        assert!(j["run"].get("to").is_none(), "where a run comes down is found out by running");
        assert_eq!(View::from_rows(1, None, &[], NOW, 0.0).runs_to(false), Outcome::Lands(7));
        assert_eq!(j["next"]["wide"], wide(n + 1));
        assert_eq!(j["back"]["wide"], wide(n));
        let first = json(&View::from_rows(1, None, &[], NOW, 0.0));
        assert!(first["back"].is_null() && first["run_back"].is_null());
        let top = View::from_rows(TOP, None, &[], NOW, 0.0);
        assert_eq!(json(&top)["next"], Value::Null);
        assert_eq!(json(&top)["run"], Value::Null);
    }
}
