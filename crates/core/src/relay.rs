//! Speak into the Void. A receiver for a bank of recordings and a very small language model that answers
//! in them, all of it running in the visitor's browser.
//!
//! The model, the meanings of its recordings, its receiver and its voices are other
//! authors' work. It is delivered whole in `llm/`, checked against its own manifest, and
//! served unchanged under `/llm/`. This module only says where the receiver goes on a
//! page, and tells a reader without a browser where the same things can be read.

/// The title in the menu, on the instrument and on an answer.
pub const TITLE: &str = "Speak into the Void";
pub const PAGE: &str = "void";
pub const PATH: &str = "/void";

/// How many recordings the receiver has, as its authors' own index says.
pub const LINES: &str = env!("SITE_RELAY_LINES");

/// The file that holds the model's weights, and the engine that runs them if the delivery
/// has one. Both are whatever their authors delivered.
pub const WEIGHTS: &str = env!("SITE_RELAY_WEIGHTS");
pub const ENGINE: &str = env!("SITE_RELAY_ENGINE");

/// What the Void said to a question: the recording it chose and the four it nearly chose.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    /// The question as it was put to the model: what was asked, or the receiver's own
    /// question when nothing was.
    pub question: String,
    /// True when nothing was asked, so that the receiver's own question stood in for it.
    /// Nobody is to be told they asked something they did not.
    pub defaulted: bool,
    /// What the model was told about the site before it answered.
    pub lamp: &'static str,
    pub fog: &'static str,
    pub soap: &'static str,
    pub clock: &'static str,
    /// The five recordings it ranked highest, the first being its answer.
    pub ranked: Vec<Said>,
}

/// One recording as the Void ranked it.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub channel: u16,
    pub meaning: String,
    /// The recording's file, under `/llm/audio/`.
    pub media: String,
    /// Its share of the model's preference across every recording, from 0 to 1. It is not
    /// the chance that the answer is right.
    pub share: f64,
}

std::thread_local! {
    /// The model, loaded once: the same four files the browser's receiver fetches, built
    /// into the site so that a reader with no browser can ask too.
    static LOADED: Option<(relay_core::Relay, std::cell::RefCell<relay_core::Workspace>)> = {
        relay_core::Relay::load(
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../llm/receiver/", env!("SITE_RELAY_WEIGHTS"))),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../llm/receiver/vocab.json")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../llm/receiver/oov_map.json")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../llm/receiver/utterances.json")),
        )
        .ok()
        .map(|relay| {
            let room = std::cell::RefCell::new(relay.workspace());
            (relay, room)
        })
    };
}

/// Ask the Void. The model is the one in the browser's receiver and so is its answer;
/// only the place it runs is different. `lamp` is the bit if it has been set either way,
/// `ice_g` the dry ice in the site, and `clock` the speed the page is running at.
///
/// # Errors
///
/// When the model could not be loaded, or would not score the question.
pub fn ask(question: &str, lamp: Option<bool>, ice_g: f64, soap: bool, clock: f32) -> Result<Reply, String> {
    use relay_core::{Clock, Fog, Lamp, PageState, Soap};
    // What was sent is made ready by the engine's authors' own function, which does to it
    // exactly what the browser's receiver does to what is typed. Trimming or cutting it
    // here first would be a second opinion about what a question is, and the two differ.
    // Typing the receiver's own question is asking it; sending nothing is not.
    let asked_it = question.contains(relay_core::DEFAULT_QUESTION);
    let question = relay_core::submitted_question(question);
    let state = PageState {
        lamp: match lamp {
            Some(true) => Lamp::On,
            Some(false) => Lamp::Off,
            None => Lamp::Unknown,
        },
        fog: Fog::from_grams(ice_g),
        soap: if soap { Soap::On } else { Soap::Off },
        clock: Clock::from_multiplier(clock),
    };
    LOADED.with(|engine| {
        let (relay, room) = engine.as_ref().ok_or("the model could not be loaded")?;
        let ranked = relay.ask_with(&question, state, 5, &mut room.borrow_mut()).map_err(|e| e.to_string())?;
        Ok(Reply {
            defaulted: question == relay_core::DEFAULT_QUESTION && !asked_it,
            question: question.clone(),
            // In the site's own words; the model's name for "not set either way" is a letter.
            lamp: match lamp {
                Some(true) => "on",
                Some(false) => "off",
                None => "unset",
            },
            fog: state.fog.as_str(),
            // Soap needs fog to sit on; the model is told what there actually is.
            soap: state.effective_soap().as_str(),
            clock: state.clock.as_str(),
            ranked: ranked.into_iter().map(|r| Said { channel: r.channel, meaning: r.meaning, media: r.media, share: r.prob }).collect(),
        })
    })
}

