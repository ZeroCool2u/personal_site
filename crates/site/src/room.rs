//! The room: every window that has the site open, and the paper planes between them.
//!
//! One Durable Object holds every open window's WebSocket. It sleeps between messages, so an
//! idle site costs nothing. It keeps no names and no addresses: only which page each open
//! window is on and how far down it, and up to a dozen planes that were thrown when nobody
//! was there to catch them.

use crate::state::{number, whole};
use crate::{Visit, not_found, respond, respond_doc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use site_core::doc::{Doc, Link};
use site_core::negotiate::Format;
use site_core::presence::{self, Plane, Said};
use site_core::world::SITE;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::time::Duration;
use worker::{
    Date, DurableObject, Env, Error, Method, Request, RequestInit, Response, Result, State, WebSocket, WebSocketIncomingMessage,
    WebSocketPair, WebSocketRequestResponsePair, durable_object, js_sys, wasm_bindgen, web_sys,
};

/// What is remembered about one open window: its page, how far down it, when it last
/// threw, and how much it has said lately.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Seat {
    p: String,
    y: f32,
    #[serde(default)]
    threw: f64,
    #[serde(default)]
    since: f64,
    #[serde(default)]
    said: u32,
    /// When this window last asked for dry ice.
    #[serde(default)]
    asked: f64,
}

/// Windows are told what changed at most once in this long, per page, in milliseconds.
const PACE_MS: f64 = 1000.0;
/// One window may say this many things in `BUDGET_MS`. A browser says far fewer.
const BUDGET: u32 = 12;
const BUDGET_MS: f64 = 5000.0;
/// The key for "tell everybody", beside the pages' own.
const EVERYBODY: &str = "*";

/// When each page's windows were last told, and which are owed a telling. This is only
/// in memory: if the room sleeps and forgets it, the next change is told at once.
#[derive(Default)]
struct Pace {
    told: HashMap<String, f64>,
    owed: BTreeSet<String>,
    due: bool,
}

#[durable_object]
pub struct Room {
    state: State,
    pace: RefCell<Pace>,
}

impl Room {
    fn seats(&self) -> Vec<(WebSocket, Seat)> {
        // A window that is leaving is not counted. One that has only just been let in is:
        // its socket does not call itself open until its first answer has gone out.
        let open = |ws: &WebSocket| AsRef::<web_sys::WebSocket>::as_ref(ws).ready_state() < web_sys::WebSocket::CLOSING;
        let seated = |ws: WebSocket| {
            let seat = ws.deserialize_attachment::<Seat>().ok().flatten().unwrap_or_default();
            (ws, seat)
        };
        self.state.get_websockets().into_iter().filter(open).map(seated).collect()
    }

    /// What one window can see: where the others on its page are, and how many other
    /// windows have the site open.
    fn view(seats: &[(WebSocket, Seat)], i: usize) -> String {
        let page = &seats[i].1.p;
        let ys: Vec<f32> = seats.iter().enumerate().filter(|(j, (_, s))| *j != i && s.p == *page).map(|(_, (_, s))| s.y).collect();
        presence::here(&ys, seats.len() - 1)
    }

    /// Tell windows what they can see. With a page, only that page's windows are told.
    fn tell(seats: &[(WebSocket, Seat)], page: Option<&str>) {
        for (i, (ws, seat)) in seats.iter().enumerate() {
            if page.is_none_or(|p| p == seat.p) {
                let _ = ws.send_with_str(Self::view(seats, i));
            }
        }
    }

