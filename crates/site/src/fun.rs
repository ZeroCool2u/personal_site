//! The parts of the building that exist only because they are fun: the fortune cookies,
//! the bell nobody answers, the teapot, the random door and the modem.

use crate::{Visit, respond, respond_doc, state};
use futures_util::stream;
use site_core::dialup;
use site_core::doc::{Doc, Link};
use site_core::negotiate::Format;
use site_core::{fortune, world};
use std::time::Duration;
use worker::*;

/// A number nobody chose. Good enough for picking a cookie or a door.
fn dice() -> u64 {
    (js_sys::Math::random() * 9_007_199_254_740_991.0) as u64
}

// ---------------------------------------------------------------- fortune cookies

pub fn fortune_page(v: &Visit) -> Result<Response> {
    let n = v.query.get("n").and_then(|n| n.parse::<u64>().ok()).unwrap_or_else(dice);
    let Some(slip) = fortune::take(n) else {
        return respond_doc(&Doc::new("The bowl is empty", "/fortune").para("Somebody has eaten them all."), 404, v);
    };
    let count = fortune::bowl().len();
    let mut doc = Doc::new("Fortune cookie", "/fortune");
    doc.description = "One line of his, on a slip of paper, with the date he said it.".into();
    doc = doc.para("One cookie. Inside it, one line of his and the date he said it. Some slips are a whole comment and some are one sentence lifted out of a long one, which is traditional.").quote(
        &slip.text,
        &slip.label,
        &slip.url,
    );
    if let Some(lucky) = fortune::lucky_number(&slip) {
        doc = doc.para(format!("Lucky number: {lucky}."));
    }
    doc = doc.para(format!("The building did not write the fortune and would not have dared. There are {count} slips in the bowl.")).links(
        vec![
            Link::new("Take another", "/fortune", "they are free"),
            Link::new(format!("Where it was said: {}", slip.room.title), slip.room.path(), slip.room.blurb),
            Link::new("Back to the front desk", "/desk", ""),
        ],
    );
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["fortune"] = serde_json::json!({ "text": slip.text, "source": slip.label, "url": slip.url, "room": slip.room.id, "lucky_number": fortune::lucky_number(&slip), "slips_in_bowl": count });
        return respond(value.to_string(), 200, "/fortune", v);
    }
    respond_doc(&doc, 200, v)
}

// ---------------------------------------------------------------- the bell

const BELL_PER_HOUR: u64 = 2_000;

/// What happens when the bell is rung. The building is imaginary, so this is fiction.
const NOBODY: [&str; 12] = [
    "Nobody comes.",
    "A chair moves, three floors up.",
    "The lift indicator lights at 2, considers it, and goes dark.",
    "A skater crosses the doorway without slowing.",
    "In the second floor doorway one eye opens. The cape does not move.",
    "In the basement a rack light goes amber, green, amber.",
    "The meme machine answers from the third floor, at length, and about something else.",
    "The kitchen does not respond, which is consistent with its handling of the card about the cabbage.",
    "The log records the time, the floor and no arrival.",
    "Four months later somebody comes back, explains their reasoning properly, and changes the building's mind.",
    "A counter increments and a maintainer is notified. The counter is the maintainer.",
    "",
];

/// What ring number `n` produced. The twelfth of every dozen reports the service level.
fn outcome(n: u64) -> String {
    match NOBODY[((n.max(1) - 1) % NOBODY.len() as u64) as usize] {
        "" => format!(
            "Nobody comes, for the {} time, and the management regards the service level as consistent.",
            site_core::audit::ordinal(n)
        ),
        line => line.to_string(),
    }
}

fn times(n: u64) -> String {
    match n {
        0 => "It has never been rung".to_string(),
        1 => "It has been rung once".to_string(),
        n => format!("It has been rung {n} times"),
    }
}

pub async fn bell_page(v: &Visit, env: &Env) -> Result<Response> {
    let Some(n) = state::rings(env).await else {
        let doc = Doc::new("The bell", "/bell")
            .para("A brass bell on the front desk. Its counter has been taken downstairs to be rewound and cannot be read just now.")
            .links(vec![Link::new("Back to the front desk", "/desk", "")]);
        return respond_doc(&doc, 503, v);
    };
    let mut doc = Doc::new("The bell", "/bell");
    doc.description = "A brass bell on the front desk, and a count of how often it has been rung.".into();
    // A browser that has just rung the bell is sent back here, so that reloading does not ring it again.
    if let Some(rang) = v.query.get("rang").and_then(|r| r.parse::<u64>().ok()).filter(|r| *r >= 1 && *r <= n) {
        doc = doc.para(format!("The bell rings. {}", outcome(rang)));
    }
    doc = doc
        .para(format!("A brass bell on the front desk. Ring it. The count goes up. Nothing else does. {}.", times(n)))
        .action("Ring the bell", "/bell", vec![("ring".to_string(), "ding".to_string())])
        .links(vec![Link::new("Back to the front desk", "/desk", "")]);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["rings"] = serde_json::json!(n);
        return respond(value.to_string(), 200, "/bell", v);
    }
    respond_doc(&doc, 200, v)
}

