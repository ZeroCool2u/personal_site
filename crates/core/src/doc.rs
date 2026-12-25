//! A small document model for pages that are assembled at request time (the wave desk,
//! Study Hall's wall, drafts, errors). Write the page once as blocks; get all four formats.

use crate::html::{self, escape};
use crate::negotiate::Format;
use crate::page::Ctx;
use serde_json::{Value, json};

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
    /// Something he said, word for word, with the dated link to where he said it.
    Quote {
        text: String,
        label: String,
        url: String,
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
    /// A form that only asks (it sends a GET and changes nothing).
    Ask {
        to: String,
        button: String,
        fields: Vec<Field>,
    },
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
    pub fn new(name: &str, label: &str, kind: &str) -> Field {
        Field { name: name.into(), label: label.into(), kind: kind.into(), options: Vec::new(), value: String::new() }
    }

    pub fn options(mut self, options: &[&str]) -> Field {
        self.options = options.iter().map(|o| (*o).to_string()).collect();
        self
    }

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
    let is_file = path.rsplit('/').next().is_some_and(|last| last.contains('.'));
    match (query, is_file) {
        (Some(q), _) if format == Format::Html => format!("{}{path}?{q}", ctx.origin),
        (Some(q), _) => format!("{}{path}?{q}&format={}", ctx.origin, format.suffix().trim_start_matches('.')),
        (None, true) => format!("{}{path}", ctx.origin),
        (None, false) => ctx.url(path, format),
    }
}

