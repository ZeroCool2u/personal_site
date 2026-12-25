//! The Relay: a receiver for a bank of recordings and a very small language model that answers
//! in them, all of it running in the visitor's browser.
//!
//! The model, the meanings of its recordings, its receiver and its voices are other
//! authors' work. It is delivered whole in `llm/`, checked against its own manifest, and
//! served unchanged under `/llm/`. This module only says where the receiver goes on a
//! page, and tells a reader without a browser where the same things can be read.

/// How many recordings the receiver has, as its authors' own index says.
pub const LINES: &str = env!("SITE_RELAY_LINES");

/// The marker a page carries where the receiver goes.
pub const MARKER: &str = "{{live:relay}}";

/// The receiver's mount, exactly as its authors ask for it.
pub const MOUNT: &str = "<div class=\"relay-slot\"><div data-relay>Switch on JavaScript to use the receiver.</div></div>\n<script type=\"module\" src=\"/llm/receiver/mount.js\"></script>";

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
        file("relay.tlm2", "The model's weights"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(txt.contains("  * The model's weights\n      https://example.test/llm/receiver/relay.tlm2"));
        assert!(!txt.contains("]("), "plain text has no Markdown in it");
    }
}
