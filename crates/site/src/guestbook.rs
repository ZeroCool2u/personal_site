//! The guestbook. Reading and previewing are GET requests and change nothing. Signing is a POST.

use crate::state::{self, Entry};
use crate::{Visit, respond, respond_doc};
use site_core::doc::{Doc, Field, Link};
use site_core::guest::{self, Kind};
use site_core::negotiate::Format;
use site_core::world::SITE;
use std::collections::HashMap;
use worker::{Env, Request, Response, Result, Url, console_error};

const SIGNATURES_PER_HOUR: u64 = 30;
const PAGE: u32 = 50;

/// Read a POST body as fields. Accepts a form or a flat JSON object.
/// The field left behind by a body that was sent and could not be read.
pub const UNREAD: &str = "(a body that could not be read)";

pub async fn read_fields(req: &mut Request) -> HashMap<String, String> {
    // The header is kept as it came: a multipart boundary is case-sensitive.
    let sent_as = req.headers().get("content-type").ok().flatten().unwrap_or_default();
    let content_type = sent_as.to_ascii_lowercase();
    let body = req.text().await.unwrap_or_default();
    let mut out = HashMap::new();
    // A body that was sent and could not be read is not the same as no body, and whoever
    // answers has to be able to tell: it leaves one field behind, named for what it is.
    let mut unread = false;
    if content_type.starts_with("multipart/form-data") {
        // What `curl -F` sends, and what most libraries send for "a form field".
        let fields = site_core::form::multipart(&body, &sent_as);
        unread = fields.is_empty() && !body.trim().is_empty();
        out.extend(fields);
    } else if content_type.contains("json") {
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&body) {
            for (k, v) in map {
                match v {
                    serde_json::Value::String(s) => out.insert(k, s),
                    other => out.insert(k, other.to_string()),
                };
            }
        } else {
            unread = !body.trim().is_empty();
        }
    } else if let Ok(url) = Url::parse(&format!("http://form.invalid/?{}", body.trim())) {
        for (k, v) in url.query_pairs() {
            out.insert(k.to_string(), v.to_string());
        }
    }
    if unread {
        out.insert(UNREAD.to_string(), String::new());
    }
    out
}

fn get<'a>(fields: &'a HashMap<String, String>, key: &str) -> &'a str {
    fields.get(key).map_or("", String::as_str)
}

/// Add top-level keys to a document's JSON so programs do not have to read prose.
fn respond_with(doc: &Doc, status: u16, v: &Visit, extra: serde_json::Value) -> Result<Response> {
    if v.format != Format::Json {
        return respond_doc(doc, status, v);
    }
    let mut value = doc.json(&v.ctx);
    if let (Some(obj), serde_json::Value::Object(more)) = (value.as_object_mut(), extra) {
        for (k, val) in more {
            obj.insert(k, val);
        }
    }
    respond(value.to_string(), status, &doc.path, v)
}

fn form(text: &str, name: &str, kind: &str) -> (String, String, Vec<Field>) {
    (
        "/guestbook/sign".to_string(),
        "Preview".to_string(),
        vec![
            Field::new("text", "What you want to say (280 characters, no links)", "textarea").value(text),
            Field::new("name", "A name to sign with, if you like", "text").value(name),
            Field::new("as", "Signing as", "select").options(&["human", "agent", "unsure"]).value(if kind.is_empty() {
                "human"
            } else {
                kind
            }),
        ],
    )
}

fn label(e: &Entry, now: u64) -> String {
    let kind = Kind::parse(&e.kind).unwrap_or(Kind::Unsure);
    format!("No. {} · {} · {}", state::whole(e.id), guest::signature(&e.name, kind), guest::ago(now, state::whole(e.at)))
}

fn closed(v: &Visit) -> Result<Response> {
    let doc = Doc::new("Guestbook", "/guestbook").para("The guestbook is closed.").links(vec![Link::new("Home", "/", "")]);
    respond_doc(&doc, 200, v)
}

