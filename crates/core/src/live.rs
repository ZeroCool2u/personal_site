//! The few facts on the site that are computed when a page is requested.
//!
//! Content may contain `{{live:name}}` markers. The press leaves them alone and the
//! Worker fills them in. Everything here is a pure function of its inputs.

/// Replace every `{{live:name}}` marker using `value`. Unknown names are left visible,
/// so a typo in the content shows up on the page instead of vanishing.
pub fn fill(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    if !text.contains("{{live:") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 64);
    let mut rest = text;
    while let Some(start) = rest.find("{{live:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 7..];
        if let Some(end) = after.find("}}") {
            let name = &after[..end];
            match value(name) {
                Some(v) => out.push_str(&v),
                None => out.push_str(&rest[start..start + 7 + end + 2]),
            }
            rest = &after[end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

/// The facts a page may state about the site itself.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// The address the visitor used, without a trailing slash.
    pub origin: String,
    /// The size of the whole site as one file, if this build carries it.
    pub sqlite_bytes: Option<u64>,
}

/// The value of one `{{live:name}}` marker.
pub fn value(name: &str, facts: &Facts) -> Option<String> {
    use crate::world::{PAGES, SITE};
    Some(match name {
        "rustc" => env!("SITE_RUSTC").to_string(),
        "built" => env!("SITE_BUILT").to_string(),
        "pages" => PAGES.iter().filter(|p| !p.unlisted).count().to_string(),
        // The playable circuit is put in by the page itself before anything else is filled in.
        // The wire is put in by the page's own rendering, and a reader of text is told who
        // is here on a page of its own, so the marker leaves nothing behind.
        "latch" | "lamp" | "fog" | "relay" | "wire" => String::new(),
        "waiting" => SITE.waiting.to_string(),
        "origin" => facts.origin.clone(),
        "sqlite_bytes" => facts.sqlite_bytes.map_or_else(|| "some number of".to_string(), crate::html::thousands),
        "relay_lines" => crate::relay::LINES.to_string(),
        // Speech is the one thing here that is somebody else's work, and the card says so.
        "speech" => crate::relay::speech_mb().map_or_else(
            || "your browser's own, and only if you ask".to_string(),
            |mb| format!("Moonshine Tiny (MIT, not mine), {mb} MB on request"),
        ),
        // The scripts every page carries: who else is here, and sound. Counted at build time.
        "js_bytes" => crate::html::thousands(env!("SITE_JS_BYTES").parse().unwrap_or(0)),
        _ => return None,
    })
}

/// The release card: the author's words from `content/site.nfo` with the numbers written in.
#[must_use]
pub fn nfo(facts: &Facts) -> String {
    let mut out = crate::world::SITE.nfo.to_string();
    for name in ["rustc", "built", "pages", "waiting", "origin", "sqlite_bytes", "js_bytes", "speech"] {
        if let Some(v) = value(name, facts) {
            out = out.replace(&format!("{{{name}}}"), &v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_are_filled_and_typos_stay_visible() {
        let out = fill("a {{live:x}} b {{live:nope}} c", |n| (n == "x").then(|| "1".to_string()));
        assert_eq!(out, "a 1 b {{live:nope}} c");
        assert_eq!(fill("no markers", |_| None), "no markers");
    }

    #[test]
    fn every_marker_the_pages_use_can_be_filled() {
        let facts = Facts { origin: "https://example.test".into(), sqlite_bytes: Some(61_440) };
        for p in crate::world::PAGES {
            for body in [p.markdown, p.html, p.text] {
                let out = fill(body, |name| value(name, &facts));
                assert!(!out.contains("{{live:"), "{}: a marker nothing knows how to fill", p.id);
            }
        }
        assert_eq!(value("sqlite_bytes", &facts).as_deref(), Some("61,440"));
        assert_eq!(value("nonsense", &facts), None);
    }

    #[test]
    fn the_release_card_has_its_numbers_written_in() {
        let card = nfo(&Facts { origin: "https://example.test".into(), sqlite_bytes: Some(61_440) });
        if !crate::world::SITE.nfo.is_empty() {
            assert!(card.contains("https://example.test/theo.sqlite") && card.contains("61,440 bytes"), "{card}");
            assert!(!card.contains('{') && !card.contains('}'), "a blank was left unfilled:\n{card}");
            assert!(card.lines().all(|l| l.chars().count() <= 72), "the card fits a terminal");
            // The numbers written in here are small ones. The card has to fit with the
            // largest that could be, and with either thing the speech line can say.
            for speech in ["Moonshine Tiny (MIT, not mine), 999 MB on request", "your browser's own, and only if you ask"] {
                let widest = crate::world::SITE
                    .nfo
                    .replace("{js_bytes}", "999,999")
                    .replace("{sqlite_bytes}", "9,999,999")
                    .replace("{pages}", "99")
                    .replace("{waiting}", "99")
                    .replace("{rustc}", "1.999.0-nightly")
                    .replace("{built}", "2026-12-25")
                    .replace("{speech}", speech);
                for l in widest.lines().filter(|l| !l.contains("{origin}")) {
                    assert!(l.chars().count() <= 72, "too wide for a terminal: {l}");
                }
            }
        }
    }
}
