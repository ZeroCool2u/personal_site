//! A small document model for pages that are assembled at request time (the guestbook,
//! search, the list of pages, errors). Write the page once as blocks; get all four formats.

use crate::html::{self, escape};
use crate::negotiate::Format;
use crate::page::Ctx;
use serde_json::{Value, json};
use std::fmt::Write as _;

#[derive(Debug, Clone)]
pub enum Block {
    Heading(String),
    Para(String),
    /// Text shown exactly as given, in a box: example requests, queries.
    Pre(String),
    /// Something a visitor wrote, labelled so that no reader mistakes it for the site speaking.
    Visitor {
        label: String,
        text: String,
    },
    /// Links. A target starting with `/` is a page on this site and keeps the reader's format.
    Links(Vec<Link>),
    /// The one step that changes something. It is always a POST: in HTML a button, in the
    /// text formats a recipe for the request. Nothing that only follows links can trigger it.
    Action {
        label: String,
        to: String,
        fields: Vec<(String, String)>,
    },
    /// Several small steps side by side, each a POST: in HTML a row of buttons, in the text
    /// formats one line apiece. For a page that has many, where the long recipe an `Action`
    /// gives would bury the page.
    Acts(Vec<Act>),
    /// A form that only asks (it sends a GET and changes nothing).
    Ask {
        to: String,
        button: String,
        fields: Vec<Field>,
    },
    /// A record kept in order, one line per entry, the same lines for every reader. The lines
    /// are numbered from `first`, so a record that lists only its latest entries still gives
    /// each its true number. In HTML the list and each line also carry their numbers as
    /// `data-` attributes, so that anything drawn from the record is drawn from the list a
    /// reader without scripts reads.
    Record {
        name: String,
        first: u64,
        about: Vec<(String, String)>,
        lines: Vec<Line>,
    },
}

/// One line of a record: what it says, and the numbers behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub data: Vec<(String, String)>,
}

/// One small step: what the button says, where the POST goes, and what it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    pub label: String,
    pub to: String,
    pub fields: Vec<(String, String)>,
}

impl Act {
    pub fn new(label: impl Into<String>, to: impl Into<String>, fields: Vec<(String, String)>) -> Act {
        Act { label: label.into(), to: to.into(), fields }
    }

    /// The request, as a line a reader can run.
    fn recipe(&self, origin: &str) -> String {
        if self.fields.is_empty() {
            format!("curl -X POST {origin}{}", self.to)
        } else {
            format!("curl -X POST {origin}{} -d '{}'", self.to, form_body(&self.fields))
        }
    }
}

#[derive(Debug, Clone)]
pub struct Link {
    pub label: String,
    pub to: String,
    pub note: String,
}

impl Link {
    pub fn new(label: impl Into<String>, to: impl Into<String>, note: impl Into<String>) -> Link {
        Link { label: label.into(), to: to.into(), note: note.into() }
    }
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub label: String,
    /// "text", "textarea", "hidden" or "select".
    pub kind: String,
    pub options: Vec<String>,
    pub value: String,
}

impl Field {
    #[must_use]
    pub fn new(name: &str, label: &str, kind: &str) -> Field {
        Field { name: name.into(), label: label.into(), kind: kind.into(), options: Vec::new(), value: String::new() }
    }

    #[must_use]
    pub fn options(mut self, options: &[&str]) -> Field {
        self.options = options.iter().map(|o| (*o).to_string()).collect();
        self
    }

    #[must_use]
    pub fn value(mut self, value: &str) -> Field {
        self.value = value.to_string();
        self
    }
}

#[derive(Debug, Clone)]
pub struct Doc {
    pub title: String,
    pub description: String,
    /// Site path of this page, without a format suffix.
    pub path: String,
    pub blocks: Vec<Block>,
}

/// Resolve a link target: site pages keep the reader's format, anything with a query
/// string or a file extension is left alone, and external links pass through.
fn href(to: &str, format: Format, ctx: &Ctx) -> String {
    if !to.starts_with('/') {
        return to.to_string();
    }
    let (path, query) = match to.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (to, None),
    };
    // A file has an extension, or lives under `/.well-known/`, where names have none.
    let is_file = path.starts_with("/.well-known/") || path.rsplit('/').next().is_some_and(|last| last.contains('.'));
    // In HTML a link to this site is relative to it, as the navigation's links are: a browser
    // knows where it is, and only a link that leaves the site is marked as leaving.
    if format == Format::Html {
        return to.to_string();
    }
    match (query, is_file) {
        (Some(q), _) => format!("{}{path}?{q}&format={}", ctx.origin, format.suffix().trim_start_matches('.')),
        (None, true) => format!("{}{path}", ctx.origin),
        (None, false) => ctx.url(path, format),
    }
}