pub async fn bell_ring(v: &Visit, env: &Env) -> Result<Response> {
    if !state::allow(env, "bell", BELL_PER_HOUR).await {
        let doc = Doc::new("The bell", "/bell")
            .para("The bell has been rung a great deal this hour and has been taken away to cool down. Try again later.");
        return respond_doc(&doc, 429, v);
    }
    let Some(n) = state::ring(env).await else {
        let doc =
            Doc::new("The bell", "/bell").para("The bell made no sound. Something behind the desk is out of order. It was not your fault.");
        return respond_doc(&doc, 503, v);
    };
    let outcome = outcome(n);
    if v.format == Format::Html {
        let mut res = Response::empty()?.with_status(303);
        res.headers_mut().set("location", &format!("/bell?rang={n}"))?;
        res.headers_mut().set("cache-control", "no-store")?;
        return Ok(res);
    }
    let doc = Doc::new("Ding", "/bell").para(format!("The bell rings. {outcome}")).para(format!("{}.", times(n))).links(vec![
        Link::new("Look at the bell again", "/bell", ""),
        Link::new("Take a fortune cookie instead", "/fortune", "they are next to the bell"),
        Link::new("Back to the front desk", "/desk", ""),
    ]);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["rings"] = serde_json::json!(n);
        value["outcome"] = serde_json::json!(outcome);
        return respond(value.to_string(), 200, "/bell", v);
    }
    respond_doc(&doc, 200, v)
}

// ---------------------------------------------------------------- the like button

const HEARTS_PER_HOUR: u64 = 2_000;

fn liked(n: u64) -> String {
    match n {
        0 => "It has not been liked yet".to_string(),
        1 => "It has been liked once".to_string(),
        n => format!("It has been liked {n} times"),
    }
}

/// The balcony's one button, as blocks to drop into the room or onto its own small page.
pub fn heart_blocks(doc: Doc, n: Option<u64>) -> Doc {
    let count = match n {
        Some(n) => format!("{}.", liked(n)),
        None => "The count is downstairs being rewound and cannot be read just now.".to_string(),
    };
    doc.para(count).action("Like this room", "/balcony/heart", vec![("like".to_string(), "1".to_string())])
}

pub async fn heart_page(v: &Visit, env: &Env) -> Result<Response> {
    let n = state::hearts(env).await;
    let mut doc = Doc::new("The only button", "/balcony/heart");
    doc.description = "The balcony cannot be posted from. It can be liked.".into();
    doc = heart_blocks(doc.para("Nothing can be posted from the balcony. It can be liked."), n).links(vec![Link::new(
        "Back to the balcony",
        "/balcony",
        "",
    )]);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["likes"] = serde_json::json!(n);
        return respond(value.to_string(), 200, "/balcony/heart", v);
    }
    respond_doc(&doc, 200, v)
}

pub async fn heart_press(v: &Visit, env: &Env) -> Result<Response> {
    if !state::allow(env, "heart", HEARTS_PER_HOUR).await {
        return respond_doc(
            &Doc::new("The only button", "/balcony/heart")
                .para("The button has been pressed a great deal this hour and is resting. Try again later."),
            429,
            v,
        );
    }
    let Some(n) = state::heart(env).await else {
        return respond_doc(
            &Doc::new("The only button", "/balcony/heart")
                .para("The like did not register. Something behind the wall is out of order. It was not your fault."),
            503,
            v,
        );
    };
    if v.format == Format::Html {
        let mut res = Response::empty()?.with_status(303);
        res.headers_mut().set("location", "/balcony#the-only-button")?;
        res.headers_mut().set("cache-control", "no-store")?;
        return Ok(res);
    }
    let doc = Doc::new("Liked", "/balcony/heart")
        .para(format!("Liked. {}. He would recognise the gesture.", liked(n)))
        .links(vec![Link::new("Back to the balcony", "/balcony", "")]);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["likes"] = serde_json::json!(n);
        return respond(value.to_string(), 200, "/balcony/heart", v);
    }
    respond_doc(&doc, 200, v)
}

// ---------------------------------------------------------------- small things