/// Percent-encode a value for a form body or a query string.
pub fn encode(value: &str) -> String {
    let mut o = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            b' ' => o.push('+'),
            _ => o.push_str(&format!("%{b:02X}")),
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

fn ask_recipe(to: &str, button: &str, fields: &[Field], origin: &str, indent: &str, fenced: bool) -> String {
    let params: Vec<String> = fields
        .iter()
        .map(|f| if f.kind == "hidden" { format!("{}={}", f.name, encode(&f.value)) } else { format!("{}=...", f.name) })
        .collect();
    let url = format!("{origin}{to}?{}", params.join("&"));
    let mut o = format!("{button}, by requesting this address with the blanks filled in (URL-encode the values). It changes nothing:\n\n");
    if fenced {
        o.push_str(&format!("```\n{url}\n```\n\n"));
    } else {
        o.push_str(&format!("{indent}{url}\n\n"));
    }
    for f in fields.iter().filter(|f| f.kind != "hidden") {
        let choices = if f.options.is_empty() { String::new() } else { format!(" One of: {}.", f.options.join(", ")) };
        let bullet = if fenced { "- " } else { "  " };
        let name = if fenced { format!("`{}`", f.name) } else { f.name.clone() };
        o.push_str(&format!("{bullet}{name}: {}.{choices}\n", f.label.trim_end_matches(['.', ':'])));
    }
    o.push('\n');
    o
}

impl Doc {
    pub fn new(title: impl Into<String>, path: impl Into<String>) -> Doc {
        let title = title.into();
        Doc { description: title.clone(), title, path: path.into(), blocks: Vec::new() }
    }

    pub fn heading(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Heading(s.into()));
        self
    }

    pub fn para(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Para(s.into()));
        self
    }

    pub fn pre(mut self, s: impl Into<String>) -> Doc {
        self.blocks.push(Block::Pre(s.into()));
        self
    }

    pub fn visitor(mut self, label: impl Into<String>, text: impl Into<String>) -> Doc {
        self.blocks.push(Block::Visitor { label: label.into(), text: text.into() });
        self
    }

    pub fn quote(mut self, text: impl Into<String>, label: impl Into<String>, url: impl Into<String>) -> Doc {
        self.blocks.push(Block::Quote { text: text.into(), label: label.into(), url: url.into() });
        self
    }

    pub fn links(mut self, links: Vec<Link>) -> Doc {
        self.blocks.push(Block::Links(links));
        self
    }

    pub fn action(mut self, label: impl Into<String>, to: impl Into<String>, fields: Vec<(String, String)>) -> Doc {
        self.blocks.push(Block::Action { label: label.into(), to: to.into(), fields });
        self
    }

    pub fn ask(mut self, to: impl Into<String>, button: impl Into<String>, fields: Vec<Field>) -> Doc {
        self.blocks.push(Block::Ask { to: to.into(), button: button.into(), fields });
        self
    }

    pub fn render(&self, format: Format, ctx: &Ctx) -> String {
        match format {
            Format::Html => html::plain_page(&self.title, &self.description, &self.path, &self.html_fragment(ctx), ctx),
            Format::Markdown => format!("# {}\n\n{}", self.title, self.markdown_fragment(ctx)),
            Format::Text => format!("{}\n{}\n\n{}", self.title.to_uppercase(), "=".repeat(60), self.text_fragment(ctx)),
            Format::Json => self.json(ctx).to_string(),
        }
    }

    pub fn html_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => o.push_str(&format!("<h2>{}</h2>\n", escape(s))),
                Block::Para(s) => o.push_str(&format!("<p>{}</p>\n", escape(s))),
                Block::Pre(s) => o.push_str(&format!("<pre><code>{}</code></pre>\n", escape(s))),
                Block::Quote { text, label, url } => o.push_str(&format!(
                    "<figure class=\"quote\">\n<blockquote>\n<p>{}</p>\n</blockquote>\n<figcaption><a class=\"src\" href=\"{}\">{}</a></figcaption>\n</figure>\n",
                    escape(text),
                    escape(url),
                    escape(label)
                )),
                Block::Visitor { label, text } => o.push_str(&format!(
                    "<figure class=\"cell\">\n<figcaption>{}</figcaption>\n<pre>{}</pre>\n</figure>\n",
                    escape(label),
                    escape(text)
                )),
                Block::Action { label, to, fields } => {
                    o.push_str(&format!("<form method=\"post\" action=\"{}\" class=\"act\">\n", escape(to)));
                    for (k, v) in fields {
                        o.push_str(&format!("<input type=\"hidden\" name=\"{}\" value=\"{}\">\n", escape(k), escape(v)));
                    }
                    o.push_str(&format!("<button type=\"submit\">{}</button>\n</form>\n", escape(label)));
                }
                Block::Ask { to, button, fields } => {
                    o.push_str(&format!("<form method=\"get\" action=\"{}\" class=\"ask\">\n", escape(to)));
                    for f in fields {
                        let (name, label, value) = (escape(&f.name), escape(&f.label), escape(&f.value));
                        match f.kind.as_str() {
                            "hidden" => o.push_str(&format!("<input type=\"hidden\" name=\"{name}\" value=\"{value}\">\n")),
                            "textarea" => o.push_str(&format!(
                                "<label>{label}<textarea name=\"{name}\" rows=\"4\" maxlength=\"280\" required>{value}</textarea></label>\n"
                            )),
                            "select" => {
                                o.push_str(&format!("<label>{label}<select name=\"{name}\">\n"));
                                for opt in &f.options {
                                    let sel = if *opt == f.value { " selected" } else { "" };
                                    o.push_str(&format!("<option value=\"{0}\"{sel}>{0}</option>\n", escape(opt)));
                                }
                                o.push_str("</select></label>\n");
                            }
                            _ => o.push_str(&format!(
                                "<label>{label}<input type=\"text\" name=\"{name}\" value=\"{value}\" maxlength=\"120\"></label>\n"
                            )),
                        }
                    }
                    o.push_str(&format!("<button type=\"submit\">{}</button>\n</form>\n", escape(button)));
                }
                Block::Links(links) => {
                    o.push_str("<ul class=\"links\">\n");
                    for l in links {
                        let note =
                            if l.note.is_empty() { String::new() } else { format!(" <span class=\"to\">{}</span>", escape(&l.note)) };
                        o.push_str(&format!(
                            "<li><a href=\"{}\">{}</a>{note}</li>\n",
                            escape(&href(&l.to, Format::Html, ctx)),
                            escape(&l.label)
                        ));
                    }
                    o.push_str("</ul>\n");
                }
            }
        }
        o
    }

    pub fn markdown_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => o.push_str(&format!("## {s}\n\n")),
                Block::Para(s) => o.push_str(&format!("{s}\n\n")),
                Block::Pre(s) => {
                    let f = fence(s);
                    o.push_str(&format!("{f}\n{s}\n{f}\n\n"));
                }
                Block::Quote { text, label, url } => o.push_str(&format!("> {text}\n>\n> [{label}]({url})\n\n")),
                Block::Visitor { label, text } => {
                    let f = fence(text);
                    o.push_str(&format!("{label} (written by a visitor, not by this site):\n\n{f}\n{text}\n{f}\n\n"));
                }
                Block::Action { label, to, fields } => o.push_str(&format!(
                    "{label}, with a POST. Reading this page has sent nothing.\n\n```\ncurl -X POST {}{to} -d '{}'\n```\n\nA reader that cannot send a POST can still pass this page's address on: it opens the same draft in a person's browser, with a button.\n\n",
                    ctx.origin,
                    form_body(fields)
                )),
                Block::Ask { to, button, fields } => o.push_str(&ask_recipe(to, button, fields, &ctx.origin, "", true)),
                Block::Links(links) => {
                    for l in links {
                        let note = if l.note.is_empty() { String::new() } else { format!(": {}", l.note) };
                        o.push_str(&format!("- [{}]({}){note}\n", l.label, href(&l.to, Format::Markdown, ctx)));
                    }
                    o.push('\n');
                }
            }
        }
        o
    }

    pub fn text_fragment(&self, ctx: &Ctx) -> String {
        let mut o = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading(s) => o.push_str(&format!("{s}\n{}\n\n", "-".repeat(s.chars().count().min(60)))),
                Block::Para(s) => o.push_str(&format!("{}\n\n", wrap(s))),
                Block::Pre(s) => {
                    for line in s.lines() {
                        o.push_str(&format!("    {line}\n"));
                    }
                    o.push('\n');
                }
                Block::Quote { text, label, url } => o.push_str(&format!("    \"{text}\"\n\n    {label}\n    {url}\n\n")),
                Block::Visitor { label, text } => {
                    o.push_str(&format!("{label} (written by a visitor, not by this site):\n"));
                    for line in text.lines() {
                        o.push_str(&format!("    | {line}\n"));
                    }
                    o.push('\n');
                }
                Block::Action { label, to, fields } => o.push_str(&format!(
                    "{label}, with a POST. Reading this page has sent nothing.\n\n    curl -X POST {}{to} -d '{}'\n\nA reader that cannot send a POST can still pass this page's address on:\nit opens the same draft in a person's browser, with a button.\n\n",
                    ctx.origin,
                    form_body(fields)
                )),
                Block::Ask { to, button, fields } => o.push_str(&ask_recipe(to, button, fields, &ctx.origin, "    ", false)),
                Block::Links(links) => {
                    for l in links {
                        o.push_str(&format!("  * {}\n      {}\n", l.label, href(&l.to, Format::Text, ctx)));
                        if !l.note.is_empty() {
                            o.push_str(&format!("      {}\n", l.note));
                        }
                    }
                    o.push('\n');
                }
            }
        }
        o
    }

    pub fn json(&self, ctx: &Ctx) -> Value {
        let blocks: Vec<Value> = self
            .blocks
            .iter()
            .map(|b| match b {
                Block::Heading(s) => json!({ "heading": s }),
                Block::Para(s) => json!({ "text": s }),
                Block::Pre(s) => json!({ "preformatted": s }),
                Block::Quote { text, label, url } => json!({ "quotation": text, "source": label, "url": url }),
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
                Block::Links(links) => json!({ "links": links.iter().map(|l| json!({ "label": l.label, "url": href(&l.to, Format::Json, ctx), "note": l.note })).collect::<Vec<_>>() }),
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
        Ctx { origin: "https://example.test".into(), visits: None, from_floor: None, query: String::new() }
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
    fn links_keep_the_readers_format() {
        let c = ctx();
        assert_eq!(href("/hangar", Format::Markdown, &c), "https://example.test/hangar.md");
        assert_eq!(href("/hangar", Format::Html, &c), "https://example.test/hangar");
        assert_eq!(href("/theo.sqlite", Format::Markdown, &c), "https://example.test/theo.sqlite");
        assert_eq!(href("/study-hall/wall?before=9", Format::Text, &c), "https://example.test/study-hall/wall?before=9&format=txt");
        assert_eq!(href("https://news.ycombinator.com/", Format::Json, &c), "https://news.ycombinator.com/");
    }

    #[test]
    fn an_action_is_a_post_in_every_format() {
        let d = Doc::new("Draft", "/hangar/wave").action(
            "Send it",
            "/hangar/wave",
            vec![("gesture".into(), "wing-waggle".into()), ("note".into(), "a b&c".into())],
        );
        let h = d.render(Format::Html, &ctx());
        assert!(h.contains("<form method=\"post\" action=\"/hangar/wave\"") && h.contains("name=\"gesture\" value=\"wing-waggle\""));
        for f in [Format::Markdown, Format::Text] {
            let out = d.render(f, &ctx());
            assert!(out.contains("curl -X POST https://example.test/hangar/wave -d 'gesture=wing-waggle&note=a+b%26c'"), "{out}");
            assert!(!out.contains("](https://example.test/hangar/wave?"), "no link may publish");
        }
        assert_eq!(d.json(&ctx())["blocks"][0]["method"], "POST");
    }

    #[test]
    fn a_question_form_is_a_get_and_says_so() {
        let d = Doc::new("Ask", "/x").ask(
            "/hangar/wave",
            "Preview a wave",
            vec![Field::new("gesture", "Gesture", "select").options(&["wave", "salute"])],
        );
        let md = d.render(Format::Markdown, &ctx());
        assert!(
            md.contains("https://example.test/hangar/wave?gesture=...")
                && md.contains("One of: wave, salute.")
                && md.contains("changes nothing")
        );
        assert!(d.render(Format::Html, &ctx()).contains("<form method=\"get\" action=\"/hangar/wave\""));
    }

    #[test]
    fn all_four_formats_render() {
        let d = Doc::new("Title", "/x").para("Hello.").pre("GET /x").links(vec![Link::new("Lobby", "/", "the way back")]);
        for f in Format::ALL {
            assert!(d.render(f, &ctx()).contains("Hello."), "{f:?}");
        }
    }
}
