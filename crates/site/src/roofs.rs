//! The roofs: where each thing is, and the steps that change it.
//!
//! What the rules are is written in `site_core::roof`. This file keeps the one record they
//! need: a line for each thing that is not lying, undented, on the roof it began on. A line
//! says which roof the thing is on, whose hand it is in if it is in one, and what kind of
//! thing it is: the kind it was when it was first touched, which it keeps. A thing in a
//! hand is on the roof its carrier last stepped to. Reading a roof changes nothing: a reader
//! who carries something crosses with a step, and the step is what moves the thing. Nothing
//! else is kept: no visitor, no address, no count of anybody.
//!
//! How a step is kept safe. Each is one transaction that begins by letting go of everything
//! whose carrier has stopped, so that inside it a hand that holds something is a live one. A
//! step that has to know what is carried before it can decide (a run, a blow) reads first,
//! and then every statement it writes names what it decided on: the ticket, the very roof,
//! the very thing. If any of that has changed in between, the statement changes nothing and
//! the reader is told their hands are empty. So two readers reaching for one thing cannot
//! both come away with it, a thing put down is never in two places, and a ticket never holds
//! two things (the record's own index refuses it).

use crate::state::{db, now_ms, number, whole};
use crate::{Visit, respond, respond_doc};
use serde::Deserialize;
use site_core::doc::{Doc, Link};
use site_core::negotiate::Format;
use site_core::roof::{self, Did, Just, Outcome, Row, Step, View};
use std::collections::HashMap;
use worker::{D1Database, D1PreparedStatement, Env, Error, Response, Result, console_error, query};

/// How many steps that changed something may be taken on all the roofs together in one hour,
/// and how many of the lighter kind that only carries a thing from one roof to the next.
const STEPS_PER_HOUR: u64 = 3000;
const CROSSINGS_PER_HOUR: u64 = 12_000;

// The heap queries below name these numbers: twelve are shown and can be taken, and one more
// is asked for, to know whether there is more.
const _: () = assert!(roof::HEAP == 12 && roof::FURTHEST == 4);

const COLUMNS: &str = "origin, roof, hand, at, dented, kind";

#[derive(Deserialize)]
struct Raw {
    origin: f64,
    roof: f64,
    hand: Option<String>,
    at: f64,
    dented: f64,
    kind: Option<String>,
}

impl From<Raw> for Row {
    fn from(r: Raw) -> Row {
        let kind = r.kind.as_deref().and_then(roof::kind_named);
        Row { origin: whole(r.origin), roof: whole(r.roof), hand: r.hand, at: whole(r.at), dented: r.dented != 0.0, kind }
    }
}

#[derive(Deserialize)]
struct Moved {
    origin: f64,
    roof: f64,
}

/// A thing lying undented on the roof it began on needs no line, provided the line says
/// nothing the roof would not say today: a line that names another kind is what keeps a
/// thing somebody has carried from turning into something else, and it stays.
async fn forget_if_home(db: &D1Database, origin: u64) {
    let wrote = query!(
        db,
        "DELETE FROM roof_things WHERE origin = ?1 AND roof = ?1 AND hand IS NULL AND dented = 0 AND (kind IS NULL OR kind = ?2)",
        number(origin),
        roof::kind(origin).key
    );
    let done = match wrote {
        Ok(statement) => statement.run().await.map(|_| ()),
        Err(e) => Err(e),
    };
    if let Err(e) = done {
        console_error!("a line that was no longer needed was not removed: {e}");
    }
}

#[derive(Deserialize)]
struct Count {
    n: f64,
}

#[derive(Deserialize)]
struct Gap {
    gap: f64,
}

/// A wide gap's line in the record of carpets.
#[derive(Deserialize)]
struct Laid {
    gap: f64,
    down: f64,
    times: f64,
}

