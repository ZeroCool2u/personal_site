//! Read `content/` from disk into a rendered [`World`].

use crate::model::*;
use crate::render;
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
pub fn split_front(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("+++")?;
    let end = rest.find("\n+++")?;
    let front = &rest[..end];
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']);
    Some((front, body))
}

fn list_markdown(list: &List) -> String {
    let mut out = String::new();
    for item in &list.items {
        out.push_str("- ");
        if item.url.is_empty() {
            out.push_str(&format!("**{}**", item.name));
        } else {
            out.push_str(&format!("[{}]({})", item.name, item.url));
        }
        if !item.note.is_empty() {
            out.push_str(&format!(": {}", item.note));
        }
        if !item.date.is_empty() {
            out.push_str(&format!(" ({})", item.date));
        }
        out.push('\n');
    }
    out
}

/// Corrections as a Markdown list: the old text struck through, then what is true.
fn corrections_markdown(corrections: &[Correction], room: Option<&str>) -> String {
    let mut out = String::new();
    for c in corrections {
        let whence = room.map(|r| format!(" In the {r}.")).unwrap_or_default();
        out.push_str(&format!("- {}.{whence} ~~{}~~ {}\n", c.date, c.was.trim(), c.now.trim()));
    }
    out
}

fn title_of<'a>(fronts: &'a [Front], id: &str) -> &'a str {
    fronts.iter().find(|f| f.id == id).map(|f| f.title.as_str()).unwrap_or("?")
}

/// The rooms a room's doors lead to, and the rooms with a door leading into it. Both are read
/// off the real graph, so a page that shows them cannot disagree with the building.
fn door_list(fronts: &[Front], direction: &str, room: &str, whence: &str) -> Result<String, LoadError> {
    let Some(front) = fronts.iter().find(|f| f.id == room) else {
        return err(format!("{whence}: {{{{doors:{direction}:{room}}}}} names a room that does not exist"));
    };
    let mut ids: Vec<&str> = match direction {
        "out" => front.doors.iter().map(|d| d.to.as_str()).collect(),
        "in" => fronts.iter().filter(|f| f.doors.iter().any(|d| d.to == room)).map(|f| f.id.as_str()).collect(),
        other => {
            return err(format!("{whence}: unknown door direction {other:?}; use in or out"));
        }
    };
    // Doors out keep the order they were written in, like buttons on a panel.
    // Doors in are listed in building order.
    if direction == "in" {
        ids.sort_by_key(|id| fronts.iter().position(|f| f.id == *id));
    }
    let mut out = String::new();
    for id in ids {
        out.push_str(&format!("- {}\n", title_of(fronts, id)));
    }
    if out.is_empty() {
        out.push_str("- (none)\n");
    }
    Ok(out)
}