/// The marker a page carries where the receiver goes.
pub const MARKER: &str = "{{live:relay}}";

/// The receiver's mount, exactly as its authors ask for it.
pub const MOUNT: &str = "<div class=\"relay-slot\"><div data-relay>Switch on JavaScript to use the receiver.</div></div>\n<script type=\"module\" src=\"/llm/receiver/mount.js\"></script>";

/// The small receiver the entrance carries, exactly as its authors ask for it. With a
/// speech model staged, the same snippet names that model's files and their checksums.
pub const MOUNT_HOME: &str = include_str!(concat!(env!("OUT_DIR"), "/relay_home_mount.html"));

/// The size in megabytes of the speech model a visitor may ask for, if one is being served.
/// The entrance's mount names it, so the mount is where this is read from.
#[must_use]
pub fn speech_mb() -> Option<u64> {
    let bytes: u64 =
        MOUNT_HOME.split_once("\"modelBytes\":")?.1.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?;
    Some((bytes + 500_000) / 1_000_000)
}

/// What stands in the receiver's place where nothing can run: what it is, and where a
/// program can read the same things for itself.
#[must_use]
pub fn says(origin: &str, markdown: bool) -> String {
    let file = |path: &str, what: &str| {
        let url = format!("{origin}/llm/receiver/{path}");
        if markdown { format!("- [{what}]({url})") } else { format!("  * {what}\n      {url}") }
    };
    [
        format!("In a browser there is a receiver here. Its dial tunes through {LINES} recordings, each drawn as a waveform with what it means written under it. Typing a question asks a language model of about 590,000 parameters, which runs in the page: in one voice it chooses a whole recording, in the other it makes up a sentence a word at a time. Nothing typed leaves the page."),
        String::new(),
        format!("A program can POST a question to {origin}{PATH} in the field `q`. The same model runs on the server and picks a recording. A JSON answer carries that choice and the next four under `void`. The site does not keep the question. These are the files the receiver reads.").replace('`', if markdown { "`" } else { "" }),
        String::new(),
        file("utterances.json", &format!("The {LINES} recordings and what each one means")),
        file("vocab.json", "The model's vocabulary"),
        file(WEIGHTS, "The model's weights"),
    ]
    .into_iter()
    .chain((!ENGINE.is_empty()).then(|| file(ENGINE, "The engine that runs them, as WebAssembly")))
    .collect::<Vec<_>>()
    .join("\n")
}

