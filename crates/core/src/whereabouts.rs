//! The building has one guest and leaves a light on for him. It works out which light from
//! what he last did in public.
//!
//! Two traces are used, both public and both his own. His most recent comment on Hacker
//! News is where he was last *heard*; the building reads the title of the thread and guesses
//! a room from the words in it. His most recent like on Bluesky is when he was last *seen*
//! on the balcony. Neither is quoted, named or linked. Times are given to the day and no
//! finer. If the words match nothing, the building says so instead of guessing.
//!
//! A second list holds subjects the building keeps off this site. A title containing any
//! word on it lights no room at all, whatever else the title contains.
//!
//! Everything here is a pure function. The Worker does the fetching.

use crate::world;

/// What the building currently believes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sighting {
    /// The room his last public comment suggests, if any room fits.
    pub room: Option<&'static str>,
    /// When he last commented. Which comment it was is not kept.
    pub heard_ms: Option<u64>,
    /// When he last liked something on Bluesky.
    pub seen_ms: Option<u64>,
}

/// Subjects the building keeps off this site: health, politics, money, family, religion,
/// the law, and bad news. If the title of a thread contains any of these words, the building
/// lights no room, even when the title also contains a word it knows.
pub const UNSAID: &[&str] = &[
    "health",
    "healthcare",
    "medical",
    "medicine",
    "doctor",
    "hospital",
    "diagnosis",
    "disease",
    "cancer",
    "covid",
    "vaccine",
    "mental",
    "depression",
    "anxiety",
    "adhd",
    "autism",
    "therapy",
    "pregnancy",
    "pregnant",
    "fertility",
    "baby",
    "child",
    "children",
    "kid",
    "parent",
    "parenting",
    "family",
    "marriage",
    "divorce",
    "election",
    "vote",
    "president",
    "congress",
    "senate",
    "government",
    "democrat",
    "republican",
    "trump",
    "biden",
    "politics",
    "political",
    "immigration",
    "abortion",
    "war",
    "military",
    "israel",
    "gaza",
    "ukraine",
    "russia",
    "protest",
    "police",
    "religion",
    "church",
    "god",
    "salary",
    "salaries",
    "layoff",
    "layoffs",
    "fired",
    "tax",
    "taxes",
    "debt",
    "rent",
    "mortgage",
    "lawsuit",
    "sued",
    "court",
    "arrested",
    "prison",
    "death",
    "died",
    "dies",
    "dead",
    "suicide",
    "shooting",
    "murder",
    "crime",
];

/// Words the building knows, and the room each set of words belongs to. Read top to
/// bottom; the first room with a matching word wins.
pub const RULES: &[(&str, &[&str])] = &[
    (
        "lab",
        &[
            "llm",
            "gpt",
            "chatgpt",
            "claude",
            "gemini",
            "copilot",
            "openai",
            "anthropic",
            "mistral",
            "llama",
            "ai",
            "model",
            "language model",
            "agent",
            "prompt",
            "token",
            "inference",
            "transformer",
            "neural",
            "machine learning",
        ],
    ),
    (
        "hangar",
        &[
            "drone",
            "flight",
            "pilot",
            "aircraft",
            "airplane",
            "airline",
            "simulator",
            "x-plane",
            "vtol",
            "quadcopter",
            "skydive",
            "skydiving",
            "parachute",
            "rocket",
            "orbit",
            "nasa",
            "virtual reality",
        ],
    ),
    (
        "wire",
        &[
            "fiber",
            "fibre",
            "broadband",
            "router",
            "wi-fi",
            "wifi",
            "bandwidth",
            "modem",
            "ethernet",
            "latency",
            "dial-up",
            "starlink",
            "isp",
            "dns",
            "ipv6",
        ],
    ),
    ("study-hall", &["math", "mathematics", "proof", "theorem", "lean", "course", "tutorial", "textbook", "lecture"]),
    ("grudge-list", &["outage", "postmortem", "post-mortem", "incident", "deprecated", "discontinued", "bricked"]),
    (
        "workshop",
        &[
            "rust",
            "cargo",
            "python",
            "compiler",
            "editor",
            "zed",
            "vim",
            "emacs",
            "linux",
            "kernel",
            "macos",
            "macbook",
            "mac",
            "apple",
            "nvidia",
            "gpu",
            "cpu",
            "chip",
            "laptop",
            "thinkpad",
            "android",
            "iphone",
            "docker",
            "kubernetes",
            "terminal",
            "database",
            "sqlite",
            "postgres",
            "duckdb",
            "polars",
            "geospatial",
            "parquet",
            "wasm",
            "webassembly",
            "git",
            "javascript",
            "typescript",
            "zig",
        ],
    ),
    ("reading-room", &["book", "essay", "documentation", "docs", "writing", "novel", "typography"]),
    ("vault", &["federal reserve", "central bank", "treasury", "monetary", "gold", "fednow"]),
    ("chelsea", &["chelsea hotel", "manhattan", "new york city", "subway"]),
];

fn words(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    for c in text.chars() {
        out.push(if c.is_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { ' ' });
    }
    out.push(' ');
    out
}

/// Guess a room from the title of the thread he last commented in. Whole words only:
/// "agent" does not match "agentic" spelled as part of a longer word, and "git" does not
/// match "digit". The room must be in the directory.
pub fn room_for(title: &str) -> Option<&'static str> {
    let hay = words(title);
    if UNSAID.iter().any(|w| hay.contains(&format!(" {w} ")) || hay.contains(&format!(" {w}s "))) {
        return None;
    }
    RULES
        .iter()
        .find(|(_, keys)| keys.iter().any(|k| hay.contains(&format!(" {k} ")) || hay.contains(&format!(" {k}s "))))
        .map(|(room, _)| *room)
        .filter(|room| world::listed().any(|r| r.id == *room))
}