/// The lines of the record that touch roof `n`: its own thing's, the next roof's own thing's,
/// the one `ticket` is for, the top of what lies here, and the top of what lies on the next.
/// `also` is one more thing whose line is wanted, because the address makes a claim about it.
/// It only reads.
async fn look(env: &Env, n: u64, ticket: Option<&str>, also: Option<u64>) -> Result<(Vec<Row>, u64, roof::Carpets)> {
    let db = db(env).await?;
    let now = now_ms();
    // A thing whose carrier's last step is this old or older is lying where they stood.
    let stale = number(now.saturating_sub(roof::IDLE_MS));
    let (here, there, other) = (number(n), number(n + 1), number(also.unwrap_or(n)));
    let own = format!("SELECT {COLUMNS} FROM roof_things WHERE origin IN (?1, ?2, ?3)");
    let mut steps: Vec<D1PreparedStatement> = Vec::new();
    match ticket {
        Some(t) => steps.push(query!(&db, &format!("{own} OR hand = ?4"), here, there, other, t)?),
        None => steps.push(query!(&db, &own, here, there, other)?),
    }
    // What lies on a roof is what was put down there and what a stopped carrier still has a
    // line for. Each is read newest first from the index; `View::from_rows` puts the two in
    // one order, by when each came to be lying, which is the order a step would leave them in.
    let lying = |most: &str| {
        format!(
            "SELECT * FROM (SELECT {COLUMNS} FROM roof_things WHERE roof = ?1 AND origin != ?1 AND hand IS NULL ORDER BY at DESC, origin LIMIT {most}) UNION ALL SELECT * FROM (SELECT {COLUMNS} FROM roof_things WHERE roof = ?1 AND origin != ?1 AND hand IS NOT NULL AND at <= ?2 ORDER BY at DESC, origin LIMIT {most})"
        )
    };
    steps.push(query!(&db, &lying("13"), here, stale)?);
    if n == 1 {
        // On roof 1 the things that came furthest hang first, however long ago they were hung.
        let furthest =
            format!("SELECT {COLUMNS} FROM roof_things WHERE roof = ?1 AND origin != ?1 AND hand IS NULL ORDER BY origin DESC LIMIT 4");
        steps.push(query!(&db, &furthest, here)?);
    }
    if n < roof::TOP {
        steps.push(query!(&db, &lying("1"), there, stale)?);
    }
    // And the carpets, where there is a wide gap for one: across the gap ahead, and across
    // the gap just crossed.
    let carpeted = roof::wide(n) || (n > 1 && roof::wide(n - 1));
    if carpeted {
        steps.push(query!(&db, "SELECT gap, down, times FROM roof_carpets WHERE gap IN (?1, ?2)", here, number(n.saturating_sub(1)))?);
    }
    let answers = db.batch(steps).await?;
    let (lines, laid) = match answers.split_last() {
        Some((carpets, lines)) if carpeted => (lines, carpets.results::<Laid>()?),
        _ => (answers.as_slice(), Vec::new()),
    };
    let mut rows = Vec::new();
    for answer in lines {
        rows.extend(answer.results::<Raw>()?.into_iter().map(Row::from));
    }
    let across = |gap: u64| {
        laid.iter().find(|l| gap > 0 && whole(l.gap) == gap).map_or_else(roof::Carpet::default, |l| roof::Carpet {
            down: l.down > 0.0,
            times: u32::try_from(whole(l.times)).unwrap_or(u32::MAX).min(roof::PRINTS),
        })
    };
    Ok((rows, now, roof::Carpets { ahead: across(n), behind: across(n.saturating_sub(1)) }))
}

/// What a ticket holds, if it holds anything: one line, read on its own.
async fn held_by(db: &D1Database, ticket: &str, now: u64) -> Result<Option<Row>> {
    let sql = format!("SELECT {COLUMNS} FROM roof_things WHERE hand = ?1");
    let row = query!(db, &sql, ticket)?.first::<Raw>(None).await?.map(Row::from);
    Ok(row.filter(|r| r.held(now)))
}

/// The two statements every step begins with. A thing whose carrier has stopped is let go
/// of: it is lying, since the moment the carrier's half hour ran out. (A line that names no
/// kind, for a thing lying undented on its own roof, says nothing and is forgotten; one that
/// names a kind is kept, because here nobody can ask what that roof would begin with today.) After
/// these, within the same transaction, a line with a hand is a thing somebody holds.
fn let_go(db: &D1Database, now: u64) -> Result<[D1PreparedStatement; 2]> {
    let stale = number(now.saturating_sub(roof::IDLE_MS));
    Ok([
        query!(db, "DELETE FROM roof_things WHERE hand IS NOT NULL AND at <= ?1 AND roof = origin AND dented = 0 AND kind IS NULL", stale)?,
        query!(db, "UPDATE roof_things SET hand = NULL, at = at + ?2 WHERE hand IS NOT NULL AND at <= ?1", stale, number(roof::IDLE_MS))?,
    ])
}

/// A new ticket: sixteen hex digits nobody can guess. If the platform cannot make one, there
/// is no ticket, and the step that wanted it fails.
fn fresh_ticket() -> Result<String> {
    use worker::js_sys::{Function, Reflect, global};
    use worker::wasm_bindgen::{JsCast, JsValue};
    let uuid = Reflect::get(&global(), &JsValue::from_str("crypto")).ok().and_then(|crypto| {
        let make = Reflect::get(&crypto, &JsValue::from_str("randomUUID")).ok()?.dyn_into::<Function>().ok()?;
        make.call0(&crypto).ok()?.as_string()
    });
    // A version 4 UUID is random except for six fixed bits near its middle, so its first eight
    // and last eight hex digits are sixty-four random bits.
    let hex: String = uuid.unwrap_or_default().chars().filter(char::is_ascii_hexdigit).map(|c| c.to_ascii_lowercase()).collect();
    if hex.len() == 32 { Ok(format!("{}{}", &hex[..8], &hex[24..])) } else { Err(Error::RustError("no source of random tickets".into())) }
}

/// What reaching for a thing came to.
enum Took {
    /// It is in the reader's hand under this ticket. What their old ticket held has been let
    /// go of: `let_go` is that thing and the roof it is lying on now, if there was one.
    Yes { ticket: String, let_go: Option<(u64, u64)> },
    /// It was not lying here to be taken.
    Gone,
}

