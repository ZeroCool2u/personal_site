//! The little that the site remembers, kept in D1 (SQLite).
//!
//! A request count per page, the guestbook, and one line per cold spell. Nothing here records
//! who anyone is: no addresses, no cookies, no user agents.

use serde::Deserialize;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use worker::{Context, D1Database, D1PreparedStatement, Date, Env, Error, Result, console_warn, query};

static READY: AtomicBool = AtomicBool::new(false);

const SCHEMA: [&str; 13] = [
    "CREATE TABLE IF NOT EXISTS pellets (id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL)",
    "CREATE TABLE IF NOT EXISTS hits (page TEXT PRIMARY KEY, n INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS guestbook (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, kind TEXT NOT NULL, family TEXT NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL, removed TEXT)",
    "CREATE TABLE IF NOT EXISTS limits (bucket TEXT PRIMARY KEY, n INTEGER NOT NULL) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS spells (id INTEGER PRIMARY KEY AUTOINCREMENT, began INTEGER NOT NULL, last_pellet INTEGER NOT NULL, pellets INTEGER NOT NULL, most_g REAL NOT NULL, clock REAL, ghz REAL, iced INTEGER)",
    "CREATE TABLE IF NOT EXISTS since (what TEXT PRIMARY KEY, at INTEGER NOT NULL) WITHOUT ROWID",
    // The roofs. One line for each thing that is not lying, undented, on the roof it began on:
    // the roof it is on, the ticket of the hand it is in if it is in one, when it last moved,
    // whether it is dented, and what kind of thing it was when it was first touched.
    "CREATE TABLE IF NOT EXISTS roof_things (origin INTEGER PRIMARY KEY, roof INTEGER NOT NULL, hand TEXT, at INTEGER NOT NULL, dented INTEGER NOT NULL DEFAULT 0, kind TEXT)",
    // What lies on a roof, newest on top; a ticket holds one thing and no more; and the
    // carriers who have stopped, found by when they last stepped.
    "CREATE INDEX IF NOT EXISTS roof_things_lying ON roof_things (roof, at DESC, origin, hand)",
    "CREATE UNIQUE INDEX IF NOT EXISTS roof_things_in_hand ON roof_things (hand) WHERE hand IS NOT NULL",
    "CREATE INDEX IF NOT EXISTS roof_things_carried_since ON roof_things (at) WHERE hand IS NOT NULL",
    // And, for the hooks of roof 1, what lies on a roof by how far it came.
    "CREATE INDEX IF NOT EXISTS roof_things_far ON roof_things (roof, origin DESC) WHERE hand IS NULL",
    // The wide gaps somebody has pinned a carpet across for the next runner: whether one is
    // down now, and how many times one has been pinned there.
    "CREATE TABLE IF NOT EXISTS roof_carpets (gap INTEGER PRIMARY KEY, down INTEGER NOT NULL, times INTEGER NOT NULL, at INTEGER NOT NULL)",
    // The record's first draft, which named no kinds. Only tests ever wrote to it.
    "DROP TABLE IF EXISTS things",
];

