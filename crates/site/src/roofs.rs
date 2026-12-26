//! The roofs: where each thing is, and the four steps that change it.
//!
//! What the rules are is written in `site_core::roof`. This file keeps the one record they
//! need: a line for each thing that is not lying, undented, on the roof it began on. A line
//! says which roof the thing is on, and whose hand it is in if it is in one. A thing in a
//! hand is on the roof its carrier last stepped to. Reading a roof changes nothing: a reader
//! who carries something crosses with a step, and the step is what moves the thing. Nothing
//! else is kept: no visitor, no address, no count of anybody.
//!
//! Every step is one transaction, so that two readers reaching for the same thing cannot
//! both come away with it and a thing put down is never in two places.

use crate::state::{self, db, now_ms, number, whole};
use crate::{Visit, respond, respond_doc};
use serde::Deserialize;
use site_core::doc::{Doc, Link};
use site_core::negotiate::Format;
use site_core::roof::{self, Did, Just, Outcome, Row, Step, View};
use std::collections::HashMap;
use worker::{D1PreparedStatement, Env, Response, Result, console_error, query};

/// How many steps may be taken on all the roofs together in one hour, and how many of the
/// lighter kind that only carries a thing from one roof to the next.
const STEPS_PER_HOUR: u64 = 3000;
const CROSSINGS_PER_HOUR: u64 = 12_000;

// The heap query below asks for one more than is shown, to know whether there is more.
const _: () = assert!(roof::HEAP == 12);

#[derive(Deserialize)]
struct Raw {
    origin: f64,
    roof: f64,
    hand: Option<String>,
    at: f64,
    dented: f64,
}

impl From<Raw> for Row {
    fn from(r: Raw) -> Row {
        Row { origin: whole(r.origin), roof: whole(r.roof), hand: r.hand, at: whole(r.at), dented: r.dented != 0.0 }
    }
}

#[derive(Deserialize)]
struct Origin {
    origin: f64,
}

/// The lines of the record that touch roof `n`: its own thing's, the next roof's own thing's,
/// the one `ticket` is for, the top of what lies here, and the top of what lies on the next.
/// It only reads.
async fn look(env: &Env, n: u64, ticket: Option<&str>) -> Result<(Vec<Row>, u64)> {
    let db = db(env).await?;
    let now = now_ms();
    let (here, there, idle, at) = (number(n), number(n + 1), number(roof::IDLE_MS), number(now));
    let mut steps: Vec<D1PreparedStatement> = Vec::new();
    match ticket {
        Some(t) => steps.push(query!(
            &db,
            "SELECT origin, roof, hand, at, dented FROM things WHERE origin IN (?1, ?2) OR hand = ?3",
            here,
            there,
            t
        )?),
        None => steps.push(query!(&db, "SELECT origin, roof, hand, at, dented FROM things WHERE origin IN (?1, ?2)", here, there)?),
    }
    for (roof, most) in [(here, "13"), (there, "1")] {
        let sql = format!(
            "SELECT origin, roof, hand, at, dented FROM things WHERE roof = ?1 AND origin != ?1 AND (hand IS NULL OR at + ?2 <= ?3) ORDER BY at DESC LIMIT {most}"
        );
        steps.push(query!(&db, &sql, roof, idle, at)?);
    }
    let answers = db.batch(steps).await?;
    let mut rows = Vec::new();
    for answer in &answers {
        rows.extend(answer.results::<Raw>()?.into_iter().map(Row::from));
    }
    Ok((rows, now))
}