/// Take the thing that began on roof `id` from roof `n`, and let go of whatever `old` was
/// holding. Either both happen or neither does.
async fn take(env: &Env, n: u64, id: u64, old: Option<&str>) -> Result<Took> {
    let db = db(env).await?;
    let fresh = fresh_ticket()?;
    let now = now_ms();
    let (here, thing, at) = (number(n), number(id), number(now));
    let mut steps: Vec<D1PreparedStatement> = let_go(&db, now)?.into();
    if id == n {
        // A thing nobody has touched has no line yet. It is lying on its own roof. Its line
        // names what kind of thing it is today, and it stays that kind from now on.
        steps.push(query!(
            &db,
            "INSERT INTO roof_things (origin, roof, hand, at, dented, kind) VALUES (?1, ?1, ?2, ?3, 0, ?4) ON CONFLICT (origin) DO NOTHING",
            thing,
            fresh,
            at,
            roof::kind(id).key
        )?);
    }
    // One that has a line can be taken if it lies here, and is the roof's own or in the top
    // twelve of what has been left. If the line was made just above, this changes nothing.
    steps.push(query!(
        &db,
        "UPDATE roof_things SET hand = ?1, at = ?2 WHERE origin = ?3 AND roof = ?4 AND hand IS NULL AND (origin = ?4 OR origin IN (SELECT origin FROM roof_things WHERE roof = ?4 AND origin != ?4 AND hand IS NULL ORDER BY at DESC, origin LIMIT 12))",
        fresh,
        at,
        thing,
        here
    )?);
    let let_go_at = old.map(|_| steps.len());
    if let Some(old) = old {
        // Only if the new ticket now holds something does the old one let go. What it held
        // stays on the roof it is on, which is this one if the reader carried it here. If
        // that is its own roof and it is undented it needs no line; otherwise it lies there.
        steps.push(query!(
            &db,
            "UPDATE roof_things SET hand = NULL, at = ?3 WHERE hand = ?1 AND EXISTS (SELECT 1 FROM roof_things WHERE hand = ?2) RETURNING origin, roof",
            old,
            fresh,
            at
        )?);
    }
    let holder_at = steps.len();
    steps.push(query!(&db, "SELECT origin, roof FROM roof_things WHERE origin = ?1 AND hand = ?2", thing, fresh)?);
    let answers = db.batch(steps).await?;
    let got = answers.get(holder_at).map(worker::D1Result::results::<Moved>).transpose()?.is_some_and(|rows| !rows.is_empty());
    if !got {
        return Ok(Took::Gone);
    }
    let let_go = match let_go_at.and_then(|i| answers.get(i)) {
        Some(answer) => answer.results::<Moved>()?.first().map(|m| (whole(m.origin), whole(m.roof))),
        None => None,
    };
    // If what was let go of is lying on its own roof, it may need no line any more.
    if let Some((origin, _)) = let_go.filter(|(origin, on)| origin == on) {
        forget_if_home(&db, origin).await;
    }
    Ok(Took::Yes { ticket: fresh, let_go })
}

/// Put down on roof `n` what `ticket` holds there. Says which thing it was, if it held one.
/// With `only`, nothing is put down unless it is that very thing.
async fn put(env: &Env, n: u64, ticket: &str, only: Option<u64>) -> Result<Option<u64>> {
    let db = db(env).await?;
    let now = now_ms();
    let (here, at) = (number(n), number(now));
    let mut steps: Vec<D1PreparedStatement> = let_go(&db, now)?.into();
    steps.push(match only {
        Some(id) => query!(
            &db,
            "UPDATE roof_things SET hand = NULL, at = ?1 WHERE hand = ?2 AND roof = ?3 AND origin = ?4 RETURNING origin, roof",
            at,
            ticket,
            here,
            number(id)
        )?,
        None => query!(
            &db,
            "UPDATE roof_things SET hand = NULL, at = ?1 WHERE hand = ?2 AND roof = ?3 RETURNING origin, roof",
            at,
            ticket,
            here
        )?,
    });
    // If that was the roof's own thing, undented, and still the kind the roof begins with, it
    // needs no line.
    steps.push(query!(
        &db,
        "DELETE FROM roof_things WHERE origin = ?1 AND roof = ?1 AND hand IS NULL AND dented = 0 AND (kind IS NULL OR kind = ?2)",
        here,
        roof::kind(n).key
    )?);
    let answers = db.batch(steps).await?;
    Ok(answers.get(2).map(worker::D1Result::results::<Moved>).transpose()?.and_then(|rows| rows.first().map(|m| whole(m.origin))))
}

/// Carry what `ticket` holds from roof `from`, where it must be, to roof `to`. With `only`,
/// nothing is carried unless it is that very thing.
async fn carry(env: &Env, from: u64, to: u64, ticket: &str, only: Option<u64>) -> Result<bool> {
    let db = db(env).await?;
    let now = now_ms();
    let (at, there, here) = (number(now), number(to), number(from));
    let mut steps: Vec<D1PreparedStatement> = let_go(&db, now)?.into();
    steps.push(match only {
        Some(id) => query!(
            &db,
            "UPDATE roof_things SET roof = ?1, at = ?2 WHERE hand = ?3 AND roof = ?4 AND origin = ?5 RETURNING origin, roof",
            there,
            at,
            ticket,
            here,
            number(id)
        )?,
        None => query!(
            &db,
            "UPDATE roof_things SET roof = ?1, at = ?2 WHERE hand = ?3 AND roof = ?4 RETURNING origin, roof",
            there,
            at,
            ticket,
            here
        )?,
    });
    let answers = db.batch(steps).await?;
    Ok(answers.get(2).map(worker::D1Result::results::<Moved>).transpose()?.is_some_and(|rows| !rows.is_empty()))
}

