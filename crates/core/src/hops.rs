//! The route: how a request reached the site, and what the site reached for to answer it.
//!
//! Three hops, all real. The reader to the nearest of Cloudflare's data centres, where this
//! program runs; from there to the database; and then to the room where open windows meet.
//! The first is what Cloudflare says about the connection. The other two are asked one after
//! the other while the page is being answered, and timed, and each line carries something
//! the hop said, so that a hop which is not asked visibly has nothing to say.
//!
//! A reader may pull the plug on the database, the room or both, for one request. The plug is
//! real for that request: nothing on the page asks what was unplugged. Nothing here is about
//! the reader beyond the connection they have just made, and none of it is kept.

use crate::doc::{Doc, Line, Link};
use serde_json::{Value, json};

/// The pages on which a reader may pull a plug: the route itself, and the three that rest on
/// the database or the room and say so in their own words when it is out.
pub const PLUGGABLE: [&str; 4] = ["/route", "/fog", "/guestbook", "/here"];

/// Which plugs a reader has pulled for this request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Plugs {
    pub database: bool,
    pub room: bool,
}

impl Plugs {
    /// `database`, `room`, `both`, or the two names with a comma between them. Anything else
    /// pulls nothing.
    #[must_use]
    pub fn parse(raw: Option<&str>) -> Plugs {
        let mut plugs = Plugs::default();
        for part in raw.unwrap_or("").split(',') {
            match part.trim() {
                "database" => plugs.database = true,
                "room" => plugs.room = true,
                "both" => plugs = Plugs { database: true, room: true },
                _ => {}
            }
        }
        plugs
    }

    #[must_use]
    pub fn any(self) -> bool {
        self.database || self.room
    }

    /// The one word that says the same thing in an address.
    #[must_use]
    pub fn word(self) -> Option<&'static str> {
        match (self.database, self.room) {
            (true, true) => Some("both"),
            (true, false) => Some("database"),
            (false, true) => Some("room"),
            (false, false) => None,
        }
    }
}

/// The connection as Cloudflare describes it: which data centre answered, how the request was
/// carried there, and the round trip Cloudflare measures on the connection. Any part may be
/// missing when it was not said.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edge {
    pub colo: String,
    pub http: String,
    pub tls: String,
    pub cipher: String,
    pub rtt_ms: Option<u64>,
}

/// What became of one hop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hop {
    /// It answered, in this many milliseconds.
    Answered(u64),
    /// It was asked and did not answer.
    Silent,
    /// It was not asked, because the reader pulled its plug for this request.
    Unplugged,
}

/// What the database said when it was asked: the dry ice in the pot, and how many cold spells
/// have ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kept {
    pub grams: f64,
    pub pellets: usize,
    pub spells: u64,
}

/// What the room said: how many windows have the site open, and the planes in the air.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    pub windows: usize,
    pub planes: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub edge: Option<Edge>,
    pub database: Hop,
    pub kept: Option<Kept>,
    pub room: Hop,
    pub open: Option<Open>,
    /// How many pages the program carries inside it, and how many of those are in the menu.
    /// The second is the number the list of pages and the search give.
    pub pages: usize,
    pub listed: usize,
    /// How long this copy of the program has been awake, and how many requests it has
    /// answered, this one included.
    pub awake_ms: u64,
    pub answered: u64,
}

impl Route {
    #[must_use]
    pub fn plugs(&self) -> Plugs {
        Plugs { database: self.database == Hop::Unplugged, room: self.room == Hop::Unplugged }
    }
}