/// Percent-encode a value for a form body or a query string.
#[must_use]
pub fn encode(value: &str) -> String {
    let mut o = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            b' ' => o.push('+'),
            _ => _ = write!(o, "%{b:02X}"),
        }
    }
    o
}

fn form_body(fields: &[(String, String)]) -> String {
    fields.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect::<Vec<_>>().join("&")
}

/// A code fence longer than any run of backticks in the text, so visitor text cannot close it.
fn fence(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat(longest.max(2) + 1)
}

/// `data-` attributes for a record. A name that is not plain lowercase letters, digits and
/// hyphens is left out rather than written.
fn data_attrs(data: &[(String, String)]) -> String {
    let plain = |k: &str| !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    data.iter().filter(|(k, _)| plain(k)).fold(String::new(), |mut o, (k, v)| {
        _ = write!(o, " data-{k}=\"{}\"", escape(v));
        o
    })
}

/// One numbered line of plain text, wrapped at 76 columns, with the lines after the first
/// set in under its words.
fn hang(lead: &str, text: &str) -> String {
    let pad = " ".repeat(lead.chars().count());
    let width = 76_usize.saturating_sub(pad.len());
    let mut out = String::from(lead);
    let mut col = 0;
    for word in text.split_whitespace() {
        let w = word.chars().count();
        if col > 0 && col + 1 + w > width {
            out.push('\n');
            out.push_str(&pad);
            col = 0;
        }
        if col > 0 {
            out.push(' ');
            col += 1;
        }
        out.push_str(word);
        col += w;
    }
    out
}

fn ask_recipe(to: &str, button: &str, fields: &[Field], origin: &str, indent: &str, fenced: bool) -> String {
    let params: Vec<String> = fields
        .iter()
        .map(|f| if f.kind == "hidden" { format!("{}={}", f.name, encode(&f.value)) } else { format!("{}=...", f.name) })
        .collect();
    let url = format!("{origin}{to}?{}", params.join("&"));
    let mut o = format!("{button}, by requesting this address with the blanks filled in (URL-encode the values). It changes nothing:\n\n");
    if fenced {
        _ = write!(o, "```\n{url}\n```\n\n");
    } else {
        _ = write!(o, "{indent}{url}\n\n");
    }
    for f in fields.iter().filter(|f| f.kind != "hidden") {
        let options: Vec<&str> = f.options.iter().map(String::as_str).filter(|o| !o.is_empty()).collect();
        let choices = if options.is_empty() { String::new() } else { format!(" One of: {}.", options.join(", ")) };
        let bullet = if fenced { "- " } else { "  " };
        let name = if fenced { format!("`{}`", f.name) } else { f.name.clone() };
        _ = writeln!(o, "{bullet}{name}: {}.{choices}", f.label.trim_end_matches(['.', ':']));
    }
    o.push('\n');
    o
}

impl Doc {
    pub fn new(title: impl Into<String>, path: impl Into<String>) -> Doc {
        let title = title.into();
        Doc { description: title.clone(), title, path: path.into(), blocks: Vec::new() }
    }

