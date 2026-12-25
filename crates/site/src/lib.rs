//! The Worker. Everything interesting lives in the `core` crate; this crate routes
//! requests, talks to storage, and sets headers.

use site_core::doc::{Doc, Link};
use site_core::negotiate::{self, Format};
use site_core::page::{self, Ctx};
use site_core::{html, mcp, search, world};
use std::collections::HashMap;
use worker::*;

mod desk;
mod files;
mod fun;
mod guest_register;
mod live;
mod state;

/// One request, after negotiation.
pub struct Visit {
    pub format: Format,
    pub reason: &'static str,
    /// Path with any format suffix removed.
    pub path: String,
    pub ctx: Ctx,
    pub query: HashMap<String, String>,
    pub method: Method,
}

fn origin_of(url: &Url) -> String {
    match url.port() {
        Some(port) => format!("{}://{}:{port}", url.scheme(), url.host_str().unwrap_or("")),
        None => format!("{}://{}", url.scheme(), url.host_str().unwrap_or("")),
    }
}

/// The floor of the page the visitor just left, if that page was in this building.
/// It is read from the Referer header, used to start the dial's hand in the right place,
/// and then forgotten. Nothing about it is stored.
fn came_from(req: &Request, url: &Url) -> Option<&'static str> {
    let referer = req.headers().get("referer").ok().flatten()?;
    let from = Url::parse(&referer).ok()?;
    // Same origin means the same scheme, host and port, not merely the same name.
    if (from.scheme(), from.host_str(), from.port_or_known_default()) != (url.scheme(), url.host_str(), url.port_or_known_default()) {
        return None;
    }
    let path = negotiate::choose(from.path(), None, None, None).path.to_string();
    Some(world::resolve(&path).map(|(room, _)| room.floor).unwrap_or("ground"))
}

/// The methods an address answers. Only three places take a POST.
fn allowed(path: &str) -> &'static str {
    match path {
        "/hangar/wave" | "/study-hall/note" | "/bell" | "/balcony/heart" => "GET, HEAD, POST, OPTIONS",
        p if p.starts_with("/study-hall/cell/") && p.ends_with("/revoke") => "POST, OPTIONS",
        _ => "GET, HEAD, OPTIONS",
    }
}

/// The part of a query that makes a page what it is: a search, a lift ticket, a page of the
/// wall or the log, a particular fortune. It is kept when the page links to itself in another
/// format, so that changing format does not lose the place. Drafts and tokens are never kept.
fn kept(query: &HashMap<String, String>) -> String {
    ["q", "ticket", "sender", "before", "n", "theme"]
        .iter()
        .filter_map(|k| query.get(*k).map(|v| format!("{k}={}", site_core::doc::encode(v))))
        .collect::<Vec<_>>()
        .join("&")
}