/// Replace `{{list:id}}` with that list as Markdown, and `{{doors:in:room}}` or
/// `{{doors:out:room}}` with the rooms on the other side of that room's doors.
fn expand(markdown: &str, lists: &[List], fronts: &[Front], whence: &str) -> Result<String, LoadError> {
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
            ["list", id] => {
                let Some(list) = lists.iter().find(|l| l.id == *id) else {
                    return err(format!("{whence}: no list named {id:?} in content/lists"));
                };
                out.push_str(&list_markdown(list));
            }
            ["doors", direction, room] => out.push_str(&door_list(fronts, direction, room, whence)?),
            // Every correction in the building, newest first, for the Errata room.
            ["corrections", "all"] => {
                let mut all: Vec<(&Correction, &str)> =
                    fronts.iter().flat_map(|f| f.corrections.iter().map(move |c| (c, f.title.as_str()))).collect();
                all.sort_by(|a, b| b.0.date.cmp(&a.0.date));
                if all.is_empty() {
                    out.push_str("No corrections yet.\n");
                }
                for (c, title) in all {
                    out.push_str(&corrections_markdown(std::slice::from_ref(c), Some(title)));
                }
            }
            // Filled in by the Worker when the page is requested; see core::live.
            ["live", _] => out.push_str(&rest[start..start + 2 + end + 2]),
            _ => {
                return err(format!("{whence}: unknown marker {{{{{}}}}}", &after[..end]));
            }
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

pub fn load(content: &Path) -> Result<World, LoadError> {
    let site: Site = toml::from_str(&read(&content.join("site.toml"))?).map_err(|e| LoadError(format!("site.toml: {e}")))?;

    let mut lists = Vec::new();
    for path in sorted_files(&content.join("lists"), "toml")? {
        let list: List = toml::from_str(&read(&path)?).map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
        lists.push(list);
    }

    // First pass: read every room's header, so that generated passages can see the whole building.
    let mut parsed: Vec<(Front, String, String)> = Vec::new();
    for path in sorted_files(&content.join("rooms"), "md")? {
        let source = read(&path)?;
        let whence = path.display().to_string();
        let Some((front, body)) = split_front(&source) else {
            return err(format!("{whence}: missing +++ front matter"));
        };
        let front: Front = toml::from_str(front).map_err(|e| LoadError(format!("{whence}: {e}")))?;
        parsed.push((front, body.trim().to_string(), whence));
    }
    // Building order: top floor first, then each floor's rooms in their stated order.
    let rank = |f: &Front| (site.floors.iter().position(|x| x.id == f.floor).unwrap_or(usize::MAX), f.order, f.id.clone());
    parsed.sort_by_key(|(f, _, _)| rank(f));
    let fronts: Vec<Front> = parsed.iter().map(|(f, _, _)| f.clone()).collect();

    let mut rooms = Vec::new();
    for (front, body, whence) in parsed {
        let mut markdown = expand(&body, &lists, &fronts, &whence)?;
        if !front.corrections.is_empty() {
            markdown.push_str("\n\n## Corrections\n\n");
            markdown.push_str(&corrections_markdown(&front.corrections, None));
        }
        let mut things = Vec::new();
        for t in &front.things {
            let md = expand(t.text.trim(), &lists, &fronts, &whence)?;
            things.push(Thing {
                id: t.id.clone(),
                name: t.name.clone(),
                html: render::to_html(&md),
                text: render::to_text(&md),
                markdown: md,
            });
        }
        // Cards are an HTML nicety; the Markdown and plain text carry the same words without them.
        let html = render::to_html_with_cards(&markdown);
        let markdown = render::without_cards(&markdown);
        rooms.push(Room { html, text: render::to_text(&markdown), markdown, things, front });
    }
    let floor_rank = |id: &str| site.floors.iter().position(|f| f.id == id).unwrap_or(usize::MAX);
    rooms.sort_by(|a, b| {
        (floor_rank(&a.front.floor), a.front.order, a.front.id.as_str()).cmp(&(
            floor_rank(&b.front.floor),
            b.front.order,
            b.front.id.as_str(),
        ))
    });
    let questions_path = content.join("questions.toml");
    let questions = if questions_path.exists() {
        toml::from_str::<Questions>(&read(&questions_path)?).map_err(|e| LoadError(format!("questions.toml: {e}")))?.questions
    } else {
        Vec::new()
    };
    Ok(World { site, rooms, lists, questions })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_splits() {
        let (front, body) = split_front("+++\nid = \"x\"\n+++\n\nHello\n").unwrap();
        assert_eq!(front.trim(), "id = \"x\"");
        assert_eq!(body, "Hello\n");
        assert!(split_front("no front matter").is_none());
    }

    #[test]
    fn lists_expand() {
        let lists = vec![List {
            id: "tools".into(),
            title: "T".into(),
            blurb: String::new(),
            items: vec![Item { name: "Cargo".into(), note: "the yardstick".into(), url: String::new(), date: String::new() }],
        }];
        let out = expand("Before\n\n{{list:tools}}\nAfter", &lists, &[], "test").unwrap();
        assert_eq!(out, "Before\n\n- **Cargo**: the yardstick\n\nAfter");
        assert!(expand("{{list:nope}}", &lists, &[], "test").is_err());
    }

    fn front(id: &str, doors: &[&str]) -> Front {
        Front {
            id: id.into(),
            title: id.to_uppercase(),
            floor: "g".into(),
            blurb: "b".into(),
            does: "d".into(),
            updated: "u".into(),
            order: 0,
            hidden: false,
            doors: doors.iter().map(|d| Door { to: (*d).into(), label: "l".into() }).collect(),
            things: vec![],
            sources: vec![],
            number: String::new(),
            hanger: String::new(),
            corrections: vec![],
        }
    }

    #[test]
    fn door_markers_are_read_off_the_real_graph() {
        let fronts = vec![front("lobby", &["lift"]), front("lift", &["lobby"]), front("roof", &["lift"])];
        // The lift has one button and two origins.
        assert_eq!(expand("{{doors:out:lift}}", &[], &fronts, "t").unwrap(), "- LOBBY\n");
        assert_eq!(expand("{{doors:in:lift}}", &[], &fronts, "t").unwrap(), "- LOBBY\n- ROOF\n");
        assert_eq!(expand("{{doors:in:roof}}", &[], &fronts, "t").unwrap(), "- (none)\n");
        assert!(expand("{{doors:in:attic}}", &[], &fronts, "t").is_err());
    }
}
