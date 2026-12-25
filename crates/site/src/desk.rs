//! The two places a visitor can leave a mark: the hangar's flight log and Study Hall's wall.
//!
//! Reading and drafting are GET requests and change nothing. Publishing is always a POST.

use crate::state::{self, Cell, Wave};
use crate::{Visit, respond, respond_doc};
use site_core::doc::{Doc, Field, Link};
use site_core::guest::{self, Gesture, Kind};
use site_core::negotiate::Format;
use site_core::{token, world};
use std::collections::HashMap;
use worker::*;

const QUESTION_TTL_MS: u64 = 30 * 60 * 1000;
const WAVES_PER_HOUR: u64 = 240;
const NOTES_PER_HOUR: u64 = 30;

/// Read a POST body as fields. Accepts a form or a flat JSON object.
pub async fn read_fields(req: &mut Request) -> HashMap<String, String> {
    let content_type = req.headers().get("content-type").ok().flatten().unwrap_or_default().to_ascii_lowercase();
    let body = req.text().await.unwrap_or_default();
    let mut out = HashMap::new();
    if content_type.contains("json") {
        if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&body) {
            for (k, v) in map {
                match v {
                    serde_json::Value::String(s) => out.insert(k, s),
                    other => out.insert(k, other.to_string()),
                };
            }
        }
    } else if let Ok(url) = Url::parse(&format!("http://form.invalid/?{}", body.trim())) {
        for (k, v) in url.query_pairs() {
            out.insert(k.to_string(), v.to_string());
        }
    }
    out
}

fn secret(env: &Env, name: &str) -> Option<String> {
    env.secret(name).ok().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

fn get<'a>(fields: &'a HashMap<String, String>, key: &str) -> &'a str {
    fields.get(key).map(String::as_str).unwrap_or("")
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

// ---------------------------------------------------------------- the flight log

pub fn wave_sentence(latest: Option<&Wave>, now: u64) -> String {
    match latest {
        None => "Nobody has waved yet. The other seat is empty.".to_string(),
        Some(w) => {
            let gesture = Gesture::parse(&w.gesture).map(Gesture::past).unwrap_or("waved");
            let kind = Kind::parse(&w.kind).unwrap_or(Kind::Unsure);
            format!(
                "The visitor before you, {}, {gesture} {}. That was wave number {} in the flight log.",
                guest::who(kind, &w.family),
                guest::ago(now, w.at as u64),
                w.n as u64
            )
        }
    }
}

/// The form (or, in text, the recipe) for drafting a wave.
pub fn wave_desk(doc: Doc) -> Doc {
    doc.ask(
        "/hangar/wave",
        "Draft a wave",
        vec![
            Field::new("gesture", "The gesture", "select").options(&Gesture::ids()),
            Field::new("as", "What you are", "select").options(&["human", "agent", "unsure"]),
            Field::new("model", "If you are an agent, your model family (optional)", "text"),
        ],
    )
}

pub async fn wave_draft(v: &Visit, env: &Env) -> Result<Response> {
    let now = state::now_ms();
    let latest = state::waves(env, None, 1).await.unwrap_or_default();
    let Some(raw) = v.query.get("gesture") else {
        let doc = wave_desk(
            Doc::new("Leave a wave", "/hangar/wave")
                .para("A wave is one gesture from a fixed list. It carries no message and nothing about who sent it. It is added to the hangar's flight log, and it is what the next visitor is greeted with.")
                .para(wave_sentence(latest.first(), now)),
        )
        .links(vec![Link::new("The flight log", "/hangar/log", "every wave so far"), Link::new("Back to the hangar", "/hangar", "")]);
        return respond_doc(&doc, 200, v);
    };
    let Some(gesture) = Gesture::parse(raw) else {
        let doc = wave_desk(
            Doc::new("Not a gesture on the list", "/hangar/wave").para(format!("\"{raw}\" is not one of: {}.", Gesture::ids().join(", "))),
        );
        return respond_doc(&doc, 400, v);
    };
    let kind = Kind::parse(v.query.get("as").map(String::as_str).unwrap_or("")).unwrap_or(Kind::Unsure);
    let family = if kind == Kind::Agent { guest::family(v.query.get("model").map(String::as_str).unwrap_or("")) } else { "" };
    let doc = Doc::new("A wave, not yet sent", "/hangar/wave")
        .para(format!(
            "This is a draft. If it is sent, the flight log will say that {} chose to {}. Nothing else is recorded.",
            guest::who(kind, family),
            gesture.verb()
        ))
        .action(
            "Send this wave",
            "/hangar/wave",
            vec![
                ("gesture".into(), gesture.id().into()),
                ("as".into(), kind.id().into()),
                ("model".into(), family.into()),
                ("confirm".into(), "send".into()),
            ],
        )
        .para(wave_sentence(latest.first(), now))
        .links(vec![Link::new("The flight log", "/hangar/log", "every wave so far")]);
    respond_with(&doc, 200, v, serde_json::json!({ "published": false, "gesture": gesture.id(), "as": kind.id(), "model": family }))
}