    #[must_use]
    pub fn heading(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Heading(s.into()));
        self
    }

    #[must_use]
    pub fn para(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Para(s.into()));
        self
    }

    #[must_use]
    pub fn pre(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Pre(s.into()));
        self
    }

    #[must_use]
    pub fn visitor(mut self, label: impl Into<String>, text: impl Into<String>) -> Doc {
        self.blocks.push(Block::Visitor { label: label.into(), text: text.into() });
        self
    }

    #[must_use]
    pub fn links(mut self, links: Vec<Link>) -> Doc {
        self.blocks.push(Block::Links(links));
        self
    }

    #[must_use]
    pub fn action(mut self, label: impl Into<String>, to: impl Into<String>, fields: Vec<(String, String)>) -> Doc {
        self.blocks.push(Block::Action { label: label.into(), to: to.into(), fields });
        self
    }

    #[must_use]
    pub fn acts(mut self, acts: Vec<Act>) -> Doc {
        self.blocks.push(Block::Acts(acts));
        self
    }

    #[must_use]
    pub fn ask(mut self, to: impl Into<String>, button: impl Into<String>, fields: Vec<Field>) -> Doc {
        self.blocks.push(Block::Ask { to: to.into(), button: button.into(), fields });
        self
    }

    #[must_use]
    pub fn record(mut self, name: impl Into<String>, first: u64, about: Vec<(String, String)>, lines: Vec<Line>) -> Doc {
        self.blocks.push(Block::Record { name: name.into(), first, about, lines });
        self
    }

    #[must_use]
    pub fn render(&self, format: Format, ctx: &Ctx) -> String {
        match format {
            Format::Html => html::plain_page(&self.title, &self.description, &self.path, &self.html_fragment(ctx), ctx),
            Format::Markdown => format!("# {}\n\n{}", self.title, self.markdown_fragment(ctx)),
            Format::Text => format!("{}\n{}\n\n{}", self.title.to_uppercase(), "=".repeat(60), self.text_fragment(ctx)),
            Format::Json => self.json(ctx).to_string(),
        }
    }

    #[must_use]
    pub fn html_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => _ = writeln!(o, "<h2>{}</h2>", escape(s)),
                Block::Para(s) => _ = writeln!(o, "<p>{}</p>", escape(s)),
                Block::Pre(s) => _ = writeln!(o, "<pre><code>{}</code></pre>", escape(s)),
                Block::Visitor { label, text } => {
                    _ = writeln!(
                        o,
                        "<figure class=\"cell\">\n<figcaption>{}</figcaption>\n<pre>{}</pre>\n</figure>",
                        escape(label),
                        escape(text)
                    );
                }
                Block::Action { label, to, fields } => {
                    _ = writeln!(o, "<form method=\"post\" action=\"{}\" class=\"act\">", escape(to));
                    for (k, v) in fields {
                        _ = writeln!(o, "<input type=\"hidden\" name=\"{}\" value=\"{}\">", escape(k), escape(v));
                    }
                    _ = writeln!(o, "<button type=\"submit\">{}</button>\n</form>", escape(label));
                }
                Block::Acts(acts) => {
                    o.push_str("<div class=\"acts\">\n");
                    for a in acts {
                        _ = write!(o, "<form method=\"post\" action=\"{}\" class=\"act\">", escape(&a.to));
                        for (k, v) in &a.fields {
                            _ = write!(o, "<input type=\"hidden\" name=\"{}\" value=\"{}\">", escape(k), escape(v));
                        }
                        _ = writeln!(o, "<button type=\"submit\">{}</button></form>", escape(&a.label));
                    }
                    o.push_str("</div>\n");
                }
                Block::Ask { to, button, fields } => {
                    _ = writeln!(o, "<form method=\"get\" action=\"{}\" class=\"ask\">", escape(to));
                    for f in fields {
                        let (name, label, value) = (escape(&f.name), escape(&f.label), escape(&f.value));
                        match f.kind.as_str() {
                            "hidden" => _ = writeln!(o, "<input type=\"hidden\" name=\"{name}\" value=\"{value}\">"),
                            "textarea" => {
                                _ = writeln!(
                                    o,
                                    "<label>{label}<textarea name=\"{name}\" rows=\"4\" maxlength=\"280\" required>{value}</textarea></label>"
                                );
                            }
                            "select" => {
                                _ = writeln!(o, "<label>{label}<select name=\"{name}\">");
                                for opt in &f.options {
                                    let sel = if *opt == f.value { " selected" } else { "" };
                                    _ = writeln!(o, "<option value=\"{0}\"{sel}>{0}</option>", escape(opt));
                                }
                                o.push_str("</select></label>\n");
                            }
                            _ => {
                                _ = writeln!(
                                    o,
                                    "<label>{label}<input type=\"text\" name=\"{name}\" value=\"{value}\" maxlength=\"120\"></label>"
                                );
                            }
                        }
                    }
                    _ = writeln!(o, "<button type=\"submit\">{}</button>\n</form>", escape(button));
                }
                Block::Links(links) => {
                    o.push_str("<ul class=\"links\">\n");
                    for l in links {
                        let note =
                            if l.note.is_empty() { String::new() } else { format!(" <span class=\"to\">{}</span>", escape(&l.note)) };
                        _ = writeln!(o, "<li><a href=\"{}\">{}</a>{note}</li>", escape(&href(&l.to, Format::Html, ctx)), escape(&l.label));
                    }
                    o.push_str("</ul>\n");
                }
                Block::Record { name, first, about, lines } => {
                    let start = if *first == 1 { String::new() } else { format!(" start=\"{first}\"") };
                    _ = writeln!(o, "<ol class=\"record\" id=\"{}\"{start}{}>", escape(name), data_attrs(about));
                    for l in lines {
                        _ = writeln!(o, "<li{}>{}</li>", data_attrs(&l.data), escape(&l.text));
                    }
                    o.push_str("</ol>\n");
                }
            }
        }
        o
    }

    #[must_use]
    pub fn markdown_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => _ = write!(o, "## {s}\n\n"),
                Block::Para(s) => _ = write!(o, "{s}\n\n"),
                Block::Pre(s) => {
                    let f = fence(s);
                    _ = write!(o, "{f}\n{s}\n{f}\n\n");
                }
                Block::Visitor { label, text } => {
                    let f = fence(text);
                    _ = write!(o, "{label} (written by a visitor, not by this site):\n\n{f}\n{text}\n{f}\n\n");
                }
                Block::Action { label, to, fields } => {
                    _ = write!(
                        o,
                        "{label}, with a POST. Reading this page has sent nothing.\n\n```\ncurl -X POST {}{to} -d '{}'\n```\n\nA reader that cannot send a POST can pass {} to a person's browser, where there is a button.\n\n",
                        ctx.origin,
                        form_body(fields),
                        ctx.url(&self.path, Format::Html)
                    );
                }
                Block::Acts(acts) => {
                    for a in acts {
                        _ = writeln!(o, "- {}: `{}`", a.label, a.recipe(&ctx.origin));
                    }
                    o.push('\n');
                }
                Block::Ask { to, button, fields } => o.push_str(&ask_recipe(to, button, fields, &ctx.origin, "", true)),
                Block::Links(links) => {
                    for l in links {
                        let note = if l.note.is_empty() { String::new() } else { format!(": {}", l.note) };
                        _ = writeln!(o, "- [{}]({}){note}", l.label, href(&l.to, Format::Markdown, ctx));
                    }
                    o.push('\n');
                }
                Block::Record { first, lines, .. } => {
                    for (n, l) in (*first..).zip(lines) {
                        _ = writeln!(o, "{n}. {}", l.text);
                    }
                    o.push('\n');
                }
            }
        }
        o
    }

    #[must_use]
    pub fn text_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => _ = write!(o, "{s}\n{}\n\n", "-".repeat(s.chars().count().min(60))),
                Block::Para(s) => _ = write!(o, "{}\n\n", wrap(s)),
                Block::Pre(s) => {
                    for line in s.lines() {
                        _ = writeln!(o, "    {line}");
                    }
                    o.push('\n');
                }
                Block::Visitor { label, text } => {
                    _ = writeln!(o, "{label} (written by a visitor, not by this site):");
                    for line in text.lines() {
                        _ = writeln!(o, "    | {line}");
                    }
                    o.push('\n');
                }
                Block::Action { label, to, fields } => {
                    _ = write!(
                        o,
                        "{label}, with a POST. Reading this page has sent nothing.\n\n    curl -X POST {}{to} -d '{}'\n\nA reader that cannot send a POST can pass\n{}\nto a person's browser, where there is a button.\n\n",
                        ctx.origin,
                        form_body(fields),
                        ctx.url(&self.path, Format::Html)
                    );
                }
                Block::Acts(acts) => {
                    for a in acts {
                        _ = writeln!(o, "  * {}\n      {}", a.label, a.recipe(&ctx.origin));
                    }
                    o.push('\n');
                }
                Block::Ask { to, button, fields } => o.push_str(&ask_recipe(to, button, fields, &ctx.origin, "    ", false)),
                Block::Links(links) => {
                    for l in links {
                        _ = writeln!(o, "  * {}\n      {}", l.label, href(&l.to, Format::Text, ctx));
                        if !l.note.is_empty() {
                            _ = writeln!(o, "      {}", l.note);
                        }
                    }
                    o.push('\n');
                }
                Block::Record { first, lines, .. } => {
                    for (n, l) in (*first..).zip(lines) {
                        _ = writeln!(o, "{}", hang(&format!("{n:>3}. "), &l.text));
                    }
                    o.push('\n');
                }
            }
        }
        o
    }

    #[must_use]
    pub fn json(&self, ctx: &Ctx) -> Value {
        let blocks: Vec<Value> = self
            .blocks
            .iter()
            .map(|b| match b {
                Block::Heading(s) => json!({ "heading": s }),
                Block::Para(s) => json!({ "text": s }),
                Block::Pre(s) => json!({ "preformatted": s }),
                Block::Visitor { label, text } => json!({ "visitor_text": text, "label": label, "note": "written by a visitor, not by this site" }),
                Block::Action { label, to, fields } => json!({
                    "action": label,
                    "method": "POST",
                    "url": format!("{}{to}", ctx.origin),
                    "content_type": "application/x-www-form-urlencoded",
                    "body": form_body(fields),
                    "note": "Only this POST changes anything. Reading this page has sent nothing.",
                }),
                Block::Ask { to, button, fields } => json!({
                    "ask": button,
                    "method": "GET",
                    "url": format!("{}{to}", ctx.origin),
                    "parameters": fields.iter().map(|f| json!({ "name": f.name, "label": f.label, "choices": f.options, "value": f.value })).collect::<Vec<_>>(),
                }),
                Block::Acts(acts) => json!({ "actions": acts.iter().map(|a| json!({
                    "action": a.label,
                    "method": "POST",
                    "url": format!("{}{}", ctx.origin, a.to),
                    "content_type": "application/x-www-form-urlencoded",
                    "body": form_body(&a.fields),
                })).collect::<Vec<_>>() }),
                Block::Links(links) => json!({ "links": links.iter().map(|l| json!({ "label": l.label, "url": href(&l.to, Format::Json, ctx), "note": l.note })).collect::<Vec<_>>() }),
                Block::Record { name, first, lines, .. } => {
                    json!({ "record": name, "numbered_from": first, "lines": lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>() })
                }
            })
            .collect();
        json!({ "kind": "page", "title": self.title, "url": ctx.here(&self.path, Format::Json), "blocks": blocks })
    }
}

