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

/// Replace every `{{list:id}}` with that list rendered as Markdown.
fn expand(markdown: &str, lists: &[List], whence: &str) -> Result<String, LoadError> {
    let mut out = String::with_capacity(markdown.len());
    let mut rest = markdown;
    while let Some(start) = rest.find("{{list:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 7..];
        let Some(end) = after.find("}}") else {
            return err(format!("{whence}: unterminated {{{{list:"));
        };
        let id = after[..end].trim();
        let Some(list) = lists.iter().find(|l| l.id == id) else {
            return err(format!("{whence}: no list named {id:?} in content/lists"));
        };
        out.push_str(&list_markdown(list));
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

pub fn load(content: &Path) -> Result<World, LoadError> {
    let site: Site = toml::from_str(&read(&content.join("site.toml"))?)
        .map_err(|e| LoadError(format!("site.toml: {e}")))?;

    let mut lists = Vec::new();
    for path in sorted_files(&content.join("lists"), "toml")? {
        let list: List = toml::from_str(&read(&path)?)
            .map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
        lists.push(list);
    }

    let mut rooms = Vec::new();
    for path in sorted_files(&content.join("rooms"), "md")? {
        let source = read(&path)?;
        let whence = path.display().to_string();
        let Some((front, body)) = split_front(&source) else {
            return err(format!("{whence}: missing +++ front matter"));
        };
        let front: Front =
            toml::from_str(front).map_err(|e| LoadError(format!("{whence}: {e}")))?;
        let markdown = expand(body.trim(), &lists, &whence)?;
        let mut things = Vec::new();
        for t in &front.things {
            let md = expand(t.text.trim(), &lists, &whence)?;
            things.push(Thing {
                id: t.id.clone(),
                name: t.name.clone(),
                html: render::to_html(&md),
                text: render::to_text(&md),
                markdown: md,
            });
        }
        rooms.push(Room {
            html: render::to_html(&markdown),
            text: render::to_text(&markdown),
            markdown,
            things,
            front,
        });
    }
    let floor_rank = |id: &str| {
        site.floors
            .iter()
            .position(|f| f.id == id)
            .unwrap_or(usize::MAX)
    };
    rooms.sort_by(|a, b| {
        (
            floor_rank(&a.front.floor),
            a.front.order,
            a.front.id.as_str(),
        )
            .cmp(&(
                floor_rank(&b.front.floor),
                b.front.order,
                b.front.id.as_str(),
            ))
    });
    Ok(World { site, rooms, lists })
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
            items: vec![Item {
                name: "Cargo".into(),
                note: "the yardstick".into(),
                url: String::new(),
                date: String::new(),
            }],
        }];
        let out = expand("Before\n\n{{list:tools}}\nAfter", &lists, "test").unwrap();
        assert_eq!(out, "Before\n\n- **Cargo**: the yardstick\n\nAfter");
        assert!(expand("{{list:nope}}", &lists, "test").is_err());
    }
}