/// The same for the entrance, where the receiver is only a question box. A program reading
/// the home page came to read about a person, so this is two sentences and the way to the
/// rest: the dial, the files and how it works are on the full page.
/// `relay` is that page in the format being read.
#[must_use]
pub fn says_home(origin: &str, relay: &str, markdown: bool) -> String {
    let page = if markdown { format!("[{TITLE}]({relay})") } else { format!("{TITLE} ({relay})") };
    let field = if markdown { "`q`" } else { "q" };
    format!(
        "{page}\n\nWill the Void speak back? Type or speak a question in a browser and a small language model chooses one of {LINES} recordings. A program can ask with a POST to {origin}{PATH} carrying the question as {field}."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_invitation_is_present_in_every_edition() {
        use crate::{html, page, world};
        let ctx = page::Ctx { origin: "https://example.test".into(), ..Default::default() };
        let dial = world::page(PAGE).unwrap();
        assert_eq!(dial.title, TITLE);
        assert_eq!(dial.summary, "Will the Void speak back?");
        assert_eq!(dial.path(), PATH);
        let body = html::page(dial, &ctx);
        assert!(body.contains(&format!("<h1>{TITLE}</h1>")));
        for edition in [body, page::markdown(dial, &ctx), page::text(dial, &ctx)] {
            assert!(edition.contains(dial.summary));
            assert!(!edition.contains("The Relay"));
        }
        for page in [world::entrance(), dial] {
            let json = page::json(page, &ctx);
            let md = json["markdown"].as_str().unwrap();
            assert!(md.contains("POST") && md.contains("https://example.test/void") && !md.contains(MARKER));
        }
    }

    #[test]
    fn a_reader_without_a_browser_gets_the_receivers_own_answer() {
        // With nothing typed and nothing set, the browser's receiver plays channel 112, and
        // ranks 34, 109, 5 and 63 after it. The site's copy of the model has to agree.
        let reply = ask("", None, 0.0, false, 1.0).unwrap();
        assert_eq!(reply.question, "Is anybody there?");
        assert!(reply.defaulted, "nothing was asked, and the reply has to say so");
        assert!(ask(" \u{feff}\n", None, 0.0, false, 1.0).unwrap().defaulted, "blank is nothing asked, as a browser sees it");
        assert!(!ask("Is anybody there?", None, 0.0, false, 1.0).unwrap().defaulted, "typed, it was asked");
        assert!(!ask("Hello!", None, 0.0, false, 1.0).unwrap().defaulted);
        assert_eq!(reply.ranked.iter().map(|r| r.channel).collect::<Vec<_>>(), [112, 34, 109, 5, 63]);
        assert_eq!(reply.ranked[0].meaning, "We are still here.");
        assert!(reply.ranked[0].media.starts_with("theboard_") && reply.ranked[0].share > 0.5);
        let sum: f64 = reply.ranked.iter().map(|r| r.share).sum();
        assert!(sum <= 1.0 + 1e-9, "five of 121 shares cannot come to more than all of them");
        assert_eq!(ask("   ", None, 0.0, false, 1.0).unwrap(), reply, "blank is nothing typed");
    }

    #[test]
    fn what_the_site_is_like_is_part_of_the_question() {
        let quiet = ask("Hello!", None, 0.0, false, 1.0).unwrap();
        assert_eq!((quiet.lamp, quiet.fog, quiet.soap, quiet.clock), ("unset", "clear", "off", "stock"));
        // Soap has nothing to sit on in clear air, so the model is not told there is any.
        assert_eq!(ask("Hello!", None, 0.0, true, 1.0).unwrap().soap, "off");
        let busy = ask("Hello!", Some(true), 400.0, true, 3.0).unwrap();
        assert_eq!((busy.lamp, busy.soap), ("on", "on"));
        assert_ne!((busy.fog, busy.clock), (quiet.fog, quiet.clock));
        // A very long question is cut where the receiver cuts it, not refused.
        assert!(ask(&"why ".repeat(500), None, 0.0, false, 1.0).unwrap().question.encode_utf16().count() <= 200);
    }

    #[test]
    fn a_question_is_made_ready_the_way_the_receiver_does_it() {
        // A browser trims a byte-order mark; Rust's own trim does not, and the model then
        // answers a different question. Found in review: this must say what the browser says.
        let plain = ask("Hello!", None, 0.0, false, 1.0).unwrap();
        let marked = ask("\u{feff}\nHello!", None, 0.0, false, 1.0).unwrap();
        assert_eq!(marked.question, "Hello!");
        assert_eq!(marked.ranked, plain.ranked);
        assert_eq!(plain.ranked[0].channel, 5, "{}", plain.ranked[0].meaning);
        // The limit is counted the way a browser counts, in UTF-16 units: a hundred emoji
        // are two hundred of them, so nothing after them is asked.
        let crowded = ask(&format!("{}Hello!", "\u{1f600}".repeat(100)), None, 0.0, false, 1.0).unwrap();
        assert!(!crowded.question.contains("Hello"));
    }

    #[test]
    fn the_speech_model_is_sized_from_the_mount_or_not_at_all() {
        assert_eq!(speech_mb().is_some(), MOUNT_HOME.contains("data-speech"));
    }

    #[test]
    fn the_entrance_gets_the_small_receiver_and_a_way_to_the_whole_one() {
        assert!(MOUNT_HOME.starts_with("<div class=\"relay-slot\"><div data-relay=\"home\""), "{MOUNT_HOME}");
        assert!(
            MOUNT_HOME.contains("<a href=\"/void\">Speak into the Void</a>")
                && MOUNT_HOME.ends_with("src=\"/llm/receiver/mount.js\"></script>")
        );
        let md = says_home("https://example.test", "https://example.test/void.md", true);
        assert!(md.contains("[Speak into the Void](https://example.test/void.md)"));
        assert!(md.contains("a POST to https://example.test/void carrying the question as `q`"));
        // The entrance is about a person. The parts list lives on the full page.
        assert!(!md.contains("/llm/receiver/") && md.split_whitespace().count() < 70, "{md}");
        let txt = says_home("https://example.test", "https://example.test/void.txt", false);
        assert!(txt.contains("Speak into the Void (https://example.test/void.txt)") && !txt.contains("](") && !txt.contains('`'));
    }

    #[test]
    fn the_mount_is_what_its_authors_asked_for() {
        assert!(MOUNT.contains("<div class=\"relay-slot\"><div data-relay>") && MOUNT.contains("src=\"/llm/receiver/mount.js\""));
    }

    #[test]
    fn a_reader_without_a_browser_is_told_where_to_look() {
        let md = says("https://example.test", true);
        assert!(
            md.contains(&format!("- [The {LINES} recordings and what each one means](https://example.test/llm/receiver/utterances.json)"))
        );
        let txt = says("https://example.test", false);
        assert!(txt.contains(&format!("  * The model's weights\n      https://example.test/llm/receiver/{WEIGHTS}")));
        assert!(!txt.contains("]("), "plain text has no Markdown in it");
    }
}
