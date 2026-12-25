//! The room: every window that has the site open, and the paper planes between them.
//!
//! One Durable Object holds every open window's WebSocket. It sleeps between messages, so an
//! idle site costs nothing. It keeps no names and no addresses: only which page each open
//! window is on and how far down it, and up to a dozen planes that were thrown when nobody
//! was there to catch them.

use crate::{Visit, not_found, respond, respond_doc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use site_core::doc::{Doc, Link};
use site_core::negotiate::Format;
use site_core::presence::{self, Plane, Said};
use site_core::world::SITE;
use worker::*;

/// What is remembered about one open window: its page, how far down it, and when it last threw.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Seat {
    p: String,
    y: f32,
    #[serde(default)]
    threw: f64,
}

#[durable_object]
pub struct Room {
    state: State,
}

impl Room {
    fn seats(&self) -> Vec<(WebSocket, Seat)> {
        let seated = |ws: WebSocket| {
            let seat = ws.deserialize_attachment::<Seat>().ok().flatten().unwrap_or_default();
            (ws, seat)
        };
        self.state.get_websockets().into_iter().map(seated).collect()
    }

    /// Tell windows what they can see: where the others on their page are, and how many
    /// other windows have the site open. With a page, only that page's windows are told.
    fn tell(&self, seats: &[(WebSocket, Seat)], page: Option<&str>) {
        for (i, (ws, seat)) in seats.iter().enumerate() {
            if page.is_some_and(|p| p != seat.p) {
                continue;
            }
            let ys: Vec<f32> = seats.iter().enumerate().filter(|(j, (_, s))| *j != i && s.p == seat.p).map(|(_, (_, s))| s.y).collect();
            let _ = ws.send_with_str(presence::here(&ys, seats.len() - 1));
        }
    }

    async fn air(&self) -> Vec<Plane> {
        let kept = self.state.storage().get::<String>("planes").await.ok().flatten();
        kept.map(|text| presence::queue_from_text(&text)).unwrap_or_default()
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
        let pick = (js_sys::Math::random() * catchers.len() as f64) as usize % catchers.len();
        let (ws, seat) = &catchers[pick];
        let _ = ws.send_with_str(presence::plane(&plane, plane.at));
        Some(seat.p.clone())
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
        Room { state }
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
                pair.server.serialize_attachment(Seat { p: page, y: 0.0, threw: 0.0 })?;
                // A plane thrown at an empty site has been waiting for somebody. This is somebody.
                if let Some(plane) = self.land(now).await {
                    let _ = pair.server.send_with_str(presence::plane(&plane, now));
                }
                self.tell(&self.seats(), None);
                Response::from_websocket(pair.client)
            }
            // The rest is asked by the Worker, on behalf of something without a window.
            (Method::Get, "/here") => {
                let seats = self.seats();
                let now_here = presence::Now {
                    pages: presence::tally(seats.iter().map(|(_, s)| s.p.as_str())),
                    planes: presence::in_air(&self.air().await, now),
                };
                Response::from_json(&now_here.to_json())
            }
            (Method::Post, "/plane") => {
                let plane = Plane { y: (0.2 + 0.6 * js_sys::Math::random()) as f32, v: 1.0, at: now, from: String::new() };
                let landed_on = self.throw(plane, &self.seats()).await;
                Response::from_json(&json!({ "landed_on": landed_on, "in_the_air": presence::in_air(&self.air().await, now) }))
            }
            (Method::Post, "/catch") => Response::from_json(&match self.land(now).await {
                Some(plane) => json!({ "caught": true, "from": plane.from, "flew_ms": now.saturating_sub(plane.at) }),
                None => json!({ "caught": false }),
            }),
            _ => Response::error("Not found", 404),
        }
    }

    async fn websocket_message(&self, ws: WebSocket, message: WebSocketIncomingMessage) -> Result<()> {
        let WebSocketIncomingMessage::String(text) = message else { return Ok(()) };
        let Some(said) = presence::hear(&text) else { return Ok(()) };
        let mut seat = ws.deserialize_attachment::<Seat>().ok().flatten().unwrap_or_default();
        match said {
            Said::At(y) => {
                seat.y = y;
                ws.serialize_attachment(&seat)?;
                self.tell(&self.seats(), Some(&seat.p));
            }
            Said::Plane { y, v } => {
                let now = Date::now().as_millis();
                if (now as f64) - seat.threw < presence::BETWEEN_THROWS_MS as f64 {
                    return Ok(());
                }
                seat.threw = now as f64;
                ws.serialize_attachment(&seat)?;
                let others: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(other, _)| *other != ws).collect();
                self.throw(Plane { y, v, at: now, from: seat.p.clone() }, &others).await;
            }
        }
        Ok(())
    }

    async fn websocket_close(&self, ws: WebSocket, _code: usize, _reason: String, _was_clean: bool) -> Result<()> {
        let left: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(other, _)| *other != ws).collect();
        self.tell(&left, None);
        Ok(())
    }

    async fn websocket_error(&self, ws: WebSocket, _error: Error) -> Result<()> {
        let left: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(other, _)| *other != ws).collect();
        self.tell(&left, None);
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
        .para("A paper plane is thrown or caught with a POST, so that nothing happens by accident.")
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