/// Build a response with the headers every page carries.
pub fn respond(body: String, status: u16, canonical: &str, v: &Visit) -> Result<Response> {
    let mut res = Response::ok(body)?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", v.format.content_type())?;
    // The rendering depends on Accept, and on User-Agent when Accept does not decide. An HTML
    // page also depends on where the visitor came from, so it is never shared between visitors.
    h.set("vary", "Accept, User-Agent")?;
    h.set("cache-control", if v.format == Format::Html { "private, no-cache" } else { "no-cache" })?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    // The address of the page just left is sent only to this site, which uses it for one
    // thing: to know which floor the lift is coming from. See `came_from`.
    h.set("referrer-policy", "same-origin")?;
    // Say plainly which rendering was chosen and why, and where the others are.
    h.set("x-served-as", &format!("{} ({})", v.format.media_type(), v.reason))?;
    let alternates: Vec<String> = Format::ALL
        .iter()
        .filter(|f| **f != v.format)
        .map(|f| format!("<{}>; rel=\"alternate\"; type=\"{}\"", v.ctx.here(canonical, *f), f.media_type()))
        .collect();
    h.set("link", &alternates.join(", "))?;
    if v.format == Format::Html {
        h.set(
            "content-security-policy",
            "default-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        )?;
    }
    Ok(res)
}

pub fn respond_doc(doc: &Doc, status: u16, v: &Visit) -> Result<Response> {
    respond(doc.render(v.format, &v.ctx), status, &doc.path, v)
}

fn not_found(v: &Visit) -> Result<Response> {
    let links: Vec<Link> = world::listed().map(|r| Link::new(r.title, r.path(), r.blurb)).collect();
    let doc = Doc::new("No such room", v.path.clone())
        .para(format!(
            "There is no room at {}. Nothing has been removed. This door was never cut. The front desk keeps a directory, and an empty search returns the lot.",
            v.path
        ))
        .links(links)
        .links(vec![Link::new("Search the building", "/search?q=", "an empty search lists everything")]);
    respond_doc(&doc, 404, v)
}

fn directory(v: &Visit) -> Result<Response> {
    if v.format == Format::Json {
        let body = serde_json::json!({
            "kind": "directory",
            "floors": world::SITE.floors.iter().filter(|f| world::listed().any(|r| r.floor == f.id)).map(|f| serde_json::json!({
                "id": f.id, "name": f.name,
                "rooms": world::listed().filter(|r| r.floor == f.id).map(|r| serde_json::json!({
                    "id": r.id, "title": r.title, "blurb": r.blurb, "does": r.does, "url": v.ctx.url(&r.path(), Format::Json),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "offline_copy": format!("{}/theo.sqlite", v.ctx.origin),
        });
        return respond(body.to_string(), 200, "/directory", v);
    }
    let mut doc = Doc::new("Directory", "/directory");
    doc.description = "Every listed room in the building.".into();
    for f in world::SITE.floors {
        let rooms: Vec<Link> =
            world::listed().filter(|r| r.floor == f.id).map(|r| Link::new(r.title, r.path(), format!("{} {}", r.blurb, r.does))).collect();
        if !rooms.is_empty() {
            doc = doc.heading(f.name).links(rooms);
        }
    }
    doc = doc.links(vec![Link::new("Take the whole place home", "/theo.sqlite", "the offline copy, as one SQLite file")]);
    respond_doc(&doc, 200, v)
}

fn search_page(v: &Visit) -> Result<Response> {
    let q = v.query.get("q").map(String::as_str).unwrap_or("").trim().to_string();
    let hits = search::search(&q);
    let download = serde_json::json!({
        "url": format!("{}/theo.sqlite", v.ctx.origin),
        "bytes": files::offline_bytes(),
        "room_count": world::ROOMS.len(),
        "what": "The complete edition of this site as one SQLite file: every room, door, thing and source.",
    });
    if v.format == Format::Json {
        let body = serde_json::json!({
            "kind": "search", "query": q, "count": hits.len(),
            "results": hits.iter().map(|h| serde_json::json!({
                "id": h.room.id, "title": h.room.title, "url": v.ctx.url(&h.room.path(), Format::Json), "snippet": h.snippet, "matches": h.score,
            })).collect::<Vec<_>>(),
            "download": download,
        });
        return respond(body.to_string(), 200, "/search", v);
    }
    let mut doc = Doc::new("Search", "/search").ask(
        "/search",
        "Search",
        vec![site_core::doc::Field::new("q", "Words to look for. Leave blank to take the whole place home", "text").value(&q)],
    );
    if q.is_empty() {
        doc = doc.para(format!("An empty search lists every room in the directory: {} of them.", hits.len()));
    } else if hits.is_empty() {
        doc = doc.para(format!("Nothing in the directory mentions \"{q}\"."));
    } else {
        doc = doc.para(format!("{} room(s) mention \"{q}\".", hits.len()));
    }
    doc = doc.links(hits.iter().map(|h| Link::new(h.room.title, h.room.path(), h.snippet.clone())).collect());
    let bytes = files::offline_bytes().map(|b| format!("{b} bytes")).unwrap_or_else(|| "one file".to_string());
    doc = doc.heading("The whole place").para(format!(
        "The complete edition is one SQLite file ({bytes}). It holds {} rooms. It was built from the same files as these pages and contains nothing about visitors.",
        world::ROOMS.len()
    ));
    doc = doc.links(vec![Link::new("theo.sqlite", "/theo.sqlite", "download the offline copy")]);
    respond_doc(&doc, 200, v)
}

async fn room_page(v: &mut Visit, env: &Env, ctx: &Context) -> Result<Response> {
    let Some((room, thing)) = world::resolve(&v.path) else {
        return not_found(v);
    };
    if v.method == Method::Get && thing.is_none() {
        v.ctx.visits = state::visit(env, ctx, room.id).await;
    }
    let canonical = match thing {
        Some(t) => format!("{}/{}", if room.id == world::ENTRANCE { format!("/{}", room.id) } else { room.path() }, t.id),
        None => room.path(),
    };
    let body = match (v.format, thing) {
        (Format::Html, None) => html::room(room, &v.ctx),
        (Format::Html, Some(t)) => html::thing(room, t, &v.ctx),
        (Format::Markdown, t) => page::markdown(room, t, &v.ctx),
        (Format::Text, t) => page::text(room, t, &v.ctx),
        (Format::Json, t) => {
            let mut value = page::json(room, t, &v.ctx);
            if let Some(md) = value.get("markdown").and_then(|m| m.as_str()).map(str::to_string) {
                value["markdown"] = serde_json::Value::String(live::fill(&md, Format::Markdown, v, env).await);
            }
            value.to_string()
        }
    };
    let body = if v.format == Format::Json { body } else { live::fill(&body, v.format, v, env).await };
    let mut res = respond(body, 200, &canonical, v)?;
    let h = res.headers_mut();
    h.set("hotel-floor", site_core::fixtures::floor_code(room.floor))?;
    if room.id == world::ENTRANCE && thing.is_none() {
        // The first thing a visitor with `curl -i` sees that a visitor with a browser does not.
        h.set("hotel-incident", site_core::hunt::INCIDENT)?;
        h.append("link", "</robots.txt>; rel=\"related\"; title=\"Statement of the night vacuum\"")?;
    }
    Ok(res)
}

async fn route(mut req: Request, env: Env, ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let method = req.method();
    let raw_path = url.path().to_string();

    // Plain files that are generated rather than negotiated.
    if matches!(method, Method::Get | Method::Head) {
        if raw_path == "/theo.sqlite" {
            // A HEAD describes the whole file whatever Range it carries (RFC 9110, section 14.2).
            let range = if method == Method::Get { req.headers().get("range")? } else { None };
            return files::edition(range.as_deref());
        }
        // The stylesheet. Its address carries a hash of its contents, so it is cached for a year.
        if raw_path.starts_with("/style.") && raw_path.ends_with(".css") {
            let mut res = Response::ok(html::STYLE)?;
            let h = res.headers_mut();
            h.set("content-type", "text/css; charset=utf-8")?;
            h.set(
                "cache-control",
                if raw_path == html::style_path() { "public, max-age=31536000, immutable" } else { "public, max-age=300" },
            )?;
            h.set("x-content-type-options", "nosniff")?;
            return Ok(res);
        }
        if let Some(res) = files::serve(&raw_path, &origin_of(&url))? {
            return Ok(res);
        }
    }

    let query: HashMap<String, String> = url.query_pairs().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let accept = req.headers().get("accept")?;
    let user_agent = req.headers().get("user-agent")?;
    let choice = negotiate::choose(&raw_path, query.get("format").map(String::as_str), accept.as_deref(), user_agent.as_deref());
    let mut v = Visit {
        format: choice.format,
        reason: choice.reason.as_str(),
        path: choice.path.to_string(),
        ctx: Ctx { origin: origin_of(&url), visits: None, from_floor: came_from(&req, &url), query: kept(&query) },
        query,
        method: method.clone(),
    };

    // The guest register is brought up to date in the background, never while a page waits.
    guest_register::keep_current(&env, &ctx);

    if raw_path == "/mcp" {
        return mcp_endpoint(&mut req, &method, &url, &env, &ctx).await;
    }

    match method {
        Method::Get | Method::Head => {
            let res = dispatch(&mut v, None, &env, &ctx).await?;
            if method != Method::Get || v.path == "/teapot" {
                return Ok(res);
            }
            // The 2001 edition is a stylesheet and a habit of following you around. See the Wire.
            let res = if v.format == Format::Html && v.query.get("theme").map(String::as_str) == Some("2001") {
                fun::year_2001(res).await?
            } else {
                res
            };
            // Any page can be had at the speed of a modem. See the Wire. Line noise is not
            // itemised, so a page that arrives by modem comes without a bill.
            match v.query.get("baud").and_then(|b| site_core::dialup::parse(b)) {
                Some(baud) if res.status_code() == 200 && v.format != Format::Json => {
                    // The way out keeps everything about the address except the speed.
                    let hang_up = v.ctx.here(&v.path, v.format).replacen(&v.ctx.origin, "", 1);
                    fun::at_modem_speed(res, baud, v.format, &hang_up).await
                }
                // Every other page that is simply fetched comes with its bill.
                _ => fun::night_audit(res, v.format, &v.path).await,
            }
        }
        Method::Post => {
            let fields = desk::read_fields(&mut req).await;
            if v.path.starts_with("/study-hall/cell/") && v.path.ends_with("/revoke") {
                return desk::revoke(&v, &env, &req, &fields).await;
            }
            dispatch(&mut v, Some(fields), &env, &ctx).await
        }
        Method::Options => {
            let allow = allowed(&v.path);
            let mut res = Response::empty()?.with_status(204);
            let h = res.headers_mut();
            h.set("allow", allow)?;
            h.set("access-control-allow-origin", "*")?;
            h.set("access-control-allow-methods", allow)?;
            h.set("access-control-allow-headers", "content-type, accept")?;
            Ok(res)
        }
        _ => {
            let mut res = Response::ok("This site answers GET and HEAD everywhere and POST in four places: the hangar's wave, the Study Hall wall, the front desk bell and the balcony's like button.\n")?.with_status(405);
            res.headers_mut().set("allow", allowed(&v.path))?;
            Ok(res)
        }
    }
}

/// Every page and both actions. A browser, curl and an MCP client all end up here.
/// `fields` is the body of a POST; a GET has none.
async fn dispatch(v: &mut Visit, fields: Option<HashMap<String, String>>, env: &Env, ctx: &Context) -> Result<Response> {
    match fields {
        None => match v.path.as_str() {
            "/directory" => directory(v),
            "/search" => search_page(v),
            "/fortune" => fun::fortune_page(v),
            "/bell" => fun::bell_page(v, env).await,
            "/balcony/heart" => fun::heart_page(v, env).await,
            "/random" => fun::random_room(v),
            "/teapot" => fun::teapot(),
            "/whereabouts" => whereabouts_page(v, env).await,
            "/hangar/wave" => desk::wave_draft(v, env).await,
            "/hangar/log" => desk::wave_log(v, env).await,
            "/study-hall/question" => desk::question(v, env).await,
            "/study-hall/note" => desk::note_draft(v, env).await,
            "/study-hall/wall" => desk::wall(v, env).await,
            p if p.starts_with("/study-hall/cell/") => desk::cell(v, env).await,
            _ => room_page(v, env, ctx).await,
        },
        Some(fields) => match v.path.as_str() {
            "/bell" => fun::bell_ring(v, env).await,
            "/balcony/heart" => fun::heart_press(v, env).await,
            "/hangar/wave" => desk::wave_send(v, env, &fields).await,
            "/study-hall/note" => desk::note_send(v, env, &fields).await,
            _ => {
                let doc = Doc::new("Nothing to post here", v.path.clone()).para(
                    "This address only answers GET. The things on this site that accept a POST are /hangar/wave, /study-hall/note, /bell and /balcony/heart.",
                );
                let mut res = respond_doc(&doc, 405, v)?;
                res.headers_mut().set("allow", allowed(&v.path))?;
                Ok(res)
            }
        },
    }
}

/// Which lights are on, and how the building decided.
async fn whereabouts_page(v: &Visit, env: &Env) -> Result<Response> {
    use site_core::whereabouts::{self, RULES, UNSAID};
    let now = state::now_ms();
    let sighting = guest_register::read(env).await;
    let mut doc = Doc::new("Which lights are on", "/whereabouts");
    doc.description = "How the building decides which room to leave a light on in.".into();
    doc = doc.para("The building has one guest and leaves a light on for him. It works out which light from two things he does in public, looks about every ten minutes, and writes the answer in the register.");
    if !world::SITE.whereabouts {
        doc = doc.para("The register is closed. The owner has asked the building to stop.");
        return respond_doc(&doc, 200, v);
    }
    match &sighting {
        Some(s) => {
            match (s.heard_ms, s.room.and_then(world::room)) {
                (Some(at), Some(room)) => doc = doc.para(format!(
                    "Last heard: he last commented on Hacker News {}. The building read the title of the thread, found a word it knows, and left the light on in the {}.",
                    whereabouts::days_ago(now, at),
                    room.title
                )),
                (Some(at), None) => doc = doc.para(format!(
                    "Last heard: he last commented on Hacker News {}. The building found nothing in the title of the thread that it could use, so it says he is between floors and does not guess.",
                    whereabouts::days_ago(now, at)
                )),
                _ => doc = doc.para("Last heard: the building has not been able to read his comments yet."),
            }
            match s.seen_ms {
                Some(at) => {
                    doc = doc.para(format!(
                        "Last seen: he last liked something on Bluesky {}, which the building counts as standing on the balcony.",
                        whereabouts::days_ago(now, at)
                    ))
                }
                None => doc = doc.para("Last seen: the building has not been able to read his likes yet."),
            }
        }
        None => doc = doc.para("The register has not been opened yet. It will be shortly."),
    }
    doc = doc
        .para("What the building does not do: it does not quote him here, name the thread, link to the comment, or give a time finer than a day. Both records are public and both are his own. The whole thing is one line in a settings file, and he can turn it off.")
        .heading("Words that turn a light on")
        .para("Tried in this order. Whole words only; the first room with a match gets the light.")
        .pre(RULES.iter().map(|(room, keys)| format!("{:<13} {}", room, keys.join(", "))).collect::<Vec<_>>().join("\n"))
        .heading("Words that keep every light off")
        .para("Some subjects are kept off this site. If the title of the thread contains any of these words, no light goes on, whatever else the title says. The list is blunt on purpose and errs towards saying nothing.")
        .pre(UNSAID.join(", "));
    let mut links = Vec::new();
    if let Some(room) = sighting.as_ref().and_then(|s| s.room).and_then(world::room) {
        links.push(Link::new(format!("Go and look in the {}", room.title), room.path(), room.blurb));
    }
    links.push(Link::new("The balcony", "/balcony", "where he watches and does not post"));
    links.push(Link::new("Back to the lobby", "/", ""));
    doc = doc.links(links);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        if let Some(s) = &sighting {
            value["whereabouts"] = serde_json::json!({
                "last_heard": { "room": s.room, "when": s.heard_ms.map(|at| whereabouts::days_ago(now, at)) },
                "last_seen": { "room": "balcony", "when": s.seen_ms.map(|at| whereabouts::days_ago(now, at)) },
            });
        }
        return respond(value.to_string(), 200, "/whereabouts", v);
    }
    respond_doc(&doc, 200, v)
}

fn json_response(body: &serde_json::Value, status: u16) -> Result<Response> {
    let mut res = Response::ok(body.to_string())?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", "application/json")?;
    h.set("cache-control", "no-store")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    Ok(res)
}

/// The Model Context Protocol endpoint. The protocol is decided in `core`; this function
/// only carries messages, and runs each tool through `dispatch` like any other request.
async fn mcp_endpoint(req: &mut Request, method: &Method, url: &Url, env: &Env, ctx: &Context) -> Result<Response> {
    let origin = origin_of(url);
    match method {
        Method::Post => {}
        Method::Options => {
            let mut res = Response::empty()?.with_status(204);
            let h = res.headers_mut();
            h.set("allow", "POST, OPTIONS")?;
            h.set("access-control-allow-origin", "*")?;
            h.set("access-control-allow-methods", "POST, OPTIONS")?;
            h.set("access-control-allow-headers", "content-type, accept, mcp-protocol-version, mcp-method, mcp-name")?;
            return Ok(res);
        }
        _ => {
            let body = format!(
                "This is a Model Context Protocol endpoint. It answers POST with JSON-RPC, protocol revision {}.\nThe same building is readable without it: {origin}/index.md\n",
                mcp::MODERN
            );
            let mut res = Response::ok(body)?.with_status(405);
            res.headers_mut().set("allow", "POST, OPTIONS")?;
            res.headers_mut().set("content-type", "text/plain; charset=utf-8")?;
            return Ok(res);
        }
    }
    let headers = mcp::Headers {
        protocol_version: req.headers().get("mcp-protocol-version")?,
        method: req.headers().get("mcp-method")?,
        name: req.headers().get("mcp-name")?,
    };
    let raw = req.text().await.unwrap_or_default();
    match mcp::handle(&raw, &headers, &origin) {
        mcp::Outcome::Reply { status, body } => json_response(&body, status),
        mcp::Outcome::Accepted => Ok(Response::empty()?.with_status(202)),
        mcp::Outcome::Run { id, modern, shape, uri, op } => {
            let mut v = Visit {
                format: Format::Markdown,
                reason: "asked for through MCP",
                path: op.path.clone(),
                ctx: Ctx {
                    origin,
                    visits: None,
                    from_floor: None,
                    query: if op.post { String::new() } else { kept(&op.fields.iter().cloned().collect()) },
                },
                query: if op.post { HashMap::new() } else { op.fields.iter().cloned().collect() },
                method: if op.post { Method::Post } else { Method::Get },
            };
            let fields = op.post.then(|| op.fields.iter().cloned().collect::<HashMap<String, String>>());
            let mut res = if op.path == "/theo.sqlite" {
                files::header_range(v.query.get("range").map(String::as_str).unwrap_or(""))?
            } else if let Some(file) = files::serve(&op.path, &v.ctx.origin)? {
                file
            } else {
                dispatch(&mut v, fields, env, ctx).await?
            };
            let status = res.status_code();
            // An MCP client cannot see response headers, so the ones worth seeing are read out.
            let mut notes = Vec::new();
            for name in ["hotel-floor", "hotel-incident"] {
                if let Some(value) = res.headers().get(name)? {
                    notes.push(format!("{name}: {value}"));
                }
            }
            if let Some(related) =
                res.headers().get("link")?.and_then(|l| l.split(", ").find(|p| p.contains("rel=\"related\"")).map(str::to_string))
            {
                notes.push(format!("link: {related}"));
            }
            let mut text = res.text().await.unwrap_or_default();
            if !notes.is_empty() {
                text = format!("Response headers: {}\n\n{text}", notes.join("; "));
            }
            json_response(&mcp::finish(id, modern, shape, &uri, status, text), 200)
        }
    }
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, ctx: Context) -> Result<Response> {
    match route(req, env, ctx).await {
        Ok(res) => Ok(res),
        Err(e) => {
            console_error!("request failed: {e}");
            Ok(Response::ok("Something broke on our side. It has been logged.\n")?.with_status(500))
        }
    }
}