/// Dent the thing that began on roof `id`, lying on roof `n`, with the thing `with` that
/// `ticket` holds there. It dents only if all of that is still so, only once, and only what
/// can be reached: the roof's own thing or the top twelve of what has been left. A blow that
/// lands is a step, so the carrier's half hour starts again; one that does not changes nothing.
async fn dent(env: &Env, n: u64, id: u64, ticket: &str, with: u64) -> Result<bool> {
    let db = db(env).await?;
    let now = now_ms();
    let (here, thing, at, held) = (number(n), number(id), number(now), number(with));
    let mut steps: Vec<D1PreparedStatement> = let_go(&db, now)?.into();
    // The blow lands only while that very thing is in that very hand on this very roof.
    let swings = "EXISTS (SELECT 1 FROM roof_things WHERE hand = ?2 AND roof = ?1 AND origin = ?3)";
    steps.push(if id == n {
        // The roof's own thing may have no line yet: it is lying here untouched.
        let sql = format!(
                        "INSERT INTO roof_things (origin, roof, hand, at, dented, kind) SELECT ?1, ?1, NULL, ?4, 1, ?5 WHERE {swings} ON CONFLICT (origin) DO UPDATE SET dented = 1 WHERE roof_things.roof = ?1 AND roof_things.hand IS NULL AND roof_things.dented = 0 RETURNING origin, roof"
        );
        query!(&db, &sql, here, ticket, held, at, roof::kind(id).key)?
    } else {
                // What can be reached is what the page shows: the top twelve of what has been left,
        // and on roof 1 the four that came furthest and then the latest eight.
        let top = "SELECT origin FROM roof_things WHERE roof = ?1 AND origin != ?1 AND hand IS NULL";
        let reach = if n == 1 {
            let furthest = format!("{top} ORDER BY origin DESC LIMIT 4");
            format!("(origin IN ({furthest}) OR origin IN ({top} AND origin NOT IN ({furthest}) ORDER BY at DESC, origin LIMIT 8))")
        } else {
            format!("origin IN ({top} ORDER BY at DESC, origin LIMIT 12)")
        };
        let sql = format!("UPDATE roof_things SET dented = 1 WHERE origin = ?4 AND roof = ?1 AND hand IS NULL AND dented = 0 AND {swings} AND {reach} RETURNING origin, roof");
        query!(&db, &sql, here, ticket, held, thing)?
    });
    let answers = db.batch(steps).await?;
    let landed = answers.get(2).map(worker::D1Result::results::<Moved>).transpose()?.is_some_and(|rows| !rows.is_empty());
    if landed {
        // Nothing depends on this being in the same transaction: it only says the carrier
        // moved, and it names the same hand, roof and thing. The blow has landed whether or
        // not this is written.
        let moved =
            match query!(&db, "UPDATE roof_things SET at = ?1 WHERE hand = ?2 AND roof = ?3 AND origin = ?4", at, ticket, here, held) {
                Ok(statement) => statement.run().await.map(|_| ()),
                Err(e) => Err(e),
            };
        if let Err(e) = moved {
            console_error!("a blow landed and its carrier's step was not kept: {e}");
        }
    }
    Ok(landed)
}

/// The hour's bucket for one kind of step.
fn bucket(what: &str) -> String {
    format!("{what}:{}", now_ms() / 3_600_000)
}

/// Whether the hour still has room for a step of this kind. Reading it counts nothing, so a
/// request that changes nothing cannot use the hour up for everybody else. If the count
/// cannot be read, there is no room.
async fn room_for(env: &Env, what: &str, max: u64) -> bool {
    let read = async {
        let db = db(env).await?;
        let row = query!(&db, "SELECT n FROM limits WHERE bucket = ?1", bucket(what))?.first::<Count>(None).await?;
        Ok::<_, Error>(row.map_or(0, |c| whole(c.n)))
    };
    match read.await {
        Ok(n) => n < max,
        Err(e) => {
            console_error!("the roofs' limit could not be read, so nothing is moved: {e}");
            false
        }
    }
}

/// A step changed something: count it against the hour.
async fn count(env: &Env, what: &str) {
    let wrote = async {
        let db = db(env).await?;
        query!(&db, "INSERT INTO limits (bucket, n) VALUES (?1, 1) ON CONFLICT (bucket) DO UPDATE SET n = n + 1", bucket(what))?
            .run()
            .await?;
        Ok::<_, Error>(())
    };
    if let Err(e) = wrote.await {
        console_error!("a step on the roofs was not counted: {e}");
    }
}

/// Go to a roof after a step. The address carries the reader's ticket and what just happened.
fn go(v: &Visit, n: u64, hand: Option<&str>, just: Option<Just>) -> Result<Response> {
    let mut query: Vec<String> = Vec::new();
    if let Some(hand) = hand {
        query.push(format!("hand={hand}"));
    }
    if let Some(just) = just {
        query.push(format!("just={}", just.word()));
    }
    // A reader who asked for a step in one format lands on a page in the same one.
    let path = format!("/roof/{n}");
    let base = if v.format == Format::Html { path } else { v.ctx.url(&path, v.format) };
    let to = if query.is_empty() { base } else { format!("{base}?{}", query.join("&")) };
    let mut res = Response::ok(format!("{to}\n"))?.with_status(303);
    let h = res.headers_mut();
    h.set("location", &to)?;
    h.set("cache-control", "no-store")?;
    h.set("content-type", "text/uri-list; charset=utf-8")?;
    if site_core::world::SITE.draft {
        h.set("x-robots-tag", "noindex, nofollow")?;
    }
    Ok(res)
}

