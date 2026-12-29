//! Which rendering of a page does this visitor want?
//!
//! Every page exists as HTML (for people in browsers), Markdown (for agents and
//! anyone reading in a terminal), plain text, and JSON. One URL serves all four.
//! In order of precedence:
//!
//! 1. an explicit suffix on the path: `/vault.md`, `/vault.txt`, `/vault.json`, `/vault.html`
//! 2. an explicit `?format=` query parameter
//! 3. the `Accept` header, honoured strictly when it names a type we serve
//! 4. when the client will take anything (`*/*` or no header): browsers get HTML,
//!    everything else gets Markdown, because a wall of markup is a poor welcome.

/// One of the four renderings every page has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Html,
    Markdown,
    Text,
    Json,
}

impl Format {
    pub const ALL: [Format; 4] = [Format::Html, Format::Markdown, Format::Text, Format::Json];

    #[must_use]
    pub fn content_type(self) -> &'static str {
        match self {
            Format::Html => "text/html; charset=utf-8",
            Format::Markdown => "text/markdown; charset=utf-8",
            Format::Text => "text/plain; charset=utf-8",
            Format::Json => "application/json; charset=utf-8",
        }
    }

    #[must_use]
    pub fn media_type(self) -> &'static str {
        match self {
            Format::Html => "text/html",
            Format::Markdown => "text/markdown",
            Format::Text => "text/plain",
            Format::Json => "application/json",
        }
    }

    #[must_use]
    pub fn suffix(self) -> &'static str {
        match self {
            Format::Html => ".html",
            Format::Markdown => ".md",
            Format::Text => ".txt",
            Format::Json => ".json",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Format> {
        match name.trim().to_ascii_lowercase().as_str() {
            "html" | "htm" => Some(Format::Html),
            "md" | "markdown" => Some(Format::Markdown),
            "txt" | "text" | "plain" => Some(Format::Text),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
}

/// Why a format was chosen. Reported in a response header so the choice is never a mystery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Suffix,
    Query,
    Accept,
    BrowserDefault,
    NonBrowserDefault,
}

impl Reason {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Suffix => "path suffix",
            Reason::Query => "format query parameter",
            Reason::Accept => "accept header",
            Reason::BrowserDefault => "default for browsers",
            Reason::NonBrowserDefault => "default for non-browsers",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice<'a> {
    pub format: Format,
    pub reason: Reason,
    /// The path with any format suffix removed, and without a trailing slash (except for `/`).
    pub path: &'a str,
}

/// Split a known format suffix off a path. `/vault.md` becomes (`/vault`, Markdown).
/// A bare `/index.md` or `/.md` addresses the front page.
#[must_use]
pub fn split_suffix(path: &str) -> (&str, Option<Format>) {
    for f in Format::ALL {
        if let Some(stem) = path.strip_suffix(f.suffix()) {
            if stem.ends_with('/') || stem.is_empty() {
                continue;
            }
            let stem = stem.strip_suffix("/index").unwrap_or(stem);
            return (if stem.is_empty() { "/" } else { stem }, Some(f));
        }
    }
    (path, None)
}

fn trim_slash(path: &str) -> &str {
    if path.len() > 1 { path.trim_end_matches('/') } else { path }
}

fn named(media: &str) -> Option<Format> {
    match media {
        "text/html" | "application/xhtml+xml" => Some(Format::Html),
        "text/markdown" | "text/x-markdown" => Some(Format::Markdown),
        "text/plain" => Some(Format::Text),
        "application/json" | "application/ld+json" => Some(Format::Json),
        _ => None,
    }
}

/// Parse an `Accept` header into (format, q) preferences, the q given to `*/*` if present,
/// and the formats the client refused outright with `q=0`. A refusal of a specific type
/// outranks a wider range that would otherwise include it (RFC 9110, section 12.5.1).
fn parse_accept(accept: &str) -> (Vec<(Format, f32)>, Option<f32>, Vec<Format>) {
    let ranges: Vec<(String, f32)> = accept
        .split(',')
        .map(|part| {
            let mut pieces = part.split(';');
            let media = pieces.next().unwrap_or("").trim().to_ascii_lowercase();
            let q =
                pieces.filter_map(|p| p.trim().strip_prefix("q=").map(|v| v.trim().parse().unwrap_or(0.0))).next_back().unwrap_or(1.0f32);
            (media, q)
        })
        .collect();
    let refused: Vec<Format> = ranges.iter().filter(|(_, q)| *q <= 0.0).filter_map(|(m, _)| named(m)).collect();
    let mut prefs: Vec<(Format, f32)> = Vec::new();
    let mut wildcard = None;
    for (media, q) in ranges.iter().filter(|(_, q)| *q > 0.0) {
        let format = match media.as_str() {
            "*/*" => {
                wildcard = Some(*q);
                None
            }
            // `text/*` with nothing more specific: the best text that was not refused.
            "text/*" => [Format::Markdown, Format::Text, Format::Html].into_iter().find(|f| !refused.contains(f)),
            other => named(other),
        };
        if let Some(f) = format.filter(|f| !refused.contains(f)) {
            match prefs.iter_mut().find(|(pf, _)| *pf == f) {
                Some(existing) => existing.1 = existing.1.max(*q),
                None => prefs.push((f, *q)),
            }
        }
    }
    (prefs, wildcard, refused)
}

/// A browser, as opposed to a script, a crawler or an agent. Deliberately conservative:
/// anything we are not sure about is treated as a non-browser and offered Markdown,
/// which a person can still read.
#[must_use]
pub fn looks_like_browser(user_agent: &str) -> bool {
    const NOT_A_PERSON: [&str; 16] = [
        "bot",
        "crawl",
        "spider",
        "agent",
        "claude",
        "gpt",
        "openai",
        "anthropic",
        "perplexity",
        "gemini",
        "google-extended",
        "headless",
        "python",
        "curl",
        "http",
        "fetch",
    ];
    let ua = user_agent.to_ascii_lowercase();
    if !ua.contains("mozilla/") {
        return false;
    }
    // "compatible;" is how well-behaved bots announce themselves inside a Mozilla string.
    if ua.contains("compatible;") && !ua.contains("msie") {
        return false;
    }
    !NOT_A_PERSON.iter().any(|needle| ua.contains(needle))
}

/// Decide what to serve.
pub fn choose<'a>(path: &'a str, format_param: Option<&str>, accept: Option<&str>, user_agent: Option<&str>) -> Choice<'a> {
    let (stem, suffix) = split_suffix(path);
    let stem = trim_slash(stem);
    if let Some(format) = suffix {
        return Choice { format, reason: Reason::Suffix, path: stem };
    }
    if let Some(format) = format_param.and_then(Format::from_name) {
        return Choice { format, reason: Reason::Query, path: stem };
    }
    let browser = looks_like_browser(user_agent.unwrap_or(""));
    let fallback = if browser {
        Choice { format: Format::Html, reason: Reason::BrowserDefault, path: stem }
    } else {
        Choice { format: Format::Markdown, reason: Reason::NonBrowserDefault, path: stem }
    };
    let Some(accept) = accept.filter(|a| !a.trim().is_empty()) else {
        return fallback;
    };
    let (prefs, wildcard, refused) = parse_accept(accept);
    // The fallback is what we would send unasked. If the client refused exactly that, send
    // the next best thing it did not refuse.
    let fallback = if refused.contains(&fallback.format) {
        match [Format::Markdown, Format::Text, Format::Html, Format::Json].into_iter().find(|f| !refused.contains(f)) {
            Some(format) => Choice { format, reason: Reason::Accept, path: stem },
            None => fallback,
        }
    } else {
        fallback
    };
    let best = prefs.iter().copied().fold(None::<(Format, f32)>, |best, (f, q)| match best {
        Some((_, bq)) if bq >= q => best,
        _ => Some((f, q)),
    });
    match (best, wildcard) {
        // A named type that outranks the wildcard wins outright.
        (Some((format, q)), w) if w.is_none_or(|wq| q > wq) => Choice { format, reason: Reason::Accept, path: stem },
        // Named types that only tie with `*/*` (browsers never do this; some tools do).
        (Some(_), _) if !browser && prefs.iter().any(|(f, _)| *f == Format::Markdown) => {
            Choice { format: Format::Markdown, reason: Reason::Accept, path: stem }
        }
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIREFOX: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:133.0) Gecko/20100101 Firefox/133.0";
    const CHROME_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8";
    const CLAUDE_USER: &str = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; Claude-User/1.0; +Claude-User@anthropic.com)";

    #[test]
    fn a_browser_gets_html() {
        let c = choose("/vault", None, Some(CHROME_ACCEPT), Some(FIREFOX));
        assert_eq!((c.format, c.reason, c.path), (Format::Html, Reason::Accept, "/vault"));
    }

    #[test]
    fn curl_gets_markdown() {
        let c = choose("/", None, Some("*/*"), Some("curl/8.14.1"));
        assert_eq!((c.format, c.reason), (Format::Markdown, Reason::NonBrowserDefault));
    }

    #[test]
    fn no_headers_at_all_gets_markdown() {
        assert_eq!(choose("/", None, None, None).format, Format::Markdown);
    }

    #[test]
    fn an_agent_asking_for_markdown_gets_it() {
        let c = choose("/vault", None, Some("text/markdown, text/html;q=0.9, */*;q=0.1"), Some(CLAUDE_USER));
        assert_eq!((c.format, c.reason), (Format::Markdown, Reason::Accept));
    }

    #[test]
    fn an_agent_that_insists_on_html_gets_html() {
        let c = choose("/vault", None, Some("text/html"), Some(CLAUDE_USER));
        assert_eq!(c.format, Format::Html);
    }

    #[test]
    fn an_agent_with_a_browser_style_accept_but_a_wildcard_only_gets_markdown() {
        let c = choose("/vault", None, Some("*/*"), Some(CLAUDE_USER));
        assert_eq!(c.format, Format::Markdown);
    }

    #[test]
    fn suffix_beats_everything() {
        let c = choose("/vault.json", Some("md"), Some(CHROME_ACCEPT), Some(FIREFOX));
        assert_eq!((c.format, c.reason, c.path), (Format::Json, Reason::Suffix, "/vault"));
    }

    #[test]
    fn query_beats_accept() {
        let c = choose("/vault/", Some("txt"), Some(CHROME_ACCEPT), Some(FIREFOX));
        assert_eq!((c.format, c.reason, c.path), (Format::Text, Reason::Query, "/vault"));
    }

    #[test]
    fn index_suffixes_address_the_front_page() {
        assert_eq!(split_suffix("/index.md"), ("/", Some(Format::Markdown)));
        assert_eq!(split_suffix("/vault/index.json"), ("/vault", Some(Format::Json)));
        assert_eq!(split_suffix("/vault"), ("/vault", None));
        assert_eq!(split_suffix("/a.b/readme"), ("/a.b/readme", None));
    }

    #[test]
    fn json_is_served_when_it_is_the_only_thing_asked_for() {
        assert_eq!(choose("/vault", None, Some("application/json"), Some("python-requests/2.32")).format, Format::Json);
    }

    #[test]
    fn q_zero_means_no() {
        let c = choose("/", None, Some("text/html;q=0, text/plain"), Some(FIREFOX));
        assert_eq!(c.format, Format::Text);
    }

    #[test]
    fn bots_inside_mozilla_strings_are_not_browsers() {
        assert!(looks_like_browser(FIREFOX));
        assert!(!looks_like_browser(CLAUDE_USER));
        assert!(!looks_like_browser("Mozilla/5.0 (compatible; GPTBot/1.2; +https://openai.com/gptbot)"));
        assert!(!looks_like_browser("curl/8.14.1"));
        assert!(!looks_like_browser(""));
    }

    #[test]
    fn a_refusal_is_a_refusal() {
        // text/markdown;q=0 refuses Markdown even though text/* would otherwise include it.
        let c = choose("/work", None, Some("text/markdown;q=0, text/*;q=1"), Some("curl/8.7.1"));
        assert_eq!(c.format, Format::Text);
        // Refusing our default for non-browsers falls through to the next best thing.
        let c = choose("/work", None, Some("text/markdown;q=0, */*"), Some("curl/8.7.1"));
        assert_ne!(c.format, Format::Markdown);
        let c = choose("/work", None, Some("text/html;q=0"), Some(FIREFOX));
        assert_ne!(c.format, Format::Html);
        // The last q on a range is the one that counts, and an explicit suffix still wins.
        assert_eq!(choose("/work.md", None, Some("text/markdown;q=0"), None).format, Format::Markdown);
    }
}