pub(crate) async fn db(env: &Env) -> Result<D1Database> {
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

/// When this copy of the program first answered anything, and how many requests it has
/// answered. A copy is started wherever somebody asks for the site and stopped when nobody
/// does, so both numbers are small and say nothing about anybody.
static WOKE: AtomicU64 = AtomicU64::new(0);
static ANSWERED: AtomicU64 = AtomicU64::new(0);

/// Count one request. The first one a copy sees is also the moment it woke.
pub fn count_request() {
    let _ = WOKE.compare_exchange(0, now_ms(), Ordering::Relaxed, Ordering::Relaxed);
    ANSWERED.fetch_add(1, Ordering::Relaxed);
}

/// How long this copy has been awake, in milliseconds, and how many requests it has answered.
#[must_use]
pub fn awake() -> (u64, u64) {
    (now_ms().saturating_sub(WOKE.load(Ordering::Relaxed)), ANSWERED.load(Ordering::Relaxed))
}

#[derive(Deserialize)]
struct NewestSpell {
    id: f64,
    last_pellet: f64,
}

/// Ask the database what the route page shows of it, and time the answer: the dry ice in the
/// pot and how many cold spells have ended, in one round trip. The tables are made ready
/// first, so that a copy's first request is not timed making them.
pub async fn asked(env: &Env) -> (site_core::hops::Hop, Option<site_core::hops::Kept>) {
    use site_core::fog::{LIFETIME_MS, Pool};
    use site_core::hops::{Hop, Kept};
    let Ok(db) = db(env).await else { return (Hop::Silent, None) };
    let began = now_ms();
    let read = async {
        let answers = db
            .batch(vec![
                query!(&db, "SELECT at FROM pellets WHERE at > ?1 ORDER BY at", number(began.saturating_sub(LIFETIME_MS)))?,
                db.prepare("SELECT id, last_pellet FROM spells ORDER BY id DESC LIMIT 1"),
            ])
            .await?;
        let pellets = answers.first().map(worker::D1Result::results::<At>).transpose()?.unwrap_or_default();
        let newest = answers.get(1).map(worker::D1Result::results::<NewestSpell>).transpose()?.unwrap_or_default();
        Ok::<_, Error>((pellets, newest))
    };
    let Ok((pellets, newest)) = read.await else { return (Hop::Silent, None) };
    let now = now_ms();
    let pool = Pool::at(now, &pellets.iter().map(|p| whole(p.at)).collect::<Vec<_>>());
    // Every spell but one under way has ended, and they are numbered as they happened.
    let spells =
        newest.first().map_or(0, |s| whole(s.id).saturating_sub(u64::from(whole(s.last_pellet).saturating_add(LIFETIME_MS) > now)));
    (Hop::Answered(now.saturating_sub(began)), Some(Kept { grams: pool.grams(), pellets: pool.pellets(), spells }))
}

#[derive(Deserialize)]
struct N {
    n: f64,
}

thread_local! {
    /// Per-page counts as last seen by this isolate, with when they were read.
    static COUNTS: RefCell<HashMap<String, (u64, u64)>> = RefCell::new(HashMap::new());
}

/// The database hands numbers back as JavaScript numbers. The counts, ids and times kept
/// here are whole, never negative and far below 2^53, so nothing is lost either way.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "whole, never negative and below 2^53: see above")]
#[must_use]
pub fn whole(n: f64) -> u64 {
    n as u64
}

/// The other way: a count, an id or a time, as the database wants it.
#[allow(clippy::cast_precision_loss, reason = "below 2^53: see above")]
#[must_use]
pub fn number(n: u64) -> f64 {
    n as f64
}

async fn count_in_db(env: &Env, page: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(&db, "INSERT INTO hits (page, n) VALUES (?1, 1) ON CONFLICT (page) DO UPDATE SET n = n + 1 RETURNING n", page)?
        .first::<N>(None)
        .await?;
    Ok(row.map(|c| whole(c.n)))
}

/// How many times a page has been requested, without this counting as one. `None` when the
/// counter cannot be read.
pub async fn peek(env: &Env, page: &str) -> Option<u64> {
    let db = db(env).await.ok()?;
    let row = query!(&db, "SELECT n FROM hits WHERE page = ?1", page).ok()?.first::<N>(None).await.ok()?;
    Some(row.map_or(0, |c| whole(c.n)))
}

/// A reader has asked for the way to the duck. Count them, and say how many had asked
/// before. `None` when the count could not be kept, which the page then leaves out.
pub async fn asked_the_way(env: &Env) -> Option<u64> {
    match count_in_db(env, "stuck:duck").await {
        Ok(n) => n.map(|n| n.saturating_sub(1)),
        Err(e) => {
            console_warn!("stuck counter: {e}");
            None
        }
    }
}

/// Count one request for a page and return the running total.
///
/// The first request an isolate sees waits for the database, so the number is exact. For the
/// next minute the count is kept in memory and written in the background, so the page does
/// not wait on storage. Storage trouble is never the visitor's problem: no count, no error.
pub async fn hit(env: &Env, ctx: &Context, page: &'static str) -> Option<u64> {
    let now = now_ms();
    let cached = COUNTS.with(|c| c.borrow().get(page).copied());
    if let Some((n, read_at)) = cached
        && now.saturating_sub(read_at) < 60_000
    {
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
    pub body: String,
    pub at: f64,
    pub removed: Option<String>,
}

/// Guestbook entries, newest first. `None` means the book could not be read.
pub async fn entries(env: &Env, before: Option<u64>, limit: u32) -> Option<Vec<Entry>> {
    let attempt = async {
        let db = db(env).await?;
        let before = before.map_or(9.0e15, number);
        query!(&db, "SELECT id, name, kind, body, at, removed FROM guestbook WHERE id < ?1 ORDER BY id DESC LIMIT ?2", before, limit)?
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
pub async fn sign(env: &Env, name: &str, kind: &str, body: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let row = query!(
        &db,
        "INSERT INTO guestbook (name, kind, family, body, at) SELECT ?1, ?2, '', ?3, ?4 WHERE NOT EXISTS (
           SELECT 1 FROM (SELECT body FROM guestbook WHERE removed IS NULL ORDER BY id DESC LIMIT 50) WHERE body = ?3
         ) RETURNING id AS n",
        name,
        kind,
        body,
        number(now_ms())
    )?
    .first::<N>(None)
    .await?;
    Ok(row.map(|r| whole(r.n)))
}

/// Take an entry out of the book. Its words are deleted; its number and the reason stay.
pub async fn remove(env: &Env, id: u64, reason: &str) -> Result<bool> {
    let db = db(env).await?;
    let done = query!(
        &db,
        "UPDATE guestbook SET body = '', name = '', removed = ?2 WHERE id = ?1 AND removed IS NULL RETURNING id AS n",
        number(id),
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
        Ok::<_, Error>(row.map_or(0, |r| whole(r.n)))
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
/// When each live pellet went in, read from the database now. Nothing is remembered and
/// nothing remembered is used.
async fn pellets(env: &Env) -> Result<Vec<u64>> {
    let db = db(env).await?;
    let since = number(now_ms().saturating_sub(site_core::fog::LIFETIME_MS));
    let rows = query!(&db, "SELECT at FROM pellets WHERE at > ?1 ORDER BY at", since)?.all().await?.results::<At>()?;
    Ok(rows.iter().map(|r| whole(r.at)).collect())
}

/// The dry ice read afresh, with the moment it was read at: for anything that puts a time
/// beside an amount of ice and signs the two together. The moment is taken after the
/// database has answered, and the pool is aged to exactly that moment.
///
/// # Errors
///
/// When the database cannot be read. What this copy of the site happens to remember from
/// an earlier request is never used instead.
pub async fn fog_now(env: &Env) -> Result<(site_core::fog::Pool, u64)> {
    let dropped = pellets(env).await?;
    let now = now_ms();
    PELLETS.with(|p| *p.borrow_mut() = Some((dropped.clone(), now)));
    Ok((site_core::fog::Pool::at(now, &dropped), now))
}

pub async fn fog(env: &Env, fresh: bool) -> site_core::fog::Pool {
    use site_core::fog::Pool;
    let now = now_ms();
    // Somebody who has just dropped a pellet is shown the truth, not what this copy of the
    // site happened to remember from a few seconds ago.
    if let Some((dropped, read_at)) = PELLETS.with(|p| p.borrow().clone()).filter(|_| !fresh)
        && now.saturating_sub(read_at) < 10_000
    {
        return Pool::at(now, &dropped);
    }
    match pellets(env).await {
        Ok(dropped) => {
            PELLETS.with(|p| *p.borrow_mut() = Some((dropped.clone(), now)));
            Pool::at(now, &dropped)
        }
        Err(e) => {
            console_warn!("fog unavailable: {e}");
            Pool::default()
        }
    }
}

/// Drop one pellet in, and say when it went in. `Ok(None)` means the site already holds as
/// many as it will take. The count and the insert are one statement, so the limit holds under
/// a rush.
pub async fn drop_pellet(env: &Env) -> Result<Option<u64>> {
    use site_core::fog::{FULL, LIFETIME_MS};
    let db = db(env).await?;
    let now = now_ms();
    let live_since = number(now.saturating_sub(LIFETIME_MS));
    let row = query!(
        &db,
        "INSERT INTO pellets (at) SELECT ?1 WHERE (SELECT count(*) FROM pellets WHERE at > ?2) < ?3 RETURNING id AS n",
        number(now),
        live_since,
        number(u64::try_from(FULL).unwrap_or(u64::MAX))
    )?
    .first::<N>(None)
    .await?;
    // Pellets that have gone are swept out. Nothing else is kept about them.
    let _ = query!(&db, "DELETE FROM pellets WHERE at <= ?1", live_since)?.run().await;
    PELLETS.with(|p| *p.borrow_mut() = None);
    Ok(row.map(|_| now))
}

/// How many lines of the record of cold spells are kept. More than are ever listed.
const SPELLS_KEPT: u64 = 96;

/// A pellet has gone in, at `at`, and the pot now holds `pot_g`. If a cold spell is under way
/// it is longer by this pellet. If the pot was dry, a new one begins with it. The three
/// statements are one transaction, so two pellets at once cannot begin two spells.
///
/// Both statements look only at the newest line. A pellet belongs to it if the pellet and the
/// spell overlap: the spell's last pellet was still there when this one went in, and this one
/// was still there when the spell began (two first pellets can arrive in either order). A
/// new line is begun only if the newest is over as of this pellet. So a pellet that arrives
/// badly late, after a later spell has begun, joins nothing and begins nothing: it can
/// neither stretch that spell back across a dry pot nor be written in after it.
///
/// # Errors
///
/// When the database cannot be written.
pub async fn spell_fed(env: &Env, at: u64, pot_g: f64) -> Result<()> {
    let db = db(env).await?;
    let (at, life) = (number(at), number(site_core::fog::LIFETIME_MS));
    let steps: Vec<D1PreparedStatement> = vec![
        query!(
            &db,
            "UPDATE spells SET began = min(began, ?1), last_pellet = max(last_pellet, ?1), pellets = pellets + 1, most_g = max(most_g, ?2) WHERE id = (SELECT max(id) FROM spells) AND last_pellet + ?3 > ?1 AND ?1 + ?3 > began",
            at,
            pot_g,
            life
        )?,
        query!(
            &db,
            "INSERT INTO spells (began, last_pellet, pellets, most_g) SELECT ?1, ?1, 1, ?2 WHERE NOT EXISTS (SELECT 1 FROM spells WHERE id = (SELECT max(id) FROM spells) AND last_pellet + ?3 > ?1)",
            at,
            pot_g,
            life
        )?,
        query!(&db, "DELETE FROM spells WHERE id <= (SELECT max(id) FROM spells) - ?1", number(SPELLS_KEPT))?,
    ];
    db.batch(steps).await?;
    Ok(())
}

thread_local! {
    /// The fastest page the spell under way is known to have served, and when the pot that
    /// spell is in will be empty. It saves writing the same line on every request.
    static SERVED: Cell<(u64, f64)> = const { Cell::new((0, 0.0)) };
}

/// When the pot this copy last read will be empty: the newest pellet it knows of, plus a
/// pellet's lifetime. This is the pellets' own times, so it does not drift with how long a
/// request took or how old the reading is. It can be too early (a pellet this copy has not
/// heard of yet) and never too late, so a spell that has ended is never taken for one that
/// is still going.
fn pot_ends() -> Option<u64> {
    PELLETS.with(|p| {
        p.borrow().as_ref().and_then(|(dropped, _)| dropped.iter().max().map(|at| at.saturating_add(site_core::fog::LIFETIME_MS)))
    })
}

#[derive(Deserialize)]
struct LiveSpell {
    clock: Option<f64>,
}

/// A page was served while there was dry ice in the pot. If it ran faster than any page the
/// spell under way has served, the spell's line says so. The page does not wait for that.
/// What is kept is a speed: not the page, and nothing about who read it.
///
/// After writing, the line is read back, and what this copy remembers is what the line holds.
/// If there is no line for that moment (the pellet's spell is not written yet, or the page
/// was served across the end of one) nothing is remembered, and the next page tries again.
pub fn spell_served(env: &Env, ctx: &Context, pool: &site_core::fog::Pool, cpu: site_core::clock::Reading) {
    if pool.is_empty() || cpu.tripped() {
        return;
    }
    let now = now_ms();
    let Some(until) = pot_ends().filter(|until| *until > now) else {
        // This copy does not know when the pot ends, so it remembers nothing and writes.
        SERVED.set((0, 0.0));
        return spell_fastest(env, ctx, now, cpu, 0);
    };
    let (known_until, written) = SERVED.get();
    if now < known_until && f64::from(cpu.effective) <= written {
        SERVED.set((until.max(known_until), written));
        return;
    }
    SERVED.set((until, f64::from(cpu.effective)));
    spell_fastest(env, ctx, now, cpu, until);
}

/// Write a page's speed into the line of the spell that was under way at `now`, if it is the
/// fastest so far, and remember what that line then holds.
fn spell_fastest(env: &Env, ctx: &Context, now: u64, cpu: site_core::clock::Reading, until: u64) {
    let (clock, ghz) = (f64::from(cpu.effective), site_core::clock::ghz(cpu.effective));
    let iced = cpu.effective > site_core::processor::dry_ceiling();
    let env = env.clone();
    ctx.wait_until(async move {
        let wrote = async {
            let db = db(&env).await?;
            let life = number(site_core::fog::LIFETIME_MS);
            // The spell must have begun by `now` as well as not be over: a write that is
            // carried out late must not land in the spell that came after.
            let answers = db
                .batch(vec![
                    query!(
                        &db,
                        "UPDATE spells SET clock = ?2, ghz = ?3, iced = ?4 WHERE id = (SELECT max(id) FROM spells) AND began <= ?1 AND last_pellet + ?5 > ?1 AND (clock IS NULL OR clock < ?2)",
                        number(now),
                        clock,
                        ghz,
                        u32::from(iced),
                        life
                    )?,
                    query!(&db, "SELECT clock FROM spells WHERE id = (SELECT max(id) FROM spells) AND began <= ?1 AND last_pellet + ?2 > ?1", number(now), life)?,
                ])
                .await?;
            let found = answers.get(1).map(worker::D1Result::results::<LiveSpell>).transpose()?.unwrap_or_default();
            Ok::<_, Error>(found.first().map(|row| row.clock.unwrap_or(0.0)))
        };
        match wrote.await {
            Ok(Some(kept)) if until > 0 => SERVED.set((until.max(SERVED.get().0), kept)),
            Ok(_) => SERVED.set((0, 0.0)),
            Err(e) => {
                console_warn!("fastest page not kept: {e}");
                SERVED.set((0, 0.0));
            }
        }
    });
}

#[derive(Deserialize)]
struct SpellRow {
    id: f64,
    began: f64,
    last_pellet: f64,
    pellets: f64,
    most_g: f64,
    clock: Option<f64>,
    ghz: Option<f64>,
    iced: Option<f64>,
}

/// The record of cold spells, read now. `None` when it cannot be read, which the page says
/// rather than showing an empty record.
pub async fn spells(env: &Env) -> Option<site_core::spells::Record> {
    use site_core::spells::{Fastest, Record, SHOWN, Spell};
    let read = async {
        let db = db(env).await?;
        let shown = number(u64::try_from(SHOWN).unwrap_or(48) + 1);
        let answers = db
            .batch(vec![
                query!(
                    &db,
                    "SELECT id, began, last_pellet, pellets, most_g, clock, ghz, iced FROM spells ORDER BY id DESC LIMIT ?1",
                    shown
                )?,
                db.prepare("SELECT at FROM since WHERE what = 'spells'"),
            ])
            .await?;
        let rows = answers.first().map(worker::D1Result::results::<SpellRow>).transpose()?.unwrap_or_default();
        let since = answers.get(1).map(worker::D1Result::results::<At>).transpose()?.and_then(|r| r.first().map(|a| whole(a.at)));
        Ok::<_, Error>((since, rows))
    };
    match read.await {
        Ok((since, rows)) => {
            let newest: Vec<Spell> = rows
                .iter()
                .map(|r| Spell {
                    number: whole(r.id),
                    began: whole(r.began),
                    last_pellet: whole(r.last_pellet),
                    pellets: whole(r.pellets),
                    most_g: r.most_g,
                    fastest: r.clock.zip(r.ghz).map(|(clock, ghz)| Fastest { clock, ghz, on_ice: r.iced.is_some_and(|i| i > 0.0) }),
                })
                .collect();
            Some(Record::from_newest(since, now_ms(), &newest))
        }
        Err(e) => {
            console_warn!("cold spells unavailable: {e}");
            None
        }
    }
}