    /// Something changed, on one page or for everybody. Those windows are told at once if
    /// they have not been told lately, and otherwise a moment later, all in one go. A busy
    /// page is told once a second however much happens on it.
    async fn changed(&self, page: Option<&str>, gone: Option<&WebSocket>) {
        let now = number(Date::now().as_millis());
        let key = page.unwrap_or(EVERYBODY);
        let wait = {
            let mut tempo = self.pace.borrow_mut();
            let last = tempo.told.get(key).copied().unwrap_or(0.0);
            if now - last >= PACE_MS {
                tempo.told.insert(key.to_string(), now);
                None
            } else {
                tempo.owed.insert(key.to_string());
                let first = !tempo.due;
                tempo.due = true;
                Some((first, last + PACE_MS - now))
            }
        };
        match wait {
            None => {
                let seats: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(ws, _)| gone != Some(ws)).collect();
                Self::tell(&seats, page);
            }
            Some((true, ms)) => {
                let _ = self.state.storage().set_alarm(Duration::from_millis(whole(ms.max(1.0)))).await;
            }
            Some((false, _)) => {}
        }
    }

    async fn air(&self) -> Vec<Plane> {
        let kept = self.state.storage().get::<String>("planes").await.ok().flatten();
        kept.map_or_default(|text| presence::queue_from_text(&text))
    }

    async fn keep(&self, air: &[Plane]) {
        let _ = self.state.storage().put("planes", presence::queue_to_text(air)).await;
    }

    /// Send a plane on its way. With somebody to catch it, it lands in one of their windows
    /// and this says which page that window is on. With nobody, it waits in the air.
    async fn throw(&self, plane: Plane, catchers: &[(WebSocket, Seat)]) -> Option<String> {
        if catchers.is_empty() {
            let mut air = self.air().await;
            presence::launch(&mut air, plane);
            self.keep(&air).await;
            return None;
        }
        let pick = crate::extras::one_of(catchers.len());
        let (ws, seat) = &catchers[pick];
        let _ = ws.send_with_str(presence::plane(&plane, plane.at));
        Some(seat.p.clone())
    }

    /// The request for dry ice that is still standing, if there is one.
    async fn jump(&self, now: u64) -> Option<presence::Jump> {
        let kept = self.state.storage().get::<String>("jump").await.ok().flatten()?;
        presence::Jump::from_text(&kept).filter(|j| j.live(now))
    }

    /// Somebody needs dry ice. It is remembered for a minute and every window but theirs is
    /// told now. This says how many windows heard.
    async fn ask(&self, g: f32, now: u64, but: Option<&WebSocket>) -> usize {
        let jump = presence::Jump { g, at: now };
        let _ = self.state.storage().put("jump", jump.to_text()).await;
        let told = presence::jump(&jump, now);
        let others: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(ws, _)| but != Some(ws)).collect();
        for (ws, _) in &others {
            let _ = ws.send_with_str(&told);
        }
        others.len()
    }

    /// Take the plane that has waited longest out of the air.
    async fn land(&self, now: u64) -> Option<Plane> {
        let mut air = self.air().await;
        let before = air.len();
        let plane = presence::land(&mut air, now);
        if air.len() != before {
            self.keep(&air).await;
        }
        plane
    }
}