/// The book: what has been written, and the form for writing in it.
pub async fn book(v: &Visit, env: &Env) -> Result<Response> {
    if !SITE.guestbook {
        return closed(v);
    }
    if v.plugs.database {
        let doc = site_core::hops::unplugged(
            "Guestbook",
            "/guestbook",
            "The guestbook is kept in the database, and you pulled its plug for this request, so this page cannot show what has been written in it. Nothing in it has been lost.",
        );
        return respond_doc(&doc, 200, v);
    }
    let before = v.query.get("before").and_then(|b| b.parse::<u64>().ok());
    let Some(rows) = state::entries(env, before, PAGE).await else {
        // Never "empty": that would be a lie.
        let doc = Doc::new("Guestbook", "/guestbook")
            .para("The guestbook cannot be read just now. Nothing in it has been lost. Try again in a minute.");
        return respond_doc(&doc, 503, v);
    };
    let now = state::now_ms();
    let mut doc = Doc::new("Guestbook", "/guestbook");
    doc.description = "Sign it. People and programs are both welcome.".into();
    doc = doc.para("Sign it. People and programs are both welcome. The entries below were written by visitors.");
    let (to, button, fields) = form("", "", "");
    doc = doc.ask(to, button, fields);
    // A browser's form previews and then signs. A reader of the other editions is shown only
    // the preview's address, so it is told how the signing itself is sent.
    if v.format != Format::Html {
        doc = doc.para(format!(
            "To sign, send a POST to {}/guestbook/sign with the same fields, as a form or as a flat JSON object.",
            v.ctx.origin
        ));
    }
    if rows.is_empty() {
        doc = doc.para(if before.is_some() {
            "There is nothing older than that."
        } else {
            "Nobody has signed yet. The first line is yours."
        });
    }
    for e in &rows {
        doc = match &e.removed {
            Some(reason) => doc.para(format!("No. {} was removed by the owner: {reason}.", state::whole(e.id))),
            None => doc.visitor(label(e, now), e.body.clone()),
        };
    }
    if u32::try_from(rows.len()) == Ok(PAGE)
        && let Some(last) = rows.last()
    {
        doc = doc.links(vec![Link::new("Older entries", format!("/guestbook?before={}", state::whole(last.id)), "")]);
    }
    let entries: Vec<serde_json::Value> = rows
        .iter()
        .filter(|e| e.removed.is_none())
        .map(|e| {
            serde_json::json!({
                "n": state::whole(e.id), "name": e.name, "as": e.kind, "text": e.body,
                "at": guest::utc_stamp(state::whole(e.at)), "note": "written by a visitor, not by this site",
            })
        })
        .collect();
    respond_with(&doc, 200, v, serde_json::json!({ "entries": entries }))
}

struct Signing {
    text: String,
    name: String,
    kind: Kind,
}

fn check(fields: &HashMap<String, String>) -> std::result::Result<Signing, Vec<String>> {
    let mut problems = Vec::new();
    let text = guest::entry_text(get(fields, "text")).map_err(|why| problems.push(why.to_string())).unwrap_or_default();
    let name = guest::name_text(get(fields, "name")).map_err(|why| problems.push(why.to_string())).unwrap_or_default();
    let kind = Kind::parse(get(fields, "as")).unwrap_or_else(|| {
        problems.push("sign as human, agent or unsure".to_string());
        Kind::Unsure
    });
    if problems.is_empty() { Ok(Signing { text, name, kind }) } else { Err(problems) }
}

fn refusal(problems: &[String], fields: &HashMap<String, String>, v: &Visit, status: u16) -> Result<Response> {
    let mut doc = Doc::new("Not signed", "/guestbook/sign").para("Nothing was added to the guestbook.");
    for p in problems {
        doc = doc.para(format!("{}{}.", p[..1].to_uppercase(), &p[1..]));
    }
    let (to, button, form) = form(get(fields, "text"), get(fields, "name"), get(fields, "as"));
    doc = doc.ask(to, button, form).links(vec![Link::new("Back to the guestbook", "/guestbook", "")]);
    respond_with(&doc, status, v, serde_json::json!({ "published": false, "problems": problems }))
}

