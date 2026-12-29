//! Markdown in, HTML and plain text out.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use std::fmt::Write as _;

fn options() -> Options {
    // No smart punctuation: the words stay exactly as their author typed them.
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES
}

#[must_use]
pub fn to_html(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, Parser::new_ext(markdown, options()));
    linkable_headings(&out)
}

/// Give every heading an id made from its words, so a section can be linked to.
fn linkable_headings(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 256);
    let mut rest = html;
    let mut used: Vec<String> = Vec::new();
    loop {
        let next = ["<h2>", "<h3>", "<h4>"].iter().filter_map(|t| rest.find(t).map(|i| (i, *t))).min();
        let Some((at, tag)) = next else { break };
        let close = format!("</{}>", &tag[1..3]);
        let Some(end) = rest[at..].find(&close).map(|e| at + e) else { break };
        let inner = &rest[at + tag.len()..end];
        // The words of the heading, without any markup inside it.
        let mut text = String::new();
        let mut in_tag = false;
        for c in inner.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }
        let mut slug: String = text.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        while slug.contains("--") {
            slug = slug.replace("--", "-");
        }
        let mut slug = slug.trim_matches('-').to_string();
        if slug.is_empty() {
            slug = "section".into();
        }
        if used.contains(&slug) {
            slug = format!("{slug}-{}", used.len() + 1);
        }
        used.push(slug.clone());
        out.push_str(&rest[..at]);
        _ = write!(
            out,
            "<{} id=\"{slug}\">{inner} <a class=\"anchor\" href=\"#{slug}\" aria-label=\"Link to this section\">#</a>{close}",
            &tag[1..3]
        );
        rest = &rest[end + close.len()..];
    }
    out.push_str(rest);
    out
}

const WIDTH: usize = 76;

/// Greedy word wrap. `first` prefixes the first line, `rest` every following line.
#[must_use]
pub fn wrap(text: &str, first: &str, rest: &str) -> String {
    let mut out = String::new();
    let mut line = String::from(first);
    let mut used = first.chars().count();
    let mut empty = true;
    for word in text.split_whitespace() {
        let w = word.chars().count();
        if !empty && used + 1 + w > WIDTH {
            out.push_str(line.trim_end());
            out.push('\n');
            line = String::from(rest);
            used = rest.chars().count();
            empty = true;
        }
        if !empty {
            line.push(' ');
            used += 1;
        }
        line.push_str(word);
        used += w;
        empty = false;
    }
    out.push_str(line.trim_end());
    out
}

#[derive(Default)]
struct TextWriter {
    out: String,
    /// Inline text being collected for the current block.
    buf: String,
    /// Stack of list counters: `None` for bullets, `Some(n)` for numbered lists.
    lists: Vec<Option<u64>>,
    quote_depth: usize,
    link_urls: Vec<String>,
    in_code_block: bool,
    table_row: Vec<String>,
    in_table_head: bool,
    pending_item_prefix: Option<String>,
}

impl TextWriter {
    fn blank_line(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with("\n\n") {
            if !self.out.ends_with('\n') {
                self.out.push('\n');
            }
            self.out.push('\n');
        }
    }

    fn prefixes(&mut self) -> (String, String) {
        let quote = "> ".repeat(self.quote_depth);
        let indent = "  ".repeat(self.lists.len().saturating_sub(1));
        match self.pending_item_prefix.take() {
            Some(bullet) => {
                let hang = " ".repeat(bullet.chars().count());
                (format!("{quote}{indent}{bullet}"), format!("{quote}{indent}{hang}"))
            }
            None if !self.lists.is_empty() => {
                let p = format!("{quote}{indent}  ");
                (p.clone(), p)
            }
            None => (quote.clone(), quote),
        }
    }

    fn flush_block(&mut self) {
        let text = std::mem::take(&mut self.buf);
        if text.trim().is_empty() {
            return;
        }
        let (first, rest) = self.prefixes();
        // Hard breaks inside a paragraph are kept as line breaks.
        let lines: Vec<&str> = text.split('\u{2028}').collect();
        for (i, l) in lines.iter().enumerate() {
            let f = if i == 0 { first.as_str() } else { rest.as_str() };
            self.out.push_str(&wrap(l, f, &rest));
            self.out.push('\n');
        }
    }
}