/// A new ticket: sixteen hex digits nobody can guess.
fn fresh_ticket() -> String {
    use worker::js_sys::{Function, Math, Reflect, global};
    use worker::wasm_bindgen::{JsCast, JsValue};
    let uuid = Reflect::get(&global(), &JsValue::from_str("crypto")).ok().and_then(|crypto| {
        let make = Reflect::get(&crypto, &JsValue::from_str("randomUUID")).ok()?.dyn_into::<Function>().ok()?;
        make.call0(&crypto).ok()?.as_string()
    });
    // A version 4 UUID is random except for six fixed bits near its middle, so its first eight
    // and last eight hex digits are sixty-four random bits.
    let hex: String = uuid.unwrap_or_default().chars().filter(char::is_ascii_hexdigit).map(|c| c.to_ascii_lowercase()).collect();
    if hex.len() == 32 {
        return format!("{}{}", &hex[..8], &hex[24..]);
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a random number below 2^32")]
    let half = || (Math::random() * 4_294_967_296.0) as u32;
    format!("{:08x}{:08x}", half(), half())
}

/// What reaching for a thing came to.
enum Took {
    /// It is in the reader's hand under this ticket; what they held before is lying here.
    Yes { ticket: String, put_down: Option<u64> },
    /// It was not lying here to be taken.
    Gone,
}

/// Take the thing that began on roof `id` from roof `n`, and put down here whatever `old`
/// was holding. Either both happen or neither does.
async fn take(env: &Env, n: u64, id: u64, old: Option<&str>) -> Result<Took> {
    let db = db(env).await?;
    let fresh = fresh_ticket();
    let (here, thing, idle, at) = (number(n), number(id), number(roof::IDLE_MS), number(now_ms()));
    let mut steps: Vec<D1PreparedStatement> = Vec::new();
    if id == n {
        // A thing nobody has touched has no line yet. It is lying on its own roof.
        steps.push(query!(
            &db,
            "INSERT INTO things (origin, roof, hand, at, dented) VALUES (?1, ?1, ?2, ?3, 0) ON CONFLICT (origin) DO NOTHING",
            thing,
            fresh,
            at
        )?);
    }
    // One that has a line can be taken if it lies here: put down, or left by a carrier who
    // has not moved for too long. If the line was made just above, this changes nothing.
    steps.push(query!(
        &db,
        "UPDATE things SET hand = ?1, at = ?2 WHERE origin = ?3 AND roof = ?4 AND (hand IS NULL OR at + ?5 <= ?2)",
        fresh,
        at,
        thing,
        here,
        idle
    )?);
    let put_down_at = old.map(|_| steps.len());
    if let Some(old) = old {
        // Only if the new ticket now holds something does the old one let go.
        steps.push(query!(
            &db,
            "UPDATE things SET hand = NULL, at = ?2 WHERE hand = ?3 AND at + ?4 > ?2 AND roof = ?1 AND EXISTS (SELECT 1 FROM things WHERE hand = ?5) RETURNING origin",
            here,
            at,
            old,
            idle,
            fresh
        )?);
    }
    let holder_at = steps.len();
    steps.push(query!(&db, "SELECT origin FROM things WHERE origin = ?1 AND hand = ?2", thing, fresh)?);
    // A thing put back on its own roof, undented, needs no line.
    steps.push(query!(&db, "DELETE FROM things WHERE origin = ?1 AND roof = ?1 AND hand IS NULL AND dented = 0", here)?);
    let answers = db.batch(steps).await?;
    let got = answers.get(holder_at).map(worker::D1Result::results::<Origin>).transpose()?.is_some_and(|rows| !rows.is_empty());
    if !got {
        return Ok(Took::Gone);
    }
    let put_down = match put_down_at.and_then(|i| answers.get(i)) {
        Some(answer) => answer.results::<Origin>()?.first().map(|o| whole(o.origin)),
        None => None,
    };
    Ok(Took::Yes { ticket: fresh, put_down })
}

/// Put down on roof `n` what `ticket` holds. Says which thing it was, if it held one here.
async fn put(env: &Env, n: u64, ticket: &str) -> Result<Option<u64>> {
    let db = db(env).await?;
    let (here, idle, at) = (number(n), number(roof::IDLE_MS), number(now_ms()));
    let answers = db
        .batch(vec![
            query!(
                &db,
                "UPDATE things SET hand = NULL, at = ?2 WHERE hand = ?3 AND at + ?4 > ?2 AND roof = ?1 RETURNING origin",
                here,
                at,
                ticket,
                idle
            )?,
            query!(&db, "DELETE FROM things WHERE origin = ?1 AND roof = ?1 AND hand IS NULL AND dented = 0", here)?,
        ])
        .await?;
    Ok(answers.first().map(worker::D1Result::results::<Origin>).transpose()?.and_then(|rows| rows.first().map(|o| whole(o.origin))))
}

/// Carry what `ticket` holds from roof `from`, where it must be, to roof `to`.
async fn carry(env: &Env, from: u64, to: u64, ticket: &str) -> Result<bool> {
    let db = db(env).await?;
    let moved = query!(
        &db,
        "UPDATE things SET roof = ?1, at = ?2 WHERE hand = ?3 AND at + ?4 > ?2 AND roof = ?5 RETURNING origin",
        number(to),
        number(now_ms()),
        ticket,
        number(roof::IDLE_MS),
        number(from)
    )?
    .all()
    .await?
    .results::<Origin>()?;
    Ok(!moved.is_empty())
}

/// Dent the thing that began on roof `id`, if it is lying on roof `n`.
async fn dent(env: &Env, n: u64, id: u64) -> Result<bool> {
    let db = db(env).await?;
    let (here, thing, idle, at) = (number(n), number(id), number(roof::IDLE_MS), number(now_ms()));
    let statement = if id == n {
        query!(
            &db,
            "INSERT INTO things (origin, roof, hand, at, dented) VALUES (?1, ?1, NULL, ?2, 1) ON CONFLICT (origin) DO UPDATE SET dented = 1 WHERE things.roof = ?1 AND (things.hand IS NULL OR things.at + ?3 <= ?2) RETURNING origin",
            thing,
            at,
            idle
        )?
    } else {
        query!(
            &db,
            "UPDATE things SET dented = 1 WHERE origin = ?1 AND roof = ?2 AND (hand IS NULL OR at + ?3 <= ?4) RETURNING origin",
            thing,
            here,
            idle,
            at
        )?
    };
    Ok(!statement.all().await?.results::<Origin>()?.is_empty())
}

/// The roof as this reader finds it. A record that cannot be read just now is an untouched
/// roof, which is what a roof is until somebody touches it.
async fn view(v: &Visit, env: &Env, n: u64, ticket: Option<&str>) -> View {
    let (rows, now) = match look(env, n, ticket).await {
        Ok(found) => found,
        Err(e) => {
            console_error!("the roofs could not be read: {e}");
            (Vec::new(), now_ms())
        }
    };
    View::from_rows(n, ticket, &rows, now, v.ctx.fog.grams())
}

/// Go to a roof after a step. The address carries what is in hand and what just happened.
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

/// Any roof, read.
async fn page(v: &Visit, env: &Env, n: u64) -> Result<Response> {
    let ticket = v.query.get("hand").and_then(|h| roof::ticket(h));
    let mut seen = view(v, env, n, ticket).await;
    seen.just = v.query.get("just").and_then(|j| Just::read(j));
    seen.did = v.query.get("do").and_then(|d| Did::read(d));
    let doc = roof::doc(&seen);
    let mut res = if v.format == Format::Json {
        let mut body = doc.json(&v.ctx);
        body["roof"] = roof::json(&seen);
        respond(body.to_string(), 200, &doc.path, v)?
    } else if v.format == Format::Html {
        let (bit, _) = site_core::latch::play(v.query.get("h").map_or("", String::as_str));
        let mut html = roof::drawing(&seen, bit.latch.lamp());
        html.push_str(&doc.html_fragment(&v.ctx));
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

/// One of the four steps.
async fn step(v: &Visit, env: &Env, n: u64, step: Step, fields: &HashMap<String, String>) -> Result<Response> {
    // A form on somebody else's site may not move things about on a visitor's behalf.
    if v.sent_from.as_deref().is_some_and(|from| from != v.ctx.origin) {
        let doc = Doc::new("Nothing moved", format!("/roof/{n}")).para("That request was sent from another site, so nothing was moved.");
        return respond_doc(&doc, 403, v);
    }
    let field = |name: &str| fields.get(name).or_else(|| v.query.get(name)).map(String::as_str);
    let ticket = field("hand").and_then(roof::ticket);
    let within = match step {
        Step::Cross | Step::Back => state::allow(env, "roof-walk", CROSSINGS_PER_HOUR).await,
        _ => state::allow(env, "roof", STEPS_PER_HOUR).await,
    };
    if !within {
        return go(v, n, ticket, Some(Just::Busy));
    }
    let thing = field("thing").and_then(|t| t.parse::<u64>().ok()).filter(|id| (1..=roof::TOP).contains(id));
    let done: Result<Response> = async {
        match step {
            Step::Take => {
                let Some(id) = thing else { return go(v, n, ticket, None) };
                if roof::fixed(id) {
                    return go(v, n, ticket, Some(Just::Fixed));
                }
                match take(env, n, id, ticket).await? {
                    Took::Yes { ticket: fresh, put_down } => go(v, n, Some(&fresh), Some(put_down.map_or(Just::Took, Just::Swapped))),
                    Took::Gone => go(v, n, ticket, Some(Just::Gone)),
                }
            }
            Step::Put => match ticket {
                Some(t) => {
                    let put_down = put(env, n, t).await?;
                    go(v, n, None, put_down.map(Just::Put))
                }
                None => go(v, n, None, None),
            },
            Step::Cross | Step::Back => {
                let to = if step == Step::Cross { (n + 1).min(roof::TOP) } else { n.saturating_sub(1).max(1) };
                let came = match ticket {
                    Some(t) => carry(env, n, to, t).await?,
                    None => false,
                };
                go(v, to, ticket.filter(|_| came), None)
            }
            Step::Run => {
                let seen = view(v, env, n, ticket).await;
                match (seen.runs_to(), seen.hand.as_ref()) {
                    (Outcome::Lands(to), Some((_, held))) => {
                        let came = carry(env, n, to, held).await?;
                        go(v, to, came.then_some(held.as_str()), Some(Just::Landed))
                    }
                    // Empty boots never fall, so the second of these does not happen.
                    (Outcome::Lands(to) | Outcome::Falls(to), None) => go(v, to, None, Some(Just::Landed)),
                    (Outcome::Falls(to), Some((_, held))) => match put(env, n, held).await? {
                        Some(id) => go(v, to, None, Some(Just::Fell(n, id))),
                        None => go(v, to, None, Some(Just::Landed)),
                    },
                }
            }
            Step::Hit => {
                let seen = view(v, env, n, ticket).await;
                let swings = seen.carried().is_some_and(|held| held.is("heavy"));
                let target = thing.filter(|id| seen.here.iter().any(|l| l.id == *id && !l.dented));
                let hand = seen.hand.as_ref().map(|(_, t)| t.as_str());
                match target {
                    Some(id) if swings && dent(env, n, id).await? => go(v, n, hand, Some(Just::Dented)),
                    _ => go(v, n, hand, None),
                }
            }
        }
    }
    .await;
    match done {
        Ok(res) => Ok(res),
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
pub async fn answer(v: &Visit, fields: Option<HashMap<String, String>>, env: &Env, n: u64, asked: Option<Step>) -> Result<Response> {
    match (fields, asked) {
        (None, None) => page(v, env, n).await,
        (Some(fields), Some(asked)) => step(v, env, n, asked, &fields).await,
        (None, Some(_)) | (Some(_), None) => wrong_method(v, n, asked),
    }
}