/// Cloudflare names its data centres after the airport nearest each. These are those
/// airports' cities. A code that is not here is shown as the code alone.
const NEAR: &[(&str, &str)] = &[
    ("ABQ", "Albuquerque"),
    ("ACC", "Accra"),
    ("ADD", "Addis Ababa"),
    ("ADL", "Adelaide"),
    ("AKL", "Auckland"),
    ("ALA", "Almaty"),
    ("ALG", "Algiers"),
    ("AMD", "Ahmedabad"),
    ("AMM", "Amman"),
    ("AMS", "Amsterdam"),
    ("ANC", "Anchorage"),
    ("ARN", "Stockholm"),
    ("ASU", "Asunción"),
    ("ATH", "Athens"),
    ("ATL", "Atlanta"),
    ("AUS", "Austin"),
    ("BAH", "Manama"),
    ("BCN", "Barcelona"),
    ("BEG", "Belgrade"),
    ("BEY", "Beirut"),
    ("BGI", "Bridgetown"),
    ("BGR", "Bangor"),
    ("BGW", "Baghdad"),
    ("BKK", "Bangkok"),
    ("BLR", "Bangalore"),
    ("BNA", "Nashville"),
    ("BNE", "Brisbane"),
    ("BOD", "Bordeaux"),
    ("BOG", "Bogotá"),
    ("BOM", "Mumbai"),
    ("BOS", "Boston"),
    ("BRU", "Brussels"),
    ("BSB", "Brasília"),
    ("BTS", "Bratislava"),
    ("BUD", "Budapest"),
    ("BUF", "Buffalo"),
    ("CAI", "Cairo"),
    ("CBR", "Canberra"),
    ("CCU", "Kolkata"),
    ("CDG", "Paris"),
    ("CEB", "Cebu"),
    ("CGK", "Jakarta"),
    ("CHC", "Christchurch"),
    ("CLE", "Cleveland"),
    ("CLT", "Charlotte"),
    ("CMB", "Colombo"),
    ("CMH", "Columbus"),
    ("CMN", "Casablanca"),
    ("CNF", "Belo Horizonte"),
    ("COK", "Kochi"),
    ("CPH", "Copenhagen"),
    ("CPT", "Cape Town"),
    ("CUR", "Willemstad"),
    ("CWB", "Curitiba"),
    ("DAC", "Dhaka"),
    ("DAR", "Dar es Salaam"),
    ("DEL", "New Delhi"),
    ("DEN", "Denver"),
    ("DFW", "Dallas"),
    ("DKR", "Dakar"),
    ("DME", "Moscow"),
    ("DOH", "Doha"),
    ("DPS", "Denpasar"),
    ("DTW", "Detroit"),
    ("DUB", "Dublin"),
    ("DUR", "Durban"),
    ("DUS", "Düsseldorf"),
    ("DXB", "Dubai"),
    ("EBL", "Erbil"),
    ("EDI", "Edinburgh"),
    ("EVN", "Yerevan"),
    ("EWR", "Newark"),
    ("EZE", "Buenos Aires"),
    ("FCO", "Rome"),
    ("FOR", "Fortaleza"),
    ("FRA", "Frankfurt"),
    ("FUK", "Fukuoka"),
    ("GDL", "Guadalajara"),
    ("GEO", "Georgetown"),
    ("GIG", "Rio de Janeiro"),
    ("GOT", "Gothenburg"),
    ("GRU", "São Paulo"),
    ("GUA", "Guatemala City"),
    ("GUM", "Guam"),
    ("GVA", "Geneva"),
    ("GYD", "Baku"),
    ("GYE", "Guayaquil"),
    ("HAM", "Hamburg"),
    ("HAN", "Hanoi"),
    ("HBA", "Hobart"),
    ("HEL", "Helsinki"),
    ("HKG", "Hong Kong"),
    ("HNL", "Honolulu"),
    ("HRE", "Harare"),
    ("HYD", "Hyderabad"),
    ("IAD", "Ashburn"),
    ("IAH", "Houston"),
    ("ICN", "Seoul"),
    ("IND", "Indianapolis"),
    ("ISB", "Islamabad"),
    ("IST", "Istanbul"),
    ("JAX", "Jacksonville"),
    ("JED", "Jeddah"),
    ("JHB", "Johor Bahru"),
    ("JIB", "Djibouti"),
    ("JNB", "Johannesburg"),
    ("KBP", "Kyiv"),
    ("KEF", "Reykjavík"),
    ("KGL", "Kigali"),
    ("KHH", "Kaohsiung"),
    ("KHI", "Karachi"),
    ("KIN", "Kingston"),
    ("KIV", "Chișinău"),
    ("KIX", "Osaka"),
    ("KTM", "Kathmandu"),
    ("KUL", "Kuala Lumpur"),
    ("KWI", "Kuwait City"),
    ("LAD", "Luanda"),
    ("LAS", "Las Vegas"),
    ("LAX", "Los Angeles"),
    ("LHE", "Lahore"),
    ("LHR", "London"),
    ("LIM", "Lima"),
    ("LIS", "Lisbon"),
    ("LOS", "Lagos"),
    ("LUX", "Luxembourg"),
    ("LYS", "Lyon"),
    ("MAA", "Chennai"),
    ("MAD", "Madrid"),
    ("MAN", "Manchester"),
    ("MBA", "Mombasa"),
    ("MCI", "Kansas City"),
    ("MCT", "Muscat"),
    ("MDE", "Medellín"),
    ("MEL", "Melbourne"),
    ("MEM", "Memphis"),
    ("MEX", "Mexico City"),
    ("MFE", "McAllen"),
    ("MFM", "Macau"),
    ("MIA", "Miami"),
    ("MNL", "Manila"),
    ("MPM", "Maputo"),
    ("MRS", "Marseille"),
    ("MRU", "Port Louis"),
    ("MSP", "Minneapolis"),
    ("MUC", "Munich"),
    ("MXP", "Milan"),
    ("NAG", "Nagpur"),
    ("NBO", "Nairobi"),
    ("NOU", "Nouméa"),
    ("NRT", "Tokyo"),
    ("OKA", "Naha"),
    ("OKC", "Oklahoma City"),
    ("OMA", "Omaha"),
    ("ORD", "Chicago"),
    ("ORF", "Norfolk"),
    ("ORK", "Cork"),
    ("OSL", "Oslo"),
    ("OTP", "Bucharest"),
    ("PAT", "Patna"),
    ("PBM", "Paramaribo"),
    ("PDX", "Portland"),
    ("PER", "Perth"),
    ("PHL", "Philadelphia"),
    ("PHX", "Phoenix"),
    ("PIT", "Pittsburgh"),
    ("PMO", "Palermo"),
    ("PNH", "Phnom Penh"),
    ("POA", "Porto Alegre"),
    ("PPT", "Papeete"),
    ("PRG", "Prague"),
    ("PTY", "Panama City"),
    ("QRO", "Querétaro"),
    ("RDU", "Raleigh-Durham"),
    ("REC", "Recife"),
    ("RGN", "Yangon"),
    ("RIC", "Richmond"),
    ("RIX", "Riga"),
    ("RUH", "Riyadh"),
    ("SAN", "San Diego"),
    ("SAT", "San Antonio"),
    ("SCL", "Santiago"),
    ("SDQ", "Santo Domingo"),
    ("SEA", "Seattle"),
    ("SGN", "Ho Chi Minh City"),
    ("SIN", "Singapore"),
    ("SJC", "San Jose"),
    ("SJO", "San José"),
    ("SJU", "San Juan"),
    ("SKG", "Thessaloniki"),
    ("SLC", "Salt Lake City"),
    ("SMF", "Sacramento"),
    ("SOF", "Sofia"),
    ("SSA", "Salvador"),
    ("STL", "St. Louis"),
    ("STR", "Stuttgart"),
    ("SUV", "Suva"),
    ("SYD", "Sydney"),
    ("TAS", "Tashkent"),
    ("TBS", "Tbilisi"),
    ("TLH", "Tallahassee"),
    ("TLL", "Tallinn"),
    ("TLV", "Tel Aviv"),
    ("TNR", "Antananarivo"),
    ("TPA", "Tampa"),
    ("TPE", "Taipei"),
    ("TUN", "Tunis"),
    ("TXL", "Berlin"),
    ("UIO", "Quito"),
    ("ULN", "Ulaanbaatar"),
    ("VIE", "Vienna"),
    ("VNO", "Vilnius"),
    ("VTE", "Vientiane"),
    ("WAW", "Warsaw"),
    ("YHZ", "Halifax"),
    ("YOW", "Ottawa"),
    ("YUL", "Montréal"),
    ("YVR", "Vancouver"),
    ("YWG", "Winnipeg"),
    ("YXE", "Saskatoon"),
    ("YYC", "Calgary"),
    ("YYZ", "Toronto"),
    ("ZAG", "Zagreb"),
    ("ZRH", "Zürich"),
];

