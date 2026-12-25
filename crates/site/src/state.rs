//! The little that the site remembers, kept in D1 (SQLite).
//!
//! A visit count per room, the log of waves, and the notes in Study Hall. The log and the
//! wall are append-only: nothing a visitor leaves is silently replaced.
//! Nothing here records who anyone is: no addresses, no cookies, no user agents.

use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use worker::*;

static READY: AtomicBool = AtomicBool::new(false);

const SCHEMA: [&str; 5] = [
    "CREATE TABLE IF NOT EXISTS visits (room TEXT PRIMARY KEY, n INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS waves (n INTEGER PRIMARY KEY AUTOINCREMENT, gesture TEXT NOT NULL, kind TEXT NOT NULL, family TEXT NOT NULL, at INTEGER NOT NULL)",
    "CREATE TABLE IF NOT EXISTS cells (id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, family TEXT NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL, revoked TEXT)",
    "CREATE TABLE IF NOT EXISTS limits (bucket TEXT PRIMARY KEY, n INTEGER NOT NULL) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS notes (k TEXT PRIMARY KEY, v TEXT NOT NULL, at INTEGER NOT NULL) WITHOUT ROWID",
];

async fn db(env: &Env) -> Result<D1Database> {
    let db = env.d1("DB")?;
    if !READY.load(Ordering::Relaxed) {
        db.batch(SCHEMA.iter().map(|sql| db.prepare(*sql)).collect()).await?;
        READY.store(true, Ordering::Relaxed);
    }
    Ok(db)
}

pub fn now_ms() -> u64 {
    Date::now().as_millis()
}

#[derive(Deserialize)]
struct N {
    n: f64,
}

thread_local! {
    /// Per-room counts as last seen by this isolate, with when they were read.
    static COUNTS: RefCell<HashMap<String, (u64, u64)>> = RefCell::new(HashMap::new());
}

async fn count_in_db(env: &Env, room: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(&db, "INSERT INTO visits (room, n) VALUES (?1, 1) ON CONFLICT (room) DO UPDATE SET n = n + 1 RETURNING n", room)?
        .first::<N>(None)
        .await?;
    Ok(row.map(|c| c.n as u64))
}

