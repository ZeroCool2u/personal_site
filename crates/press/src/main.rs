//! `press check <content>`            report problems, exit non-zero if any
//! `press export <content> <out_dir>` also write the offline copy of the site, `theo.sqlite`

use press::model::World;
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SCHEMA: &str = "
CREATE TABLE edition (version TEXT NOT NULL, as_of TEXT NOT NULL, start TEXT NOT NULL, readme TEXT NOT NULL);
CREATE TABLE floors  (id TEXT PRIMARY KEY, name TEXT NOT NULL, position INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE rooms   (id TEXT PRIMARY KEY, title TEXT NOT NULL, floor TEXT NOT NULL REFERENCES floors(id),
                      blurb TEXT NOT NULL, does TEXT NOT NULL, updated TEXT NOT NULL,
                      url TEXT NOT NULL, body TEXT NOT NULL, plain TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE doors   (src TEXT NOT NULL REFERENCES rooms(id), label TEXT NOT NULL, dst TEXT NOT NULL REFERENCES rooms(id),
                      PRIMARY KEY (src, dst)) WITHOUT ROWID;
CREATE TABLE things  (room TEXT NOT NULL REFERENCES rooms(id), id TEXT NOT NULL, name TEXT NOT NULL,
                      body TEXT NOT NULL, PRIMARY KEY (room, id)) WITHOUT ROWID;
CREATE TABLE sources (id INTEGER PRIMARY KEY, citation TEXT NOT NULL, url TEXT NOT NULL UNIQUE, date TEXT NOT NULL);
CREATE TABLE credits (room TEXT NOT NULL REFERENCES rooms(id), source INTEGER NOT NULL REFERENCES sources(id),
                      PRIMARY KEY (room, source)) WITHOUT ROWID;
CREATE TABLE lists   (id TEXT PRIMARY KEY, title TEXT NOT NULL, blurb TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE items   (list TEXT NOT NULL REFERENCES lists(id), position INTEGER NOT NULL, name TEXT NOT NULL,
                      note TEXT NOT NULL, url TEXT NOT NULL, date TEXT NOT NULL, PRIMARY KEY (list, position)) WITHOUT ROWID;
CREATE VIRTUAL TABLE search USING fts5(room UNINDEXED, title, body, tokenize = 'porter unicode61');
";

fn export(world: &World, out: &Path, snapshot: &str) -> rusqlite::Result<PathBuf> {
    std::fs::create_dir_all(out).ok();
    let path = out.join("theo.sqlite");
    let _ = std::fs::remove_file(&path);
    let mut db = Connection::open(&path)?;
    db.execute_batch("PRAGMA page_size = 4096; PRAGMA journal_mode = OFF;")?;
    db.execute_batch(SCHEMA)?;
    let tx = db.transaction()?;
    let base = world.site.base_url.trim_end_matches('/');
    let readme = format!(
        "This file is a complete offline copy of the public pages of {base}: every room, every door between rooms, every thing in a room, every source. \
It was built from the same reviewed files as the website and contains nothing about visitors. \
Rooms are in `rooms`, the doors between them in `doors` (src, label, dst), full-text search in `search`. \
A maintenance note from the last inspection: one room has no way in."
    );
    tx.execute(
        "INSERT INTO edition (version, as_of, start, readme) VALUES (?1, ?2, ?3, ?4)",
        params![
            env!("CARGO_PKG_VERSION"),
            snapshot,
            "SELECT src, label, dst FROM doors WHERE src = 'lobby';",
            readme
        ],
    )?;
    for (i, f) in world.site.floors.iter().enumerate() {
        tx.execute(
            "INSERT INTO floors (id, name, position) VALUES (?1, ?2, ?3)",
            params![f.id, f.name, i as i64],
        )?;
    }
    for r in &world.rooms {
        let f = &r.front;
        let url = if f.id == press::check::ENTRANCE {
            format!("{base}/")
        } else {
            format!("{base}/{}", f.id)
        };
        tx.execute(
            "INSERT INTO rooms (id, title, floor, blurb, does, updated, url, body, plain) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![f.id, f.title, f.floor, f.blurb, f.does, f.updated, url, r.markdown, r.text],
        )?;
        let mut body = r.text.clone();
        for t in &r.things {
            tx.execute(
                "INSERT INTO things (room, id, name, body) VALUES (?1, ?2, ?3, ?4)",
                params![f.id, t.id, t.name, t.markdown],
            )?;
            body.push_str("\n\n");
            body.push_str(&t.name);
            body.push('\n');
            body.push_str(&t.text);
        }
        for s in &f.sources {
            tx.execute(
                "INSERT OR IGNORE INTO sources (citation, url, date) VALUES (?1, ?2, ?3)",
                params![s.label, s.url, s.date],
            )?;
            tx.execute("INSERT OR IGNORE INTO credits (room, source) SELECT ?1, id FROM sources WHERE url = ?2", params![f.id, s.url])?;
        }
        tx.execute(
            "INSERT INTO search (room, title, body) VALUES (?1, ?2, ?3)",
            params![f.id, f.title, body],
        )?;
    }
    for r in &world.rooms {
        for d in &r.front.doors {
            tx.execute(
                "INSERT INTO doors (src, label, dst) VALUES (?1, ?2, ?3)",
                params![r.front.id, d.label, d.to],
            )?;
        }
    }
    for l in &world.lists {
        tx.execute(
            "INSERT INTO lists (id, title, blurb) VALUES (?1, ?2, ?3)",
            params![l.id, l.title, l.blurb],
        )?;
        for (i, it) in l.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO items (list, position, name, note, url, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![l.id, i as i64, it.name, it.note, it.url, it.date],
            )?;
        }
    }
    tx.commit()?;
    db.execute_batch("VACUUM;")?;
    Ok(path)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, content) = match args.as_slice() {
        [cmd, content, ..] => (cmd.as_str(), Path::new(content)),
        _ => {
            eprintln!("usage: press check <content> | press export <content> <out_dir>");
            return ExitCode::from(2);
        }
    };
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
    println!(
        "{} rooms, {} doors, {} lists: content is sound",
        world.rooms.len(),
        world
            .rooms
            .iter()
            .map(|r| r.front.doors.len())
            .sum::<usize>(),
        world.lists.len()
    );
    if cmd == "export" {
        let Some(out) = args.get(2) else {
            eprintln!("export needs an output directory");
            return ExitCode::from(2);
        };
        let snapshot = std::env::var("SNAPSHOT_DATE").unwrap_or_else(|_| "unknown".to_string());
        match export(&world, Path::new(out), &snapshot) {
            Ok(path) => {
                let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                println!("wrote {} ({bytes} bytes)", path.display());
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
