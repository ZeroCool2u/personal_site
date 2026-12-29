//! Read `content/` from disk into a rendered [`World`].

use crate::model::{Front, Item, List, Open, Page, Site, World};
use crate::render;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

#[derive(Debug)]
pub struct LoadError(pub String);

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

fn err<T>(msg: impl Into<String>) -> Result<T, LoadError> {
    Err(LoadError(msg.into()))
}

fn read(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|e| LoadError(format!("{}: {e}", path.display())))
}

fn sorted_files(dir: &Path, ext: &str) -> Result<Vec<std::path::PathBuf>, LoadError> {
    let mut files = Vec::new();
    if !dir.exists() {
        return Ok(files);
    }
    for entry in fs::read_dir(dir).map_err(|e| LoadError(format!("{}: {e}", dir.display())))? {
        let path = entry.map_err(|e| LoadError(e.to_string()))?.path();
        if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Split a `+++`-fenced TOML header from the Markdown below it.
#[must_use]
pub fn split_front(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("+++")?;
    let end = rest.find("\n+++")?;
    let front = &rest[..end];
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']);
    Some((front, body))
}

/// What stands in the text where a passage is waiting for its author. It survives rendering
/// untouched and is swapped for something readable in each format afterwards.
pub const WAITING: &str = "\u{27e6}waiting\u{27e7}";

/// A name as part of an address: "Shop class, 2027" gives "shop-class-2027".
#[must_use]
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// The address of the page a series gets: the list's id, then the series.
#[must_use]
pub fn series_id(list: &str, series: &str) -> String {
    format!("{list}-{}", slug(series))
}

/// One entry of a list as a Markdown list item.
fn item_markdown(list: &List, it: &Item, link_series: bool) -> String {
    let waiting = if it.unconfirmed { format!("{WAITING} ") } else { String::new() };
    let date = if list.dated && !it.date.is_empty() { format!("**{}** ", it.date) } else { String::new() };
    let name = match (it.name.is_empty(), it.url.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("[{}]({})", it.note, it.url),
        (false, true) => format!("**{}**", it.name),
        (false, false) => format!("[{}]({})", it.name, it.url),
    };
    let note = match (it.name.is_empty(), it.url.is_empty(), it.note.is_empty()) {
        (_, _, true) | (true, false, _) => String::new(),
        (true, true, false) => it.note.clone(),
        (false, _, false) => format!(": {}", it.note),
    };
    let mut out = format!("- {waiting}{date}");
    // A correction goes first and the entry stays as it was underneath.
    if !it.correction.is_empty() {
        let when = if it.corrected.is_empty() { String::new() } else { format!(", {}", it.corrected) };
        _ = write!(out, "**Correction{when}:** {}\n\n  As first written: ", it.correction);
    }
    _ = write!(out, "{name}{note}");
    if link_series && !it.series.is_empty() {
        _ = write!(out, " ([{}](/{}))", it.series, series_id(&list.id, &it.series));
    }
    out.push('\n');
    if !it.images.is_empty() {
        let pictures: Vec<String> = it.images.iter().map(|i| format!("![{}]({})", i.alt, i.src)).collect();
        _ = writeln!(out, "\n  {}", pictures.join("\n  "));
    }
    out
}

/// A list as Markdown: newest first when every entry is dated, otherwise as written.
/// `limit` keeps only the first few.
fn list_markdown(list: &List, limit: Option<usize>) -> String {
    let mut items: Vec<&Item> = list.items.iter().collect();
    if items.iter().all(|i| !i.date.is_empty()) {
        items.sort_by(|a, b| b.date.cmp(&a.date));
    }
    let mut out = String::new();
    for it in items.into_iter().take(limit.unwrap_or(usize::MAX)) {
        out.push_str(&item_markdown(list, it, true));
    }
    if out.is_empty() {
        out.push_str("Nothing here yet.\n");
    }
    out
}

/// A series as Markdown: the same entries in the order they happened.
fn series_markdown(list: &List, series: &str) -> String {
    let mut items: Vec<&Item> = list.items.iter().filter(|i| i.series == series).collect();
    items.sort_by(|a, b| a.date.cmp(&b.date));
    items.into_iter().map(|it| item_markdown(list, it, false)).collect()
}

/// Replace `{{list:id}}` with that list as Markdown. `{{live:name}}` is left for the Worker,
/// which fills it in when the page is requested.
fn expand(markdown: &str, lists: &[List], whence: &str) -> Result<String, LoadError> {
    let mut out = String::with_capacity(markdown.len());
    let mut rest = markdown;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return err(format!("{whence}: unterminated {{{{"));
        };
        let parts: Vec<&str> = after[..end].trim().split(':').collect();
        match parts.as_slice() {
            ["list", id] | ["list", id, _] | ["list", id, _, _] => {
                let Some(list) = lists.iter().find(|l| l.id == *id) else {
                    return err(format!("{whence}: no list named {id:?} in content/lists"));
                };
                let limit = match parts.get(2).map(|n| n.parse::<usize>()) {
                    None => None,
                    Some(Ok(n)) if n > 0 => Some(n),
                    Some(_) => return err(format!("{whence}: {{{{{}}}}} should name a number of entries", &after[..end])),
                };
                match parts.get(3) {
                    // With a heading, the whole section stays away until the list has something
                    // in it, and points at the rest once there is more than fits.
                    Some(heading) => {
                        if !list.items.is_empty() {
                            _ = write!(out, "## {heading}\n\n{}", list_markdown(list, limit));
                            // The section always points at the list's own page, so that page
                            // is never left without a way in.
                            _ = writeln!(
                                out,
                                "\n[{}](/{id}).",
                                if limit.is_some_and(|n| list.items.len() > n) {
                                    format!("All {} of them", list.items.len())
                                } else {
                                    "On a page of its own".to_string()
                                }
                            );
                        }
                    }
                    None => out.push_str(&list_markdown(list, limit)),
                }
            }
            ["live", _] => out.push_str(&rest[start..start + 2 + end + 2]),
            _ => return err(format!("{whence}: unknown marker {{{{{}}}}}", &after[..end])),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// How much of a waiting passage its line on the author's list shows.
const EXCERPT: usize = 72;

/// The start of a waiting passage, short enough for one line of a list. A passage that is
/// cut says so, so that nobody takes the cut for the end of the sentence.
fn excerpt(text: &str) -> String {
    if text.chars().count() <= EXCERPT {
        return text.to_string();
    }
    let cut: String = text.chars().take(EXCERPT - 1).collect();
    format!("{}…", cut.trim_end())
}

/// Find the passages marked `[THEO]` or `[THEO: note]`, note them down, and leave the
/// [`WAITING`] mark where each marker stood. `first_line` is the line the body starts on.
#[must_use]
pub fn take_marks(body: &str, file: &str, first_line: usize) -> (String, Vec<Open>) {
    let mut out = String::with_capacity(body.len());
    let mut open = Vec::new();
    for (i, line) in body.lines().enumerate() {
        // The marker opens a paragraph or a list item.
        let indent = line.len() - line.trim_start().len();
        let (lead, rest) = line.split_at(indent);
        let (bullet, rest) = match rest.split_once(' ') {
            Some((b, r))
                if b == "-" || b == "*" || (b.ends_with('.') && b[..b.len() - 1].chars().all(|c| c.is_ascii_digit()) && b.len() > 1) =>
            {
                (format!("{b} "), r)
            }
            _ => (String::new(), rest),
        };
        let marked =
            rest.strip_prefix("[THEO").and_then(|r| r.split_once(']')).filter(|(note, _)| note.is_empty() || note.starts_with(':'));
        if let Some((note, text)) = marked {
            let text = text.trim();
            let note = note.trim_start_matches(':').trim().to_string();
            // A marker with nothing after it is a question for the author and no draft:
            // it goes on his list and nothing is printed on the page.
            if text.is_empty() {
                open.push(Open {
                    file: file.to_string(),
                    line: first_line + i,
                    note,
                    text: "(nothing drafted: a question for you)".into(),
                });
                out.push('\n');
                continue;
            }
            open.push(Open { file: file.to_string(), line: first_line + i, note, text: excerpt(text) });
            _ = writeln!(out, "{lead}{bullet}{WAITING} {text}");
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    (out, open)
}

/// The mark in HTML: the passage is tinted and labelled. A visitor sees that it is a draft;
/// the note to the author stays in the content file.
fn mark_html(html: &str) -> String {
    let label = "<span class=\"waiting-mark\">not confirmed</span> ";
    html.replace(&format!("<p>{WAITING} "), &format!("<p class=\"waiting\">{label}"))
        .replace(&format!("<li>{WAITING} "), &format!("<li class=\"waiting\">{label}"))
        .replace(&format!("{WAITING} "), label)
        .replace(WAITING, label)
}

/// The mark in Markdown and plain text.
fn mark_plain(text: &str) -> String {
    text.replace(&format!("{WAITING} "), "(draft, not confirmed) ").replace(WAITING, "(draft, not confirmed)")
}

///
/// # Errors
///
/// A file that cannot be read, or settings or front matter that cannot be parsed, with the file named.
pub fn load(content: &Path) -> Result<World, LoadError> {
    let mut site: Site = toml::from_str(&read(&content.join("site.toml"))?).map_err(|e| LoadError(format!("site.toml: {e}")))?;
    let nfo = content.join("site.nfo");
    if nfo.exists() {
        site.nfo = read(&nfo)?;
    }

    let mut open = Vec::new();
    let mut lists = Vec::new();
    for path in sorted_files(&content.join("lists"), "toml")? {
        let list: List = toml::from_str(&read(&path)?).map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
        let file = format!("lists/{}", path.file_name().and_then(|n| n.to_str()).unwrap_or(""));
        for it in list.items.iter().filter(|it| it.unconfirmed) {
            let (note, text) = if it.name.is_empty() {
                ("a line written for you; keep it, change it, or delete it", it.note.clone())
            } else {
                ("a suggested link; keep it, write your own note, or delete it", it.name.clone())
            };
            open.push(Open { file: file.clone(), line: 0, note: note.into(), text });
        }
        lists.push(list);
    }

    let mut pages = Vec::new();
    for path in sorted_files(&content.join("pages"), "md")? {
        let source = read(&path)?;
        let whence = path.display().to_string();
        let file = format!("pages/{}", path.file_name().and_then(|n| n.to_str()).unwrap_or(""));
        let Some((front, body)) = split_front(&source) else {
            return err(format!("{whence}: missing +++ front matter"));
        };
        let first_line = source[..source.len() - body.len()].lines().count() + 1;
        let mut front: Front = toml::from_str(front).map_err(|e| LoadError(format!("{whence}: {e}")))?;
        if !front.listed_when.is_empty() {
            let Some(list) = lists.iter().find(|l| l.id == front.listed_when) else {
                return err(format!("{whence}: listed_when names a list that does not exist: {:?}", front.listed_when));
            };
            front.unlisted = list.items.is_empty();
        }
        let (body, marks) = take_marks(body.trim(), &file, first_line);
        open.extend(marks);
        // A question for the author leaves a hole where its marker stood, and a list ends
        // with a line of its own. Close the gaps up.
        let mut marked = expand(body.trim(), &lists, &whence)?;
        while marked.contains("\n\n\n") {
            marked = marked.replace("\n\n\n", "\n\n");
        }
        let html = mark_html(&render::to_html(&marked));
        let markdown = mark_plain(&marked);
        let text = render::to_text(&markdown);
        pages.push(Page { front, source, markdown, html, text });
    }
    // Every series gets a page of its own, in the order it happened. Nobody types these.
    for list in &lists {
        let mut names: Vec<&str> = list.items.iter().map(|i| i.series.as_str()).filter(|n| !n.is_empty()).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let entries = list.items.iter().filter(|i| i.series == name).count();
            let newest = list.items.iter().filter(|i| i.series == name).map(|i| i.date.as_str()).max().unwrap_or("");
            let markdown = format!("{}\n[Back to the {}](/{}).\n", series_markdown(list, name), list.title.to_lowercase(), list.id);
            pages.push(Page {
                front: Front {
                    id: series_id(&list.id, name),
                    title: name.to_string(),
                    summary: format!("{entries} entries, in the order they happened."),
                    updated: newest.to_string(),
                    order: 100,
                    unlisted: true,
                    listed_when: String::new(),
                    status: 200,
                    checks: Vec::new(),
                },
                source: String::new(),
                html: mark_html(&render::to_html(&markdown)),
                text: render::to_text(&mark_plain(&markdown)),
                markdown: mark_plain(&markdown),
            });
        }
    }
    pages.sort_by(|a, b| (a.front.order, a.front.id.as_str()).cmp(&(b.front.order, b.front.id.as_str())));
    Ok(World { site, pages, lists, open })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Image;

    #[test]
    fn front_matter_splits() {
        let (front, body) = split_front("+++\nid = \"x\"\n+++\n\nHello\n").unwrap();
        assert_eq!(front.trim(), "id = \"x\"");
        assert_eq!(body, "Hello\n");
        assert!(split_front("no front matter").is_none());
    }

    fn item(name: &str, date: &str) -> Item {
        Item {
            name: name.into(),
            note: "worth it".into(),
            url: "https://example.org".into(),
            date: date.into(),
            unconfirmed: false,
            images: vec![],
            series: String::new(),
            correction: String::new(),
            corrected: String::new(),
        }
    }

    #[test]
    fn lists_expand_newest_first() {
        let line = |note: &str, url: &str, date: &str, unconfirmed: bool| Item {
            name: String::new(),
            note: note.into(),
            url: url.into(),
            date: date.into(),
            unconfirmed,
            images: vec![],
            series: String::new(),
            correction: String::new(),
            corrected: String::new(),
        };
        let lists = vec![
            List {
                id: "links".into(),
                title: "T".into(),
                blurb: String::new(),
                dated: false,
                items: vec![item("Old", "2026-01-01"), item("New", "2026-12-01")],
            },
            List {
                id: "log".into(),
                title: "L".into(),
                blurb: String::new(),
                dated: true,
                items: vec![
                    line("Started.", "", "2026-01-01", false),
                    line("Read this", "https://example.org", "2026-03-01", false),
                    line("Stopped.", "", "2026-02-01", true),
                ],
            },
        ];
        let out = expand("Before\n\n{{list:links}}\nAfter", &lists, "test").unwrap();
        assert_eq!(out, "Before\n\n- [New](https://example.org): worth it\n- [Old](https://example.org): worth it\n\nAfter");
        // A log leads with the date, newest first, and can be cut short.
        assert_eq!(
            expand("{{list:log}}", &lists, "test").unwrap(),
            format!("- **2026-03-01** [Read this](https://example.org)\n- {WAITING} **2026-02-01** Stopped.\n- **2026-01-01** Started.\n")
        );
        assert_eq!(expand("{{list:log:1}}", &lists, "test").unwrap(), "- **2026-03-01** [Read this](https://example.org)\n");
        assert!(expand("{{list:log:many}}", &lists, "test").is_err());
        // A list with a heading is a section, and an empty section is not there at all.
        assert_eq!(
            expand("{{list:log:2:Lately}}", &lists, "test").unwrap(),
            format!(
                "## Lately\n\n- **2026-03-01** [Read this](https://example.org)\n- {WAITING} **2026-02-01** Stopped.\n\n[All 3 of them](/log).\n"
            )
        );
        let short = expand("{{list:log:3:Lately}}", &lists, "test").unwrap();
        assert!(!short.contains("All 3") && short.ends_with("\n[On a page of its own](/log).\n"));
        let empty = vec![List { id: "log".into(), title: "L".into(), blurb: String::new(), dated: true, items: vec![] }];
        assert_eq!(expand("Above.\n\n{{list:log:3:Lately}}\n\nBelow.", &empty, "test").unwrap(), "Above.\n\n\n\nBelow.");
        assert_eq!(expand("{{list:log}}", &empty, "test").unwrap(), "Nothing here yet.\n");
        assert!(expand("{{list:nope}}", &lists, "test").is_err());
        assert!(expand("{{bogus}}", &lists, "test").is_err());
        assert_eq!(expand("It is {{live:now}}.", &lists, "test").unwrap(), "It is {{live:now}}.");
    }

    #[test]
    fn an_entry_can_hold_pictures_belong_to_a_series_and_be_corrected_in_the_open() {
        let entry = |date: &str, note: &str| Item {
            name: String::new(),
            note: note.into(),
            url: String::new(),
            date: date.into(),
            unconfirmed: false,
            images: vec![],
            series: "Shop class".into(),
            correction: String::new(),
            corrected: String::new(),
        };
        let mut first = entry("2027-01-03", "Built a shelf.");
        first.images = vec![
            Image { src: "/static/log/a.jpg".into(), alt: "A shelf".into() },
            Image { src: "/static/log/b.jpg".into(), alt: "The same shelf, on the floor".into() },
        ];
        let mut second = entry("2027-01-05", "The shelf holds.");
        second.correction = "It did not hold.".into();
        second.corrected = "2027-01-06".into();
        let list = List { id: "log".into(), title: "Log".into(), blurb: String::new(), dated: true, items: vec![first, second] };
        // Newest first on the log, each entry pointing at its series.
        assert_eq!(
            list_markdown(&list, None),
            "- **2027-01-05** **Correction, 2027-01-06:** It did not hold.\n\n  As first written: The shelf holds. ([Shop class](/log-shop-class))\n- **2027-01-03** Built a shelf. ([Shop class](/log-shop-class))\n\n  ![A shelf](/static/log/a.jpg)\n  ![The same shelf, on the floor](/static/log/b.jpg)\n"
        );
        // Oldest first on the series page, so the story is read in the order it happened.
        let series = series_markdown(&list, "Shop class");
        assert!(series.find("Built a shelf.").unwrap() < series.find("It did not hold.").unwrap());
        assert!(!series.contains("/log-shop-class"), "a series page does not link to itself");
        assert_eq!(
            (slug("Shop class, 2027!"), series_id("log", "Shop class")),
            ("shop-class-2027".to_string(), "log-shop-class".to_string())
        );
        let html = render::to_html(&list_markdown(&list, None));
        assert!(
            html.contains("<img src=\"/static/log/a.jpg\" alt=\"A shelf\"")
                && html.contains("<strong>Correction, 2027-01-06:</strong>")
                && html.contains("As first written: The shelf holds."),
            "{html}"
        );
    }

    #[test]
    fn a_waiting_passage_that_is_cut_says_so() {
        let short = "A link I might like";
        assert_eq!(excerpt(short), short);
        let long = "A sentence that runs on well past the width of one line of a list and has to be cut somewhere.";
        let cut = excerpt(long);
        assert!(cut.ends_with('…') && cut.chars().count() <= EXCERPT, "{cut}");
        assert!(long.starts_with(cut.trim_end_matches('…')), "{cut}");
        let exact: String = "x".repeat(EXCERPT);
        assert_eq!(excerpt(&exact), exact, "a passage that fits is not marked as cut");
    }

    #[test]
    fn passages_waiting_for_their_author_are_found_and_counted() {
        let body = "I work at a bank.\n\n[THEO] I swim.\n\n[THEO: 2019 wording. Still true?] I climb, and run.\n\n- [THEO] A link I might like\n- A link I do like\n1. [THEO] First\n";
        let (out, open) = take_marks(body, "pages/home.md", 10);
        assert_eq!(open.len(), 4);
        assert_eq!((open[0].line, open[0].note.as_str(), open[0].text.as_str()), (12, "", "I swim."));
        assert_eq!((open[1].line, open[1].note.as_str()), (14, "2019 wording. Still true?"));
        assert!(out.contains(&format!("- {WAITING} A link I might like")) && out.contains(&format!("1. {WAITING} First")));
        assert!(!out.contains("[THEO") && !out.contains("2019 wording"), "the note to the author never reaches a page");
        // A marker with nothing drafted after it is a question: listed, never printed.
        let (out, open) = take_marks("Before.\n\n[THEO: Anything to add?] \n\nAfter.", "f", 1);
        assert_eq!((open.len(), open[0].line, open[0].note.as_str()), (1, 3, "Anything to add?"));
        assert!(!out.contains(WAITING) && out.contains("Before.") && out.contains("After."));
        // A bracket that is not the marker is left alone.
        assert_eq!(take_marks("[THEORY] is fine", "f", 1).1, vec![]);
    }

    #[test]
    fn the_mark_reads_properly_in_every_format() {
        let (md, _) = take_marks("[THEO] I swim.\n\n- [THEO] A link", "f", 1);
        let html = mark_html(&render::to_html(&md));
        assert!(html.contains("<p class=\"waiting\"><span class=\"waiting-mark\">not confirmed</span> I swim.</p>"), "{html}");
        assert!(html.contains("<li class=\"waiting\">"), "{html}");
        assert!(!html.contains(WAITING));
        assert_eq!(mark_plain(&md), "(draft, not confirmed) I swim.\n\n- (draft, not confirmed) A link\n");
    }
}