impl DurableObject for Room {
    fn new(state: State, _env: Env) -> Self {
        // A browser says "ping" now and then so that the line is not dropped for being
        // quiet. The answer is given without waking the room.
        if let Ok(pair) = WebSocketRequestResponsePair::new("ping", "pong") {
            state.set_websocket_auto_response(&pair);
        }
        Room { state, pace: RefCell::new(Pace::default()) }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        let url = req.url()?;
        let now = Date::now().as_millis();
        let asked = |key: &str| url.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned());
        match (req.method(), url.path()) {
            // A window opening. From here on it is a WebSocket.
            (Method::Get, "/live") => {
                if !req.headers().get("upgrade")?.unwrap_or_default().eq_ignore_ascii_case("websocket") {
                    return Response::error("This address speaks WebSocket and nothing else.", 426);
                }
                let Some(page) = asked("p").and_then(|p| presence::page_for(&p)) else {
                    return Response::error("There is no such page to have open.", 403);
                };
                if self.state.get_websockets().len() >= presence::ROOM {
                    return Response::error("The site is full.", 503);
                }
                let pair = WebSocketPair::new()?;
                self.state.accept_web_socket(&pair.server);
                pair.server.serialize_attachment(Seat { p: page, ..Seat::default() })?;
                // The newcomer is told what it can see straight away; the others in their turn.
                let seats = self.seats();
                if let Some(i) = seats.iter().position(|(ws, _)| *ws == pair.server) {
                    let _ = pair.server.send_with_str(Self::view(&seats, i));
                }
                // A plane thrown at an empty site has been waiting for somebody. This is somebody.
                if let Some(plane) = self.land(now).await {
                    let _ = pair.server.send_with_str(presence::plane(&plane, now));
                }
                // And if somebody is asking for dry ice right now, the newcomer may be the one to answer.
                if let Some(jump) = self.jump(now).await {
                    let _ = pair.server.send_with_str(presence::jump(&jump, now));
                }
                self.changed(None, None).await;
                Response::from_websocket(pair.client)
            }
            // The rest is asked by the Worker, on behalf of something without a window.
            (Method::Get, "/here") => {
                let seats = self.seats();
                let now_here = presence::Now {
                    pages: presence::tally(seats.iter().map(|(_, s)| s.p.as_str())),
                    planes: presence::in_air(&self.air().await, now),
                    jump: self.jump(now).await.map(|j| j.asked(now)),
                };
                Response::from_json(&now_here.to_json())
            }
            (Method::Post, "/plane") => {
                #[allow(clippy::cast_possible_truncation, reason = "a height between 0.2 and 0.8")]
                let plane = Plane { y: (0.2 + 0.6 * js_sys::Math::random()) as f32, v: 1.0, at: now, from: String::new() };
                let landed_on = self.throw(plane, &self.seats()).await;
                Response::from_json(&json!({ "landed_on": landed_on, "in_the_air": presence::in_air(&self.air().await, now) }))
            }
            // A request for dry ice from something without a window.
            (Method::Post, "/jump") => {
                #[allow(clippy::cast_possible_truncation, reason = "clamped to what a full pot holds first")]
                let Some(g) = asked("g")
                    .and_then(|g| g.parse::<f64>().ok())
                    .filter(|g| g.is_finite() && *g > 0.0)
                    .map(|g| g.clamp(0.1, 640.0) as f32)
                else {
                    return Response::error("How many grams?", 400);
                };
                Response::from_json(&json!({ "told": self.ask(g, now, None).await }))
            }
            // Dry ice went in. If somebody was asking for some, that is so much less to ask
            // for, and when it is enough the request is over: nobody new is told of it.
            (Method::Post, "/fed") => {
                // Every open window is told what is in the pot now, so that fog pours and a
                // chip cools in a window that was already open, and not only on the next load.
                if let Some(ages) = asked("ages") {
                    let ages: Vec<u64> = ages.split(',').filter_map(|a| a.parse().ok()).take(site_core::fog::FULL).collect();
                    let told = presence::ice(&ages);
                    for (ws, _) in self.seats() {
                        let _ = ws.send_with_str(&told);
                    }
                }
                let fed = asked("g").and_then(|g| g.parse::<f32>().ok()).filter(|g| g.is_finite() && *g > 0.0).unwrap_or(0.0);
                if let Some(mut jump) = self.jump(now).await {
                    jump.g -= fed;
                    if jump.g > 0.0 {
                        let _ = self.state.storage().put("jump", jump.to_text()).await;
                    } else {
                        let _ = self.state.storage().delete("jump").await;
                    }
                }
                Response::ok("")
            }
            (Method::Post, "/catch") => Response::from_json(&match self.land(now).await {
                Some(plane) => json!({ "caught": true, "from": plane.from, "flew_ms": now.saturating_sub(plane.at) }),
                None => json!({ "caught": false }),
            }),
            _ => Response::error("Not found", 404),
        }
    }

    /// The telling that was put off a moment ago.
    #[allow(clippy::unused_async_trait_impl, reason = "the trait declares it async")]
    async fn alarm(&self) -> Result<Response> {
        let owed = {
            let mut tempo = self.pace.borrow_mut();
            tempo.due = false;
            std::mem::take(&mut tempo.owed)
        };
        let now = number(Date::now().as_millis());
        let seats = self.seats();
        // If the note of who is owed was lost to sleep, everybody is told.
        let everybody = owed.is_empty() || owed.contains(EVERYBODY);
        if everybody {
            Self::tell(&seats, None);
        } else {
            for page in &owed {
                Self::tell(&seats, Some(page));
            }
        }
        let mut tempo = self.pace.borrow_mut();
        for key in owed.iter().map(String::as_str).chain(everybody.then_some(EVERYBODY)) {
            tempo.told.insert(key.to_string(), now);
        }
        Response::ok("")
    }

    async fn websocket_message(&self, ws: WebSocket, message: WebSocketIncomingMessage) -> Result<()> {
        let now = Date::now().as_millis();
        let mut seat = ws.deserialize_attachment::<Seat>().ok().flatten().unwrap_or_default();
        // A browser says little. Something that says a great deal is shown out.
        if number(now) - seat.since > BUDGET_MS {
            seat.since = number(now);
            seat.said = 0;
        }
        seat.said += 1;
        if seat.said > BUDGET {
            return ws.close(Some(1008), Some("too much, too fast"));
        }
        let said = match message {
            WebSocketIncomingMessage::String(text) => presence::hear(&text),
            WebSocketIncomingMessage::Binary(_) => None,
        };
        match said {
            Some(Said::At(y)) => {
                seat.y = y;
                ws.serialize_attachment(&seat)?;
                self.changed(Some(&seat.p), None).await;
            }
            Some(Said::Plane { y, v }) if number(now) - seat.threw >= number(presence::BETWEEN_THROWS_MS) => {
                seat.threw = number(now);
                ws.serialize_attachment(&seat)?;
                let others: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(other, _)| *other != ws).collect();
                self.throw(Plane { y, v, at: now, from: seat.p.clone() }, &others).await;
            }
            Some(Said::Ask(g)) if number(now) - seat.asked >= number(presence::BETWEEN_ASKS_MS) => {
                seat.asked = number(now);
                ws.serialize_attachment(&seat)?;
                self.ask(g, now, Some(&ws)).await;
            }
            _ => ws.serialize_attachment(&seat)?,
        }
        Ok(())
    }

    async fn websocket_close(&self, ws: WebSocket, _code: usize, _reason: String, _was_clean: bool) -> Result<()> {
        self.changed(None, Some(&ws)).await;
        Ok(())
    }

    async fn websocket_error(&self, ws: WebSocket, _error: Error) -> Result<()> {
        self.changed(None, Some(&ws)).await;
        Ok(())
    }
}