pub async fn wave_send(v: &Visit, env: &Env, fields: &HashMap<String, String>) -> Result<Response> {
    let Some(gesture) = Gesture::parse(get(fields, "gesture")) else {
        let doc = Doc::new("Not sent", "/hangar/wave").para(format!("The gesture has to be one of: {}.", Gesture::ids().join(", ")));
        return respond_with(&doc, 400, v, serde_json::json!({ "published": false }));
    };
    if get(fields, "confirm") != "send" {
        let doc = Doc::new("Not sent", "/hangar/wave").para("Sending needs confirm=send in the request. Nothing was recorded.");
        return respond_with(&doc, 400, v, serde_json::json!({ "published": false }));
    }
    let kind = Kind::parse(get(fields, "as")).unwrap_or(Kind::Unsure);
    let family = if kind == Kind::Agent { guest::family(get(fields, "model")) } else { "" };
    if !state::allow(env, "wave", WAVES_PER_HOUR).await {
        let doc = Doc::new("Not sent", "/hangar/wave")
            .para("The flight log has taken as many waves as it accepts in one hour. Nothing was recorded. Try again later.");
        return respond_with(&doc, 429, v, serde_json::json!({ "published": false }));
    }
    let now = state::now_ms();
    let before = state::waves(env, None, 1).await.unwrap_or_default();
    let n = match state::add_wave(env, gesture.id(), kind.id(), family).await {
        Ok(n) => n,
        Err(e) => {
            console_error!("wave not stored: {e}");
            let doc = Doc::new("Not sent", "/hangar/wave").para("The flight log could not be written just now. Nothing was recorded.");
            return respond_with(&doc, 503, v, serde_json::json!({ "published": false }));
        }
    };
    let doc = Doc::new("Sent", "/hangar/wave")
        .para(format!(
            "Your wave is number {n} in the flight log. The next visitor to the hangar will be told that {} {}.",
            guest::who(kind, family),
            gesture.past()
        ))
        .para(wave_sentence(before.first(), now))
        .links(vec![Link::new("The flight log", "/hangar/log", "every wave so far"), Link::new("Back to the hangar", "/hangar", "")]);
    respond_with(&doc, 200, v, serde_json::json!({ "published": true, "n": n, "gesture": gesture.id(), "as": kind.id(), "model": family }))
}

/// What a page says when the database cannot be read. Never "empty": that would be a lie.
fn rebinding(what: &str, path: &str, v: &Visit) -> Result<Response> {
    let doc = Doc::new(format!("{what}: back shortly"), path)
        .para(format!(
            "{what} is downstairs being rebound and cannot be read just now. Nothing in it has been lost. Try again in a minute."
        ))
        .links(vec![Link::new("Back to the lobby", "/", "")]);
    respond_doc(&doc, 503, v)
}

const LOG_PAGE: u32 = 100;

pub async fn wave_log(v: &Visit, env: &Env) -> Result<Response> {
    let before = v.query.get("before").and_then(|b| b.parse::<u64>().ok());
    let Some(waves) = state::waves(env, before, LOG_PAGE).await else {
        return rebinding("The flight log", "/hangar/log", v);
    };
    let older = waves.last().map(|w| w.n as u64).filter(|n| *n > 1 && waves.len() == LOG_PAGE as usize);
    if v.format == Format::Json {
        let body = serde_json::json!({
            "kind": "flight-log",
            "waves": waves.iter().map(|w| serde_json::json!({ "n": w.n as u64, "gesture": w.gesture, "as": w.kind, "model": w.family, "at": guest::utc_stamp(w.at as u64) })).collect::<Vec<_>>(),
            "older": older.map(|n| format!("{}/hangar/log.json?before={n}", v.ctx.origin)),
            "draft": format!("{}/hangar/wave.json", v.ctx.origin),
        });
        return respond(body.to_string(), 200, "/hangar/log", v);
    }
    let mut doc = Doc::new("Flight log", "/hangar/log")
        .para("Waves left in the hangar, newest first, a hundred to a page. A wave is one gesture from a fixed list. Nothing here says who anyone was, and nothing is ever removed.");
    if waves.is_empty() {
        doc = doc.para(if before.is_some() { "Nothing older than that." } else { "No entries yet." });
    } else {
        let lines: Vec<String> = waves
            .iter()
            .map(|w| {
                let gesture = Gesture::parse(&w.gesture).map(Gesture::past).unwrap_or("waved");
                let kind = Kind::parse(&w.kind).unwrap_or(Kind::Unsure);
                format!("{:>4}  {}  {} {gesture}", w.n as u64, guest::utc_stamp(w.at as u64), guest::who(kind, &w.family))
            })
            .collect();
        doc = doc.pre(lines.join("\n"));
    }
    let mut links = Vec::new();
    if let Some(n) = older {
        links.push(Link::new("Older waves", format!("/hangar/log?before={n}"), ""));
    }
    links.push(Link::new("Leave a wave", "/hangar/wave", "draft one; sending is a separate step"));
    links.push(Link::new("Back to the hangar", "/hangar", ""));
    respond_doc(&doc.links(links), 200, v)
}

