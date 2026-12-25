//! The little that the site remembers, kept in D1 (SQLite).
//!
//! A request count per page and the guestbook. Nothing here records who anyone is: no
//! addresses, no cookies, no user agents.

use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use worker::*;

static READY: AtomicBool = AtomicBool::new(false);

const SCHEMA: [&str; 4] = [
    "CREATE TABLE IF NOT EXISTS pellets (id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL)",
    "CREATE TABLE IF NOT EXISTS hits (page TEXT PRIMARY KEY, n INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS guestbook (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, kind TEXT NOT NULL, family TEXT NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL, removed TEXT)",
    "CREATE TABLE IF NOT EXISTS limits (bucket TEXT PRIMARY KEY, n INTEGER NOT NULL) WITHOUT ROWID",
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
    /// Per-page counts as last seen by this isolate, with when they were read.
    static COUNTS: RefCell<HashMap<String, (u64, u64)>> = RefCell::new(HashMap::new());
}

async fn count_in_db(env: &Env, page: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(&db, "INSERT INTO hits (page, n) VALUES (?1, 1) ON CONFLICT (page) DO UPDATE SET n = n + 1 RETURNING n", page)?
        .first::<N>(None)
        .await?;
    Ok(row.map(|c| c.n as u64))
}

/// Count one request for a page and return the running total.
///
/// The first request an isolate sees waits for the database, so the number is exact. For the
/// next minute the count is kept in memory and written in the background, so the page does
/// not wait on storage. Storage trouble is never the visitor's problem: no count, no error.
pub async fn hit(env: &Env, ctx: &Context, page: &'static str) -> Option<u64> {
    let now = now_ms();
    let cached = COUNTS.with(|c| c.borrow().get(page).copied());
    if let Some((n, read_at)) = cached {
        if now.saturating_sub(read_at) < 60_000 {
            let next = n + 1;
            COUNTS.with(|c| c.borrow_mut().insert(page.to_string(), (next, read_at)));
            let env = env.clone();
            ctx.wait_until(async move {
                if let Err(e) = count_in_db(&env, page).await {
                    console_warn!("hit counter: {e}");
                }
            });
            return Some(next);
        }
    }
    match count_in_db(env, page).await {
        Ok(Some(n)) => {
            COUNTS.with(|c| c.borrow_mut().insert(page.to_string(), (n, now)));
            Some(n)
        }
        Ok(None) => None,
        Err(e) => {
            console_warn!("hit counter unavailable: {e}");
            None
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    pub id: f64,
    pub name: String,
    pub kind: String,
    pub family: String,
    pub body: String,
    pub at: f64,
    pub removed: Option<String>,
}

/// Guestbook entries, newest first. `None` means the book could not be read.
pub async fn entries(env: &Env, before: Option<u64>, limit: u32) -> Option<Vec<Entry>> {
    let attempt = async {
        let db = db(env).await?;
        let before = before.map(|b| b as f64).unwrap_or(9.0e15);
        query!(
            &db,
            "SELECT id, name, kind, family, body, at, removed FROM guestbook WHERE id < ?1 ORDER BY id DESC LIMIT ?2",
            before,
            limit
        )?
        .all()
        .await?
        .results::<Entry>()
    };
    match attempt.await {
        Ok(rows) => Some(rows),
        Err(e) => {
            console_warn!("guestbook unavailable: {e}");
            None
        }
    }
}

/// Add an entry and return its number, or `None` if the same text is already among the
/// fifty most recent entries still standing. The check and the insert are one statement,
/// so two identical entries arriving together cannot both get in.
pub async fn sign(env: &Env, name: &str, kind: &str, family: &str, body: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(
        &db,
        "INSERT INTO guestbook (name, kind, family, body, at) SELECT ?1, ?2, ?3, ?4, ?5 WHERE NOT EXISTS (
           SELECT 1 FROM (SELECT body FROM guestbook WHERE removed IS NULL ORDER BY id DESC LIMIT 50) WHERE body = ?4
         ) RETURNING id AS n",
        name,
        kind,
        family,
        body,
        now_ms() as f64
    )?
    .first::<N>(None)
    .await?;
    Ok(row.map(|r| r.n as u64))
}

/// Take an entry out of the book. Its words are deleted; its number and the reason stay.
pub async fn remove(env: &Env, id: u64, reason: &str) -> Result<bool> {
    let db = db(env).await?;
    let done = query!(
        &db,
        "UPDATE guestbook SET body = '', name = '', removed = ?2 WHERE id = ?1 AND removed IS NULL RETURNING id AS n",
        id as f64,
        reason
    )?
    .first::<N>(None)
    .await?;
    Ok(done.is_some())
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

#[derive(Deserialize)]
struct At {
    at: f64,
}

thread_local! {
    /// When each live pellet of dry ice went in, as last read by this isolate, and when that was.
    static PELLETS: RefCell<Option<(Vec<u64>, u64)>> = const { RefCell::new(None) };
}

/// The dry ice in the site. Read from the database at most every ten seconds per isolate,
/// so a page does not wait on storage for decoration. Storage trouble means no fog, not an error.
pub async fn fog(env: &Env, fresh: bool) -> site_core::fog::Pool {
    use site_core::fog::{LIFETIME_MS, Pool};
    let now = now_ms();
    // Somebody who has just dropped a pellet is shown the truth, not what this copy of the
    // site happened to remember from a few seconds ago.
    if let Some((dropped, read_at)) = PELLETS.with(|p| p.borrow().clone()).filter(|_| !fresh) {
        if now.saturating_sub(read_at) < 10_000 {
            return Pool::at(now, &dropped);
        }
    }
    let attempt = async {
        let db = db(env).await?;
        query!(&db, "SELECT at FROM pellets WHERE at > ?1 ORDER BY at", now.saturating_sub(LIFETIME_MS) as f64)?
            .all()
            .await?
            .results::<At>()
    };
    match attempt.await {
        Ok(rows) => {
            let dropped: Vec<u64> = rows.iter().map(|r| r.at as u64).collect();
            PELLETS.with(|p| *p.borrow_mut() = Some((dropped.clone(), now)));
            Pool::at(now, &dropped)
        }
        Err(e) => {
            console_warn!("fog unavailable: {e}");
            Pool::default()
        }
    }
}

/// Drop one pellet in. `Ok(false)` means the site already holds as many as it will take.
/// The count and the insert are one statement, so the limit holds under a rush.
pub async fn drop_pellet(env: &Env) -> Result<bool> {
    use site_core::fog::{FULL, LIFETIME_MS};
    let db = db(env).await?;
    let now = now_ms();
    let live_since = now.saturating_sub(LIFETIME_MS) as f64;
    let row = query!(
        &db,
        "INSERT INTO pellets (at) SELECT ?1 WHERE (SELECT count(*) FROM pellets WHERE at > ?2) < ?3 RETURNING id AS n",
        now as f64,
        live_since,
        FULL as f64
    )?
    .first::<N>(None)
    .await?;
    // Pellets that have gone are swept out. Nothing else is kept about them.
    let _ = query!(&db, "DELETE FROM pellets WHERE at <= ?1", live_since)?.run().await;
    PELLETS.with(|p| *p.borrow_mut() = None);
    Ok(row.is_some())
}
