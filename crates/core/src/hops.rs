//! The route: how a request reached the site, and what the site reached for to answer it.
//!
//! Three hops, all real. The reader to the nearest of Cloudflare's data centres, where this
//! program runs; from there to the database; from there to the room where open windows meet.
//! The first is what Cloudflare says about the connection. The other two are timed while the
//! page is being answered. Nothing here is about the reader beyond the connection they have
//! just made, and none of it is kept.

use crate::doc::{Doc, Line, Link};
use serde_json::{Value, json};

/// The connection as Cloudflare describes it: which data centre answered, and how the
/// request was carried there. Any part may be empty when it was not said.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edge {
    pub colo: String,
    pub http: String,
    pub tls: String,
    pub cipher: String,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub edge: Option<Edge>,
    pub database: Hop,
    pub room: Hop,
    /// How long this copy of the program has been awake, and how many requests it has
    /// answered, this one included.
    pub awake_ms: u64,
    pub answered: u64,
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

/// Where the program ran, in a few words: "Newark (EWR)", or the code alone.
fn where_it_ran(edge: Option<&Edge>) -> Option<String> {
    let colo = edge.map(|e| e.colo.trim()).filter(|c| !c.is_empty() && c.len() <= 8 && c.chars().all(|ch| ch.is_ascii_alphanumeric()))?;
    Some(near(colo).map_or_else(|| colo.to_string(), |city| format!("{city} ({colo})")))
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

/// "42 seconds", "3 minutes", "2 hours".
fn awake(ms: u64) -> String {
    let secs = ms / 1000;
    let (n, unit) = match secs {
        0..=89 => (secs.max(1), "second"),
        90..=5_399 => (secs / 60, "minute"),
        _ => (secs / 3_600, "hour"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

fn lines(r: &Route) -> Vec<Line> {
    let data = |pairs: &[(&str, String)]| pairs.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| ((*k).to_string(), v.clone())).collect();
    let first = match (&r.edge, where_it_ran(r.edge.as_ref())) {
        (Some(e), Some(place)) => {
            let carried: Vec<&str> = [e.http.trim(), e.tls.trim(), e.cipher.trim()].into_iter().filter(|s| !s.is_empty()).collect();
            let how = if carried.is_empty() { String::new() } else { format!(" · {}", carried.join(" · ")) };
            Line {
                text: format!("You to Cloudflare's data centre near {place}{how}"),
                data: data(&[("hop", "edge".into()), ("colo", e.colo.clone()), ("http", e.http.clone()), ("tls", e.tls.clone())]),
            }
        }
        _ => Line {
            text: "You to one of Cloudflare's data centres · it did not say which".to_string(),
            data: data(&[("hop", "edge".into())]),
        },
    };
    let timed = |name: &str, to: &str, hop: Hop| Line {
        text: format!("From there to {to} · {}", took(hop)),
        data: data(&[
            ("hop", name.to_string()),
            ("state", state(hop).to_string()),
            ("ms", if let Hop::Answered(ms) = hop { ms.to_string() } else { String::new() }),
        ]),
    };
    vec![first, timed("database", "the database", r.database), timed("room", "the room where open windows meet", r.room)]
}

/// What this copy of the program says about itself.
fn this_copy(r: &Route) -> String {
    let lead = "The site is a small program that Cloudflare starts wherever somebody asks for it, and stops when nobody does.";
    if r.answered <= 1 {
        format!("{lead} This copy woke to answer you: yours is the first request it has seen.")
    } else {
        format!("{lead} This copy has been awake for {} and has answered {} requests, yours included.", awake(r.awake_ms), r.answered)
    }
}

/// The page, in every rendering.
#[must_use]
pub fn doc(r: &Route) -> Doc {
    let mut doc = Doc::new("The route", "/route");
    doc.description = "How the request you just made reached this site, measured while it was answered.".into();
    doc = doc
        .para("This page came to you in three hops. Each line is from the request you just made: the first is what Cloudflare says about your connection, and the other two were timed while this page was being put together. None of it is kept.")
        .record("route", 1, Vec::new(), lines(r))
        .para(this_copy(r));
    let pulled = match (r.database, r.room) {
        (Hop::Unplugged, _) => Some("the database"),
        (_, Hop::Unplugged) => Some("the room"),
        _ => None,
    };
    if let Some(what) = pulled {
        doc = doc.para(format!(
            "You pulled the plug on {what}, so this request asked it nothing. The plug is yours alone and lasts one request: nobody else's page noticed."
        ));
    }
    doc = doc.heading("What rests on what").para(
        "Every page is carried inside the program, so a page still arrives when both of the others are silent. The database holds the count of readers, the guestbook, the dry ice and the record of cold spells. The room holds who has the site open, the paper planes and the calls for dry ice.",
    );
    let mut links = if pulled.is_some() {
        vec![Link::new("Plug it back in", "/route", "")]
    } else {
        vec![
            Link::new("Pull the database's plug", "/route?without=database", "for one request, and only for you"),
            Link::new("Pull the room's plug", "/route?without=room", "the same"),
        ]
    };
    links.extend([Link::new("How this was made", "/colophon", ""), Link::new("Home", "/", "")]);
    doc.links(links)
}

/// The same as numbers, for a program.
#[must_use]
pub fn json(r: &Route) -> Value {
    let timed = |to: &str, hop: Hop| json!({ "from": "Cloudflare", "to": to, "state": state(hop), "ms": if let Hop::Answered(ms) = hop { Some(ms) } else { None } });
    json!({
        "edge": r.edge.as_ref().map(|e| json!({
            "data_centre": e.colo,
            "near": near(e.colo.trim()),
            "http": e.http,
            "tls": e.tls,
            "cipher": e.cipher,
        })),
        "hops": [
            json!({ "from": "you", "to": "Cloudflare", "state": "answered" }),
            timed("the database", r.database),
            timed("the room", r.room),
        ],
        "this_copy": { "awake_seconds": r.awake_ms / 1000, "requests_answered": r.answered },
        "kept": "nothing",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    fn edge() -> Edge {
        Edge { colo: "EWR".into(), http: "HTTP/2".into(), tls: "TLSv1.3".into(), cipher: "AEAD-AES128-GCM-SHA256".into() }
    }

    fn route(database: Hop, room: Hop) -> Route {
        Route { edge: Some(edge()), database, room, awake_ms: 200_000, answered: 212 }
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
    fn three_hops_are_said_as_they_went() {
        let t = text(&route(Hop::Answered(12), Hop::Answered(0)));
        assert!(t.contains("1. You to Cloudflare's data centre near Newark (EWR) · HTTP/2 · TLSv1.3 · AEAD-AES128-GCM-SHA256 2. "), "{t}");
        assert!(t.contains("2. From there to the database · answered in 12 ms 3. "), "{t}");
        assert!(t.contains("3. From there to the room where open windows meet · answered in under a millisecond The site is"), "{t}");
        assert!(t.contains("awake for 3 minutes and has answered 212 requests, yours included."), "{t}");
        assert!(t.contains("Pull the database's plug") && !t.contains("Plug it back in"), "{t}");
    }

    #[test]
    fn a_hop_that_does_not_answer_is_said_to_be_silent_and_the_page_still_arrives() {
        let t = text(&route(Hop::Silent, Hop::Answered(3)));
        assert!(t.contains("2. From there to the database · no answer 3. "), "{t}");
        assert!(t.contains("a page still arrives when both of the others are silent"), "{t}");
    }

    #[test]
    fn a_pulled_plug_is_the_readers_own_and_lasts_one_request() {
        let r = route(Hop::Unplugged, Hop::Answered(3));
        let t = text(&r);
        assert!(t.contains("2. From there to the database · not asked: you pulled its plug 3. "), "{t}");
        assert!(t.contains("You pulled the plug on the database, so this request asked it nothing."), "{t}");
        assert!(t.contains("Plug it back in") && !t.contains("Pull the room's plug"), "{t}");
        assert_eq!(json(&r)["hops"][1]["state"], "unplugged");
        assert_eq!(json(&r)["hops"][1]["ms"], Value::Null);
        let room = text(&route(Hop::Answered(9), Hop::Unplugged));
        assert!(room.contains("You pulled the plug on the room, so"), "{room}");
    }

    #[test]
    fn a_data_centre_that_is_not_named_or_not_listed_is_not_guessed() {
        let mut r = route(Hop::Answered(1), Hop::Answered(1));
        r.edge = None;
        assert!(text(&r).contains("1. You to one of Cloudflare's data centres · it did not say which 2. "));
        r.edge = Some(Edge { colo: "QQQ".into(), ..Default::default() });
        assert!(text(&r).contains("1. You to Cloudflare's data centre near QQQ 2. "), "{}", text(&r));
        r.edge = Some(Edge { colo: "<script>".into(), ..Default::default() });
        assert!(text(&r).contains("it did not say which"), "a name that is not a plain code is not repeated");
    }

    #[test]
    fn the_first_request_a_copy_sees_is_said_to_be_the_first() {
        let mut r = route(Hop::Answered(1), Hop::Answered(1));
        r.answered = 1;
        r.awake_ms = 3;
        assert!(text(&r).contains("This copy woke to answer you: yours is the first request it has seen."));
        assert_eq!(awake(42_000), "42 seconds");
        assert_eq!(awake(7_200_000), "2 hours");
    }

    #[test]
    fn a_program_gets_the_hops_as_numbers_and_is_told_nothing_is_kept() {
        let j = json(&route(Hop::Answered(12), Hop::Silent));
        assert_eq!(j["edge"]["data_centre"], "EWR");
        assert_eq!(j["edge"]["near"], "Newark");
        assert_eq!(j["hops"][1]["ms"], 12);
        assert_eq!(j["hops"][2]["state"], "silent");
        assert_eq!(j["this_copy"]["requests_answered"], 212);
        assert_eq!(j["kept"], "nothing");
        let html = doc(&route(Hop::Answered(12), Hop::Answered(4))).html_fragment(&Ctx::default());
        assert!(html.contains("<li data-hop=\"database\" data-state=\"answered\" data-ms=\"12\">"), "{html}");
        assert!(html.contains("<li data-hop=\"edge\" data-colo=\"EWR\" data-http=\"HTTP/2\" data-tls=\"TLSv1.3\">"), "{html}");
    }
}