/// In a page's plain text a link is its words and then, in angle brackets, where it leads
/// (`a guestbook </guestbook>`). The address is not something the page says, so it is left
/// out of what is searched, and so out of what a search shows. The site's
/// own search (`core`, `search.rs`) has the same function.
#[must_use]
pub fn without_addresses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let (before, from) = rest.split_at(open);
        // An address follows a space and runs to its closing bracket with no space in it.
        let inside = from[1..]
            .find(|c: char| c == '>' || c.is_whitespace())
            .filter(|end| from[1 + end..].starts_with('>'))
            .map(|end| &from[1..=end]);
        match inside {
            Some(address)
                if before.ends_with(char::is_whitespace)
                    && (address.starts_with('/') || address.contains("://") || address.starts_with("mailto:")) =>
            {
                out.push_str(before.trim_end());
                rest = &from[address.len() + 2..];
            }
            _ => {
                out.push_str(before);
                out.push('<');
                rest = &from[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[must_use]
#[allow(
    clippy::too_many_lines,
    clippy::match_same_arms,
    reason = "one arm for each Markdown construct, in the order of the grammar; merging those that happen to do the same would hide which are handled"
)]
pub fn to_text(markdown: &str) -> String {
    let mut w = TextWriter::default();
    for event in Parser::new_ext(markdown, options()) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    if w.lists.is_empty() {
                        w.blank_line();
                    }
                }
                Tag::Heading { .. } => w.blank_line(),
                Tag::BlockQuote(_) => {
                    w.blank_line();
                    w.quote_depth += 1;
                }
                Tag::CodeBlock(kind) => {
                    w.blank_line();
                    w.in_code_block = true;
                    if let CodeBlockKind::Fenced(lang) = kind {
                        let _ = lang;
                    }
                }
                Tag::List(start) => {
                    if w.lists.is_empty() {
                        w.blank_line();
                    } else {
                        w.flush_block();
                    }
                    w.lists.push(start);
                }
                Tag::Item => {
                    let bullet = match w.lists.last_mut() {
                        Some(Some(n)) => {
                            let s = format!("{n}. ");
                            *n += 1;
                            s
                        }
                        _ => "- ".to_string(),
                    };
                    w.pending_item_prefix = Some(bullet);
                }
                Tag::Link { dest_url, .. } => w.link_urls.push(dest_url.to_string()),
                Tag::Strikethrough => w.buf.push_str("[struck out: "),
                Tag::Image { .. } => w.buf.push_str("[image: "),
                Tag::Table(_) => w.blank_line(),
                Tag::TableHead => w.in_table_head = true,
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph => w.flush_block(),
                TagEnd::Heading(level) => {
                    let title = std::mem::take(&mut w.buf);
                    let title = title.trim();
                    match level {
                        HeadingLevel::H1 => {
                            w.out.push_str(&title.to_uppercase());
                            w.out.push('\n');
                            w.out.push_str(&"=".repeat(title.chars().count().min(WIDTH)));
                        }
                        HeadingLevel::H2 => {
                            w.out.push_str(title);
                            w.out.push('\n');
                            w.out.push_str(&"-".repeat(title.chars().count().min(WIDTH)));
                        }
                        _ => {
                            w.out.push_str(title);
                        }
                    }
                    w.out.push('\n');
                }
                TagEnd::BlockQuote(_) => {
                    w.flush_block();
                    w.quote_depth = w.quote_depth.saturating_sub(1);
                }
                TagEnd::CodeBlock => {
                    w.in_code_block = false;
                    let code = std::mem::take(&mut w.buf);
                    for line in code.trim_end_matches('\n').split('\n') {
                        w.out.push_str("    ");
                        w.out.push_str(line);
                        w.out.push('\n');
                    }
                }
                TagEnd::List(_) => {
                    w.flush_block();
                    w.lists.pop();
                }
                TagEnd::Item => w.flush_block(),
                TagEnd::Link => {
                    if let Some(url) = w.link_urls.pop() {
                        // Skip the URL when the link text already is the URL.
                        let shown = w.buf.trim_end();
                        if !shown.ends_with(&url) && !url.starts_with('#') {
                            _ = write!(w.buf, " <{url}>");
                        }
                    }
                }
                TagEnd::Image => w.buf.push(']'),
                TagEnd::Strikethrough => w.buf.push(']'),
                TagEnd::TableHead => {
                    let row = std::mem::take(&mut w.table_row);
                    let line = row.join(" | ");
                    w.out.push_str(&line);
                    w.out.push('\n');
                    w.out.push_str(&"-".repeat(line.chars().count().min(WIDTH)));
                    w.out.push('\n');
                    w.in_table_head = false;
                }
                TagEnd::TableRow => {
                    let row = std::mem::take(&mut w.table_row);
                    w.out.push_str(&row.join(" | "));
                    w.out.push('\n');
                }
                TagEnd::TableCell => {
                    let cell = std::mem::take(&mut w.buf);
                    w.table_row.push(cell.trim().to_string());
                }
                _ => {}
            },
            Event::Text(t) => w.buf.push_str(&t),
            Event::Code(t) => w.buf.push_str(&t),
            Event::SoftBreak => {
                if w.in_code_block {
                    w.buf.push('\n');
                } else {
                    w.buf.push(' ');
                }
            }
            Event::HardBreak => w.buf.push('\u{2028}'),
            Event::Rule => {
                w.blank_line();
                w.out.push_str(&"-".repeat(40));
                w.out.push('\n');
            }
            Event::Html(_) | Event::InlineHtml(_) => {}
            Event::FootnoteReference(name) => _ = write!(w.buf, "[{name}]"),
            _ => {}
        }
    }
    w.flush_block();
    let mut out = w.out.trim_end().to_string();
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_a_link_leads_is_left_out_of_the_search_index() {
        // The address goes, with the space before it, and the punctuation after it closes up.
        assert_eq!(
            without_addresses("There's a guestbook </guestbook>, a release\n  card </site.nfo>, and one bit </bit>."),
            "There's a guestbook, a release\n  card, and one bit."
        );
        assert_eq!(
            without_addresses("Made with Rust <https://www.rust-lang.org> and\n  <https://example.org/a?b=c>."),
            "Made with Rust and."
        );
        assert_eq!(without_addresses("Write to me <mailto:me@example.org>"), "Write to me");
        // What is not an address stays: a comparison, a piece of code, a tag with no space before it.
        for kept in ["a < b and c > d", "grep -c '<script' page.html", "x<y>z", "<b>bold</b>", "ends with <", "<"] {
            assert_eq!(without_addresses(kept), kept);
        }
        // And it undoes exactly what the plain-text edition adds for a link.
        let text = to_text("There's a [guestbook](/guestbook), and [Rust](https://www.rust-lang.org).");
        assert!(text.contains("</guestbook>") && text.contains("<https://www.rust-lang.org>"), "{text}");
        assert_eq!(without_addresses(&text).trim_end(), "There's a guestbook, and Rust.");
    }

    #[test]
    fn paragraphs_wrap_and_links_show_their_address() {
        let t = to_text(
            "Hello [world](https://example.com). This is a sentence that is long enough that it will certainly need to be wrapped onto a second line.",
        );
        assert!(t.contains("world <https://example.com>"));
        assert!(t.lines().all(|l| l.chars().count() <= WIDTH), "{t}");
        assert!(t.lines().count() >= 2);
    }

    #[test]
    fn quotes_keep_their_marker_on_every_line() {
        let t = to_text(
            "> The meme machine cannot be stopped. It's really not that much, but this has the nice side effect of I simply don't need to worry about it.\n> second paragraph line",
        );
        assert!(t.lines().filter(|l| !l.is_empty()).all(|l| l.starts_with("> ")), "{t}");
    }

    #[test]
    fn lists_and_headings() {
        let t = to_text("# Title\n\nIntro.\n\n- one\n- two with some words\n\n1. first\n2. second\n\n## Next\n\ndone");
        assert!(t.starts_with("TITLE\n====="), "{t}");
        assert!(t.contains("- one\n- two with some words"), "{t}");
        assert!(t.contains("1. first\n2. second"), "{t}");
        assert!(t.contains("Next\n----"), "{t}");
    }

    #[test]
    fn code_blocks_are_indented_and_not_wrapped() {
        let t = to_text("```sql\nSELECT id FROM rooms\nEXCEPT\nSELECT destination FROM doors\n```");
        assert_eq!(t, "    SELECT id FROM rooms\n    EXCEPT\n    SELECT destination FROM doors\n");
    }

    #[test]
    fn headings_can_be_linked_to() {
        let h = to_html("## The notice board\n\nText.\n\n### Twelve `requests`\n\n## The notice board\n");
        assert!(h.contains("<h2 id=\"the-notice-board\">The notice board <a class=\"anchor\" href=\"#the-notice-board\""), "{h}");
        assert!(h.contains("<h3 id=\"twelve-requests\">"), "{h}");
        assert!(h.contains("id=\"the-notice-board-3\""), "a repeated heading gets its own id: {h}");
        assert_eq!(to_html("No headings."), "<p>No headings.</p>\n");
    }

    #[test]
    fn struck_text_stays_legible_in_plain_text() {
        let t = to_text("- 2026-12-25. ~~He works at the bank.~~ He left in 2026.");
        assert_eq!(t, "- 2026-12-25. [struck out: He works at the bank.] He left in 2026.\n");
        assert!(to_html("~~old~~ new").contains("<del>old</del>"));
    }

    #[test]
    fn html_keeps_quotes_verbatim() {
        let h = to_html("He wrote \"rediculous\" -- and left it.");
        assert!(h.contains("\"rediculous\" -- and"), "{h}");
    }
}