/// Ask the room something on behalf of a visitor without a window.
async fn ask(env: &Env, method: Method, what: &str) -> Result<Value> {
    let stub = env.durable_object("ROOM")?.id_from_name("site")?.get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(method);
    let req = Request::new_with_init(&format!("https://room{what}"), &init)?;
    stub.fetch_with_request(req).await?.json().await
}

/// A window opening its connection. Only this site's own pages may, and only for a real page.
pub async fn connect(req: Request, env: &Env, origin: &str) -> Result<Response> {
    let own = req.headers().get("origin")?.is_none_or(|from| from == origin);
    let page = req.url()?.query_pairs().find(|(k, _)| k == "p").and_then(|(_, p)| presence::page_for(&p));
    if !SITE.presence || !own || page.is_none() {
        return Ok(Response::ok("There is no room for that.\n")?.with_status(403));
    }
    if !req.headers().get("upgrade")?.unwrap_or_default().eq_ignore_ascii_case("websocket") {
        return Ok(Response::ok("This address speaks WebSocket and nothing else. Who is here: /here\n")?.with_status(426));
    }
    env.durable_object("ROOM")?.id_from_name("site")?.get_stub()?.fetch_with_request(req).await
}

fn unreachable_room(v: &Visit, path: &str) -> Result<Response> {
    let doc = Doc::new("Not just now", path).para("The room could not be reached just now. Try again in a minute.");
    respond_doc(&doc, 503, v)
}

