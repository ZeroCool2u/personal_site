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
    /// The speed this window's page was asked to run at, as its address says. It is what
    /// tells the room how much dry ice a request from this window needs in all.
    #[serde(default)]
    c: f32,
    /// For the window whose page came back on somebody's dry ice: when the room learned
    /// that, which is also the name of that rescue. It may flash the lights for that
    /// rescue, once. Zero for every other window.
    #[serde(default)]
    flash: f64,
    /// When this window last waved from the roofs.
    #[serde(default)]
    waved: f64,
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
    /// Something on these roofs has changed. The windows that are on the roofs are told
    /// which, so that a thing a stranger throws lands in front of whoever is standing there,
    /// and not only for whoever next loads the page.
    fn tell_roofs(&self, list: &str) {
        let ns: Vec<u64> = list.split(',').filter_map(|n| n.parse().ok()).take(site_core::roof::TOLD).collect();
        if ns.is_empty() {
            return;
        }
        let told = presence::roofs(&ns);
        for (ws, seat) in self.seats() {
            if seat.p == "/roof" {
                let _ = ws.send_with_str(&told);
            }
        }
    }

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

    /// Somebody needs dry ice. The request stands while they wait and every window but
    /// theirs is told now. A tab that asks is handed a ticket to keep; a program is not.
    /// This says how many windows heard.
    async fn ask(&self, mut jump: presence::Jump, but: Option<&WebSocket>) -> usize {
        if but.is_some() {
            // Two draws of thirty-two bits. It only has to be hard to guess for five minutes.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a random number below 2^32")]
            let draw = || (js_sys::Math::random() * 4_294_967_296.0) as u32;
            jump.ticket = format!("{:08x}{:08x}", draw(), draw());
        }
        let _ = self.state.storage().put("jump", jump.to_text()).await;
        // A new request is a new story: whatever was waiting on the last one is forgotten.
        let _ = self.state.storage().delete("answered").await;
        if let Some(asker) = but {
            let _ = asker.send_with_str(presence::ticket(&jump.ticket));
        }
        let told = presence::jump(&jump, jump.at);
        let others: Vec<(WebSocket, Seat)> = self.seats().into_iter().filter(|(ws, _)| but != Some(ws)).collect();
        for (ws, _) in &others {
            let _ = ws.send_with_str(&told);
        }
        others.len()
    }

    /// Say one thing to every open window, except the one that asked for the jump made at
    /// `asked_at` (it is the page that is shut down, and has its own notice) and `but`.
    fn say(&self, what: &str, asked_at: Option<u64>, but: Option<&WebSocket>) {
        for (ws, seat) in self.seats() {
            let asker = asked_at.is_some_and(|at| seat.asked > 0.0 && whole(seat.asked) == at);
            if !asker && but != Some(&ws) {
                let _ = ws.send_with_str(what);
            }
        }
    }

    /// The page that came back on somebody's dry ice, while that is still news.
    async fn back(&self, now: u64) -> Option<presence::Back> {
        let kept = self.state.storage().get::<String>("back").await.ok().flatten()?;
        presence::Back::from_text(&kept).filter(|b| b.shows(now))
    }

    /// Dry ice went in, and the pot now holds `pot` grams. If somebody was asking for some,
    /// what they are short is what their speed needs less what the pot holds, and the
    /// windows are told the new figure. When the pot covers it the request is over, they are
    /// told that, and the room remembers that this request was answered.
    async fn fed(&self, dropped: f32, pot: f64, now: u64) {
        let Some(mut jump) = self.jump(now).await else { return };
        jump.g = jump.short_with(pot, dropped);
        if jump.g > 0.0 {
            let _ = self.state.storage().put("jump", jump.to_text()).await;
            self.say(&presence::jump(&jump, now), Some(jump.at), None);
        } else {
            let _ = self.state.storage().delete("jump").await;
            let answered =
                presence::Answered { at: now, ticket: jump.ticket.clone(), page: jump.page.clone(), ghz: jump.ghz, loaded: None };
            let _ = self.state.storage().put("answered", answered.to_text()).await;
            self.say(&presence::over(), Some(jump.at), None);
        }
    }

    async fn answered(&self, now: u64) -> Option<presence::Answered> {
        let kept = self.state.storage().get::<String>("answered").await.ok().flatten()?;
        presence::Answered::from_text(&kept).filter(|a| a.fresh(now))
    }

    /// The page that asked is back: every other window is told, and the news is kept for
    /// `/here`. `but` is that page's own window, which is told separately.
    async fn lit(&self, page: String, ghz: f32, now: u64, but: Option<&WebSocket>) {
        let _ = self.state.storage().delete("answered").await;
        let back = presence::Back { at: now, page, ghz, flashed: None };
        let _ = self.state.storage().put("back", back.to_text()).await;
        self.say(&presence::back(ghz, false), None, but);
    }

    /// A page has loaded running faster than it could without dry ice. If a request was
    /// answered a moment ago this may be the page that made it. A program has no tab to
    /// show a ticket with, so its page loading is all the evidence there will be, and the
    /// windows are told now. For a tab, the room notes the load and waits for the ticket.
    /// This says whether the windows were told.
    async fn came_back(&self, ghz: f32, page: String, now: u64) -> bool {
        let Some(mut answered) = self.answered(now).await else { return false };
        // A helper looking at another page, or at a gentler speed, is not the page that asked.
        if !answered.could_be(&page, ghz) {
            return false;
        }
        if answered.ticket.is_empty() {
            self.lit(page, ghz, now, None).await;
            return true;
        }
        answered.loaded = Some((now, page, ghz));
        let _ = self.state.storage().put("answered", answered.to_text()).await;
        false
    }

    /// A window has opened. It is given its seat and told what it can see: the others, a
    /// plane that was waiting, anybody asking for dry ice, and a page that has come back.
    async fn welcome(&self, ws: &WebSocket, page: String, clock: f32, ticket: Option<String>, now: u64) -> Result<()> {
        let mut seat = Seat { p: page.clone(), c: clock, ..Seat::default() };
        ws.serialize_attachment(&seat)?;
        // The newcomer is told what it can see straight away; the others in their turn.
        let seats = self.seats();
        if let Some(i) = seats.iter().position(|(other, _)| other == ws) {
            let _ = ws.send_with_str(Self::view(&seats, i));
        }
        // A plane thrown at an empty site has been waiting for somebody. This is somebody.
        if let Some(plane) = self.land(now).await {
            let _ = ws.send_with_str(presence::plane(&plane, now));
        }
        // And if somebody is asking for dry ice right now, the newcomer may be the one to answer.
        if let Some(jump) = self.jump(now).await {
            let _ = ws.send_with_str(presence::jump(&jump, now));
        }
        // A window whose line had dropped when a pellet went in missed being told. The page
        // it loaded with already knows the pot, so to anybody else this is nothing new.
        if let Some(kept) = self.state.storage().get::<String>("ice").await.ok().flatten() {
            let v: Value = serde_json::from_str(&kept).unwrap_or(Value::Null);
            let at = v.get("at").and_then(Value::as_u64).unwrap_or(now);
            let ages: Vec<u64> = v.get("ages").and_then(Value::as_array).map_or_default(|a| a.iter().filter_map(Value::as_u64).collect());
            let pot = presence::aged(&ages, now.saturating_sub(at));
            if !pot.is_empty() {
                let _ = ws.send_with_str(presence::ice(&pot));
            }
        }
        // A tab that asked for a jump shows its ticket when its page comes back. If the
        // room has seen that page load running, this is it: the others are told, and
        // this window alone may flash the lights. Anybody else sees the light, if lit.
        let returned = match (ticket, self.answered(now).await) {
            (Some(k), Some(answered)) => {
                #[allow(clippy::cast_possible_truncation, reason = "a clock speed in GHz")]
                let asking = site_core::clock::ghz(clock) as f32;
                answered.is(&k, &page, asking, now)
            }
            _ => None,
        };
        if let Some(ghz) = returned {
            self.lit(page, ghz, now, Some(ws)).await;
            seat.flash = number(now);
            ws.serialize_attachment(&seat)?;
            let _ = ws.send_with_str(presence::back(ghz, true));
        } else if let Some(back) = self.back(now).await {
            let _ = ws.send_with_str(presence::back(back.ghz, false));
        }
        Ok(())
    }

    /// A window is closing. If it is the one that asked for a jump, nobody is waiting on
    /// that request any longer, and the others are told it is over.
    async fn gone(&self, ws: &WebSocket, now: u64) {
        let seat = ws.deserialize_attachment::<Seat>().ok().flatten().unwrap_or_default();
        if seat.asked <= 0.0 {
            return;
        }
        if self.jump(now).await.is_some_and(|j| j.at == whole(seat.asked)) {
            let _ = self.state.storage().delete("jump").await;
            self.say(&presence::over(), None, Some(ws));
        }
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
                let clock = site_core::clock::parse(asked("c").as_deref());
                let ticket = asked("k").and_then(|k| presence::ticket_from(&k));
                self.welcome(&pair.server, page, clock, ticket, now).await?;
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
                    back: self.back(now).await.map(|b| b.returned(now)),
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
                let number = |key: &str| asked(key).and_then(|n| n.parse::<f64>().ok()).filter(|n| n.is_finite() && *n > 0.0);
                #[allow(clippy::cast_possible_truncation, reason = "a clock speed in GHz")]
                let jump = presence::Jump {
                    g,
                    need: number("need").map(|n| n.clamp(0.0001, 640.0)),
                    at: now,
                    ticket: String::new(),
                    page: None,
                    ghz: number("ghz").map_or(0.0, |n| n.min(99.0) as f32),
                    down: asked("down").as_deref() != Some("0"),
                };
                Response::from_json(&json!({ "told": self.ask(jump, None).await }))
            }
            (Method::Post, "/fed") => {
                // Every open window is told what is in the pot now, so that fog pours and a
                // chip cools in a window that was already open, and not only on the next load.
                if let Some(ages) = asked("ages") {
                    let ages: Vec<u64> = ages.split(',').filter_map(|a| a.parse().ok()).take(site_core::fog::FULL).collect();
                    let told = presence::ice(&ages);
                    for (ws, _) in self.seats() {
                        let _ = ws.send_with_str(&told);
                    }
                    // And it is remembered, for a window whose line had dropped at the time.
                    let _ = self.state.storage().put("ice", json!({ "at": now, "ages": ages }).to_string()).await;
                }
                let grams = |key: &str| asked(key).and_then(|g| g.parse::<f64>().ok()).filter(|g| g.is_finite() && *g > 0.0).unwrap_or(0.0);
                #[allow(clippy::cast_possible_truncation, reason = "the weight of a pellet")]
                self.fed(grams("g") as f32, grams("pot"), now).await;
                Response::ok("")
            }
            (Method::Post, "/roofs") => {
                self.tell_roofs(&asked("ns").unwrap_or_default());
                Response::ok("")
            }
            (Method::Post, "/back") => {
                #[allow(clippy::cast_possible_truncation, reason = "a clock speed, checked to be a small finite number first")]
                let ghz = asked("ghz")
                    .and_then(|g| g.parse::<f64>().ok())
                    .filter(|g| g.is_finite() && (0.0..100.0).contains(g))
                    .map(|g| g as f32);
                let page = asked("p").and_then(|p| presence::page_for(&p));
                let back = match (ghz, page) {
                    (Some(ghz), Some(page)) => self.came_back(ghz, page, now).await,
                    _ => false,
                };
                Response::from_json(&json!({ "back": back }))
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
                // A page can only be short of dry ice if it was asked to run faster than dry
                // air allows, and it cannot be short of more than that speed needs. A window
                // at stock, or at a speed no ice would hold, has nothing to ask for, and
                // what it says is dropped: the site does not repeat a claim it can see is false.
                if let Some(need) = site_core::clock::needed_g(seat.c).filter(|n| *n > 0.0) {
                    seat.asked = number(now);
                    ws.serialize_attachment(&seat)?;
                    #[allow(clippy::cast_possible_truncation, reason = "grams a pot can hold, and a clock speed in GHz")]
                    let jump = presence::Jump {
                        g: g.min(site_core::processor::shortfall(need, 0.0).map_or(g, |most| most as f32)),
                        need: Some(need),
                        at: now,
                        ticket: String::new(),
                        page: Some(seat.p.clone()),
                        ghz: site_core::clock::ghz(seat.c) as f32,
                        // Only a page that has shut down offers the button.
                        down: true,
                    };
                    self.ask(jump, Some(&ws)).await;
                } else {
                    ws.serialize_attachment(&seat)?;
                }
            }
            // Somebody on the roofs waves. Whoever else is on the roofs is told that somebody
            // did: not who, and not from which roof. Nothing is kept.
            Some(Said::Wave) if seat.p == "/roof" && number(now) - seat.waved >= number(presence::BETWEEN_WAVES_MS) => {
                seat.waved = number(now);
                ws.serialize_attachment(&seat)?;
                let told = presence::waved();
                for (other, there) in self.seats() {
                    if other != ws && there.p == "/roof" {
                        let _ = other.send_with_str(&told);
                    }
                }
            }
            // Only the window that came back may flash the lights, only for its own rescue,
            // and only once.
            Some(Said::Flash) if seat.flash > 0.0 => {
                let rescue = whole(seat.flash);
                seat.flash = 0.0;
                ws.serialize_attachment(&seat)?;
                if let Some(mut back) = self.back(now).await.filter(|b| b.at == rescue && b.flashed.is_none()) {
                    back.flashed = Some(now);
                    let _ = self.state.storage().put("back", back.to_text()).await;
                    self.say(&presence::flashed(), None, Some(&ws));
                }
            }
            _ => ws.serialize_attachment(&seat)?,
        }
        Ok(())
    }

    async fn websocket_close(&self, ws: WebSocket, _code: usize, _reason: String, _was_clean: bool) -> Result<()> {
        self.gone(&ws, Date::now().as_millis()).await;
        self.changed(None, Some(&ws)).await;
        Ok(())
    }

    async fn websocket_error(&self, ws: WebSocket, _error: Error) -> Result<()> {
        self.gone(&ws, Date::now().as_millis()).await;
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

/// Ask the room who is here, and time the answer.
pub async fn asked(env: &Env) -> (site_core::hops::Hop, Option<site_core::hops::Open>) {
    use site_core::hops::{Hop, Open};
    if !SITE.presence {
        return (Hop::Silent, None);
    }
    let began = crate::state::now_ms();
    match ask(env, Method::Get, "/here").await {
        Ok(value) => {
            let now = presence::Now::from_json(&value);
            (Hop::Answered(crate::state::now_ms().saturating_sub(began)), Some(Open { windows: now.windows(), planes: now.planes }))
        }
        Err(_) => (Hop::Silent, None),
    }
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
    if v.plugs.room {
        let doc = site_core::hops::unplugged(
            "Who is here",
            "/here",
            "Who has the site open is known only to the room, and you pulled its plug for this request, so this page cannot say.",
        );
        return respond_doc(&doc, 200, v);
    }
    let Ok(value) = ask(env, Method::Get, "/here").await else { return unreachable_room(v, "/here") };
    let now = presence::Now::from_json(&value);
    let doc = presence::doc(&now);
    if v.format == Format::Html {
        let body = presence::lookout(&now) + &doc.html_fragment(&v.ctx);
        let page = site_core::html::plain_page(&doc.title, &doc.description, &doc.path, &body, &v.ctx);
        return respond(page, 200, &doc.path, v);
    }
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
pub async fn fed(env: &Env, grams: f64, ages_ms: &[u64], pot: f64) {
    if SITE.presence {
        let ages = ages_ms.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let _ = ask(env, Method::Post, &format!("/fed?g={grams:.1}&ages={ages}&pot={pot}")).await;
    }
}

/// Something on these roofs has changed: a thing was taken, put down, thrown onto one, or
/// dented. The room tells the windows that are on the roofs which roofs, and nothing more.
pub async fn roofs_changed(env: &Env, ns: &[u64]) {
    if SITE.presence && !ns.is_empty() {
        let list = ns.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let _ = ask(env, Method::Post, &format!("/roofs?ns={list}")).await;
    }
}

/// A page has loaded running on dry ice. The room is told, and tells the open windows if
/// a call for a jump was answered a moment ago. `page` is the page's address on this site.
pub async fn back(env: &Env, ghz: f64, page: &str) {
    if SITE.presence && presence::page_for(page).is_some() {
        let _ = ask(env, Method::Post, &format!("/back?ghz={ghz:.2}&p={page}")).await;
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
    let need = clock::needed_g(wanted).filter(|n| *n > 0.0).map_or_else(String::new, |n| format!("&need={n:.4}"));
    // A page that has only had to slow down may ask as well, and nobody is told it shut down.
    let down = u8::from(clock::read(wanted, have).tripped());
    let more = format!("{need}&ghz={:.2}&down={down}", clock::ghz(wanted));
    let Ok(value) = ask(env, Method::Post, &format!("/jump?g={short:.1}{more}")).await else { return unreachable_room(v, "/jump") };
    let told = value.get("told").and_then(Value::as_u64).unwrap_or(0);
    let (status, said) = match told {
        0 => (
            202,
            format!(
                "Nobody has the site open right now. The request stands for ten minutes or until it is answered, and the next window to open is told that somebody needs {short:.1} g of dry ice."
            ),
        ),
        1 => (
            201,
            format!(
                "One open window has been told that somebody needs {short:.1} g of dry ice. It is not told who. The request stands for ten minutes or until it is answered."
            ),
        ),
        n => (
            201,
            format!(
                "{n} open windows have been told that somebody needs {short:.1} g of dry ice. They are not told who. The request stands for ten minutes or until it is answered."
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