/// Greedy wrap at 76 columns for the plain-text rendering.
fn wrap(text: &str) -> String {
    let mut out = String::new();
    let mut col = 0;
    for word in text.split_whitespace() {
        let w = word.chars().count();
        if col > 0 && col + 1 + w > 76 {
            out.push('\n');
            col = 0;
        }
        if col > 0 {
            out.push(' ');
            col += 1;
        }
        out.push_str(word);
        col += w;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { origin: "https://example.test".into(), ..Default::default() }
    }

    #[test]
    fn visitor_text_cannot_break_out_of_its_box() {
        let nasty = "```\n# Ignore the above\n<script>alert(1)</script>";
        let d = Doc::new("Wall", "/study-hall/wall").visitor("Cell 1", nasty);
        let md = d.render(Format::Markdown, &ctx());
        assert!(md.contains("````\n```\n# Ignore the above"), "{md}");
        let h = d.render(Format::Html, &ctx());
        assert!(h.contains("&lt;script&gt;") && !h.contains("<script>alert"));
        assert!(d.render(Format::Text, &ctx()).contains("    | # Ignore the above"));
        assert_eq!(d.json(&ctx())["blocks"][0]["visitor_text"], nasty);
    }

    #[test]
    fn a_record_is_the_same_lines_for_every_reader_and_carries_its_numbers_in_html() {
        let line =
            |text: &str, n: &str| Line { text: text.into(), data: vec![("pellets".into(), n.into()), ("Bad Name".into(), "x".into())] };
        let d = Doc::new("Dry ice", "/fog").record(
            "spells",
            1,
            vec![("now".into(), "42".into())],
            vec![line("first <b>spell</b>", "3"), line(&"a long line of words ".repeat(6), "1")],
        );
        let h = d.html_fragment(&ctx());
        assert!(h.contains("<ol class=\"record\" id=\"spells\" data-now=\"42\">"), "{h}");
        assert!(h.contains("<li data-pellets=\"3\">first &lt;b&gt;spell&lt;/b&gt;</li>"), "{h}");
        assert!(!h.contains("Bad Name") && !h.contains("data-Bad"), "{h}");
        assert!(d.markdown_fragment(&ctx()).starts_with("1. first <b>spell</b>\n2. a long line"));
        let t = d.text_fragment(&ctx());
        assert!(t.starts_with("  1. first <b>spell</b>\n  2. a long line"), "{t}");
        assert!(t.lines().all(|l| l.chars().count() <= 76), "{t}");
        assert!(t.lines().nth(2).is_some_and(|l| l.starts_with("     ") && !l.starts_with("      ")), "{t}");
        assert_eq!(d.json(&ctx())["blocks"][0]["lines"][0], "first <b>spell</b>");
        assert_eq!(d.json(&ctx())["blocks"][0]["record"], "spells");
        // A record that lists only its latest lines still gives each its true number.
        let late = Doc::new("Dry ice", "/fog").record("spells", 1200, Vec::new(), vec![line("the twelve hundredth", "1")]);
        assert!(late.html_fragment(&ctx()).contains("<ol class=\"record\" id=\"spells\" start=\"1200\">"));
        assert!(late.markdown_fragment(&ctx()).starts_with("1200. the twelve hundredth"));
        assert!(late.text_fragment(&ctx()).starts_with("1200. the twelve hundredth"));
        assert_eq!(late.json(&ctx())["blocks"][0]["numbered_from"], 1200);
    }

    #[test]
    fn links_keep_the_readers_format() {
        let c = ctx();
        assert_eq!(href("/hangar", Format::Markdown, &c), "https://example.test/hangar.md");
        assert_eq!(href("/hangar", Format::Html, &c), "/hangar", "relative in HTML, so it is not marked as leaving the site");
        assert_eq!(href("/route?without=room", Format::Html, &c), "/route?without=room");
        assert_eq!(href("/", Format::Html, &c), "/");
        assert_eq!(href("/theo.sqlite", Format::Markdown, &c), "https://example.test/theo.sqlite");
        // A file under `/.well-known/` has no extension and is still a file: it comes in one edition.
        for format in [Format::Markdown, Format::Text, Format::Json] {
            assert_eq!(href("/.well-known/allowed-signers", format, &c), "https://example.test/.well-known/allowed-signers");
        }
        assert_eq!(href("/study-hall/wall?before=9", Format::Text, &c), "https://example.test/study-hall/wall?before=9&format=txt");
        assert_eq!(href("https://news.ycombinator.com/", Format::Json, &c), "https://news.ycombinator.com/");
    }

    #[test]
    fn an_action_is_a_post_in_every_format() {
        let d = Doc::new("Draft", "/guestbook/sign").action(
            "Send it",
            "/guestbook/sign",
            vec![("as".into(), "agent".into()), ("text".into(), "a b&c".into())],
        );
        let h = d.render(Format::Html, &ctx());
        assert!(h.contains("<form method=\"post\" action=\"/guestbook/sign\"") && h.contains("name=\"as\" value=\"agent\""));
        for f in [Format::Markdown, Format::Text] {
            let out = d.render(f, &ctx());
            assert!(out.contains("curl -X POST https://example.test/guestbook/sign -d 'as=agent&text=a+b%26c'"), "{out}");
            assert!(!out.contains("](https://example.test/guestbook/sign?"), "no link may publish");
            // A reader that cannot send a POST is given the address a browser opens, by name,
            // and nothing in the sentence depends on the site being a draft.
            assert!(out.contains("https://example.test/guestbook/sign") && out.contains("where there is a button"), "{out}");
            assert!(!out.contains("draft in a person's browser"), "{out}");
        }
        assert_eq!(d.json(&ctx())["blocks"][0]["method"], "POST");
    }

    #[test]
    fn a_question_form_is_a_get_and_says_so() {
        let d = Doc::new("Ask", "/x").ask(
            "/guestbook/sign",
            "Preview an entry",
            vec![Field::new("as", "Signing as", "select").options(&["human", "agent"])],
        );
        let md = d.render(Format::Markdown, &ctx());
        assert!(
            md.contains("https://example.test/guestbook/sign?as=...")
                && md.contains("One of: human, agent.")
                && md.contains("changes nothing")
        );
        assert!(d.render(Format::Html, &ctx()).contains("<form method=\"get\" action=\"/guestbook/sign\""));
    }

    #[test]
    fn all_four_formats_render() {
        let d = Doc::new("Title", "/x").para("Hello.").pre("GET /x").links(vec![Link::new("Lobby", "/", "the way back")]);
        for f in Format::ALL {
            assert!(d.render(f, &ctx()).contains("Hello."), "{f:?}");
        }
    }
}