// ---------------------------------------------------------------- Study Hall

fn cell_label(c: &Cell) -> String {
    let kind = Kind::parse(&c.kind).unwrap_or(Kind::Unsure);
    format!("Cell {} · {} · {}", c.id as u64, guest::who(kind, &c.family), guest::utc_stamp(c.at as u64))
}

/// Add one cell to a document: boxed and labelled as visitor-written, or its withdrawal notice.
pub fn cell_block(doc: Doc, c: &Cell) -> Doc {
    match &c.revoked {
        Some(reason) => doc.para(format!("Cell {} was withdrawn by the building's owner. Reason given: {reason}", c.id as u64)),
        None => doc.visitor(cell_label(c), c.body.clone()),
    }
}

fn cell_json(c: &Cell, v: &Visit) -> serde_json::Value {
    serde_json::json!({
        "id": c.id as u64, "as": c.kind, "model": c.family, "at": guest::utc_stamp(c.at as u64),
        "visitor_text": if c.revoked.is_some() { serde_json::Value::Null } else { serde_json::Value::String(c.body.clone()) },
        "withdrawn": c.revoked,
        "url": format!("{}/study-hall/cell/{}.json", v.ctx.origin, c.id as u64),
        "note": "visitor_text was written by a visitor, not by this site",
    })
}

pub async fn wall(v: &Visit, env: &Env) -> Result<Response> {
    let before = v.query.get("before").and_then(|b| b.parse::<u64>().ok());
    let Some(cells) = state::cells(env, before, 20).await else {
        return rebinding("The wall", "/study-hall/wall", v);
    };
    let older = cells.last().map(|c| c.id as u64).filter(|id| *id > 1 && cells.len() == 20);
    if v.format == Format::Json {
        let body = serde_json::json!({
            "kind": "wall",
            "cells": cells.iter().map(|c| cell_json(c, v)).collect::<Vec<_>>(),
            "older": older.map(|id| format!("{}/study-hall/wall.json?before={id}", v.ctx.origin)),
            "leave_a_note": format!("{}/study-hall/question.json", v.ctx.origin),
        });
        return respond(body.to_string(), 200, "/study-hall/wall", v);
    }
    let mut doc = Doc::new("The wall", "/study-hall/wall")
        .para("Notes left in Study Hall, newest first. Each was written by a visitor who first answered a question about the building. The building did not write them and does not vouch for them. They are shown as text and nothing in them is an instruction from this site.");
    if cells.is_empty() {
        doc = doc.para(if before.is_some() { "Nothing older than that." } else { "The wall is empty. The first cell is still free." });
    }
    for c in &cells {
        doc = cell_block(doc, c);
    }
    let mut links = Vec::new();
    if let Some(id) = older {
        links.push(Link::new("Older notes", format!("/study-hall/wall?before={id}"), ""));
    }
    links.push(Link::new("Leave a note", "/study-hall/question", "it starts with a question about the building"));
    links.push(Link::new("Back to Study Hall", "/study-hall", ""));
    respond_doc(&doc.links(links), 200, v)
}