/// Where a step's answer points, as a request for that roof: the path without its format, and
/// what its address carries. `None` if the answer is not a step's.
pub fn led_to(answered: &Response, origin: &str) -> Option<site_core::mcp::Op> {
    if answered.status_code() != 303 {
        return None;
    }
    let to = answered.headers().get("location").ok().flatten()?;
    let rest = to.strip_prefix(origin).unwrap_or(&to);
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let path = [".md", ".txt", ".json"].iter().find_map(|s| path.strip_suffix(s)).unwrap_or(path);
    roof::parse(path)?;
    let fields = query.split('&').filter_map(|pair| pair.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Some(site_core::mcp::Op { post: false, path: path.to_string(), fields })
}

/// Any roof, read. A record that cannot be read just now is an untouched roof, which is what
/// a roof is until somebody touches it.
async fn page(v: &mut Visit, env: &Env, n: u64) -> Result<Response> {
    let ticket = v.query.get("hand").and_then(|h| roof::ticket(h)).map(str::to_string);
    let claimed = v.query.get("just").and_then(|j| Just::read(j));
    // A claim about a thing on another roof is checked against that thing's own line.
    let also = match claimed {
        Some(Just::Fell(_, id) | Just::TookLeaving(id, _) | Just::Threw(id, _)) => Some(id),
        _ => None,
    };
    let (rows, now, carpets, unread) = match look(env, n, ticket.as_deref(), also).await {
        Ok((rows, now, carpets)) => (rows, now, carpets, false),
        Err(e) => {
            console_error!("the roofs could not be read: {e}");
            (Vec::new(), now_ms(), roof::Carpets::default(), true)
        }
    };
    let mut seen = View::from_rows(n, ticket.as_deref(), &rows, now, v.ctx.fog.grams());
    seen.carpets = carpets;
    seen.settle(claimed);
    seen.did = v.query.get("do").and_then(|d| Did::read(d));
    // The page's own links to itself (its other formats, its other speeds) keep the ticket
    // only while it holds something here. A ticket that holds nothing is not passed on.
    if let Some((_, held)) = &seen.hand {
        let carried = format!("hand={held}");
        v.ctx.query = if v.ctx.query.is_empty() { carried } else { format!("{}&{carried}", v.ctx.query) };
    }
    let doc = roof::doc(&seen);
    let mut res = if v.format == Format::Json {
        let mut body = doc.json(&v.ctx);
        body["roof"] = roof::json(&seen);
        // An untouched roof is a useful fallback for a first visit. Never let
        // it make things disappear from an open window on a failed read.
        if unread {
            body["roof"]["unread"] = true.into();
        }
        respond(body.to_string(), 200, &doc.path, v)?
    } else if v.format == Format::Html {
        let (bit, _) = site_core::latch::play(v.query.get("h").map_or("", String::as_str));
        let mut html = roof::drawing(&seen, bit.latch.lamp());
        html.push_str("<div class=\"roof-story\">\n");
        html.push_str(&doc.html_fragment(&v.ctx));
        html.push_str("</div>\n");
        let page = site_core::html::plain_page(&doc.title, &doc.description, &doc.path, &html, &v.ctx);
        respond(page, 200, &doc.path, v)?
    } else {
        respond_doc(&doc, 200, v)?
    };
    // What is on a roof changes whenever anybody does anything.
    res.headers_mut().set("cache-control", "no-store")?;
    Ok(res)
}

/// A step needs a POST, and a roof needs a GET.
fn wrong_method(v: &Visit, n: u64, step: Option<Step>) -> Result<Response> {
    let doc = match step {
        Some(_) => Doc::new("Nothing to read here", v.path.clone())
            .para("This address takes a POST and answers nothing else. The buttons on the roof send it.")
            .links(vec![Link::new(format!("Roof {n}"), format!("/roof/{n}"), "")]),
        None => Doc::new("Nothing to post here", v.path.clone())
            .para("A roof only answers GET. What can be done on one is on its page.")
            .links(vec![Link::new(format!("Roof {n}"), format!("/roof/{n}"), "")]),
    };
    let mut res = respond_doc(&doc, 405, v)?;
    res.headers_mut().set("allow", if step.is_some() { "POST, OPTIONS" } else { "GET, HEAD, OPTIONS" })?;
    Ok(res)
}

/// What a step came to: where the reader is now, with which ticket in the address, what the
/// page there should say, and whether anything in the record changed.
struct Done {
    roof: u64,
    hand: Option<String>,
    just: Option<Just>,
    changed: bool,
    /// Roofs, besides the one the step was taken on, where what lies or is pinned changed.
    also: Vec<u64>,
}

impl Done {
    /// Nothing changed. The reader's ticket stays in the address, so that the page they land
    /// on can say where what they were carrying is.
    fn nothing(roof: u64, ticket: Option<&str>, just: Option<Just>) -> Done {
        Done { roof, hand: ticket.map(str::to_string), just, changed: false, also: Vec::new() }
    }
}

/// Roll up the carpets a dry run from roof `n` rides over, in one transaction, and say which.
/// A carpet carries one runner: each is taken up by the run that uses it, and a runner who
/// finds that somebody else has just used one stops at that lip like any other. Only carpets
/// the run can reach are touched: one that lies past a gap with no carpet stays down.
///
/// When something is carried, the stride was read from what is in hand. So every statement
/// names that ticket, that roof and that thing, and if the hand has lost it in between, no
/// carpet moves.
async fn ride(env: &Env, n: u64, grams: f64, held: Option<(&str, &Row)>, back: bool) -> Result<Vec<u64>> {
    let lips = roof::lips(n, grams, held.map(|(_, row)| row.thing()), back);
    if lips.is_empty() {
        return Ok(Vec::new());
    }
    let db = db(env).await?;
    let mut steps: Vec<D1PreparedStatement> = Vec::new();
    if held.is_some() {
        steps.extend(let_go(&db, now_ms())?);
    }
    let before = steps.len();
    // Furthest first. Each statement asks whether every nearer carpet is down, and when it
    // asks, the nearer ones have not been rolled up yet. The gaps are numbers worked out here,
    // never anything a visitor sent.
    for (i, lip) in lips.iter().enumerate().rev() {
        let nearer = lips[..i].iter().map(u64::to_string).collect::<Vec<_>>().join(", ");
        let reachable = if i == 0 {
            String::new()
        } else {
            format!(" AND (SELECT count(*) FROM roof_carpets WHERE gap IN ({nearer}) AND down = 1) = {i}")
        };
        let roll = format!("UPDATE roof_carpets SET down = 0 WHERE gap = {lip} AND down = 1{reachable}");
        steps.push(match held {
            Some((ticket, row)) => query!(
                &db,
                &format!("{roll} AND EXISTS (SELECT 1 FROM roof_things WHERE hand = ?1 AND roof = ?2 AND origin = ?3) RETURNING gap"),
                ticket,
                number(n),
                number(row.origin)
            )?,
            None => db.prepare(format!("{roll} RETURNING gap")),
        });
    }
    let answers = db.batch(steps).await?;
    let mut ridden = Vec::new();
    for answer in answers.iter().skip(before) {
        ridden.extend(answer.results::<Gap>()?.into_iter().map(|g| whole(g.gap)));
    }
    ridden.sort_unstable();
    Ok(ridden)
}

/// A run, on or back. What is carried decides it, so that is read first; then whatever is
/// written names the very thing that was read.
async fn run(v: &Visit, env: &Env, n: u64, ticket: Option<&str>, back: bool) -> Result<Done> {
    let grams = v.ctx.fog.grams();
    let held = match ticket {
        Some(t) => held_by(&db(env).await?, t, now_ms()).await?.filter(|r| r.roof == n),
        None => None,
    };
    let carrying = held.as_ref().map(Row::thing);
    let ridden = ride(env, n, grams, ticket.zip(held.as_ref()), back).await?;
    let outcome = roof::run_over(n, grams, carrying, back, &ridden).0;
    // The gaps whose carpets rolled up, and the roofs either side of each.
    let rolled: Vec<u64> = ridden.iter().flat_map(|gap| [*gap, gap + 1]).collect();
    // What the page says on arriving: nowhere, over a carpet (which the runner should know
    // they used up, wherever they then came down), short of the stride, or simply there.
    let arrival = |to: u64, stopped: bool| match (to == n, ridden.is_empty(), stopped) {
        (true, _, _) => Just::Balked,
        (false, false, _) => Just::Rolled,
        (false, true, true) => Just::Short,
        (false, true, false) => Just::Landed,
    };
    let (to, stopped) = match outcome {
        Outcome::Stops(to) => (to, true),
        Outcome::Lands(to) | Outcome::Falls(to) => (to, false),
    };
    // Empty boots, or boots that find what they held has left their hand between the look
    // and the leap: the page they land on says what became of it. A carpet that rolled up
    // is said either way, because it did.
    let unburdened = |keep: bool| Done {
        roof: to,
        hand: ticket.map(str::to_string),
        just: Some(arrival(to, stopped)).filter(|j| keep || matches!(j, Just::Balked | Just::Rolled)),
        changed: !ridden.is_empty(),
        also: rolled.clone(),
    };
    let (Some(held), Some(t)) = (held, ticket) else {
        return Ok(unburdened(true));
    };
    match outcome {
        Outcome::Falls(to) => Ok(put(env, n, t, Some(held.origin)).await?.map_or_else(
            || unburdened(false),
            |id| Done { roof: to, hand: None, just: Some(Just::Fell(n, id)), changed: true, also: Vec::new() },
        )),
        _ if to == n => Ok(Done::nothing(n, ticket, Some(Just::Balked))),
        _ => {
            if carry(env, n, to, t, Some(held.origin)).await? {
                Ok(Done { roof: to, hand: Some(t.to_string()), just: Some(arrival(to, stopped)), changed: true, also: rolled.clone() })
            } else {
                Ok(unburdened(false))
            }
        }
    }
}

/// Pin the carpet down across the wide gap behind roof `n`. It costs the one who does it
/// nothing, and it is there for the next runner. Says whether it was this step that pinned it.
async fn stamp(env: &Env, n: u64) -> Result<bool> {
    let db = db(env).await?;
    let pinned = query!(
        &db,
                "INSERT INTO roof_carpets (gap, down, times, at) VALUES (?1, 1, 1, ?2) \
         ON CONFLICT (gap) DO UPDATE SET down = 1, times = MIN(roof_carpets.times + 1, 1000000), at = excluded.at WHERE roof_carpets.down = 0 \
         RETURNING gap",
        number(n - 1),
        number(now_ms())
    )?
    .all()
    .await?
    .results::<Gap>()?;
    Ok(!pinned.is_empty())
}

/// Throw what `ticket` holds on roof `n`. How far it goes depends on what it is, so that is
/// read first, and the throw names the very thing that was read. It lies where it lands.
async fn throw(env: &Env, n: u64, ticket: &str) -> Result<Option<(u64, u64)>> {
    let db = db(env).await?;
    let now = now_ms();
    let Some(held) = held_by(&db, ticket, now).await?.filter(|r| r.roof == n) else { return Ok(None) };
    let to = roof::throw_to(n, held.thing());
    let mut steps: Vec<D1PreparedStatement> = let_go(&db, now)?.into();
    steps.push(query!(
        &db,
        "UPDATE roof_things SET roof = ?1, hand = NULL, at = ?2 WHERE hand = ?3 AND roof = ?4 AND origin = ?5 RETURNING origin, roof",
        number(to),
        number(now),
        ticket,
        number(n),
        number(held.origin)
    )?);
    let answers = db.batch(steps).await?;
    let thrown = answers.get(2).map(worker::D1Result::results::<Moved>).transpose()?.is_some_and(|rows| !rows.is_empty());
    if !thrown {
        return Ok(None);
    }
    // Thrown onto the very roof it began on, it may need no line any more.
    if to == held.origin {
        forget_if_home(&db, held.origin).await;
    }
    Ok(Some((held.origin, to)))
}

/// Reach for the thing that began on roof `id`, lying on roof `n`.
async fn reach_for(env: &Env, n: u64, id: u64, ticket: Option<&str>) -> Result<Done> {
    // A roof where nothing began has nothing of its own to reach for.
    if id == n && roof::empty(n) {
        return Ok(Done::nothing(n, ticket, Some(Just::Gone)));
    }
    // A landmark's own thing is part of its roof.
    if id == n && roof::fixed(id) {
        return Ok(Done::nothing(n, ticket, Some(Just::Fixed)));
    }
    // What hangs on roof 1 has been given to it. A thing that is not hanging there is
    // simply not there to be taken.
    if n == 1 {
        let db = db(env).await?;
        let stale = number(now_ms().saturating_sub(roof::IDLE_MS));
        let hangs = query!(
            &db,
            "SELECT origin, roof FROM roof_things WHERE origin = ?1 AND roof = 1 AND (hand IS NULL OR at <= ?2)",
            number(id),
            stale
        )?
        .first::<Moved>(None)
        .await?
        .is_some();
        if hangs {
            return Ok(Done::nothing(n, ticket, Some(Just::Fixed)));
        }
        // Not hanging here. Reaching for the thing in one's own hand says nothing;
        // reaching for anything else finds it gone, as on any other roof.
        let own = match ticket {
            Some(t) => held_by(&db, t, now_ms()).await?.is_some_and(|r| r.origin == id),
            None => false,
        };
        return Ok(Done::nothing(n, ticket, (!own).then_some(Just::Gone)));
    }
    match take(env, n, id, ticket).await? {
        Took::Yes { ticket: fresh, let_go } => {
            let just = match let_go {
                Some((old, on)) if on == n => Just::Swapped(old),
                Some((old, on)) => Just::TookLeaving(old, on),
                None => Just::Took,
            };
            Ok(Done { roof: n, hand: Some(fresh), just: Some(just), changed: true, also: Vec::new() })
        }
        Took::Gone => {
            // Reaching for the thing already in one's own hand is not losing a race.
            let own = match ticket {
                Some(t) => held_by(&db(env).await?, t, now_ms()).await?.is_some_and(|r| r.origin == id),
                None => false,
            };
            Ok(Done::nothing(n, ticket, (!own).then_some(Just::Gone)))
        }
    }
}

/// One step, decided and carried out.
async fn carry_out(v: &Visit, env: &Env, n: u64, step: Step, ticket: Option<&str>, thing: Option<u64>) -> Result<Done> {
    match step {
        Step::Take => match thing {
            Some(id) => reach_for(env, n, id, ticket).await,
            None => Ok(Done::nothing(n, ticket, None)),
        },
        Step::Put => match ticket {
            Some(t) => match put(env, n, t, None).await? {
                Some(id) => Ok(Done { roof: n, hand: None, just: Some(Just::Put(id)), changed: true, also: Vec::new() }),
                None => Ok(Done::nothing(n, ticket, None)),
            },
            None => Ok(Done::nothing(n, None, None)),
        },
        Step::Stamp => {
            let pinned = n > 1 && roof::wide(n - 1) && stamp(env, n).await?;
            Ok(Done {
                roof: n,
                hand: ticket.map(str::to_string),
                just: pinned.then_some(Just::Stamped),
                changed: pinned,
                also: if pinned { vec![n - 1] } else { Vec::new() },
            })
        }
        Step::Throw => match ticket {
            Some(t) => match throw(env, n, t).await? {
                Some((id, to)) => Ok(Done { roof: n, hand: None, just: Some(Just::Threw(id, to)), changed: true, also: Vec::new() }),
                None => Ok(Done::nothing(n, ticket, None)),
            },
            None => Ok(Done::nothing(n, None, None)),
        },
        Step::Cross | Step::Back => {
            // There is no roof before the first or after the last, so there is no step.
            let to = match step {
                Step::Cross if n < roof::TOP => n + 1,
                Step::Back if n > 1 => n - 1,
                _ => return Ok(Done::nothing(n, ticket, None)),
            };
            let came = match ticket {
                Some(t) => carry(env, n, to, t, None).await?,
                None => false,
            };
            Ok(Done { roof: to, hand: ticket.map(str::to_string), just: None, changed: came, also: Vec::new() })
        }
        Step::Run if n < roof::TOP => run(v, env, n, ticket, false).await,
        Step::RunBack if n > 1 => run(v, env, n, ticket, true).await,
        Step::Run | Step::RunBack => Ok(Done::nothing(n, ticket, None)),
        Step::Hit => {
            let (Some(t), Some(id)) = (ticket, thing) else { return Ok(Done::nothing(n, ticket, None)) };
            if id == n && roof::empty(n) {
                return Ok(Done::nothing(n, ticket, None));
            }
            let held = held_by(&db(env).await?, t, now_ms()).await?.filter(|r| r.roof == n && r.thing().is("heavy"));
            let dented = match held {
                Some(held) => dent(env, n, id, t, held.origin).await?,
                None => false,
            };
            Ok(Done { roof: n, hand: Some(t.to_string()), just: dented.then_some(Just::Dented), changed: dented, also: Vec::new() })
        }
    }
}

/// One of the steps.
async fn step(v: &Visit, env: &Env, n: u64, step: Step, fields: &HashMap<String, String>) -> Result<Response> {
    // A form on somebody else's site may not move things about on a visitor's behalf.
    if v.sent_from.as_deref().is_some_and(|from| from != v.ctx.origin) {
        let doc = Doc::new("Nothing moved", format!("/roof/{n}")).para("That request was sent from another site, so nothing was moved.");
        return respond_doc(&doc, 403, v);
    }
    let field = |name: &str| fields.get(name).or_else(|| v.query.get(name)).map(String::as_str);
    let ticket = field("hand").and_then(roof::ticket);
    let thing = field("thing").and_then(|t| t.parse::<u64>().ok()).filter(|id| (1..=roof::TOP).contains(id));
    let (what, max) = match step {
        Step::Cross | Step::Back => ("roof-walk", CROSSINGS_PER_HOUR),
        _ => ("roof", STEPS_PER_HOUR),
    };
    // A step that cannot change anything is answered without asking the database anything.
    let pointless = match step {
        Step::Take => thing.is_none(),
        Step::Put => ticket.is_none(),
        Step::Throw => ticket.is_none() || n >= roof::TOP,
        Step::Stamp => n <= 1 || !roof::wide(n - 1),
        Step::Hit => ticket.is_none() || thing.is_none(),
        Step::Cross | Step::Run => n >= roof::TOP,
        Step::Back | Step::RunBack => n <= 1,
    };
    if pointless {
        return go(v, n, ticket, None);
    }
    // Empty boots on a run change nothing, unless the run meets a wide gap dry, where it may
    // roll up a carpet. A step that only reads is not held to the limit on steps that write.
    let only_reads = ticket.is_none()
        && match step {
            Step::Run => roof::lips(n, v.ctx.fog.grams(), None, false).is_empty(),
            Step::RunBack => true,
            _ => false,
        };
    if !only_reads && !room_for(env, what, max).await {
        return go(v, n, ticket, Some(Just::Busy));
    }
    match carry_out(v, env, n, step, ticket, thing).await {
        Ok(done) => {
            if done.changed {
                count(env, what).await;
                // Whoever has one of these roofs open is told to look again: what lay there
                // has changed. A thing in somebody's hand is on no roof, so carrying one past
                // tells nobody anything.
                let mut touched: Vec<u64> = match done.just {
                    Some(Just::Took | Just::Swapped(_) | Just::Put(_) | Just::Dented | Just::Stamped) => vec![n],
                    Some(Just::Threw(_, to) | Just::TookLeaving(_, to)) => vec![n, to],
                    Some(Just::Fell(from, _)) => vec![from],
                    _ => Vec::new(),
                };
                touched.extend(done.also.iter().copied());
                touched.sort_unstable();
                touched.dedup();
                touched.truncate(roof::TOLD);
                crate::room::roofs_changed(env, &touched).await;
            }
            go(v, done.roof, done.hand.as_deref(), done.just)
        }
        Err(e) => {
            console_error!("a step on the roofs was not kept: {e}");
            let doc = Doc::new("Nothing moved", format!("/roof/{n}"))
                .para("The roofs could not be reached just now, so nothing was moved. Try again in a minute.")
                .links(vec![Link::new(format!("Roof {n}"), format!("/roof/{n}"), "")]);
            respond_doc(&doc, 503, v)
        }
    }
}

/// Anything under `/roof`.
pub async fn answer(v: &mut Visit, fields: Option<HashMap<String, String>>, env: &Env, n: u64, asked: Option<Step>) -> Result<Response> {
    match (fields, asked) {
        (None, None) => page(v, env, n).await,
        (Some(fields), Some(asked)) => step(v, env, n, asked, &fields).await,
        (None, Some(_)) | (Some(_), None) => wrong_method(v, n, asked),
    }
}
