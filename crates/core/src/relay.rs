//! The Relay: a receiver for a bank of recordings and a very small language model that answers
//! in them, all of it running in the visitor's browser.
//!
//! The model, the meanings of its recordings, its receiver and its voices are other
//! authors' work. It is delivered whole in `llm/`, checked against its own manifest, and
//! served unchanged under `/llm/`. This module only says where the receiver goes on a
//! page, and tells a reader without a browser where the same things can be read.

/// How many recordings the receiver has, as its authors' own index says.
pub const LINES: &str = env!("SITE_RELAY_LINES");

/// The file that holds the model's weights, and the engine that runs them if the delivery
/// has one. Both are whatever their authors delivered.
pub const WEIGHTS: &str = env!("SITE_RELAY_WEIGHTS");
pub const ENGINE: &str = env!("SITE_RELAY_ENGINE");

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
        "A program cannot turn the dial, but it can read what the receiver reads:".to_string(),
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

/// The same for the entrance, where the receiver is only a question box: say so, and say
/// where the rest of it is. `relay` is the Relay's own page in the format being read.
#[must_use]
pub fn says_home(origin: &str, relay: &str, markdown: bool) -> String {
    let file = |path: &str, what: &str| {
        let url = format!("{origin}/llm/receiver/{path}");
        if markdown { format!("- [{what}]({url})") } else { format!("  * {what}\n      {url}") }
    };
    let page = if markdown { format!("[the Relay's own page]({relay})") } else { format!("the Relay's own page, {relay}") };
    [
        format!("In a browser there is a small receiver here. Ask it a question by typing or by speaking, and a very small language model picks one of {LINES} recordings and plays it in reply. The dial and its other voice are on {page}."),
        String::new(),
        "A program cannot ask it, but it can read what the receiver reads:".to_string(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speech_model_is_sized_from_the_mount_or_not_at_all() {
        assert_eq!(speech_mb().is_some(), MOUNT_HOME.contains("data-speech"));
    }

    #[test]
    fn the_entrance_gets_the_small_receiver_and_a_way_to_the_whole_one() {
        assert!(MOUNT_HOME.starts_with("<div class=\"relay-slot\"><div data-relay=\"home\""), "{MOUNT_HOME}");
        assert!(
            MOUNT_HOME.contains("<a href=\"/relay\">The Relay</a>") && MOUNT_HOME.ends_with("src=\"/llm/receiver/mount.js\"></script>")
        );
        let md = says_home("https://example.test", "https://example.test/relay.md", true);
        assert!(md.contains("on [the Relay's own page](https://example.test/relay.md)."));
        assert!(md.contains(&format!("](https://example.test/llm/receiver/{WEIGHTS})")));
        let txt = says_home("https://example.test", "https://example.test/relay.txt", false);
        assert!(txt.contains("the Relay's own page, https://example.test/relay.txt.") && !txt.contains("]("));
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
