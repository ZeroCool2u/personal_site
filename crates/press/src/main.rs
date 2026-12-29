//! `press check <content>`            report problems, exit non-zero if any
//! `press todo <content>`             list every passage still waiting for its author
//! `press export <content> <out_dir>` also write the offline copy of the site, `theo.sqlite`

use press::model::World;
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SCHEMA: &str = "
CREATE TABLE edition (version TEXT NOT NULL, as_of TEXT NOT NULL, start TEXT NOT NULL, readme TEXT NOT NULL);
CREATE TABLE pages   (id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT NOT NULL, updated TEXT NOT NULL,
                      position INTEGER NOT NULL, listed INTEGER NOT NULL, url TEXT NOT NULL,
                      body TEXT NOT NULL, plain TEXT NOT NULL, source TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE checks  (page TEXT NOT NULL REFERENCES pages(id), claim TEXT NOT NULL, run TEXT NOT NULL, expect TEXT NOT NULL);
CREATE TABLE lists   (id TEXT PRIMARY KEY, title TEXT NOT NULL, blurb TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE items   (list TEXT NOT NULL REFERENCES lists(id), position INTEGER NOT NULL, name TEXT NOT NULL,
                      note TEXT NOT NULL, url TEXT NOT NULL, date TEXT NOT NULL, PRIMARY KEY (list, position)) WITHOUT ROWID;
CREATE VIRTUAL TABLE search USING fts5(page UNINDEXED, title, body, tokenize = 'porter unicode61');
";

/// The offline copy has no clock and no visitors, so the few passages that are computed
/// per request are replaced with a plain note saying what stands there on the site.
fn offline(text: &str) -> String {
    // The skyline is a drawing; in the offline copy there is nothing to say in its place.
    let text = &text.replace("{{live:wire}}\n\n", "");
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(start) = rest.find("{{live:") {
        out.push_str(&rest[..start]);
        if let Some(end) = rest[start..].find("}}") {
            out.push_str("(worked out when the page is requested)");
            rest = &rest[start + end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

/// Reopen the finished file the way a reader would and check it against the site it was
/// made from. A copy that disagrees with the site is worse than no copy.
fn verify(path: &Path, world: &World) -> Result<(), String> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
    let count = |sql: &str| -> Result<i64, String> { db.query_row(sql, [], |r| r.get(0)).map_err(|e| format!("{sql}: {e}")) };
    let pages = count("SELECT count(*) FROM pages")?;
    if usize::try_from(pages).ok() != Some(world.pages.len()) {
        return Err(format!("the file has {pages} pages and the site has {}", world.pages.len()));
    }
    for p in &world.pages {
        let (body, plain, source): (String, String, String) = db
            .query_row("SELECT body, plain, source FROM pages WHERE id = ?1", params![p.front.id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(|e| format!("{}: {e}", p.front.id))?;
        if body != offline(&p.markdown) || plain != offline(&p.text) || source != p.source {
            return Err(format!("{}: the text in the file is not the text on the site", p.front.id));
        }
        if body.contains("{{") || plain.contains("{{") {
            return Err(format!("{}: an unfilled marker was left in the file", p.front.id));
        }
    }
    // The file's header has to say what robots.txt says it says.
    let head = std::fs::read(path).map_err(|e| e.to_string())?;
    if head.get(60..64) != Some(&press::DUCK.to_be_bytes()[..]) {
        return Err("bytes 60 to 63 of the file are not the four letters the hunt promises".into());
    }
    let addresses = count("SELECT count(*) FROM search WHERE body LIKE '% </%' OR body LIKE '%<http%'")?;
    if addresses != 0 {
        return Err(format!("{addresses} page(s) have link addresses in the search index, where only what a page says belongs"));
    }
    let found = count("SELECT count(*) FROM search WHERE search MATCH 'corner'")?;
    if found == 0 {
        return Err("full-text search finds nothing for a word that is on the home page".into());
    }
    Ok(())
}

/// The address the offline copy says it came from, and that its commands ask. That is the
/// site's own address, unless the copy is built for a draft that is served beside the site
/// it will replace: built with `EDITION_ORIGIN` set, the copy names that address, so that
/// the commands it carries check the site that handed it out.
fn origin(world: &World) -> String {
    let given = std::env::var("EDITION_ORIGIN").ok().filter(|o| !o.trim().is_empty());
    given.as_deref().unwrap_or(&world.site.base_url).trim().trim_end_matches('/').to_string()
}

fn export(world: &World, out: &Path, snapshot: &str) -> rusqlite::Result<PathBuf> {
    std::fs::create_dir_all(out).ok();
    let path = out.join("theo.sqlite");
    let _ = std::fs::remove_file(&path);
    let mut db = Connection::open(&path)?;
    db.execute_batch("PRAGMA page_size = 4096; PRAGMA journal_mode = OFF;")?;
    db.execute_batch(SCHEMA)?;
    let tx = db.transaction()?;
    let base = &origin(world);
    let readme = format!(
        "This file is my whole site ({base}) as one SQLite database: every page as Markdown, as plain text, and as the file I typed. \
It was built from the same files as the website and contains nothing about visitors. \
Pages are in `pages`, the links I keep in `items`, and `search` is a full-text index. It is yours to keep."
    );
    tx.execute(
        "INSERT INTO edition (version, as_of, start, readme) VALUES (?1, ?2, ?3, ?4)",
        params![env!("CARGO_PKG_VERSION"), snapshot, "SELECT id, title, summary FROM pages ORDER BY position;", readme],
    )?;
    for (i, p) in world.pages.iter().enumerate() {
        let f = &p.front;
        let url = if f.id == press::check::ENTRANCE { format!("{base}/") } else { format!("{base}/{}", f.id) };
        tx.execute(
            "INSERT INTO pages (id, title, summary, updated, position, listed, url, body, plain, source) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![f.id, f.title, f.summary, f.updated, position(i), !f.unlisted, url, offline(&p.markdown), offline(&p.text), p.source],
        )?;
        for c in &f.checks {
            tx.execute(
                "INSERT INTO checks (page, claim, run, expect) VALUES (?1, ?2, ?3, ?4)",
                params![f.id, c.claim, c.run.replace("{origin}", base), c.expect],
            )?;
        }
        // What is searched is what the page says. Where its links lead is in `pages`, not here.
        tx.execute(
            "INSERT INTO search (page, title, body) VALUES (?1, ?2, ?3)",
            params![f.id, f.title, press::render::without_addresses(&offline(&p.text))],
        )?;
    }
    for l in &world.lists {
        tx.execute("INSERT INTO lists (id, title, blurb) VALUES (?1, ?2, ?3)", params![l.id, l.title, l.blurb])?;
        for (i, it) in l.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO items (list, position, name, note, url, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![l.id, position(i), it.name, it.note, it.url, it.date],
            )?;
        }
    }
    tx.commit()?;
    db.execute_batch("VACUUM;")?;
    // Four bytes at offset 60 of every SQLite file are the application's to use. See /duck.
    db.pragma_update(None, "user_version", press::DUCK)?;
    Ok(path)
}

/// Everything still waiting for its author, as a list he can work down.
fn todo(world: &World) {
    if world.open.is_empty() {
        println!("Nothing is waiting: no passage on the site is marked as unconfirmed.");
        return;
    }
    println!("{} passage(s) are waiting for you. Each is a draft somebody else wrote in your voice.", world.open.len());
    println!("To keep one, delete its [THEO] marker (or `unconfirmed = true`). To drop one, delete the passage.\n");
    for (n, o) in world.open.iter().enumerate() {
        let at = if o.line == 0 { format!("content/{}", o.file) } else { format!("content/{}:{}", o.file, o.line) };
        println!("{:>3}. {at}\n      {}", n + 1, o.text);
        if !o.note.is_empty() {
            println!("      note: {}", o.note);
        }
    }
    println!("\nWhile any are left, `draft = true` has to stay in content/site.toml, and the site says it is a draft.");
}

/// Where something sits in its list, as SQLite stores a whole number.
fn position(i: usize) -> i64 {
    i64::try_from(i).unwrap_or(i64::MAX)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cmd, content, ..] = args.as_slice() else {
        eprintln!("usage: press check <content> | press todo <content> | press export <content> <out_dir>");
        return ExitCode::from(2);
    };
    let (cmd, content) = (cmd.as_str(), Path::new(content));
    let world = match press::build(content) {
        Ok(w) => w,
        Err(problems) => {
            for p in &problems {
                eprintln!("content problem: {p}");
            }
            eprintln!("{} problem(s); nothing was built", problems.len());
            return ExitCode::FAILURE;
        }
    };
    if cmd == "todo" {
        todo(&world);
        return ExitCode::SUCCESS;
    }
    println!(
        "{} pages, {} lists, {} passage(s) waiting for their author: content is sound{}",
        world.pages.len(),
        world.lists.len(),
        world.open.len(),
        if world.site.draft { " (draft)" } else { "" }
    );
    if cmd == "export" {
        let Some(out) = args.get(2) else {
            eprintln!("export needs an output directory");
            return ExitCode::from(2);
        };
        let snapshot = std::env::var("SNAPSHOT_DATE").unwrap_or_else(|_| "unknown".to_string());
        match export(&world, Path::new(out), &snapshot) {
            Ok(path) => {
                if let Err(why) = verify(&path, &world) {
                    eprintln!("the offline copy failed its inspection: {why}");
                    let _ = std::fs::remove_file(&path);
                    return ExitCode::FAILURE;
                }
                let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
                println!("wrote {} ({bytes} bytes), reopened it read-only and checked it against the site", path.display());
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
