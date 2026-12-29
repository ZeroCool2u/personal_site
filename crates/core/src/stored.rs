//! What the site serves straight from storage, and what each file weighs.
//!
//! A page here states its own weight. A file served from storage cannot: asked for its
//! headers it gives no size, and asked for a part of itself it sends the whole. So a reader
//! who wants to know what a download costs has to start it. The build weighs every such file
//! once all of them are in place (`scripts/build-rust.sh`), and this is the list.

use crate::doc::Doc;
use crate::html::thousands;
use serde_json::{Value, json};
use std::fmt::Write as _;

/// One stored file: its address on the site and its exact size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored<'a> {
    pub path: &'a str,
    pub bytes: u64,
}

/// Read the build's list: one file to a line, its address, a tab, its size in bytes. A line
/// that is not that is not a file, and is left out. The files come back folder by folder,
/// whatever order the list had them in, so that a folder is in one place on the page.
#[must_use]
pub fn parse(list: &str) -> Vec<Stored<'_>> {
    let mut files: Vec<Stored<'_>> = list
        .lines()
        .filter_map(|line| {
            let (path, bytes) = line.split_once('\t')?;
            Some(Stored { path, bytes: bytes.trim().parse().ok()? })
        })
        .filter(|file| file.path.starts_with('/') && !file.path.contains(char::is_whitespace))
        .collect();
    files.sort_by_key(|file| (folder(file.path), file.path));
    files
}

/// The folder a file is in, as it is written in an address: `/static/live/`.
fn folder(path: &str) -> &str {
    path.rfind('/').map_or("/", |slash| &path[..=slash])
}

/// The files folder by folder, in the order the list has them.
fn folders<'a>(files: &'a [Stored<'a>]) -> Vec<(&'a str, &'a [Stored<'a>])> {
    files.chunk_by(|a, b| folder(a.path) == folder(b.path)).map(|group| (folder(group[0].path), group)).collect()
}

fn total(files: &[Stored<'_>]) -> u64 {
    files.iter().map(|file| file.bytes).sum()
}

fn count(n: usize) -> String {
    if n == 1 { "1 file".to_string() } else { format!("{} files", thousands(n as u64)) }
}

/// The page: every stored file with what it weighs, folder by folder.
#[must_use]
pub fn doc(files: &[Stored<'_>], origin: &str) -> Doc {
    let mut doc = Doc::new("Files", "/files");
    doc.description = "Every file this site serves straight from storage, and what each one weighs.".into();
    let Some(lightest) = files.iter().min_by_key(|file| file.bytes) else {
        return doc.para("This build did not weigh its stored files, so there is no list to show.");
    };
    doc = doc
        .para(format!(
            "A page on this site says what it weighs. A file served straight from storage cannot: ask for its headers and no size comes back, and ask for a part of it and all of it is sent. So each one was weighed when the site was built: {}, {} bytes in all.",
            count(files.len()),
            thousands(total(files))
        ))
        .para("To check one, take it and count. The lightest:")
        .pre(format!("curl -s {origin}{} | wc -c", lightest.path));
    // The widest number sets the column, so that the sizes line up down the page.
    let width = files.iter().map(|file| thousands(file.bytes).len()).max().unwrap_or(1);
    for (folder, group) in folders(files) {
        let mut block = String::new();
        for file in group {
            _ = writeln!(block, "{:>width$}  {}", thousands(file.bytes), file.path);
        }
        doc =
            doc.heading(format!("{folder} · {} · {} bytes", count(group.len()), thousands(total(group)))).pre(block.trim_end().to_string());
    }
    doc
}

/// The same list for a program: exact numbers, and each file's whole address.
#[must_use]
pub fn json(files: &[Stored<'_>], origin: &str) -> Value {
    json!({
        "count": files.len(),
        "bytes": total(files),
        "files": files.iter().map(|file| json!({ "path": file.path, "url": format!("{origin}{}", file.path), "bytes": file.bytes })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::negotiate::Format;
    use crate::page::Ctx;

    // As the build writes it: sorted by address, so the files at the top level are not together.
    const LIST: &str =
        "/favicon.svg\t412\n/llm/audio/a.m4a\t61234\n/llm/audio/b.m4a\t1048576\n/portrait.jpg\t90000\n/static/live/live.js\t10482\n";

    #[test]
    fn the_list_is_read_as_addresses_and_exact_sizes() {
        let files = parse(LIST);
        assert_eq!(files.len(), 5);
        // The two at the top level come first and together, then each folder.
        assert_eq!(
            files.iter().map(|file| file.path).collect::<Vec<_>>(),
            ["/favicon.svg", "/portrait.jpg", "/llm/audio/a.m4a", "/llm/audio/b.m4a", "/static/live/live.js"]
        );
        assert_eq!(files[3], Stored { path: "/llm/audio/b.m4a", bytes: 1_048_576 });
        // What is not a file and a size is not on the list.
        assert_eq!(parse("\nno tab here\n/a\tmany\nrelative/path\t3\n/has space\t3\n/ok\t 7 \n"), vec![Stored { path: "/ok", bytes: 7 }]);
        assert_eq!(parse("").len(), 0);
    }

    #[test]
    fn every_file_is_shown_with_its_size_and_the_sums_are_right() {
        let files = parse(LIST);
        let text = doc(&files, "https://example.test").render(Format::Text, &Ctx::default());
        // Prose is wrapped to the width of the page; what it says is the same on one line.
        let said = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(said.contains("5 files, 1,210,704 bytes in all"), "{text}");
        // Folder by folder, each with its own count and sum.
        assert!(text.contains("/ · 2 files · 90,412 bytes"), "{text}");
        assert_eq!(text.matches("\n/ · ").count(), 1, "the top level is listed once: {text}");
        assert!(text.contains("/llm/audio/ · 2 files · 1,109,810 bytes"), "{text}");
        assert!(text.contains("/static/live/ · 1 file · 10,482 bytes"), "{text}");
        // The sizes line up on the right, under the widest.
        assert!(text.contains("1,048,576  /llm/audio/b.m4a") && text.contains("   61,234  /llm/audio/a.m4a"), "{text}");
        // The file a reader is pointed at to check is the cheapest one to take.
        // It is a command, so it is on one line whatever the width of the page.
        assert!(text.lines().any(|line| line.trim() == "curl -s https://example.test/favicon.svg | wc -c"), "{text}");

        let value = json(&files, "https://example.test");
        assert_eq!((value["count"].as_u64(), value["bytes"].as_u64()), (Some(5), Some(1_210_704)));
        assert_eq!(
            value["files"][4],
            json!({ "path": "/static/live/live.js", "url": "https://example.test/static/live/live.js", "bytes": 10482 })
        );
    }

    #[test]
    fn a_build_that_weighed_nothing_says_so() {
        let text = doc(&[], "https://example.test").render(Format::Text, &Ctx::default());
        assert!(text.contains("did not weigh its stored files"), "{text}");
        assert_eq!(json(&[], "https://example.test")["count"], 0);
    }
}
