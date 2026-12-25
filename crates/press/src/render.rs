//! Markdown in, HTML and plain text out.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

fn options() -> Options {
    // No smart punctuation: quotations stay exactly as their author typed them.
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES
}

pub fn to_html(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, Parser::new_ext(markdown, options()));
    linkable_headings(&quote_figures(&out))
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
        out.push_str(&format!(
            "<{} id=\"{slug}\">{inner} <a class=\"anchor\" href=\"#{slug}\" aria-label=\"Link to this section\">#</a>{close}",
            &tag[1..3]
        ));
        rest = &rest[end + close.len()..];
    }
    out.push_str(rest);
    out
}

/// A passage wrapped in `:::name` and `:::` lines is a card: in HTML it becomes
/// `<aside class="name">`, so the stylesheet can pin it to a board. The other formats have
/// no boards, so [`without_cards`] simply removes the two marker lines.
pub fn to_html_with_cards(markdown: &str) -> String {
    let mut out = String::new();
    let mut plain = String::new();
    let mut card: Option<(String, String)> = None;
    // The class of the board currently open, if the last thing written was a card.
    let mut board: Option<String> = None;
    for line in markdown.lines() {
        match (line.trim().strip_prefix(":::"), card.take()) {
            (Some(name), None) if !name.trim().is_empty() => {
                // Cards separated only by blank lines are pinned to the same board.
                if !plain.trim().is_empty() {
                    if board.take().is_some() {
                        out.push_str("</div>\n");
                    }
                    out.push_str(&to_html(&plain));
                }
                plain.clear();
                card = Some((name.trim().to_string(), String::new()));
            }
            (Some(_), Some((name, body))) => {
                let class: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
                if board.as_deref() != Some(class.as_str()) {
                    if board.take().is_some() {
                        out.push_str("</div>\n");
                    }
                    out.push_str(&format!("<div class=\"{class}-board\">\n"));
                    board = Some(class.clone());
                }
                out.push_str(&format!("<aside class=\"{class}\">\n{}</aside>\n", to_html(&body)));
            }
            (_, Some((name, mut body))) => {
                body.push_str(line);
                body.push('\n');
                card = Some((name, body));
            }
            (_, None) => {
                plain.push_str(line);
                plain.push('\n');
            }
        }
    }
    if let Some((_, body)) = card {
        plain.push_str(&body);
    }
    if board.is_some() {
        out.push_str("</div>\n");
    }
    out.push_str(&to_html(&plain));
    out
}

/// The same Markdown with the card markers taken out.
pub fn without_cards(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    for line in markdown.lines() {
        if !line.trim().starts_with(":::") {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Turn each sourced quotation into a figure: his words in the blockquote, the dated
/// link to where he said them in the caption. A quotation without a source line is left
/// as it is, and the voice check refuses it before this ever matters.
fn quote_figures(html: &str) -> String {
    let (open, close) = ("<blockquote>", "</blockquote>");
    let mut out = String::with_capacity(html.len() + 256);
    let mut rest = html;
    while let Some(start) = rest.find(open) {
        out.push_str(&rest[..start]);
        let Some(len) = rest[start..].find(close) else { break };
        let inner = &rest[start + open.len()..start + len];
        rest = &rest[start + len + close.len()..];
        let trimmed = inner.trim_end();
        match trimmed.rfind("<p>") {
            Some(at) if trimmed[at..].starts_with("<p><a href=") && trimmed.ends_with("</p>") => {
                let caption = trimmed[at + 3..trimmed.len() - 4].replacen("<a href=", "<a class=\"src\" href=", 1);
                out.push_str("<figure class=\"quote\">\n<blockquote>");
                out.push_str(trimmed[..at].trim_end());
                out.push_str("\n</blockquote>\n<figcaption>");
                out.push_str(&caption);
                out.push_str("</figcaption>\n</figure>");
            }
            _ => {
                out.push_str(open);
                out.push_str(inner);
                out.push_str(close);
            }
        }
    }
    out.push_str(rest);
    out
}

const WIDTH: usize = 76;

/// Greedy word wrap. `first` prefixes the first line, `rest` every following line.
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
                            w.buf.push_str(&format!(" <{url}>"));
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
            Event::FootnoteReference(name) => w.buf.push_str(&format!("[{name}]")),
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
    fn a_sourced_quotation_becomes_a_figure_with_a_caption() {
        let h = to_html("> gg no re\n>\n> [Hacker News, 22 July 2017](https://example.test/1) · complete\n\nAfter.");
        assert!(h.contains("<figure class=\"quote\">\n<blockquote>\n<p>gg no re</p>\n</blockquote>"), "{h}");
        assert!(
            h.contains(
                "<figcaption><a class=\"src\" href=\"https://example.test/1\">Hacker News, 22 July 2017</a> · complete</figcaption>"
            ),
            "{h}"
        );
        assert!(h.contains("<p>After.</p>"));
        assert!(to_html("> no source here").contains("<blockquote>"));
    }

    #[test]
    fn cards_wrap_in_html_and_vanish_everywhere_else() {
        let md = "Before.\n\n:::notice\n**Corridors.** Skating is permitted.\n\n> gg no re\n>\n> [HN, 22 July 2017](https://example.test/1)\n:::\n\nAfter.\n";
        let h = to_html_with_cards(md);
        assert!(h.contains("<p>Before.</p>\n<div class=\"notice-board\">\n<aside class=\"notice\">\n<p><strong>Corridors.</strong> Skating is permitted.</p>"), "{h}");
        assert!(h.contains("<figure class=\"quote\">") && h.contains("</aside>\n</div>\n<p>After.</p>"), "{h}");
        // Two cards in a row share one board; a paragraph between them starts a new one.
        let two = to_html_with_cards(":::notice\nOne.\n:::\n\n:::notice\nTwo.\n:::\n\nBetween.\n\n:::notice\nThree.\n:::\n");
        assert_eq!(two.matches("<div class=\"notice-board\">").count(), 2, "{two}");
        assert_eq!(two.matches("</div>").count(), 2);
        assert!(two.contains("</aside>\n<aside class=\"notice\">\n<p>Two.</p>"));
        let plain = without_cards(md);
        assert!(!plain.contains(":::") && plain.contains("**Corridors.**") && plain.contains("After."));
        assert_eq!(to_html_with_cards("No cards here."), to_html("No cards here."));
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