/// Count one visit to a room and return the running total.
///
/// The first visit an isolate sees waits for the database, so the number is exact. For the
/// next minute the count is kept in memory and written in the background, so the page does
/// not wait on storage. Storage trouble is never the visitor's problem: no count, no error.
pub async fn visit(env: &Env, ctx: &Context, room: &'static str) -> Option<u64> {
    let now = now_ms();
    let cached = COUNTS.with(|c| c.borrow().get(room).copied());
    if let Some((n, read_at)) = cached {
        if now.saturating_sub(read_at) < 60_000 {
            let next = n + 1;
            COUNTS.with(|c| c.borrow_mut().insert(room.to_string(), (next, read_at)));
            let env = env.clone();
            ctx.wait_until(async move {
                if let Err(e) = count_in_db(&env, room).await {
                    console_warn!("visit counter: {e}");
                }
            });
            return Some(next);
        }
    }
    match count_in_db(env, room).await {
        Ok(Some(n)) => {
            COUNTS.with(|c| c.borrow_mut().insert(room.to_string(), (n, now)));
            Some(n)
        }
        Ok(None) => None,
        Err(e) => {
            console_warn!("visit counter unavailable: {e}");
            None
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Wave {
    pub n: f64,
    pub gesture: String,
    pub kind: String,
    pub family: String,
    pub at: f64,
}

/// Waves, newest first, optionally only those older than wave number `before`.
/// `None` means the log could not be read, which is not the same as an empty log.
pub async fn waves(env: &Env, before: Option<u64>, limit: u32) -> Option<Vec<Wave>> {
    let attempt = async {
        let db = db(env).await?;
        let before = before.map(|b| b as f64).unwrap_or(9.0e15);
        query!(&db, "SELECT n, gesture, kind, family, at FROM waves WHERE n < ?1 ORDER BY n DESC LIMIT ?2", before, limit)?
            .all()
            .await?
            .results::<Wave>()
    };
    match attempt.await {
        Ok(rows) => Some(rows),
        Err(e) => {
            console_warn!("waves unavailable: {e}");
            None
        }
    }
}

/// Add a wave to the log. Returns its number.
pub async fn add_wave(env: &Env, gesture: &str, kind: &str, family: &str) -> Result<u64> {
    let db = db(env).await?;
    let row = query!(
        &db,
        "INSERT INTO waves (gesture, kind, family, at) VALUES (?1, ?2, ?3, ?4) RETURNING n",
        gesture,
        kind,
        family,
        now_ms() as f64
    )?
    .first::<N>(None)
    .await?;
    row.map(|r| r.n as u64).ok_or_else(|| Error::RustError("the wave was not stored".into()))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cell {
    pub id: f64,
    pub kind: String,
    pub family: String,
    pub body: String,
    pub at: f64,
    pub revoked: Option<String>,
}

/// Notes on the wall, newest first. `None` means the wall could not be read.
pub async fn cells(env: &Env, before: Option<u64>, limit: u32) -> Option<Vec<Cell>> {
    let attempt = async {
        let db = db(env).await?;
        let before = before.map(|b| b as f64).unwrap_or(9.0e15);
        query!(&db, "SELECT id, kind, family, body, at, revoked FROM cells WHERE id < ?1 ORDER BY id DESC LIMIT ?2", before, limit)?
            .all()
            .await?
            .results::<Cell>()
    };
    match attempt.await {
        Ok(rows) => Some(rows),
        Err(e) => {
            console_warn!("wall unavailable: {e}");
            None
        }
    }
}

pub async fn cell(env: &Env, id: u64) -> Option<Cell> {
    let attempt = async {
        let db = db(env).await?;
        query!(&db, "SELECT id, kind, family, body, at, revoked FROM cells WHERE id = ?1", id as f64)?.first::<Cell>(None).await
    };
    attempt.await.unwrap_or(None)
}

/// Pin a note to the wall and return its cell number, or `None` if the same text is already
/// among the fifty most recent notes still standing. The check and the insert are one
/// statement, so two identical notes arriving together cannot both get in.
pub async fn add_cell(env: &Env, kind: &str, family: &str, body: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(
        &db,
        "INSERT INTO cells (kind, family, body, at) SELECT ?1, ?2, ?3, ?4 WHERE NOT EXISTS (
           SELECT 1 FROM (SELECT body FROM cells WHERE revoked IS NULL ORDER BY id DESC LIMIT 50) WHERE body = ?3
         ) RETURNING id AS n",
        kind,
        family,
        body,
        now_ms() as f64
    )?
    .first::<N>(None)
    .await?;
    Ok(row.map(|r| r.n as u64))
}

/// Withdraw a note. The text is deleted; the number and the reason stay on the wall.
pub async fn revoke(env: &Env, id: u64, reason: &str) -> Result<bool> {
    let db = db(env).await?;
    let done =
        query!(&db, "UPDATE cells SET body = '', revoked = ?2 WHERE id = ?1 AND revoked IS NULL RETURNING id AS n", id as f64, reason)?
            .first::<N>(None)
            .await?;
    Ok(done.is_some())
}

#[derive(Deserialize)]
struct Note {
    v: String,
}

/// One small fact the building has written down for itself, by name.
pub async fn get_note(env: &Env, key: &str) -> Option<String> {
    let attempt = async {
        let db = db(env).await?;
        query!(&db, "SELECT v FROM notes WHERE k = ?1", key)?.first::<Note>(None).await
    };
    attempt.await.ok().flatten().map(|n| n.v)
}

pub async fn put_note(env: &Env, key: &str, value: &str) -> Result<()> {
    let db = db(env).await?;
    query!(
        &db,
        "INSERT INTO notes (k, v, at) VALUES (?1, ?2, ?3) ON CONFLICT (k) DO UPDATE SET v = ?2, at = ?3",
        key,
        value,
        now_ms() as f64
    )?
    .run()
    .await?;
    Ok(())
}

/// The front desk bell shares the visits table: it is one more thing that is counted.
const BELL: &str = "(bell)";

/// How many times the bell has been rung. `None` means the count could not be read.
pub async fn rings(env: &Env) -> Option<u64> {
    let attempt = async {
        let db = db(env).await?;
        let row = query!(&db, "SELECT n FROM visits WHERE room = ?1", BELL)?.first::<N>(None).await?;
        Ok::<_, Error>(row.map(|r| r.n as u64).unwrap_or(0))
    };
    attempt.await.ok()
}

/// Ring the bell once and return the new total.
pub async fn ring(env: &Env) -> Option<u64> {
    match count_in_db(env, BELL).await {
        Ok(n) => n,
        Err(e) => {
            console_warn!("the bell could not be counted: {e}");
            None
        }
    }
}

/// The like button on the balcony, counted the same way.
const HEART: &str = "(heart)";

pub async fn hearts(env: &Env) -> Option<u64> {
    let attempt = async {
        let db = db(env).await?;
        let row = query!(&db, "SELECT n FROM visits WHERE room = ?1", HEART)?.first::<N>(None).await?;
        Ok::<_, Error>(row.map(|r| r.n as u64).unwrap_or(0))
    };
    attempt.await.ok()
}

pub async fn heart(env: &Env) -> Option<u64> {
    count_in_db(env, HEART).await.ok().flatten()
}

/// A coarse, site-wide brake: at most `max` of something per hour. No per-visitor tracking.
pub async fn allow(env: &Env, what: &str, max: u64) -> bool {
    let attempt = async {
        let db = db(env).await?;
        let bucket = format!("{what}:{}", now_ms() / 3_600_000);
        let row =
            query!(&db, "INSERT INTO limits (bucket, n) VALUES (?1, 1) ON CONFLICT (bucket) DO UPDATE SET n = n + 1 RETURNING n", bucket)?
                .first::<N>(None)
                .await?;
        Ok::<_, Error>(row.map(|r| r.n as u64).unwrap_or(0))
    };
    match attempt.await {
        Ok(n) => n <= max,
        Err(e) => {
            console_warn!("limit check failed, refusing the write: {e}");
            false
        }
    }
}