/// Who is here: how many windows have the site open, on which pages, and the planes in the air.
pub async fn here(v: &Visit, env: &Env) -> Result<Response> {
    if !SITE.presence {
        return not_found(v);
    }
    let Ok(value) = ask(env, Method::Get, "/here").await else { return unreachable_room(v, "/here") };
    let now = presence::Now::from_json(&value);
    let doc = presence::doc(&now);
    if v.format == Format::Json {
        let mut out = doc.json(&v.ctx);
        out["here"] = now.to_json();
        return respond(out.to_string(), 200, "/here", v);
    }
    respond_doc(&doc, 200, v)
}

/// A plane is thrown or caught with a POST, so that nothing happens by accident.
pub fn needs_post(v: &Visit) -> Result<Response> {
    let doc = Doc::new("This takes a POST", v.path.clone())
        .para("A paper plane is thrown or caught, and dry ice is asked for, with a POST, so that nothing happens by accident.")
        .links(vec![Link::new("Who is here", "/here", "and how the planes work")]);
    let mut res = respond_doc(&doc, 405, v)?;
    res.headers_mut().set("allow", "POST, OPTIONS")?;
    Ok(res)
}

fn refused(v: &Visit) -> Option<Result<Response>> {
    if !SITE.presence {
        return Some(not_found(v));
    }
    // A form on somebody else's site may not throw or catch on a visitor's behalf.
    if v.sent_from.as_deref().is_some_and(|from| from != v.ctx.origin) {
        let doc = Doc::new("Not done", v.path.clone()).para("That request was sent from another site, so nothing happened.");
        return Some(respond_doc(&doc, 403, v));
    }
    None
}

/// Throw a paper plane from outside any window: a form, curl, or an agent's tool.
pub async fn throw(v: &Visit, env: &Env) -> Result<Response> {
    if let Some(no) = refused(v) {
        return no;
    }
    if !crate::state::allow(env, "plane", 600).await {
        let doc = Doc::new("Not thrown", "/plane").para("A great many planes have been thrown in the last hour. Give it a while.");
        return respond_doc(&doc, 429, v);
    }
    let Ok(value) = ask(env, Method::Post, "/plane").await else { return unreachable_room(v, "/plane") };
    let landed_on = value.get("landed_on").and_then(Value::as_str);
    let (status, said) = match landed_on {
        Some(page) => (201, format!("It landed in a window that has {} open.", presence::name(page))),
        None => (
            202,
            "Nobody has the site open, so it is in the air. It lands in the next window to open a page, unless somebody catches it first."
                .to_string(),
        ),
    };
    let doc = Doc::new("Thrown", "/plane").para(said).links(vec![Link::new("Who is here", "/here", "")]);
    if v.format == Format::Json {
        let mut out = doc.json(&v.ctx);
        out["plane"] = json!({ "landed": landed_on.is_some(), "landed_on": landed_on, "in_the_air": value.get("in_the_air") });
        return respond(out.to_string(), status, "/plane", v);
    }
    respond_doc(&doc, status, v)
}

/// Tell the room that dry ice went in, so that a standing request for some is brought up
/// to date. Nothing depends on the answer.
pub async fn fed(env: &Env, grams: f64, ages_ms: &[u64]) {
    if SITE.presence {
        let ages = ages_ms.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let _ = ask(env, Method::Post, &format!("/fed?g={grams:.1}&ages={ages}")).await;
    }
}

