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
                      number TEXT NOT NULL, hanger TEXT NOT NULL,
                      blurb TEXT NOT NULL, does TEXT NOT NULL, updated TEXT NOT NULL,
                      url TEXT NOT NULL, body TEXT NOT NULL, plain TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE doors   (src TEXT NOT NULL REFERENCES rooms(id), label TEXT NOT NULL, dst TEXT NOT NULL REFERENCES rooms(id),
                      PRIMARY KEY (src, dst)) WITHOUT ROWID;
CREATE TABLE things  (room TEXT NOT NULL REFERENCES rooms(id), id TEXT NOT NULL, name TEXT NOT NULL,
                      body TEXT NOT NULL, PRIMARY KEY (room, id)) WITHOUT ROWID;
CREATE TABLE sources (id INTEGER PRIMARY KEY, citation TEXT NOT NULL, url TEXT NOT NULL UNIQUE, date TEXT NOT NULL);
CREATE TABLE credits (room TEXT NOT NULL REFERENCES rooms(id), source INTEGER NOT NULL REFERENCES sources(id),
                      PRIMARY KEY (room, source)) WITHOUT ROWID;
CREATE TABLE corrections (room TEXT NOT NULL REFERENCES rooms(id), date TEXT NOT NULL, was TEXT NOT NULL, now TEXT NOT NULL);
CREATE TABLE lists   (id TEXT PRIMARY KEY, title TEXT NOT NULL, blurb TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE items   (list TEXT NOT NULL REFERENCES lists(id), position INTEGER NOT NULL, name TEXT NOT NULL,
                      note TEXT NOT NULL, url TEXT NOT NULL, date TEXT NOT NULL, PRIMARY KEY (list, position)) WITHOUT ROWID;
CREATE VIRTUAL TABLE search USING fts5(room UNINDEXED, title, body, tokenize = 'porter unicode61');
";

/// The offline copy has no clock and no visitors, so the few passages that are computed
/// per request are replaced with a plain note saying what stands there on the site.
fn offline(text: &str) -> String {
    const STAND_INS: [(&str, &str); 13] = [
        ("map", "[On the site a cross-section drawing of the building stands here. The rooms and doors tables are the same map.]"),
        ("lift", "[On the site a diagram of the lift stands here. It is drawn from the doors table.]"),
        ("swimmer", "[On the site the swimmer's position stands here, computed from the clock when the page is requested.]"),
        ("wave", "[On the site the most recent gesture from the flight log stands here.]"),
        ("wave-desk", "[On the site the form for leaving a gesture stands here.]"),
        ("wall", "[On the site the visitors' notes stand here. None of them are in this file.]"),
        ("colophon", "[On the site the colophon stands here, counted when the page is requested.]"),
        ("download", "this file"),
        ("sign", ""),
        ("docket", ""),
        ("incident", ""),
        ("heart", "[On the site the number of times this room has been liked stands here, with a button.]"),
        ("whereabouts", "[On the site the building says here where it last heard from him and when it last saw him on the balcony.]"),
    ];
    let mut out = text.to_string();
    for (name, note) in STAND_INS {
        out = out.replace(&format!("{{{{live:{name}}}}}"), note);
    }
    out
}

/// Reopen the finished file the way a reader would and check it against the building it
/// was made from. A copy that disagrees with the site is worse than no copy.
fn verify(path: &Path, world: &World) -> Result<(), String> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
    let count = |sql: &str| -> Result<i64, String> { db.query_row(sql, [], |r| r.get(0)).map_err(|e| format!("{sql}: {e}")) };
    let rooms = count("SELECT count(*) FROM rooms")?;
    if rooms != world.rooms.len() as i64 {
        return Err(format!("the file has {rooms} rooms and the building has {}", world.rooms.len()));
    }
    let doors = count("SELECT count(*) FROM doors")?;
    let expected: usize = world.rooms.iter().map(|r| r.front.doors.len()).sum();
    if doors != expected as i64 {
        return Err(format!("the file has {doors} doors and the building has {expected}"));
    }
    // The query printed in Study Hall has to give the answer Study Hall says it gives.
    let mut stmt = db.prepare("SELECT id FROM rooms EXCEPT SELECT dst FROM doors").map_err(|e| e.to_string())?;
    let orphans: Vec<String> = stmt.query_map([], |r| r.get(0)).map_err(|e| e.to_string())?.filter_map(Result::ok).collect();
    let hidden: Vec<String> = world.rooms.iter().filter(|r| r.front.hidden).map(|r| r.front.id.clone()).collect();
    if orphans != hidden {
        return Err(format!("rooms with no way in are {orphans:?} in the file and {hidden:?} in the building"));
    }
    for r in &world.rooms {
        let (body, plain): (String, String) = db
            .query_row("SELECT body, plain FROM rooms WHERE id = ?1", params![r.front.id], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|e| format!("{}: {e}", r.front.id))?;
        if body != offline(&r.markdown) || plain != offline(&r.text) {
            return Err(format!("{}: the text in the file is not the text on the site", r.front.id));
        }
        if body.contains("{{") || plain.contains("{{") {
            return Err(format!("{}: an unfilled marker was left in the file", r.front.id));
        }
    }
    // The file's header has to say what robots.txt says it says.
    let head = std::fs::read(path).map_err(|e| e.to_string())?;
    if head.get(60..64) != Some(&press::DUCK.to_be_bytes()[..]) {
        return Err("bytes 60 to 63 of the file are not the four letters the hunt promises".into());
    }
    let found = count("SELECT count(*) FROM search WHERE search MATCH 'goggles'")?;
    if found == 0 {
        return Err("full-text search finds nothing for a word that is in the lobby".into());
    }
    Ok(())
}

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
        params![env!("CARGO_PKG_VERSION"), snapshot, "SELECT src, label, dst FROM doors WHERE src = 'lobby';", readme],
    )?;
    for (i, f) in world.site.floors.iter().enumerate() {
        tx.execute("INSERT INTO floors (id, name, position) VALUES (?1, ?2, ?3)", params![f.id, f.name, i as i64])?;
    }
    for r in &world.rooms {
        let f = &r.front;
        let url = if f.id == press::check::ENTRANCE { format!("{base}/") } else { format!("{base}/{}", f.id) };
        tx.execute(
            "INSERT INTO rooms (id, title, floor, number, hanger, blurb, does, updated, url, body, plain) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![f.id, f.title, f.floor, f.number, f.hanger, f.blurb, f.does, f.updated, url, offline(&r.markdown), offline(&r.text)],
        )?;
        let mut body = offline(&r.text);
        for t in &r.things {
            tx.execute(
                "INSERT INTO things (room, id, name, body) VALUES (?1, ?2, ?3, ?4)",
                params![f.id, t.id, t.name, offline(&t.markdown)],
            )?;
            body.push_str("\n\n");
            body.push_str(&t.name);
            body.push('\n');
            body.push_str(&offline(&t.text));
        }
        for s in &f.sources {
            tx.execute("INSERT OR IGNORE INTO sources (citation, url, date) VALUES (?1, ?2, ?3)", params![s.label, s.url, s.date])?;
            tx.execute("INSERT OR IGNORE INTO credits (room, source) SELECT ?1, id FROM sources WHERE url = ?2", params![f.id, s.url])?;
        }
        for c in &f.corrections {
            tx.execute("INSERT INTO corrections (room, date, was, now) VALUES (?1, ?2, ?3, ?4)", params![f.id, c.date, c.was, c.now])?;
        }
        tx.execute("INSERT INTO search (room, title, body) VALUES (?1, ?2, ?3)", params![f.id, f.title, body])?;
    }
    for r in &world.rooms {
        for d in &r.front.doors {
            tx.execute("INSERT INTO doors (src, label, dst) VALUES (?1, ?2, ?3)", params![r.front.id, d.label, d.to])?;
        }
    }
    for l in &world.lists {
        tx.execute("INSERT INTO lists (id, title, blurb) VALUES (?1, ?2, ?3)", params![l.id, l.title, l.blurb])?;
        for (i, it) in l.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO items (list, position, name, note, url, date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![l.id, i as i64, it.name, it.note, it.url, it.date],
            )?;
        }
    }
    tx.commit()?;
    db.execute_batch("VACUUM;")?;
    // Four bytes at offset 60 of every SQLite file are the application's to use. See incident 206.
    db.pragma_update(None, "user_version", press::DUCK)?;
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
        world.rooms.iter().map(|r| r.front.doors.len()).sum::<usize>(),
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
                if let Err(why) = verify(&path, &world) {
                    eprintln!("the offline copy failed its inspection: {why}");
                    let _ = std::fs::remove_file(&path);
                    return ExitCode::FAILURE;
                }
                let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                println!("wrote {} ({bytes} bytes), reopened it read-only and checked it against the building", path.display());
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