/// A time to the day and no finer: "within the last day", "yesterday", "3 days ago".
pub fn days_ago(now_ms: u64, then_ms: u64) -> String {
    let days = now_ms.saturating_sub(then_ms) / 86_400_000;
    match days {
        0 => "within the last day".to_string(),
        1 => "yesterday".to_string(),
        n if n < 60 => format!("{n} days ago"),
        n => format!("about {} months ago", n / 30),
    }
}

/// The two sentences for the lobby. `link` wraps a label in a link to a path, in whatever
/// format the page is being served.
pub fn sentences(s: &Sighting, now_ms: u64, link: &dyn Fn(&str, &str) -> String) -> String {
    let mut out = Vec::new();
    match (s.heard_ms, s.room.and_then(world::room)) {
        (Some(at), Some(room)) => {
            out.push(format!("Last heard from in {}, {}.", link(&format!("the {}", room.title), &room.path()), days_ago(now_ms, at)))
        }
        (Some(at), None) => out.push(format!("Last heard from somewhere between floors, {}.", days_ago(now_ms, at))),
        (None, _) => {}
    }
    if let Some(at) = s.seen_ms {
        out.push(format!("Last seen on {}, {}.", link("the balcony", "/balcony"), days_ago(now_ms, at)));
    }
    if out.is_empty() {
        return "The register has not been opened yet today, so the building cannot say where he is.".to_string();
    }
    out.push(format!("{}.", link("How the building decides which lights", "/whereabouts")));
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_building_guesses_from_words_it_knows() {
        assert_eq!(room_for("Show HN: A Rust crate for parsing GeoParquet"), Some("workshop"));
        assert_eq!(room_for("Claude Code is now generally available"), Some("lab"));
        assert_eq!(room_for("Why my drone flies itself"), Some("hangar"));
        assert_eq!(room_for("5 Gbps symmetric fiber comes to NYC"), Some("wire"));
        assert_eq!(room_for("The Federal Reserve's instant payments service"), Some("vault"));
        assert_eq!(room_for("An essay on good documentation"), Some("reading-room"));
        assert_eq!(room_for("Agents are eating the world"), Some("lab"), "plurals count");
        // The kinds of thread he has actually been in lately.
        assert_eq!(room_for("macOS Golden Gate 27.3.1 Released"), Some("workshop"));
        assert_eq!(room_for("Skydive"), Some("hangar"));
        assert_eq!(room_for("Copilot Fusion"), Some("lab"));
        assert_eq!(room_for("Anonymous Lean proof of resolution of singularities"), Some("study-hall"));
        assert_eq!(room_for("Measuring model capabilities for pacing the frontier"), Some("lab"));
        assert_eq!(room_for("New 14-inch MacBook Pro with M6"), Some("workshop"));
        assert_eq!(room_for("Cloud provider postmortem for last week's outage"), Some("grudge-list"));
    }

    #[test]
    fn it_matches_whole_words_and_says_nothing_when_unsure() {
        assert_eq!(room_for("A three-digit number puzzle"), None, "git is not in digit");
        assert_eq!(room_for("Trust in institutions is falling"), None, "rust is not in trust");
        assert_eq!(room_for("Election results"), None);
        assert_eq!(room_for("Maintaining a healthy diet"), None, "ai is not in maintaining");
        assert_eq!(room_for("Rent rises again"), None);
        // A subject the building keeps off the site lights nothing, whatever else is in the title.
        assert_eq!(room_for("ChatGPT Health"), None);
        assert_eq!(room_for("Claude and the election"), None);
        assert_eq!(room_for("A Rust library for hospital scheduling"), None);
        assert_eq!(room_for("What my kids taught me about Python"), None);
        assert_eq!(room_for("ChatGPT Atlas"), Some("lab"));
        assert_eq!(room_for("A new study on sleep and health"), None);
        assert_eq!(room_for(""), None);
        // Every room the rules name is a real room in the directory.
        for (room, keys) in RULES {
            assert!(world::listed().any(|r| r.id == *room), "{room} is not in the directory");
            assert!(!keys.is_empty());
        }
    }

    #[test]
    fn times_are_given_to_the_day_and_no_finer() {
        let day = 86_400_000;
        assert_eq!(days_ago(10 * day, 10 * day - 5_000), "within the last day");
        assert_eq!(days_ago(10 * day, 9 * day - 1), "yesterday");
        assert_eq!(days_ago(10 * day, 7 * day), "3 days ago");
        assert_eq!(days_ago(100 * day, 10 * day), "about 3 months ago");
        assert_eq!(days_ago(5, 10), "within the last day", "a clock that runs backwards is not the visitor's problem");
    }

    #[test]
    fn the_lobby_sentences() {
        let link = |label: &str, path: &str| format!("[{label}]({path})");
        let now = 100 * 86_400_000;
        let s = Sighting { room: Some("lab"), heard_ms: Some(now - 3 * 86_400_000), seen_ms: Some(now - 60_000) };
        assert_eq!(
            sentences(&s, now, &link),
            "Last heard from in [the Lab](/lab), 3 days ago. Last seen on [the balcony](/balcony), within the last day. [How the building decides which lights](/whereabouts)."
        );
        let unsure = Sighting { room: None, heard_ms: Some(now), ..Default::default() };
        assert!(sentences(&unsure, now, &link).starts_with("Last heard from somewhere between floors, within the last day."));
        assert!(sentences(&Sighting::default(), now, &link).contains("cannot say where he is"));
    }
}