/// Ask for dry ice from outside any window: a script whose page has shut down, asking the
/// people who have the site open. `clock` is the speed it wanted.
pub async fn jump(v: &Visit, env: &Env, clock: Option<&str>) -> Result<Response> {
    use site_core::clock;
    if let Some(no) = refused(v) {
        return no;
    }
    let wanted = clock::parse(clock);
    // Read afresh: a pellet somebody dropped a second ago may be what makes this unnecessary.
    let have = crate::state::fog(env, true).await.grams();
    let short = match site_core::processor::short(wanted, have) {
        site_core::processor::Short::Never => {
            let doc = Doc::new("Not asked", "/jump").para(format!(
                "No amount of dry ice holds {}. A full pot holds as far as 4×, for about three minutes.",
                clock::label(wanted)
            ));
            return respond_doc(&doc, 422, v);
        }
        site_core::processor::Short::Runs => {
            let doc = Doc::new("Not asked", "/jump").para(format!(
                "{} would run right now, with the {have:.1} g of dry ice there is. There is nobody to rescue.",
                clock::label(wanted)
            ));
            return respond_doc(&doc, 409, v);
        }
        site_core::processor::Short::By(g) => g,
    };
    if !crate::state::allow(env, "jump", 120).await {
        let doc = Doc::new("Not asked", "/jump")
            .para("A great many pages have asked for ice in the last hour. Give it a while, or drop a pellet in yourself.");
        return respond_doc(&doc, 429, v);
    }
    let Ok(value) = ask(env, Method::Post, &format!("/jump?g={short:.1}")).await else { return unreachable_room(v, "/jump") };
    let told = value.get("told").and_then(Value::as_u64).unwrap_or(0);
    let (status, said) = match told {
        0 => (
            202,
            format!(
                "Nobody has the site open right now. The request stands for a minute, and the next window to open is told that somebody needs {short:.1} g of dry ice."
            ),
        ),
        1 => (
            201,
            format!(
                "One open window has been told that somebody needs {short:.1} g of dry ice. It is not told who. The request stands for a minute."
            ),
        ),
        n => (
            201,
            format!(
                "{n} open windows have been told that somebody needs {short:.1} g of dry ice. They are not told who. The request stands for a minute."
            ),
        ),
    };
    let doc = Doc::new("Asked", "/jump")
        .para(said)
        .para(format!(
            "Ask for {} again in a while to see whether anyone answered. A pellet is 10 g, and you can drop one in yourself.",
            clock::label(wanted)
        ))
        .action("Drop a pellet of dry ice in", "/fog", Vec::new())
        .links(vec![Link::new("Who is here", "/here", "")]);
    if v.format == Format::Json {
        let mut out = doc.json(&v.ctx);
        out["jump"] = json!({ "needs_g": short, "told": told, "left_s": presence::JUMP_LASTS_MS / 1000 });
        return respond(out.to_string(), status, "/jump", v);
    }
    respond_doc(&doc, status, v)
}

/// Catch a paper plane that is waiting in the air.
pub async fn catch(v: &Visit, env: &Env) -> Result<Response> {
    if let Some(no) = refused(v) {
        return no;
    }
    if !crate::state::allow(env, "catch", 600).await {
        let doc = Doc::new("Not caught", "/plane/catch").para("A great deal of catching has gone on in the last hour. Give it a while.");
        return respond_doc(&doc, 429, v);
    }
    let Ok(value) = ask(env, Method::Post, "/catch").await else { return unreachable_room(v, "/plane/catch") };
    let caught = value.get("caught").and_then(Value::as_bool).unwrap_or(false);
    let from = value.get("from").and_then(Value::as_str).unwrap_or("");
    let flew = value.get("flew_ms").and_then(Value::as_u64).unwrap_or(0);
    let (status, title, said) = if caught {
        let thrown_from = if from.is_empty() {
            "by something without a window".to_string()
        } else {
            format!("from a window on {}", presence::name(from))
        };
        (
            200,
            "Caught",
            format!(
                "You caught a paper plane. It was thrown {thrown_from} and had been in the air for {}. It carried nothing. They never do.",
                presence::flown(flew)
            ),
        )
    } else {
        (404, "Nothing to catch", "There is no paper plane in the air right now.".to_string())
    };
    let mut doc = Doc::new(title, "/plane/catch").para(said);
    if !caught {
        doc = doc.action("Throw one", "/plane", Vec::new());
    }
    doc = doc.links(vec![Link::new("Who is here", "/here", "")]);
    if v.format == Format::Json {
        let mut out = doc.json(&v.ctx);
        out["plane"] =
            if caught { json!({ "caught": true, "thrown_from": from, "flew_seconds": flew / 1000 }) } else { json!({ "caught": false }) };
        return respond(out.to_string(), status, "/plane/catch", v);
    }
    respond_doc(&doc, status, v)
}