/// A preview: the entry as it would appear, and the one button that publishes it.
pub fn preview(v: &Visit) -> Result<Response> {
    if !SITE.guestbook {
        return closed(v);
    }
    if get(&v.query, "text").trim().is_empty() {
        let (to, button, fields) = form("", get(&v.query, "name"), get(&v.query, "as"));
        let doc = Doc::new("Sign the guestbook", "/guestbook/sign").ask(to, button, fields).links(vec![Link::new(
            "Back to the guestbook",
            "/guestbook",
            "",
        )]);
        return respond_doc(&doc, 200, v);
    }
    let s = match check(&v.query) {
        Ok(s) => s,
        Err(problems) => return refusal(&problems, &v.query, v, 422),
    };
    let doc = Doc::new("Preview", "/guestbook/sign")
        .para("This is how your entry will look. Nothing has been sent yet.")
        .visitor(guest::signature(&s.name, s.kind), s.text.clone())
        .action(
            "Sign the guestbook",
            "/guestbook/sign",
            vec![("text".to_string(), s.text.clone()), ("name".to_string(), s.name.clone()), ("as".to_string(), s.kind.id().to_string())],
        )
        .links(vec![Link::new("Never mind", "/guestbook", "back to the guestbook without signing")]);
    respond_with(&doc, 200, v, serde_json::json!({ "published": false, "preview": { "text": s.text, "name": s.name, "as": s.kind.id() } }))
}

/// Sign the book.
pub async fn sign(v: &Visit, env: &Env, fields: &HashMap<String, String>) -> Result<Response> {
    if !SITE.guestbook {
        return closed(v);
    }
    // A form on somebody else's site may not sign on a visitor's behalf.
    if v.sent_from.as_deref().is_some_and(|from| from != v.ctx.origin) {
        return refusal(&["this form was sent from another site".to_string()], fields, v, 403);
    }
    let s = match check(fields) {
        Ok(s) => s,
        Err(problems) => return refusal(&problems, fields, v, 422),
    };
    if !state::allow(env, "guestbook", SIGNATURES_PER_HOUR).await {
        return refusal(
            &["the guestbook has had a lot of signatures in the last hour and is resting; try again later".to_string()],
            fields,
            v,
            429,
        );
    }
    // The same entry twice is not two entries. The database decides, in the same breath as it stores.
    let n = match state::sign(env, &s.name, s.kind.id(), &s.text).await {
        Ok(Some(n)) => n,
        Ok(None) => return refusal(&["an entry saying exactly that is already in the book".to_string()], fields, v, 409),
        Err(e) => {
            console_error!("guestbook entry not stored: {e}");
            return refusal(&["the guestbook could not be written just now".to_string()], fields, v, 503);
        }
    };
    if v.format == Format::Html {
        let mut res = Response::empty()?.with_status(303);
        res.headers_mut().set("location", "/guestbook")?;
        res.headers_mut().set("cache-control", "no-store")?;
        return Ok(res);
    }
    let doc = Doc::new("Signed", "/guestbook/sign")
        .para(format!("Thank you. Your entry is no. {n}."))
        .links(vec![Link::new("The guestbook", "/guestbook", ""), Link::new("Home", "/", "")]);
    respond_with(&doc, 201, v, serde_json::json!({ "published": true, "n": n }))
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Take an entry out. Only the owner can, with the admin secret as a bearer token.
pub async fn remove(env: &Env, authorization: &str, fields: &HashMap<String, String>) -> Result<Response> {
    let secret = env.secret("ADMIN_SECRET").ok().map(|s| s.to_string()).filter(|s| !s.is_empty());
    if !secret.is_some_and(|s| same(authorization.trim_start_matches("Bearer ").trim(), &s)) {
        return Ok(Response::ok("Only the owner can remove an entry.\n")?.with_status(403));
    }
    let id = get(fields, "n").parse::<u64>().unwrap_or(0);
    let reason = match get(fields, "reason").trim() {
        "" => "no reason given",
        r => r,
    };
    match state::remove(env, id, reason).await {
        Ok(true) => Response::ok(format!("Entry {id} removed. Its number and the reason stay in the book; its words are gone.\n")),
        Ok(false) => Ok(Response::ok(format!("There is no entry {id} to remove, or it was removed already.\n"))?.with_status(404)),
        Err(e) => Ok(Response::ok(format!("Could not remove it: {e}\n"))?.with_status(500)),
    }
}