/// The city a data centre is named after, if the code is one of the airports listed.
#[must_use]
pub fn near(colo: &str) -> Option<&'static str> {
    NEAR.binary_search_by(|(code, _)| (*code).cmp(colo)).ok().and_then(|i| NEAR.get(i)).map(|(_, city)| *city)
}

/// The data centre's code, if it was said and is a plain code. Every rendering uses this one
/// reading of it, so none of them repeats anything else.
fn colo(edge: Option<&Edge>) -> Option<&str> {
    edge.map(|e| e.colo.trim()).filter(|c| !c.is_empty() && c.len() <= 8 && c.chars().all(|ch| ch.is_ascii_alphanumeric()))
}

/// Where the program ran, in a few words: "Newark (EWR)", or the code alone.
fn where_it_ran(edge: Option<&Edge>) -> Option<String> {
    let code = colo(edge)?;
    Some(near(code).map_or_else(|| code.to_string(), |city| format!("{city} ({code})")))
}

fn took(hop: Hop) -> String {
    match hop {
        Hop::Answered(0) => "answered in under a millisecond".to_string(),
        Hop::Answered(ms) => format!("answered in {ms} ms"),
        Hop::Silent => "no answer".to_string(),
        Hop::Unplugged => "not asked: you pulled its plug".to_string(),
    }
}

fn state(hop: Hop) -> &'static str {
    match hop {
        Hop::Answered(_) => "answered",
        Hop::Silent => "silent",
        Hop::Unplugged => "unplugged",
    }
}

fn count(n: u64, one: &str, many: &str) -> String {
    match n {
        0 => format!("no {one}"),
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    }
}