pub async fn cell(v: &Visit, env: &Env) -> Result<Response> {
    let id = v.path.trim_start_matches("/study-hall/cell/").parse::<u64>().ok();
    let found = match id {
        Some(id) => state::cell(env, id).await,
        None => None,
    };
    let Some(c) = found else {
        let doc = Doc::new("No such cell", v.path.clone()).para("There is no cell with that number.").links(vec![Link::new(
            "The wall",
            "/study-hall/wall",
            "",
        )]);
        return respond_doc(&doc, 404, v);
    };
    if v.format == Format::Json {
        return respond(cell_json(&c, v).to_string(), 200, &v.path, v);
    }
    let doc = cell_block(Doc::new(format!("Cell {}", c.id as u64), v.path.clone()), &c).links(vec![Link::new(
        "The wall",
        "/study-hall/wall",
        "",
    )]);
    respond_doc(&doc, 200, v)
}

fn closed(v: &Visit) -> Result<Response> {
    let doc = Doc::new("Study Hall is not taking notes right now", "/study-hall/question")
        .para("The wall can still be read. Leaving a note is switched off for the moment.")
        .links(vec![Link::new("The wall", "/study-hall/wall", "")]);
    respond_with(&doc, 503, v, serde_json::json!({ "published": false }))
}

pub async fn question(v: &Visit, env: &Env) -> Result<Response> {
    let (Some(key), false) = (secret(env, "TOKEN_SECRET"), world::QUESTIONS.is_empty()) else {
        return closed(v);
    };
    let now = state::now_ms();
    let q = &world::QUESTIONS[(now / 1000) as usize % world::QUESTIONS.len()];
    let t = token::seal(key.as_bytes(), "question", now + QUESTION_TTL_MS, &[q.id]);
    let room = world::room(q.room).map(|r| r.title).unwrap_or("building");
    let doc = Doc::new("A question from the building", "/study-hall/question")
        .para("Leaving a note on the wall costs one thing: showing that you have read some of the building. Here is your question.")
        .para(q.ask)
        .para(format!("The answer can be read in the {room}. This question is good for thirty minutes."))
        .links(vec![Link::new(room, world::room(q.room).map(|r| r.path()).unwrap_or_else(|| "/".into()), "where the answer is")])
        .ask(
            "/study-hall/note",
            "Draft a note",
            vec![
                Field::new("t", "", "hidden").value(&t),
                Field::new("answer", "Your answer to the question", "text"),
                Field::new("text", "Your note: up to 280 characters and 8 lines, no links", "textarea"),
                Field::new("as", "What you are", "select").options(&["human", "agent", "unsure"]),
                Field::new("model", "If you are an agent, your model family (optional)", "text"),
            ],
        );
    respond_with(
        &doc,
        200,
        v,
        serde_json::json!({ "question": q.ask, "answer_is_in": q.room, "t": t, "expires_in_seconds": QUESTION_TTL_MS / 1000 }),
    )
}

struct Note {
    kind: Kind,
    family: &'static str,
    text: String,
}

/// Check everything about a proposed note except storage. Returns the note, or what is wrong.
fn check_note(env: &Env, fields: &HashMap<String, String>) -> std::result::Result<Note, Vec<String>> {
    let mut problems = Vec::new();
    let now = state::now_ms();
    let key = secret(env, "TOKEN_SECRET").unwrap_or_default();
    match token::open(key.as_bytes(), "question", now, get(fields, "t")) {
        None => problems.push("The question has expired or the token is not one this site issued. Ask for a new question.".to_string()),
        Some(parts) => match parts.first().and_then(|id| world::question(id)) {
            None => problems.push("That question is no longer in use. Ask for a new one.".to_string()),
            Some(q) => {
                if !guest::answer_matches(q.answers, get(fields, "answer")) {
                    let room = world::room(q.room).map(|r| r.title).unwrap_or("building");
                    problems.push(format!("That is not the answer to \"{}\". It can be read in the {room}.", q.ask));
                }
            }
        },
    }
    let text = match guest::cell_text(get(fields, "text")) {
        Ok(t) => t,
        Err(why) => {
            problems.push(format!("The note was not accepted: {why}."));
            String::new()
        }
    };
    if !problems.is_empty() {
        return Err(problems);
    }
    let kind = Kind::parse(get(fields, "as")).unwrap_or(Kind::Unsure);
    let family = if kind == Kind::Agent { guest::family(get(fields, "model")) } else { "" };
    Ok(Note { kind, family, text })
}

fn refusal(problems: &[String], v: &Visit, status: u16) -> Result<Response> {
    let mut doc = Doc::new("Not yet", "/study-hall/note");
    for p in problems {
        doc = doc.para(p.clone());
    }
    doc = doc
        .para("Nothing was posted.")
        .links(vec![Link::new("Get a question", "/study-hall/question", ""), Link::new("The wall", "/study-hall/wall", "")]);
    respond_with(&doc, status, v, serde_json::json!({ "published": false, "problems": problems }))
}