/// The webring's "random" link: any listed room, chosen without thought.
pub fn random_room(v: &Visit) -> Result<Response> {
    let rooms: Vec<&world::Room> = world::listed().collect();
    let room = rooms[(dice() % rooms.len() as u64) as usize];
    let mut res = Response::empty()?.with_status(302);
    res.headers_mut().set("location", &v.ctx.url(&room.path(), v.format))?;
    res.headers_mut().set("cache-control", "no-store")?;
    Ok(res)
}

/// The teapot. It is not negotiable: whatever was asked for, it is plain text, it is
/// `200 OK`, and it weighs exactly 418 bytes. `no-transform` keeps anything on the way from
/// compressing it, so the Content-Length a visitor sees is the capacity of the pot.
pub fn teapot() -> Result<Response> {
    let mut res = Response::ok(site_core::audit::teapot())?;
    let h = res.headers_mut();
    h.set("content-type", "text/plain; charset=utf-8")?;
    h.set("cache-control", "no-transform")?;
    h.set("x-content-type-options", "nosniff")?;
    Ok(res)
}

/// Serve a page in its 2001 edition. See `site_core::html::year_2001`.
pub async fn year_2001(mut res: Response) -> Result<Response> {
    let status = res.status_code();
    let headers = res.headers().clone();
    let body = res.text().await?;
    Ok(Response::ok(site_core::html::year_2001(&body))?.with_headers(headers).with_status(status))
}

/// Present the bill. Only for pages that were simply fetched, and never for JSON.
pub async fn night_audit(mut res: Response, format: Format, path: &str) -> Result<Response> {
    // In HTML the bill is a comment in the source of every page, for whoever looks. In the
    // text formats it would be read aloud on every page, so it is presented once, at the desk.
    if res.status_code() != 200 || format == Format::Json || (format != Format::Html && path != "/desk") {
        return Ok(res);
    }
    let headers = res.headers().clone();
    let body = res.text().await?;
    Ok(Response::ok(site_core::audit::night_audit(&body, format))?.with_headers(headers))
}

// ---------------------------------------------------------------- the modem

/// Send a finished response again, slowly. The bytes are the same; only the clock differs.
pub async fn at_modem_speed(mut res: Response, baud: u32, format: Format, hang_up: &str) -> Result<Response> {
    let status = res.status_code();
    let headers = res.headers().clone();
    let mut body = res.text().await?;
    // A terminal gets to watch the call being placed. A browser only gets the wait.
    if matches!(format, Format::Text | Format::Markdown) {
        let (open, close) = if format == Format::Markdown { ("```text\n", "```\n\n") } else { ("", "\n") };
        body = format!(
            "{open}ATZ\nOK\nATDT theolinnemann.com\n{}\n{close}{body}\n{}NO CARRIER\n{}",
            dialup::connect(baud),
            open,
            close.trim_end_matches('\n').to_string() + "\n"
        );
    }
    // In a browser the head, the way out and the directory arrive at once. Only the room is slow,
    // so only the room counts towards the estimate.
    let paced = match (format, body.find("<main")) {
        (Format::Html, Some(at)) => body.len() - at,
        _ => body.len(),
    };
    let seconds = dialup::seconds(paced, baud);
    let mut opening = String::new();
    if format == Format::Html {
        if let Some(at) = body.find("<body>\n") {
            let banner = format!(
                "<p class=\"modem\">{} &middot; This page is arriving at {} on purpose and will take about {seconds} seconds. <a href=\"{}\">Hang up and load it at full speed</a></p>\n",
                dialup::connect(baud),
                dialup::name(baud),
                site_core::html::escape(hang_up)
            );
            body.insert_str(at + 7, &banner);
        }
        if let Some(at) = body.find("<main") {
            opening = body[..at].to_string();
            body = body[at..].to_string();
        }
    }
    let pieces = std::iter::once(opening).filter(|o| !o.is_empty()).chain(dialup::pieces(&body, baud)).collect::<Vec<String>>().into_iter();
    let slow = stream::unfold((pieces, true), |(mut pieces, first)| async move {
        let piece = pieces.next()?;
        if !first {
            Delay::from(Duration::from_millis(dialup::TICK_MS)).await;
        }
        Some((Ok::<Vec<u8>, Error>(piece.into_bytes()), (pieces, false)))
    });
    // Everything the page said about itself still holds. Only the pacing is new.
    let mut out = Response::from_stream(slow)?.with_headers(headers).with_status(status);
    let h = out.headers_mut();
    // Ask every hop between here and the reader to leave the pacing alone.
    h.set("cache-control", "no-store, no-transform")?;
    h.set("content-encoding", "identity")?;
    h.set("x-accel-buffering", "no")?;
    h.set("x-modem", &format!("{}; about {seconds} s for this page", dialup::connect(baud)))?;
    h.delete("content-length")?;
    Ok(out)
}