/// "42 seconds", "3 minutes", "2 hours": to the nearest, and never going backwards as it grows.
fn awake(ms: u64) -> String {
    let secs = ms / 1000;
    let (n, unit) = match secs {
        0..=59 => (secs.max(1), "second"),
        60..=3_569 => ((secs + 30) / 60, "minute"),
        _ => ((secs + 1_800) / 3_600, "hour"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// What the database had to say, in a few words.
fn kept_says(k: Kept) -> String {
    let ice = if k.grams < 0.05 { "no dry ice in the pot".to_string() } else { format!("{:.1} g of dry ice in the pot", k.grams) };
    let spells = match k.spells {
        0 => "no cold spell on record yet".to_string(),
        n => format!("{} on record", count(n, "cold spell", "cold spells")),
    };
    format!("{ice}, {spells}")
}

/// What the room had to say.
fn open_says(o: Open) -> String {
    let windows = u64::try_from(o.windows).unwrap_or(u64::MAX);
    let planes = u64::try_from(o.planes).unwrap_or(u64::MAX);
    format!("{} open, {} in the air", count(windows, "window", "windows"), count(planes, "plane", "planes"))
}

fn data(pairs: &[(&str, String)]) -> Vec<(String, String)> {
    pairs.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| ((*k).to_string(), v.clone())).collect()
}

fn lines(r: &Route) -> Vec<Line> {
    let first = match (&r.edge, where_it_ran(r.edge.as_ref())) {
        (Some(e), Some(place)) => {
            // Cloudflare does not give a round trip on every hostname. When it gives none,
            // the line says so and does not leave the first hop looking timed.
            let rtt = e.rtt_ms.map_or_else(|| "round trip not given".to_string(), |ms| format!("a round trip of {ms} ms"));
            let carried: Vec<&str> =
                [e.http.trim(), e.tls.trim(), e.cipher.trim(), rtt.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
            let how = if carried.is_empty() { String::new() } else { format!(" · {}", carried.join(" · ")) };
            Line {
                text: format!("You to Cloudflare's data centre near {place}{how}"),
                data: data(&[
                    ("hop", "edge".into()),
                    ("colo", colo(Some(e)).unwrap_or("").to_string()),
                    ("http", e.http.trim().to_string()),
                    ("tls", e.tls.trim().to_string()),
                    ("cipher", e.cipher.trim().to_string()),
                    ("ms", e.rtt_ms.map_or_else(String::new, |ms| ms.to_string())),
                ]),
            }
        }
        _ => Line {
            text: "You to one of Cloudflare's data centres · it did not say which".to_string(),
            data: data(&[("hop", "edge".into())]),
        },
    };
    let timed = |name: &str, lead: &str, hop: Hop, said: Option<String>| {
        let said = said.filter(|_| matches!(hop, Hop::Answered(_))).map_or_else(String::new, |s| format!(" · {s}"));
        Line {
            text: format!("{lead} · {}{said}", took(hop)),
            data: data(&[
                ("hop", name.to_string()),
                ("state", state(hop).to_string()),
                ("ms", if let Hop::Answered(ms) = hop { ms.to_string() } else { String::new() }),
            ]),
        }
    };
    vec![
        first,
        timed("database", "From there to the database", r.database, r.kept.map(kept_says)),
        timed("room", "Then to the room where open windows meet", r.room, r.open.map(open_says)),
    ]
}

/// How the page opens: what the lines are, or which plugs are out and what that means.
fn opening(plugs: Plugs) -> String {
    let lines = "Each line is from the request you just made, and none of it is kept.";
    match (plugs.database, plugs.room) {
        (false, false) => format!(
            "This page came to you in three hops. The first is what Cloudflare says about your connection. The other two were asked one after the other while this page was being put together, and timed. {lines}"
        ),
        (true, true) => format!(
            "You pulled both plugs, so this request asked the database and the room nothing: not for the lines below, and not for anything else on this page. The program answered by itself. The plugs are out only for you, and only for this request. {lines}"
        ),
        (true, false) => format!(
            "You pulled the plug on the database, so this request asked it nothing: not for the lines below, and not for anything else on this page. The plug is out only for you, and only for this request. The room was still asked, and it remembers the pot it was last told of, so if this window shows dry ice, the room told it. {lines}"
        ),
        (false, true) => format!(
            "You pulled the plug on the room, so this request asked it nothing: not for the lines below, and not for anything else on this page, and this window has not been connected to it. The plug is out only for you, and only for this request. {lines}"
        ),
    }
}

/// What this copy of the program says about itself.
fn this_copy(r: &Route) -> String {
    let carried = match (r.pages, r.pages.saturating_sub(r.listed)) {
        (0 | 1, _) => "It carries its pages inside it.".to_string(),
        (n, 0) => format!("It carries all {n} of the site's pages inside it."),
        (_, more) => format!(
            "It carries every page of the site inside it: the {} in the menu and {more} that {} not.",
            r.listed,
            if more == 1 { "is" } else { "are" }
        ),
    };
    let lead =
        format!("The site is a small program that Cloudflare starts wherever somebody asks for it, and stops when nobody does. {carried}");
    if r.answered <= 1 {
        format!("{lead} This copy woke to answer you: yours is the first request it has seen.")
    } else {
        format!("{lead} This copy has been awake for {} and has answered {} requests, yours included.", awake(r.awake_ms), r.answered)
    }
}

fn plug_links(plugs: Plugs) -> Vec<Link> {
    let only_you = "for one request, and only for you";
    match (plugs.database, plugs.room) {
        (false, false) => vec![
            Link::new("Pull the database's plug", "/route?without=database", only_you),
            Link::new("Pull the room's plug", "/route?without=room", only_you),
            Link::new("Pull both", "/route?without=both", "and see what the program can do by itself"),
        ],
        (true, false) => vec![
            Link::new("Plug the database back in", "/route", ""),
            Link::new("Pull the room's plug as well", "/route?without=both", ""),
            Link::new(
                "Open the dry ice without the database",
                "/fog?without=database",
                "the page arrives and cannot say how much there is",
            ),
            Link::new(
                "Open the guestbook without the database",
                "/guestbook?without=database",
                "the page arrives and says where the entries are",
            ),
        ],
        (false, true) => vec![
            Link::new("Plug the room back in", "/route", ""),
            Link::new("Pull the database's plug as well", "/route?without=both", ""),
            Link::new("Open Who is here without the room", "/here?without=room", "the page arrives and cannot say who is"),
        ],
        (true, true) => vec![
            Link::new("Plug both back in", "/route", ""),
            Link::new("Put back only the room", "/route?without=database", ""),
            Link::new("Put back only the database", "/route?without=room", ""),
        ],
    }
}

/// The page, in every rendering.
#[must_use]
pub fn doc(r: &Route) -> Doc {
    let plugs = r.plugs();
    let mut doc = Doc::new("The route", "/route");
    doc.description = "How the request you just made reached this site, measured while it was answered.".into();
    doc = doc.para(opening(plugs)).record("route", 1, Vec::new(), lines(r)).para(this_copy(r));
    doc = doc.heading("What rests on what").para(
        "Every page is carried inside the program, so a page still arrives when both of the others are silent. The database holds the count of readers, the guestbook, the dry ice and the record of cold spells. The room holds who has the site open, the paper planes and the calls for dry ice. The room is also told whenever a pellet goes in, and remembers it, so a window opened while the database is silent can still be told there is ice.",
    );
    let mut links = plug_links(plugs);
    links.extend([Link::new("How this was made", "/colophon", ""), Link::new("Home", "/", "")]);
    doc.links(links)
}

/// What a page that rests on something says when the reader has pulled that thing's plug:
/// `says` in the page's own words, and then the way back.
#[must_use]
pub fn unplugged(title: &str, path: &str, says: &str) -> Doc {
    Doc::new(title, path)
        .para(says)
        .para("The plug is out only for you, and only for this request. Nothing was changed, and nobody else's page noticed.")
        .links(vec![
            Link::new("Plug it back in", path, ""),
            Link::new("The route", "/route", "what rests on what, and how long each took to answer"),
        ])
}

/// The two timings as a `Server-Timing` header, so that a program or a browser's tools read
/// the same numbers the page prints. A hop that was not asked, or did not answer, is left out.
#[must_use]
pub fn server_timing(r: &Route) -> Option<String> {
    let parts: Vec<String> = [("db", r.database), ("room", r.room)]
        .into_iter()
        .filter_map(|(name, hop)| if let Hop::Answered(ms) = hop { Some(format!("{name};dur={ms}")) } else { None })
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// The same as numbers, for a program.
#[must_use]
pub fn json(r: &Route) -> Value {
    let ms = |hop: Hop| if let Hop::Answered(ms) = hop { Some(ms) } else { None };
    json!({
        "edge": r.edge.as_ref().map(|e| json!({
            "data_centre": colo(Some(e)),
            "near": colo(Some(e)).and_then(near),
            "http": e.http.trim(),
            "tls": e.tls.trim(),
            "cipher": e.cipher.trim(),
            "round_trip_ms": e.rtt_ms,
        })),
        "hops": [
            json!({ "from": "you", "to": "Cloudflare", "state": "answered", "ms": r.edge.as_ref().and_then(|e| e.rtt_ms) }),
            json!({
                "from": "Cloudflare", "to": "the database", "state": state(r.database), "ms": ms(r.database),
                "said": r.kept.filter(|_| ms(r.database).is_some()).map(|k| json!({
                    // Adding zero turns the minus zero of an empty pot into zero.
                    "dry_ice_grams": (k.grams * 10.0).round() / 10.0 + 0.0, "pellets": k.pellets, "cold_spells_ended": k.spells,
                })),
            }),
            json!({
                "from": "Cloudflare", "to": "the room", "state": state(r.room), "ms": ms(r.room),
                "said": r.open.filter(|_| ms(r.room).is_some()).map(|o| json!({ "windows": o.windows, "planes_in_the_air": o.planes })),
            }),
        ],
        "asked": "the database and then the room, one after the other",
        "unplugged": r.plugs().word(),
        "this_copy": {
            "pages_carried": r.pages,
            "pages_in_the_menu": r.listed,
            "awake_seconds": r.awake_ms / 1000,
            "requests_answered": r.answered,
        },
        "kept": "nothing",
    })
}

/// Station 06. The same three hops the lines above describe, drawn as the branches this one
/// request took: a trunk from the reader to the data centre, and two branches from there.
///
/// Every figure comes from the `Route` already in hand. Nothing here asks anything, keeps
/// anything, or runs after the page is written. A destination that answered shows the
/// milliseconds that were measured; one that did not is told apart by its word and by the
/// shape of its terminal and connector, not by colour. A reading that was never given stays
/// given-as-nothing: no number is invented for it.
#[must_use]
pub fn station(r: &Route) -> String {
    let mut out = String::from(r#"<div class="sb-bay sb-path">"#);
    out.push_str(&crate::switchboard::rail("06", "Request path", "This request"));
    out.push_str(r#"<ol class="sb-legs">"#);
    out.push_str(&leg("edge", "You to the data centre", &edge_leg(r.edge.as_ref())));
    out.push_str(&leg("database", "On to the database", &branch(r.database, r.kept.map(kept_says))));
    out.push_str(&leg("room", "On to the room", &branch(r.room, r.open.map(open_says))));
    out.push_str("</ol><p class=\"sb-key\">");
    out.push_str(&crate::html::escape(key(r)));
    out.push_str("</p></div>");
    out
}

/// One destination's state on the station: the word under its terminal, the reading beside it,
/// and what it said, where it said anything.
struct Terminal {
    /// `answered`, `silent`, `unplugged` or `unsaid`. The face gives each its own shape.
    state: &'static str,
    /// The measured figure, where there is one. `None` is drawn as a dash and never as a zero.
    ms: Option<u64>,
    /// The same state in words, for a reader who cannot see the shape.
    word: &'static str,
    /// One short line of what the destination said. Empty unless it answered.
    said: String,
}

/// The reader's own hop. The page is in their hands, so this one answered; Cloudflare does not
/// give a round trip on every hostname, and where it gives none the reading stays unsaid.
fn edge_leg(edge: Option<&Edge>) -> Terminal {
    let said = match (edge, where_it_ran(edge)) {
        (Some(e), Some(place)) => {
            let carried: Vec<&str> = [e.http.trim(), e.tls.trim(), e.cipher.trim()].into_iter().filter(|s| !s.is_empty()).collect();
            if carried.is_empty() { place } else { format!("{place} · {}", carried.join(" · ")) }
        }
        _ => "it did not say which".to_string(),
    };
    match edge.and_then(|e| e.rtt_ms) {
        Some(ms) => Terminal { state: "answered", ms: Some(ms), word: "round trip", said },
        None => Terminal { state: "unsaid", ms: None, word: "round trip not given", said },
    }
}

/// One of the two hops the page asks for while it is being written.
fn branch(hop: Hop, said: Option<String>) -> Terminal {
    match hop {
        Hop::Answered(ms) => Terminal { state: "answered", ms: Some(ms), word: "answered", said: said.unwrap_or_default() },
        Hop::Silent => Terminal { state: "silent", ms: None, word: "asked, no answer", said: String::new() },
        Hop::Unplugged => Terminal { state: "unplugged", ms: None, word: "plug out, not asked", said: String::new() },
    }
}

/// A terminal block, its connector strip and its reading. The strip and the lamp carry no
/// information that is not also in the words beside them.
fn leg(name: &str, lead: &str, t: &Terminal) -> String {
    let reading = match t.ms {
        Some(0) => "<b>&lt;1<span>ms</span></b>".to_string(),
        Some(ms) => format!("<b>{ms}<span>ms</span></b>"),
        None => "<b>&mdash;</b>".to_string(),
    };
    let said = if t.said.is_empty() { String::new() } else { format!("<small>{}</small>", crate::html::escape(&t.said)) };
    format!(
        r#"<li class="sb-leg" data-leg="{name}" data-state="{}"><span class="sb-term" aria-hidden="true"></span><b>{}</b><span class="sb-strip" aria-hidden="true"></span><span class="sb-read">{reading}<i>{}</i></span>{said}</li>"#,
        t.state,
        crate::html::escape(lead),
        crate::html::escape(t.word),
    )
}

/// One sentence under the face, saying what this particular drawing is of.
fn key(r: &Route) -> &'static str {
    match (r.database, r.room) {
        (Hop::Unplugged, Hop::Unplugged) => "Both branches are open at the plug, so neither was asked.",
        (Hop::Unplugged, _) | (_, Hop::Unplugged) => "A branch that is open at the plug was not asked at all.",
        (Hop::Silent, _) | (_, Hop::Silent) => "A branch that was asked and said nothing keeps its connector and loses its reading.",
        _ => "Both branches were asked while this page was written, one after the other, and both answered.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    fn edge() -> Edge {
        Edge { colo: "EWR".into(), http: "HTTP/2".into(), tls: "TLSv1.3".into(), cipher: "AEAD-AES128-GCM-SHA256".into(), rtt_ms: Some(9) }
    }

    fn route(database: Hop, room: Hop) -> Route {
        Route {
            edge: Some(edge()),
            database,
            kept: Some(Kept { grams: 17.94, pellets: 2, spells: 3 }),
            room,
            open: Some(Open { windows: 2, planes: 0 }),
            pages: 6,
            listed: 4,
            awake_ms: 200_000,
            answered: 212,
        }
    }

    /// The plain-text edition with its line breaks taken out, so that a test reads the words
    /// and not where they happened to wrap.
    fn text(r: &Route) -> String {
        let page = doc(r).render(Format::Text, &Ctx { origin: "https://example.test".into(), ..Default::default() });
        page.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_list_of_airports_is_in_order_so_that_every_one_of_them_is_found() {
        assert!(NEAR.windows(2).all(|w| w[0].0 < w[1].0), "the search needs the codes sorted, with none twice");
        assert!(NEAR.iter().all(|(code, city)| code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase()) && !city.is_empty()));
        assert_eq!(near("EWR"), Some("Newark"));
        assert_eq!(near("ZRH"), Some("Zürich"));
        assert_eq!(near("ABQ"), Some("Albuquerque"));
        assert_eq!(near("XXX"), None);
        assert_eq!(near(""), None);
    }

    #[test]
    fn three_hops_are_said_as_they_went_each_with_what_it_had_to_say() {
        let t = text(&route(Hop::Answered(12), Hop::Answered(0)));
        assert!(t.contains("This page came to you in three hops."), "{t}");
        assert!(t.contains("asked one after the other"), "{t}");
        assert!(
            t.contains("1. You to Cloudflare's data centre near Newark (EWR) · HTTP/2 · TLSv1.3 · AEAD-AES128-GCM-SHA256 · a round trip of 9 ms 2. "),
            "{t}"
        );
        assert!(
            t.contains("2. From there to the database · answered in 12 ms · 17.9 g of dry ice in the pot, 3 cold spells on record 3. "),
            "{t}"
        );
        assert!(
            t.contains("3. Then to the room where open windows meet · answered in under a millisecond · 2 windows open, no plane in the air The site is"),
            "{t}"
        );
        assert!(t.contains("It carries every page of the site inside it: the 4 in the menu and 2 that are not."), "{t}");
        let mut all_listed = route(Hop::Answered(12), Hop::Answered(0));
        all_listed.listed = 6;
        assert!(text(&all_listed).contains("It carries all 6 of the site's pages inside it."));
        assert_eq!(json(&all_listed)["this_copy"]["pages_in_the_menu"], 6);
        assert!(t.contains("awake for 3 minutes and has answered 212 requests, yours included."), "{t}");
        assert!(t.contains("Pull the database's plug") && t.contains("Pull both") && !t.contains("back in"), "{t}");
    }

    #[test]
    fn a_hop_that_does_not_answer_is_silent_and_has_nothing_to_say() {
        let t = text(&route(Hop::Silent, Hop::Answered(3)));
        assert!(t.contains("2. From there to the database · no answer 3. "), "{t}");
        assert!(t.contains("a page still arrives when both of the others are silent"), "{t}");
        assert_eq!(json(&route(Hop::Silent, Hop::Answered(3)))["hops"][1]["said"], Value::Null);
    }

    #[test]
    fn a_pulled_plug_takes_what_the_hop_had_to_say_with_it() {
        let r = route(Hop::Unplugged, Hop::Answered(3));
        let t = text(&r);
        assert!(t.starts_with("THE ROUTE ============================================================ You pulled the plug on the database, so this request asked it nothing"), "{t}");
        assert!(!t.contains("three hops") && !t.contains("dry ice in the pot"), "{t}");
        assert!(t.contains("2. From there to the database · not asked: you pulled its plug 3. "), "{t}");
        assert!(t.contains("Plug the database back in") && t.contains("Pull the room's plug as well"), "{t}");
        assert!(t.contains("/guestbook?without=database") && t.contains("/fog?without=database"), "{t}");
        let j = json(&r);
        assert_eq!((&j["hops"][1]["state"], &j["hops"][1]["ms"], &j["hops"][1]["said"]), (&json!("unplugged"), &Value::Null, &Value::Null));
        assert_eq!(j["unplugged"], "database");
        assert!(t.contains("if this window shows dry ice, the room told it"), "{t}");
        let room = text(&route(Hop::Answered(9), Hop::Unplugged));
        assert!(room.contains("You pulled the plug on the room, so") && room.contains("/here?without=room"), "{room}");
        assert!(room.contains("this window has not been connected to it"), "{room}");
        assert!(!room.contains("windows open"), "{room}");
    }

    #[test]
    fn both_plugs_can_be_pulled_and_each_put_back_by_itself() {
        let r = route(Hop::Unplugged, Hop::Unplugged);
        let t = text(&r);
        assert!(t.contains("You pulled both plugs, so this request asked the database and the room nothing"), "{t}");
        assert!(t.contains("The program answered by itself."), "{t}");
        assert!(t.contains("Plug both back in") && t.contains("Put back only the room") && t.contains("Put back only the database"), "{t}");
        assert_eq!(json(&r)["unplugged"], "both");
        assert_eq!(server_timing(&r), None);
    }

    #[test]
    fn an_empty_pot_is_zero_grams_and_never_minus_zero() {
        // The sum of no pellets is minus zero in floating point, and a strict reader of JSON
        // carries the sign.
        let empty = crate::fog::Pool::default();
        let mut r = route(Hop::Answered(3), Hop::Answered(3));
        r.kept = Some(Kept { grams: empty.grams(), pellets: 0, spells: 0 });
        let said = json(&r)["hops"][1]["said"]["dry_ice_grams"].to_string();
        assert_eq!(said, "0.0", "{said}");
        assert!(text(&r).contains("no dry ice in the pot, no cold spell on record yet"), "{}", text(&r));
    }

    #[test]
    fn plugs_are_read_from_an_address_and_written_back_as_one_word() {
        assert_eq!(Plugs::parse(Some("database")), Plugs { database: true, room: false });
        assert_eq!(Plugs::parse(Some("room")).word(), Some("room"));
        assert_eq!(Plugs::parse(Some("both")).word(), Some("both"));
        assert_eq!(Plugs::parse(Some("room, database")).word(), Some("both"));
        assert_eq!(Plugs::parse(Some("everything")), Plugs::default());
        assert_eq!(Plugs::parse(None).word(), None);
        assert!(!Plugs::default().any() && Plugs::parse(Some("room")).any());
    }

    #[test]
    fn a_data_centre_that_is_not_named_or_not_listed_is_not_guessed() {
        let mut r = route(Hop::Answered(1), Hop::Answered(1));
        r.edge = None;
        assert!(text(&r).contains("1. You to one of Cloudflare's data centres · it did not say which 2. "));
        assert_eq!(json(&r)["edge"], Value::Null);
        r.edge = Some(Edge { colo: " QQQ ".into(), ..Default::default() });
        assert!(text(&r).contains("1. You to Cloudflare's data centre near QQQ · round trip not given 2. "), "{}", text(&r));
        assert_eq!(json(&r)["edge"]["data_centre"], "QQQ");
        r.edge = Some(Edge { colo: "<script>".into(), ..Default::default() });
        assert!(text(&r).contains("it did not say which"), "a name that is not a plain code is not repeated");
        assert_eq!(json(&r)["edge"]["data_centre"], Value::Null, "in any rendering");
    }

    #[test]
    fn how_long_a_copy_has_been_awake_never_goes_backwards() {
        let mut r = route(Hop::Answered(1), Hop::Answered(1));
        r.answered = 1;
        r.awake_ms = 3;
        assert!(text(&r).contains("This copy woke to answer you: yours is the first request it has seen."));
        assert_eq!(awake(42_000), "42 seconds");
        assert_eq!(awake(59_000), "59 seconds");
        assert_eq!(awake(60_000), "1 minute");
        assert_eq!(awake(90_000), "2 minutes");
        assert_eq!(awake(3_569_000), "59 minutes");
        assert_eq!(awake(3_570_000), "1 hour");
        assert_eq!(awake(7_200_000), "2 hours");
        // The count of minutes it prints, taken as seconds, never falls as time passes.
        let as_seconds = |ms: u64| {
            let said = awake(ms);
            let n: u64 = said.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
            if said.contains("hour") {
                n * 3600
            } else if said.contains("minute") {
                n * 60
            } else {
                n
            }
        };
        assert!((0..8_000_u64).map(|s| as_seconds(s * 1000)).collect::<Vec<_>>().windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn a_program_gets_the_hops_as_numbers_the_timings_as_a_header_and_is_told_nothing_is_kept() {
        let r = route(Hop::Answered(12), Hop::Silent);
        let j = json(&r);
        assert_eq!(j["edge"]["data_centre"], "EWR");
        assert_eq!(j["edge"]["near"], "Newark");
        assert_eq!(j["hops"][0]["ms"], 9);
        assert_eq!(j["hops"][1]["ms"], 12);
        assert_eq!(j["hops"][1]["said"]["cold_spells_ended"], 3);
        assert_eq!(j["hops"][2]["state"], "silent");
        assert_eq!(j["this_copy"]["requests_answered"], 212);
        assert_eq!(j["kept"], "nothing");
        assert_eq!(server_timing(&r).as_deref(), Some("db;dur=12"));
        assert_eq!(server_timing(&route(Hop::Answered(12), Hop::Answered(4))).as_deref(), Some("db;dur=12, room;dur=4"));
        let html = doc(&route(Hop::Answered(12), Hop::Answered(4))).html_fragment(&Ctx::default());
        assert!(html.contains("<li data-hop=\"database\" data-state=\"answered\" data-ms=\"12\">"), "{html}");
        assert!(
            html.contains("<li data-hop=\"edge\" data-colo=\"EWR\" data-http=\"HTTP/2\" data-tls=\"TLSv1.3\" data-cipher=\"AEAD-AES128-GCM-SHA256\" data-ms=\"9\">"),
            "{html}"
        );
    }

    #[test]
    fn a_page_that_rests_on_something_unplugged_says_so_and_offers_the_way_back() {
        let d = unplugged("Guestbook", "/guestbook", "The guestbook is kept in the database, and you pulled its plug for this request.");
        let page = d.render(Format::Text, &Ctx { origin: "https://example.test".into(), ..Default::default() });
        let t = page.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(t.contains("you pulled its plug for this request") && t.contains("Plug it back in"), "{t}");
        assert!(t.contains("https://example.test/guestbook.txt") && t.contains("https://example.test/route.txt"), "{t}");
    }

    #[test]
    fn the_station_draws_only_what_this_request_measured() {
        // Answered: the measured figure, and the hop's own words beside it.
        let both = station(&route(Hop::Answered(27), Hop::Answered(58)));
        assert!(both.contains(r#"<b class="sb-rail"><i aria-hidden="true">06</i>Request path<small>This request</small></b>"#), "{both}");
        assert!(both.contains(r#"data-leg="database" data-state="answered""#), "{both}");
        assert!(both.contains("<b>27<span>ms</span></b>") && both.contains("<b>58<span>ms</span></b>"), "{both}");
        assert!(both.contains("17.9 g of dry ice in the pot") && both.contains("2 windows open"), "{both}");
        assert_eq!(both.matches(r#"class="sb-leg""#).count(), 3);

        // Silence, a pulled plug and a reading that was never given are three different
        // states, each with its own word, and none of them invents a figure.
        let quiet = station(&route(Hop::Silent, Hop::Unplugged));
        assert!(quiet.contains(r#"data-leg="database" data-state="silent""#), "{quiet}");
        assert!(quiet.contains(r#"data-leg="room" data-state="unplugged""#), "{quiet}");
        assert!(quiet.contains("asked, no answer") && quiet.contains("plug out, not asked"), "{quiet}");
        assert_eq!(quiet.matches("<b>&mdash;</b>").count(), 2);
        // Only the reader's own hop is left with a figure; neither branch invents one.
        assert_eq!(quiet.matches("<span>ms</span>").count(), 1, "a hop that said nothing gets no milliseconds: {quiet}");
        // Only a hop that answered reports what it said.
        assert!(!quiet.contains("dry ice in the pot") && !quiet.contains("windows open"), "{quiet}");

        let mut unsaid = route(Hop::Answered(1), Hop::Answered(0));
        unsaid.edge = Some(Edge { rtt_ms: None, ..edge() });
        let face = station(&unsaid);
        assert!(face.contains(r#"data-leg="edge" data-state="unsaid""#), "{face}");
        assert!(face.contains("round trip not given") && face.contains("Newark (EWR)"), "{face}");
        assert!(face.contains("<b>&lt;1<span>ms</span></b>"), "under a millisecond is not rounded to zero: {face}");

        // Nothing a hop says is ever written into the page as markup.
        let mut rude = route(Hop::Answered(2), Hop::Answered(2));
        rude.edge = Some(Edge { http: "<script>".into(), ..edge() });
        assert!(!station(&rude).contains("<script>"));
    }
}
