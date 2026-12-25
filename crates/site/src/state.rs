//! The little that the site remembers, kept in D1 (SQLite).
//!
//! Counts are per room, never per visitor. Nothing here records who anyone is.

use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use worker::*;

static READY: AtomicBool = AtomicBool::new(false);

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS visits (room TEXT PRIMARY KEY, n INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID;";

async fn db(env: &Env) -> Result<D1Database> {
    let db = env.d1("DB")?;
    if !READY.load(Ordering::Relaxed) {
        db.exec(SCHEMA).await?;
        READY.store(true, Ordering::Relaxed);
    }
    Ok(db)
}

#[derive(Deserialize)]
struct Count {
    n: f64,
}

/// Count one visit to a room and return the new total. Storage trouble is never the
/// visitor's problem: on any error the page is served without a count.
pub async fn visit(env: &Env, room: &str) -> Option<u64> {
    let attempt = async {
        let db = db(env).await?;
        let row = query!(&db, "INSERT INTO visits (room, n) VALUES (?1, 1) ON CONFLICT (room) DO UPDATE SET n = n + 1 RETURNING n", room)?
            .first::<Count>(None)
            .await?;
        Ok::<_, Error>(row.map(|c| c.n as u64))
    };
    match attempt.await {
        Ok(n) => n,
        Err(e) => {
            console_warn!("visit counter unavailable: {e}");
            None
        }
    }
}