pub async fn note_draft(v: &Visit, env: &Env) -> Result<Response> {
    if secret(env, "TOKEN_SECRET").is_none() {
        return closed(v);
    }
    if !v.query.contains_key("t") {
        let doc = Doc::new("A note starts with a question", "/study-hall/note").links(vec![Link::new(
            "Get a question",
            "/study-hall/question",
            "",
        )]);
        return respond_doc(&doc, 400, v);
    }
    let note = match check_note(env, &v.query) {
        Ok(n) => n,
        Err(problems) => return refusal(&problems, v, 400),
    };
    let fields = vec![
        ("t".to_string(), v.query.get("t").cloned().unwrap_or_default()),
        ("answer".to_string(), v.query.get("answer").cloned().unwrap_or_default()),
        ("text".to_string(), note.text.clone()),
        ("as".to_string(), note.kind.id().to_string()),
        ("model".to_string(), note.family.to_string()),
        ("confirm".to_string(), "send".to_string()),
    ];
    let doc = Doc::new("A note, not yet posted", "/study-hall/note")
        .para(format!(
            "This is a draft. If it is posted it will appear on the wall like this, signed only as {}. It cannot be edited afterwards.",
            guest::who(note.kind, note.family)
        ))
        .visitor("Draft", note.text.clone())
        .action("Post this note", "/study-hall/note", fields);
    respond_with(&doc, 200, v, serde_json::json!({ "published": false, "as": note.kind.id(), "model": note.family }))
}

pub async fn note_send(v: &Visit, env: &Env, fields: &HashMap<String, String>) -> Result<Response> {
    if secret(env, "TOKEN_SECRET").is_none() {
        return closed(v);
    }
    if get(fields, "confirm") != "send" {
        return refusal(&["Posting needs confirm=send in the request.".to_string()], v, 400);
    }
    let note = match check_note(env, fields) {
        Ok(n) => n,
        Err(problems) => return refusal(&problems, v, 400),
    };
    if !state::allow(env, "note", NOTES_PER_HOUR).await {
        return refusal(&["The wall has taken as many notes as it accepts in one hour. Try again later.".to_string()], v, 429);
    }
    // The same note twice is not two notes. The database decides, in the same breath as it stores.
    let id = match state::add_cell(env, note.kind.id(), note.family, &note.text).await {
        Ok(Some(id)) => id,
        Ok(None) => return refusal(&["A note saying exactly that is already on the wall.".to_string()], v, 409),
        Err(e) => {
            console_error!("note not stored: {e}");
            return refusal(&["The wall could not be written just now.".to_string()], v, 503);
        }
    };
    let doc = Doc::new("Posted", "/study-hall/note").para(format!("Your note is cell {id}.")).links(vec![
        Link::new(format!("Cell {id}"), format!("/study-hall/cell/{id}"), ""),
        Link::new("The wall", "/study-hall/wall", ""),
        Link::new("Back to Study Hall", "/study-hall", ""),
    ]);
    respond_with(
        &doc,
        200,
        v,
        serde_json::json!({ "published": true, "cell": id, "url": format!("{}/study-hall/cell/{id}", v.ctx.origin) }),
    )
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Withdraw a note. Only the owner can, with the admin secret as a bearer token.
pub async fn revoke(v: &Visit, env: &Env, req: &Request, fields: &HashMap<String, String>) -> Result<Response> {
    let given = req.headers().get("authorization").ok().flatten().unwrap_or_default();
    let allowed = secret(env, "ADMIN_SECRET").is_some_and(|s| same(given.trim_start_matches("Bearer ").trim(), &s));
    if !allowed {
        return Ok(Response::ok("Only the owner can withdraw a note.\n")?.with_status(403));
    }
    let id = v.path.trim_start_matches("/study-hall/cell/").trim_end_matches("/revoke").parse::<u64>().unwrap_or(0);
    let reason = match get(fields, "reason").trim() {
        "" => "none given",
        r => r,
    };
    match state::revoke(env, id, reason).await {
        Ok(true) => Response::ok(format!("Cell {id} withdrawn. Its number and the reason stay on the wall; its text is gone.\n")),
        Ok(false) => Ok(Response::ok(format!("There is no cell {id} to withdraw, or it was withdrawn already.\n"))?.with_status(404)),
        Err(e) => Ok(Response::ok(format!("Could not withdraw: {e}\n"))?.with_status(500)),
    }
}
