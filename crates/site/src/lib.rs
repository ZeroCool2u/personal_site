//! The Worker. Everything interesting lives in the `core` crate; this crate routes
//! requests, talks to storage, and sets headers.

use site_core::doc::{Doc, Link};
use site_core::negotiate::{self, Format};
use site_core::page::{self, Ctx};
use site_core::relay;
use site_core::{audit, clock, fog, html, latch, live, mcp, processor, search, world};
use std::collections::HashMap;
use std::fmt::Write as _;
use worker::{Context, Env, Method, Request, Response, Result, Url, console_error, event};

mod extras;
mod files;
mod guestbook;
mod receipt;
mod roofs;
mod room;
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
    /// The Origin header, if the request carried one. Only the guestbook looks at it.
    pub sent_from: Option<String>,
    /// What Cloudflare says about the connection this request arrived on. Only `/route` shows
    /// it, to the reader who made it, and nothing keeps it.
    pub edge: Option<site_core::hops::Edge>,
    /// The plugs this reader has pulled for this request. Only a GET of one of the pages that
    /// say so in their own words can pull one.
    pub plugs: site_core::hops::Plugs,
}

/// The connection a request arrived on: the data centre that answered, how the request was
/// carried there, and the round trip Cloudflare measures on it. Cloudflare supplies one
/// figure for TCP and one for QUIC and leaves the one that does not apply at zero; on some
/// hostnames it leaves both at zero, and then there is no round trip to show. Nothing about
/// who sent it.
fn edge_of(req: &Request) -> Option<site_core::hops::Edge> {
    use worker::js_sys::Reflect;
    use worker::wasm_bindgen::JsValue;
    let cf = req.cf()?;
    let rtt = Reflect::get(req.inner().as_ref(), &JsValue::from_str("cf")).ok().and_then(|raw| {
        ["clientTcpRtt", "clientQuicRtt"]
            .iter()
            .filter_map(|name| Reflect::get(&raw, &JsValue::from_str(name)).ok().and_then(|v| v.as_f64()))
            .find(|ms| ms.is_finite() && *ms >= 1.0)
    });
    Some(site_core::hops::Edge {
        colo: cf.colo(),
        http: cf.http_protocol(),
        tls: cf.tls_version(),
        cipher: cf.tls_cipher(),
        rtt_ms: rtt.map(|ms| state::whole(ms.round())),
    })
}

fn origin_of(url: &Url) -> String {
    match url.port() {
        Some(port) => format!("{}://{}:{port}", url.scheme(), url.host_str().unwrap_or("")),
        None => format!("{}://{}", url.scheme(), url.host_str().unwrap_or("")),
    }
}

/// The methods an address answers. Two places take a POST.
fn allowed(path: &str) -> &'static str {
    if let Some((_, Some(_))) = site_core::roof::parse(path) {
        return "POST, OPTIONS";
    }
    match path {
        "/guestbook/sign" | "/fog" | relay::PATH | "/relay" => "GET, HEAD, POST, OPTIONS",
        "/plane" | "/plane/catch" | "/jump" | "/guestbook/remove" => "POST, OPTIONS",
        _ => "GET, HEAD, OPTIONS",
    }
}

/// The part of a query that makes a page what it is: a search, the duck's ticket, a page of
/// the guestbook, the 2001 edition, and any plug this request has really pulled. It is kept
/// when the page links to itself in another format, so that changing format does not lose the
/// place. Drafts of entries are never kept.
fn kept(query: &HashMap<String, String>, plugs: site_core::hops::Plugs) -> String {
    ["q", "ticket", "before", "h", "ring", "theme", "page", "speed"]
        .iter()
        .filter_map(|k| query.get(*k).map(|v| format!("{k}={}", site_core::doc::encode(v))))
        .chain(plugs.word().map(|w| format!("without={w}")))
        .collect::<Vec<_>>()
        .join("&")
}

/// Build a response with the headers every page carries.
///
/// # Errors
///
/// Only if the runtime refuses a header, which it does not for the ones set here.
pub fn respond(body: String, status: u16, canonical: &str, v: &Visit) -> Result<Response> {
    let mut res = Response::ok(body)?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", v.format.content_type())?;
    // The rendering depends on Accept, and on User-Agent when Accept does not decide.
    h.set("vary", "Accept, User-Agent")?;
    h.set("cache-control", "no-cache")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    h.set("referrer-policy", "same-origin")?;
    if world::SITE.draft {
        h.set("x-robots-tag", "noindex, nofollow")?;
    }
    // Say plainly which rendering was chosen and why, and where the others are.
    h.set("x-served-as", &format!("{} ({})", v.format.media_type(), v.reason))?;
    let alternates: Vec<String> = Format::ALL
        .iter()
        .filter(|f| **f != v.format)
        .map(|f| format!("<{}>; rel=\"alternate\"; type=\"{}\"", v.ctx.here(canonical, *f), f.media_type()))
        .collect();
    h.set("link", &alternates.join(", "))?;
    if v.format == Format::Html {
        // The WebSocket address is named outright, for browsers that do not read 'self' as covering it.
        let sockets = v.ctx.origin.replacen("http", "ws", 1);
        h.set(
            "content-security-policy",
            &format!(
                "default-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' {sockets}; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
            ),
        )?;
    }
    Ok(res)
}

/// Answer with a document, in the format this visit asked for.
///
/// # Errors
///
/// As [`respond`].
pub fn respond_doc(doc: &Doc, status: u16, v: &Visit) -> Result<Response> {
    respond(doc.render(v.format, &v.ctx), status, &doc.path, v)
}

fn not_found(v: &Visit) -> Result<Response> {
    let links: Vec<Link> = world::listed().map(|p| Link::new(p.title, p.path(), p.summary)).collect();
    let doc = Doc::new("Not found", v.path.clone())
        .para(format!("There is nothing at {}. These are here:", v.path))
        .links(links)
        .links(vec![Link::new("Search", "/search?q=", "an empty search lists every page in the menu")]);
    respond_doc(&doc, 404, v)
}

/// Every file served straight from storage, and what each one weighs.
fn stored_files(v: &Visit) -> Result<Response> {
    let files = site_core::stored::parse(files::STORED);
    let doc = site_core::stored::doc(&files, &v.ctx.origin);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["stored"] = site_core::stored::json(&files, &v.ctx.origin);
        return respond(value.to_string(), 200, "/files", v);
    }
    respond_doc(&doc, 200, v)
}

/// Every page, and the addresses that are not pages.
fn all(v: &Visit) -> Result<Response> {
    let mut doc = Doc::new("Every page", "/all");
    doc.description = "The pages in this site's menu, and the addresses that are not pages.".into();
    doc = doc.links(world::listed().map(|p| Link::new(p.title, p.path(), p.summary)).collect());
    // A page that is not in the menu still answers, and the file of the whole site has it. So
    // a list called "every page" says how many it leaves out.
    let unlisted = world::PAGES.len() - world::listed().count();
    doc = match unlisted {
        0 => doc,
        1 => doc.para("One more page answers and is not in this list. The whole site as one file has it."),
        n => doc.para(format!("{n} more pages answer and are not in this list. The whole site as one file has them.")),
    };
    let mut others = Vec::new();
    if world::SITE.guestbook {
        others.push(Link::new("Guestbook", "/guestbook", "sign it"));
    }
    others.extend([
        Link::new("Search", "/search?q=", "an empty search lists every page in the menu"),
        Link::new("The route", "/route", "how the request you just made reached this site, measured"),
        Link::new("Photo finish", "/race", "a page raced against its optimised self at the speed of a modem"),
        Link::new("A ladder", "/roof", "it goes up"),
        Link::new("Dry ice", "/fog", "how much is in the site, and the record of cold spells"),
        Link::new("Who is here", "/here", "open windows, paper planes, and calls for dry ice"),
        // An address that answers a POST and nothing else has no other format to be linked in.
        Link::new("MCP", format!("{}/mcp", v.ctx.origin), "the same pages as tools, over the Model Context Protocol (POST only)"),
        Link::new("theo.sqlite", "/theo.sqlite", "the whole site as one SQLite file, to keep"),
        Link::new("Files", "/files", "every file served from storage, and what each one weighs"),
        Link::new("Feed", "/feed.xml", "new links and changed pages, as Atom"),
        Link::new("llms.txt", "/llms.txt", "a short map for programs"),
        Link::new("site.nfo", "/site.nfo", "a release card"),
        Link::new("The key that signs receipts", "/.well-known/allowed-signers", "for checking an overclock receipt with ssh-keygen"),
    ]);
    if world::SITE.draft {
        others.push(Link::new("What is waiting", "/todo", "passages that have not been confirmed yet"));
    }
    doc = doc.heading("Not pages").links(others).para("Any page's source is at its address with .src on the end.");
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["pages"] = world::listed()
            .map(|p| serde_json::json!({ "id": p.id, "title": p.title, "summary": p.summary, "updated": p.updated, "url": v.ctx.url(&p.path(), Format::Json) }))
            .collect();
        value["pages_not_listed"] = serde_json::json!(unlisted);
        return respond(value.to_string(), 200, "/all", v);
    }
    respond_doc(&doc, 200, v)
}

/// What is still waiting for the author. The page he works down before the site is published.
fn todo(v: &Visit) -> Result<Response> {
    let mut doc = Doc::new("What is waiting", "/todo");
    doc.description = "Passages that were drafted for the author and have not been confirmed by him.".into();
    if world::WAITING.is_empty() {
        doc = doc.para("Nothing is waiting: no passage on this site is marked as unconfirmed.");
        return respond_doc(&doc, 200, v);
    }
    doc = doc
        .para(format!(
            "{} passages on this site were drafted for its author and have not been confirmed by him. On the pages they are marked. This is the list, numbered so that it can be answered by number.",
            world::WAITING.len()
        ))
        .para("To keep one, delete its [THEO] marker in the file (or the line `unconfirmed = true`). To drop one, delete the passage. While any are left the site stays a draft: the build refuses to publish it.");
    let mut file = "";
    let mut block = String::new();
    let close = |doc: Doc, file: &str, block: &str| {
        let doc = doc.heading(format!("content/{file}")).pre(block.trim_end().to_string());
        if world::SITE.edit_base.is_empty() {
            doc
        } else {
            doc.links(vec![Link::new(format!("Edit {file}"), format!("{}/{file}", world::SITE.edit_base), "")])
        }
    };
    for (n, w) in world::WAITING.iter().enumerate() {
        if w.file != file {
            if !block.is_empty() {
                doc = close(doc, file, &block);
                block.clear();
            }
            file = w.file;
        }
        let at = if w.line == 0 { String::new() } else { format!("line {}: ", w.line) };
        _ = writeln!(block, "{}. {at}{}", n + 1, w.text);
        if !w.note.is_empty() {
            _ = writeln!(block, "    {}", w.note);
        }
        block.push('\n');
    }
    if !block.is_empty() {
        doc = close(doc, file, &block);
    }
    respond_doc(&doc, 200, v)
}

fn search_page(v: &Visit) -> Result<Response> {
    let q = v.query.get("q").map_or("", String::as_str).trim().to_string();
    let hits = search::search(&q, &files::facts(&v.ctx.origin));
    // The dry ice, who is here, the receipt and the rest are addresses and not pages, and
    // they are what somebody searching "dry ice" or "plane" is most likely after.
    let places: Vec<&search::Place> = if q.is_empty() { Vec::new() } else { search::places(&q) };
    // Some of them come in every rendering, like a page; the rest are one thing at one
    // address, and are linked as they stand.
    let address = |p: &search::Place, f: Format| {
        if world::NEGOTIATED.contains(&p.path) { v.ctx.url(p.path, f) } else { format!("{}{}", v.ctx.origin, p.path) }
    };
    if v.format == Format::Json {
        let body = serde_json::json!({
            "kind": "search", "query": q, "count": hits.len(),
            "not_pages": places.iter().map(|p| serde_json::json!({
                "title": p.title, "url": address(p, Format::Json), "about": p.about,
            })).collect::<Vec<_>>(),
            "results": hits.iter().map(|h| serde_json::json!({
                "id": h.page.id, "title": h.page.title, "url": v.ctx.url(&h.page.path(), Format::Json), "snippet": h.snippet, "matches": h.score,
            })).collect::<Vec<_>>(),
            "whole_site_as_one_file": { "url": format!("{}/theo.sqlite", v.ctx.origin), "bytes": files::offline_bytes() },
        });
        return respond(body.to_string(), 200, "/search", v);
    }
    let mut doc = Doc::new("Search", "/search").ask(
        "/search",
        "Search",
        vec![site_core::doc::Field::new("q", "Words to look for", "text").value(&q)],
    );
    doc = if q.is_empty() {
        doc.para(format!("An empty search lists every page in the menu: {} of them.", hits.len()))
    } else if hits.is_empty() && places.is_empty() {
        doc.para(format!("Nothing here mentions \"{q}\"."))
    } else if hits.is_empty() {
        doc.para(format!("No page mentions \"{q}\", but something else here answers to it."))
    } else {
        doc.para(format!("{} page(s) mention \"{q}\".", hits.len()))
    };
    doc = doc.links(hits.iter().map(|h| Link::new(h.page.title, h.page.path(), h.snippet.clone())).collect());
    if !places.is_empty() {
        doc = doc.heading("Not pages").links(places.iter().map(|p| Link::new(p.title, address(p, v.format), p.about)).collect());
    }
    doc = doc.links(vec![Link::new("theo.sqlite", "/theo.sqlite", "or take the whole site and search it yourself")]);
    respond_doc(&doc, 200, v)
}

/// The dry ice in the site: how much, how long it will last, and why it behaves as it does.
fn fog_doc(pool: &fog::Pool, spells: Option<&site_core::spells::Record>) -> Doc {
    let mut doc = Doc::new("Dry ice", "/fog");
    doc.description = "There may be dry ice in this site. Anyone can add some.".into();
    doc = doc.para(fog::says(pool)).para(
        "Anyone can drop a pellet in, people and programs alike. While there is any, fog lies along the bottom of every page, for every visitor, and thins as the ice goes. Nothing is kept about who dropped it.",
    );
    doc = if pool.is_full() {
        doc.para(format!("The site is holding {} pellets, which is all it will take. Wait for some to go.", fog::FULL))
    } else {
        doc.action("Drop a pellet in", "/fog", vec![("back".to_string(), "/fog".to_string())])
    };
    let doc = doc.heading("Why it behaves like this").para(fog::HOW);
    site_core::spells::add_to(doc, spells).links(vec![Link::new("Home", "/", "")])
}

/// The dry ice, and under it what earlier dry ice left behind: one line per cold spell.
async fn fog_page(v: &Visit, env: &Env) -> Result<Response> {
    if v.plugs.database {
        let doc = site_core::hops::unplugged(
            "Dry ice",
            "/fog",
            "The dry ice is kept in the database, and you pulled its plug for this request, so this page cannot say how much there is or what earlier ice left behind.",
        );
        return respond_doc(&doc, 200, v);
    }
    let spells = state::spells(env).await;
    let doc = fog_doc(&v.ctx.fog, spells.as_ref());
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["dry_ice"] = fog::json(&v.ctx.fog, &v.ctx.origin);
        value["cold_spells"] = site_core::spells::json(spells.as_ref());
        return respond(value.to_string(), 200, "/fog", v);
    }
    respond_doc(&doc, 200, v)
}

/// A page's plain-text edition as a reader fetching it now would be sent it, as it is or
/// optimised. It is put together and weighed, and not counted: nobody asked for it. `seen`
/// is what the page's counter would read for that reader.
async fn text_edition(v: &Visit, env: &Env, ctx: &Context, page: &'static world::Page, lean: bool, seen: Option<u64>) -> Result<String> {
    let query: HashMap<String, String> = if lean { HashMap::from([("lean".to_string(), "1".to_string())]) } else { HashMap::new() };
    let mut inner = Visit {
        format: Format::Text,
        reason: "weighed for a race",
        path: page.path(),
        ctx: Ctx { origin: v.ctx.origin.clone(), visits: seen, clock: 0.0, fog: v.ctx.fog.clone(), query: String::new() },
        query,
        // Not a GET, so the page's counter is left alone.
        method: Method::Head,
        sent_from: None,
        edge: None,
        plugs: site_core::hops::Plugs::default(),
    };
    let res = content_page(&mut inner, env, ctx).await?;
    finish(res, &inner).await?.text().await
}

/// The photo finish: a page in the menu raced against its optimised self, as plain text, at
/// the speed of a modem. The two editions are put together and weighed here; in a browser a
/// script then fetches them for real and plays the race.
async fn race_page(v: &Visit, env: &Env, ctx: &Context) -> Result<Response> {
    use site_core::race::{self, Race};
    let asked = race::named(v.query.get("page").map_or("", String::as_str));
    let Some(page) = world::listed().find(|p| p.path() == asked) else {
        // The home page's title is a greeting, which makes a poor name for a runner.
        let pages: Vec<(String, String)> = world::listed()
            .map(|p| (if p.id == world::ENTRANCE { "the home page".to_string() } else { p.title.to_string() }, p.path()))
            .collect();
        return respond_doc(&race::no_such(&pages), 404, v);
    };
    let baud = v.query.get("speed").and_then(|s| site_core::dialup::parse(s)).unwrap_or(race::DEFAULT_BAUD);
    // Both are put together for the same reader at the same moment: the next one to read the
    // page. So the two differ by what optimising the page does, and by nothing else.
    let seen = state::peek(env, page.counter_id()).await.map(|n| n + 1);
    let full = text_edition(v, env, ctx, page, false, seen).await?;
    let lean = text_edition(v, env, ctx, page, true, seen).await?;
    let race = Race {
        title: page.title.to_string(),
        path: page.path(),
        baud,
        full: full.len(),
        lean: lean.len(),
        line: race::left_out(&full, &lean),
    };
    let doc = race::doc(&race);
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        // A browser asks for the two editions with the numbers, in the one answer, so that
        // what it plays is exactly what was weighed.
        let texts = v.query.contains_key("lanes").then_some((full.as_str(), lean.as_str()));
        value["race"] = race::json(&race, &v.ctx.origin, texts);
        let mut res = respond(value.to_string(), 200, "/race", v)?;
        res.headers_mut().set("cache-control", "no-store")?;
        return Ok(res);
    }
    respond_doc(&doc, 200, v)
}

/// How this request reached the site, and what the site reached for to answer it: three
/// hops, the second and third asked one after the other and timed now, each with something
/// it said. A reader may pull the plug on either or both for this one request, and then it
/// is not asked, here or anywhere else in the response.
async fn route_page(v: &Visit, env: &Env) -> Result<Response> {
    use site_core::hops::{self, Hop};
    let (database, kept) = if v.plugs.database { (Hop::Unplugged, None) } else { state::asked(env).await };
    let (room, open) = if v.plugs.room { (Hop::Unplugged, None) } else { room::asked(env).await };
    let (awake_ms, answered) = state::awake();
    let route = hops::Route {
        edge: v.edge.clone(),
        database,
        kept,
        room,
        open,
        pages: world::PAGES.len(),
        listed: world::listed().count(),
        awake_ms,
        answered,
    };
    let doc = hops::doc(&route);
    let mut res = if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["route"] = hops::json(&route);
        respond(value.to_string(), 200, "/route", v)?
    } else if v.format == Format::Html {
        // Station 06 is drawn from the route already in hand, above the page's own words.
        let body = hops::station(&route) + &doc.html_fragment(&v.ctx);
        let page = site_core::html::plain_page(&doc.title, &doc.description, &doc.path, &body, &v.ctx);
        respond(page, 200, &doc.path, v)?
    } else {
        respond_doc(&doc, 200, v)?
    };
    // This page is made from one reader's connection, for that reader. Nothing in between
    // may keep a copy to hand to anybody else.
    res.headers_mut().set("cache-control", "no-store")?;
    // The same two numbers the page prints, where a browser's tools and `curl -I` look for them.
    if let Some(timing) = hops::server_timing(&route) {
        res.headers_mut().set("server-timing", &timing)?;
    }
    Ok(res)
}

/// Drop a pellet in. A browser is sent back to the page it came from, where the fog now is.
async fn fog_drop(v: &mut Visit, env: &Env, back: Option<String>) -> Result<Response> {
    // A form on somebody else's site may not drop dry ice on a visitor's behalf.
    if v.sent_from.as_deref().is_some_and(|from| from != v.ctx.origin) {
        let doc = Doc::new("Not dropped", "/fog").para("That request was sent from another site, so nothing was dropped.");
        return respond_doc(&doc, 403, v);
    }
    if !state::allow(env, "fog", 600).await {
        let doc = Doc::new("Not dropped", "/fog").para("A great deal of dry ice has gone in during the last hour. Give it a while.");
        return respond_doc(&doc, 429, v);
    }
    let went_in = match state::drop_pellet(env).await {
        Ok(went_in) => went_in,
        Err(e) => {
            console_error!("pellet not stored: {e}");
            let doc = Doc::new("Not dropped", "/fog").para("The dry ice could not be reached just now. Try again in a minute.");
            return respond_doc(&doc, 503, v);
        }
    };
    let dropped = went_in.is_some();
    v.ctx.fog = state::fog(env, true).await;
    if let Some(at) = went_in {
        // The cold spell under way is longer by this pellet, or a new one begins with it. It is
        // written before anybody is told, so that a page served a moment later finds its line.
        // A pot that has just taken a pellet holds at least a pellet, whatever a slow or a
        // failed reading of it says. The pellet is in whether or not the line could be written.
        if let Err(e) = state::spell_fed(env, at, v.ctx.fog.grams().max(site_core::fog::PELLET_G)).await {
            console_error!("cold spell not kept: {e}");
        }
        // If somebody's page had shut down and was asking for ice, this is some of it. A pot
        // that could not be read just now is not announced to the open windows as empty.
        if !v.ctx.fog.is_empty() {
            room::fed(env, site_core::fog::PELLET_G, &v.ctx.fog.ages_ms, v.ctx.fog.grams()).await;
        }
    }
    if v.format == Format::Html {
        let mut res = Response::empty()?.with_status(303);
        // The way back carries a mark that says "look again", so the page they land on is current.
        let back = fog::way_back(back.as_deref());
        let mark = format!("{back}{}fresh={}", if back.contains('?') { '&' } else { '?' }, state::now_ms() / 1000);
        res.headers_mut().set("location", &mark)?;
        res.headers_mut().set("cache-control", "no-store")?;
        return Ok(res);
    }
    let status = if dropped { 201 } else { 409 };
    let mut doc = Doc::new(if dropped { "Dropped" } else { "Full" }, "/fog");
    doc = doc
        .para(if dropped {
            "One pellet of dry ice has gone in.".to_string()
        } else {
            format!("The site is holding {} pellets, which is all it will take.", fog::FULL)
        })
        .para(fog::says(&v.ctx.fog));
    if v.format == Format::Json {
        let mut value = doc.json(&v.ctx);
        value["dropped"] = serde_json::json!(dropped);
        value["dry_ice"] = fog::json(&v.ctx.fog, &v.ctx.origin);
        return respond(value.to_string(), status, "/fog", v);
    }
    respond_doc(&doc, status, v)
}

/// The duck. See `site_core::hunt`. A reader who asks is given the whole way there, and is
/// counted, so that the next one can be told they are not the first.
async fn duck(v: &Visit, env: &Env) -> Result<Response> {
    if v.query.contains_key("stuck") {
        let before = if v.method == Method::Get { state::asked_the_way(env).await } else { None };
        return respond_doc(&site_core::hunt::stuck(&v.ctx.origin, before), 200, v);
    }
    let (found, words) = site_core::hunt::duck(v.query.get("ticket").map(String::as_str));
    let doc = if found {
        Doc::new("Duck", "/duck").pre(words)
    } else {
        Doc::new("No duck", "/duck").para(words).links(vec![Link::new("Stuck?", "/duck?stuck=1", "the whole way there, if you want it")])
    };
    respond_doc(&doc, if found { 200 } else { 404 }, v)
}

/// The dry ice line for a reader of text, and under it the processor it cools. A reader of
/// text has no instrument in the corner of the page, so the processor is said in words here.
fn ice_and_processor(v: &Visit, f: Format) -> String {
    format!(
        "{}\n\n{}",
        fog::control_text(&v.ctx.fog, &v.ctx.origin, &v.ctx.url("/fog", f), f == Format::Markdown),
        processor::says(clock::read(v.ctx.clock, v.ctx.fog.grams()), f == Format::Markdown)
    )
}

/// A ladder goes up on the home page. A reader of text is told so in one line under the lamp,
/// near the top, because it is the part of this site a program can do the most with; what the
/// ring on the wire does is told further down, where the wire hangs.
fn with_ladder(text: &str, v: &Visit, ring: &str) -> String {
    let ladder = match v.format {
        Format::Markdown => format!("[A ladder goes up.]({})", v.ctx.url("/roof", Format::Markdown)),
        _ => format!("A ladder goes up: {}", v.ctx.url("/roof", v.format)),
    };
    latch::with_city(text, &ladder, ring)
}

/// The Markdown inside the JSON edition says what the Markdown edition says about the dry ice
/// and the processor, where that edition says it. Left unfilled it is a gap, and a program
/// reading only this would not learn that there is ice to add.
fn ice_in_json(value: &mut serde_json::Value, v: &Visit) {
    if let Some(md) = value["markdown"].as_str().filter(|md| md.contains("{{live:fog}}")) {
        value["markdown"] = serde_json::json!(md.replacen("{{live:fog}}", &ice_and_processor(v, Format::Markdown), 1));
    }
}

/// The ring on the home page's wire, as this reader's address has it. That page has the lamp
/// and the wire together, and the two are joined: the ring brings a small city down under
/// the lamp, and the lamp's one bit lights it. A browser draws that. A reader of text has it
/// by the address: `ring=1` is the ring pulled.
struct Hung {
    ring: site_core::ring::Ring,
    /// Where the block's links lead, in the edition being read.
    links: site_core::ring::Links,
    /// What stands where the wire hangs: its designer's drawing, as it is. Inside the JSON
    /// edition the Markdown is still Markdown, and its links are that edition's.
    block: String,
}

impl Hung {
    /// The ring on this page, if this is the page with the lamp and the wire. `played` is
    /// the page's one bit as the address has it, and `carried` what rides along in its links.
    fn on(v: &Visit, page: &world::Page, played: Option<&latch::Run>, carried: &[String]) -> Option<Hung> {
        let here = page.id == world::ENTRANCE && world::SITE.presence && page.markdown.contains(latch::LAMP_MARKER);
        let run = played.filter(|_| here)?;
        let ring = site_core::ring::Ring::asked(v.query.get("ring").map(String::as_str), run.latch.q);
        let links = site_core::ring::links(&v.ctx.url(&page.path(), v.format), carried, &run.history);
        let block = ring.block(v.format != Format::Text, &links);
        Some(Hung { ring, links, block })
    }

    fn down(&self) -> bool {
        self.ring != site_core::ring::Ring::Up
    }
}

async fn content_page(v: &mut Visit, env: &Env, ctx: &Context) -> Result<Response> {
    let Some(page) = world::resolve(&v.path) else {
        return not_found(v);
    };
    if v.method == Method::Get {
        v.ctx.visits = state::hit(env, ctx, page.counter_id()).await;
    }
    // One page has a circuit on it, and any page may carry its lamp. The state is the history
    // in the address and nothing else.
    let has_lamp = page.markdown.contains(latch::LAMP_MARKER);
    let played = (page.id == latch::PAGE || has_lamp).then(|| latch::play(v.query.get("h").map_or("", String::as_str)));
    // Whatever else the visitor has set comes along: changing the bit does not change the clock.
    let carried: Vec<String> =
        ["theme", "clock"].iter().filter_map(|k| v.query.get(*k).map(|x| format!("{k}={}", site_core::doc::encode(x)))).collect();
    // The ring on the wire, where there is one. Pulled, it stays down while the switches are worked.
    let hung = Hung::on(v, page, played.as_ref().map(|(run, _)| run), &carried);
    let at = |ctx: &Ctx, path: &str, format: Format, history: &str| {
        let pulled = path == page.path() && hung.as_ref().is_some_and(Hung::down);
        site_core::ring::address(&ctx.url(path, format), &carried, history, pulled)
    };
    let bit_url = |ctx: &Ctx, format: Format, history: &str| at(ctx, &format!("/{}", latch::PAGE), format, history);
    // In HTML the lamp's links are relative to this page, with the same settings carried.
    let here_path = if carried.is_empty() { page.path() } else { format!("{}?{}", page.path(), carried.join("&")) };
    let told = |text: String| if let Some(hung) = &hung { with_ladder(&text, v, &hung.block) } else { text };
    let body = match v.format {
        Format::Html => html::page(page, &v.ctx),
        Format::Markdown => told(page::markdown(page, &v.ctx)),
        Format::Text => told(page::text(page, &v.ctx)),
        Format::Json => {
            let mut value = page::json(page, &v.ctx);
            if let Some(hung) = &hung {
                value["ring"] = hung.ring.json(&hung.links);
            }
            ice_in_json(&mut value, v);
            if let Some((run, problem)) = &played {
                value["bit"] = latch::json(run, |h| bit_url(&v.ctx, Format::Json, h));
                if let Some(md) = value["markdown"].as_str().map(|md| told(md.to_string())) {
                    value["markdown"] = serde_json::json!(if has_lamp {
                        latch::place_lamp(
                            &md,
                            Format::Markdown,
                            run,
                            "",
                            |h| at(&v.ctx, &page.path(), Format::Markdown, h),
                            |h| bit_url(&v.ctx, Format::Markdown, h),
                        )
                    } else {
                        value["bit"]["problem"] = serde_json::json!(problem);
                        latch::place(&md, Format::Markdown, run, problem.as_deref(), "", |h| bit_url(&v.ctx, Format::Markdown, h))
                    });
                }
            }
            value.to_string()
        }
    };
    let body = match &played {
        Some((run, _)) if has_lamp => {
            latch::place_lamp(&body, v.format, run, &here_path, |h| at(&v.ctx, &page.path(), v.format, h), |h| bit_url(&v.ctx, v.format, h))
        }
        Some((run, problem)) => latch::place(&body, v.format, run, problem.as_deref(), &here_path, |h| bit_url(&v.ctx, v.format, h)),
        None => body,
    };
    // Where a browser draws the skyline, a reader of text gets nothing at all, not a gap.
    let body = if v.format == Format::Html { body } else { body.replace("{{live:wire}}\n\n", "") };
    // A page may carry the line that says how much dry ice there is and lets a visitor add to it.
    let body = match v.format {
        Format::Html => body.replacen(
            "<p>{{live:fog}}</p>",
            &fog::control_html(&v.ctx.fog, v.ctx.clock, &{
                // Where a browser goes back to after dropping a pellet: this page, at the speed
                // that was asked for and not the one it has stepped down to. More ice can only
                // help, so the way back cannot trip, and the pellet may be what the request needed.
                let back = v.ctx.here(&page.path(), Format::Html).replacen(&v.ctx.origin, "", 1);
                if v.query.contains_key("clock") {
                    format!("{back}{}clock={}", if back.contains('?') { '&' } else { '?' }, processor::asked(v.ctx.clock))
                } else {
                    back
                }
            }),
            1,
        ),
        Format::Json => body,
        f => body.replacen("{{live:fog}}", &ice_and_processor(v, f), 1),
    };
    // And a page may carry the receiver for the small model, which its authors deliver whole.
    // The entrance gets the small one, a question box; the full page gets all of it.
    let entrance = page.id == world::ENTRANCE;
    let body = match v.format {
        Format::Html => body.replacen("<p>{{live:relay}}</p>", if entrance { relay::MOUNT_HOME } else { relay::MOUNT }, 1),
        Format::Json => body,
        f if entrance => {
            body.replacen(relay::MARKER, &relay::says_home(&v.ctx.origin, &v.ctx.url(relay::PATH, f), f == Format::Markdown), 1)
        }
        f => body.replacen(relay::MARKER, &relay::says(&v.ctx.origin, f == Format::Markdown), 1),
    };
    // The few facts that are only known now. They are numbers and addresses, so they are
    // safe to write into any of the four renderings as they stand.
    let facts = files::facts(&v.ctx.origin);
    let body = live::fill(&body, |name| live::value(name, &facts));
    // A history that cannot have happened is the visitor's mistake, and the status says so.
    // On a page that only carries the lamp it is not worth an error: the lamp just starts over.
    let status = if !has_lamp && played.as_ref().is_some_and(|(_, problem)| problem.is_some()) { 422 } else { page.status };
    let mut res = respond(body, status, &page.path(), v)?;
    if page.id == world::ENTRANCE {
        // The first thing a visitor with `curl -i` sees that a visitor with a browser does not.
        let h = res.headers_mut();
        h.set("x-clue", site_core::hunt::NOTICE)?;
        h.append("link", "</robots.txt>; rel=\"related\"")?;
        // And the map, for a reader that looks at headers before it looks at anything else.
        h.append("link", "</llms.txt>; rel=\"describedby\"; type=\"text/plain\"")?;
    }
    Ok(res)
}

/// What every finished page gets on the way out: the 2001 edition if it was asked for, its
/// weight, and the modem if it was asked for. A page that arrives by modem is not weighed:
/// line noise is not itemised.
async fn finish(mut res: Response, v: &Visit) -> Result<Response> {
    let is_text = res.headers().get("content-type")?.is_some_and(|t| t.starts_with("text/"));
    if !is_text || res.status_code() >= 300 && res.status_code() < 400 {
        return Ok(res);
    }
    let baud = v.query.get("baud").and_then(|b| site_core::dialup::parse(b));
    let status = res.status_code();
    let headers = res.headers().clone();
    let mut body = res.text().await?;
    let here = v.ctx.here(&v.path, v.format);
    let relative = here.replacen(&v.ctx.origin, "", 1);
    if v.format == Format::Html && v.query.get("theme").map(String::as_str) == Some("2001") {
        // The way back keeps everything about the address except the theme.
        let back = relative.replace("?theme=2001&", "?").replace("&theme=2001", "").replace("?theme=2001", "");
        body = html::year_2001(&body, &back);
    }
    // A preview's address carries a draft, which no link on the page repeats, so it is not weighed.
    body = match baud {
        Some(_) => body.replacen(html::WEIGHT_SLOT, "", 1),
        None if v.path == "/guestbook/sign" => body.replacen(html::WEIGHT_SLOT, "", 1),
        // The answer to a POST is a page too, with no address a link could ask again.
        None if v.method == Method::Post => audit::weigh_answer(&body, v.format),
        None => {
            let lean = v.query.contains_key("lean");
            // A page in the menu can be raced against its optimised self, and says where.
            let raceable = status == 200 && v.method != Method::Post && world::listed().any(|p| p.path() == v.path);
            match (v.format, raceable) {
                (Format::Html, true) => {
                    // The 2001 edition comes along to the race, as it does everywhere else.
                    let theme = if v.query.get("theme").map(String::as_str) == Some("2001") { "&theme=2001" } else { "" };
                    audit::weigh_with_race(&body, v.format, &relative, lean, &format!("/race?page={}{theme}", v.path))
                }
                (Format::Markdown, true) => {
                    audit::weigh_with_race(&body, v.format, &here, lean, &format!("{}/race.md?page={}", v.ctx.origin, v.path))
                }
                (Format::Html, false) => audit::weigh(&body, v.format, &relative, lean),
                _ => audit::weigh(&body, v.format, &here, lean),
            }
        }
    };
    let res = Response::ok(body)?.with_headers(headers).with_status(status);
    match baud {
        Some(baud) if status < 300 && v.format != Format::Json => extras::at_modem_speed(res, baud, v.format, &relative).await,
        _ => Ok(res),
    }
}

#[allow(clippy::too_many_lines, reason = "the router: one request walked through the site's rules in the order they apply")]
async fn route(mut req: Request, env: Env, ctx: Context) -> Result<Response> {
    state::count_request();
    let url = req.url()?;
    let method = req.method();
    let raw_path = url.path().to_string();
    let origin = origin_of(&url);

    // Plain files that are generated rather than negotiated.
    if matches!(method, Method::Get | Method::Head) {
        if raw_path == "/theo.sqlite" {
            // A HEAD describes the whole file whatever Range it carries (RFC 9110, section 14.2).
            let range = if method == Method::Get { req.headers().get("range")? } else { None };
            return files::edition(range.as_deref());
        }
        // The stylesheet. Its address carries a hash of its contents, so it is cached for a year.
        #[allow(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "part of a URL path, which is case-sensitive, not the name of a file on disk"
        )]
        let stylesheet = raw_path.starts_with("/style.") && raw_path.ends_with(".css");
        if stylesheet {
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
        if raw_path == "/teapot" {
            return extras::teapot();
        }
        if let Some(res) = files::serve(&raw_path, &origin)? {
            return Ok(res);
        }
    }

    // A signed record of an overclock that dry ice is holding, and the key that signs them.
    // Neither is a page: what is signed has to arrive exactly as it was signed.
    if raw_path == "/receipt" {
        let asked = url.query_pairs().find(|(k, _)| k == "clock").map(|(_, v)| v.into_owned());
        return receipt::give(&env, &origin, &method, asked.as_deref()).await;
    }
    if raw_path == "/.well-known/allowed-signers" {
        return receipt::signers(&env, &method);
    }

    // The live connection behind a page: who else has it open, and paper planes.
    if raw_path == "/live" {
        return room::connect(req, &env, &origin).await;
    }

    // What a program reads before it connects: the catalogue this domain publishes, and the
    // card of the server in it.
    if let Some((document, kind)) = mcp::described(&raw_path, &origin) {
        return files::described(&document, kind, &method, req.headers().get("if-none-match")?.as_deref());
    }

    if raw_path == "/mcp" {
        return mcp_endpoint(&mut req, &method, &origin, &env, &ctx).await;
    }

    let query: HashMap<String, String> = url.query_pairs().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let accept = req.headers().get("accept")?;
    let user_agent = req.headers().get("user-agent")?;
    let choice = negotiate::choose(&raw_path, query.get("format").map(String::as_str), accept.as_deref(), user_agent.as_deref());
    // A reader may pull the plug on the database or the room for one request, on the pages
    // that say what that means. Whatever is unplugged is then not asked anything at all.
    let plugs = if matches!(method, Method::Get | Method::Head) && site_core::hops::PLUGGABLE.contains(&choice.path) {
        site_core::hops::Plugs::parse(query.get("without").map(String::as_str))
    } else {
        site_core::hops::Plugs::default()
    };
    let mut v = Visit {
        format: choice.format,
        reason: choice.reason.as_str(),
        path: choice.path.to_string(),
        ctx: Ctx {
            origin,
            visits: None,
            clock: clock::parse(query.get("clock").map(String::as_str)),
            // The dry-ice page reads the pot afresh, so that what it says of the pot and what it
            // says of the spell under way are of the same moment.
            fog: if plugs.database {
                fog::Pool::default()
            } else {
                state::fog(&env, query.contains_key("fresh") || choice.path == "/fog").await
            },
            query: kept(&query, plugs),
        },
        query,
        method: method.clone(),
        sent_from: req.headers().get("origin")?,
        edge: edge_of(&req),
        plugs,
    };

    match method {
        Method::Get | Method::Head => read(&mut v, &env, &ctx, method == Method::Get).await,
        Method::Post => {
            let fields = guestbook::read_fields(&mut req).await;
            if v.path == "/guestbook/remove" {
                let authorization = req.headers().get("authorization")?.unwrap_or_default();
                return guestbook::remove(&env, &authorization, &fields).await;
            }
            // What comes back is a page like any other, so it is finished like one.
            let res = dispatch(&mut v, Some(fields), &env, &ctx).await?;
            finish(res, &v).await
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
            let mut res = Response::ok(
                "This site answers GET and HEAD everywhere, and POST in a few places: signing the guestbook, dropping dry ice, throwing or catching a paper plane, asking for dry ice, asking the Void a question, and the buttons on the roofs.\n",
            )?
            .with_status(405);
            res.headers_mut().set("allow", allowed(&v.path))?;
            Ok(res)
        }
    }
}

/// A page being read, by a browser, by curl or through MCP. The processor is read first:
/// what was asked for, and what the dry ice in the site lets it run at. A page pushed past
/// what it can hold shuts down to cool, whatever page it is; one that has had to step down
/// writes the speed it is running at into its own links, so that reading on never trips it.
/// `whole` is false for a HEAD, which is owed the headers and nothing more.
async fn read(v: &mut Visit, env: &Env, ctx: &Context, whole: bool) -> Result<Response> {
    // The original read address shares links, lamp, counter and race with /void.
    if v.path == "/relay" {
        v.path = relay::PATH.into();
    }
    let cpu = clock::read(v.ctx.clock, v.ctx.fog.grams());
    if cpu.state == "step-down" {
        v.query.insert("clock".into(), cpu.effective.to_string());
    }
    if cpu.tripped() {
        let [what, then] = clock::shutdown(cpu);
        let mut doc = Doc::new("Thermal shutdown", v.path.clone()).para(what).para(then);
        // On a roof, the way back keeps the ticket for what the reader carries.
        let kept: Vec<String> = ["h", "theme", "hand"]
            .iter()
            .filter(|k| **k != "hand" || v.query.get("hand").is_some_and(|h| site_core::roof::ticket(h).is_some()))
            .filter_map(|k| v.query.get(*k).map(|x| format!("{k}={}", site_core::doc::encode(x))))
            .collect();
        // Where dry ice would help, the page that says so hands it over: a pellet, and back
        // to this page at the speed that was asked for.
        if cpu.needed_g.is_some() {
            let again =
                std::iter::once(format!("clock={}", processor::asked(cpu.requested))).chain(kept.iter().cloned()).collect::<Vec<_>>();
            doc = doc.action("Drop a pellet of dry ice in", "/fog", vec![("back".to_string(), format!("{}?{}", v.path, again.join("&")))]);
        }
        // In a browser the instrument has the one way back. A reader of text has no
        // instrument, so the page gives the way back in words: this page at stock speed,
        // with the lamp and the edition as they were.
        if v.format != Format::Html {
            let back = if kept.is_empty() { v.path.clone() } else { format!("{}?{}", v.path, kept.join("&")) };
            doc = doc.links(vec![Link::new("Cool it down", back, "back to stock speed")]);
        }
        // A program reading JSON gets the reading as numbers, not only as a sentence.
        let mut res = if v.format == Format::Json {
            let mut out = doc.json(&v.ctx);
            out["processor"] = processor::json(cpu);
            respond(out.to_string(), 503, &v.path.clone(), v)?
        } else {
            respond_doc(&doc, 503, v)?
        };
        res.headers_mut().set("retry-after", &clock::COOL_S.to_string())?;
        for (name, value) in processor::headers(cpu) {
            res.headers_mut().set(name, &value)?;
        }
        // It is a page like any other: it states its own weight, in the edition asked for.
        return if whole { finish(res, v).await } else { Ok(res) };
    }
    // A page that loads running faster than it could without dry ice is running on
    // somebody's. If a call for a jump was answered a moment ago this is, as near as anybody
    // can tell, the page that made it, and the room tells the windows that helped. The page
    // loading is the evidence; nothing it says about itself is taken on trust.
    if whole && !v.plugs.room && cpu.requested > processor::dry_ceiling() && cpu.effective >= cpu.requested {
        room::back(env, clock::ghz(cpu.effective), &v.path).await;
    }
    let mut res = dispatch(v, None, env, ctx).await?;
    for (name, value) in processor::headers(cpu) {
        res.headers_mut().set(name, &value)?;
    }
    // A page served while there is dry ice is part of what that cold spell did. A `HEAD`
    // counts: the site invites a program to watch the processor on one.
    if res.status_code() == 200 {
        state::spell_served(env, ctx, &v.ctx.fog, cpu);
    }
    // A response with a plug pulled says so where a program will look.
    if let Some(word) = v.plugs.word() {
        res.headers_mut().set("x-unplugged", word)?;
    }
    // A page holding a speed on dry ice has earned a signed receipt, and says where it is.
    if let Some(slip) = processor::receipt(cpu) {
        res.headers_mut().append(
            "link",
            &format!("<{slip}>; rel=\"receipt\"; type=\"text/plain\"; title=\"A signed receipt for holding this speed on dry ice\""),
        )?;
    }
    if whole { finish(res, v).await } else { Ok(res) }
}

/// A question put to the Void by a reader who cannot run it in a page: the site runs the
/// same model on the same files and says what it chose. What the model is told about the
/// site is what is true of it now: the dry ice there is, and the lamp and clock the
/// request carries. Nothing that is sent is kept.
fn relay_answers(v: &Visit, fields: &HashMap<String, String>) -> Result<Response> {
    let given = |key: &str| fields.get(key).or_else(|| v.query.get(key)).map(String::as_str).filter(|s| !s.trim().is_empty());
    let cpu = clock::read(clock::parse(given("clock")), v.ctx.fog.grams());
    if cpu.tripped() {
        let doc = Doc::new(relay::TITLE, relay::PATH)
            .para("The page's processor has shut down at that speed, and the receiver with it. Ask at a speed it can hold.");
        return respond_doc(&doc, 503, v);
    }
    // A question goes in a field named q. If something else was sent and no q, saying
    // "you asked" about a question nobody asked would be a lie, so it is refused instead.
    let named_q = fields.contains_key("q") || v.query.contains_key("q");
    let other = fields.keys().any(|k| !matches!(k.as_str(), "q" | "h" | "soap" | "clock"));
    if !named_q && other {
        let doc = Doc::new(relay::TITLE, relay::PATH).para(
            "The Void received something, but no question. The question goes in a field named q: as a form, either kind, or as JSON such as {\"q\": \"Is anybody there?\"}. Nothing was asked.",
        );
        return respond_doc(&doc, 422, v);
    }
    let lamp = given("h").and_then(|h| match latch::play(h).0.latch.lamp() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    });
    let soap = given("soap").is_some_and(|s| matches!(s, "1" | "on" | "true"));
    let reply = match relay::ask(given("q").unwrap_or(""), lamp, v.ctx.fog.grams(), soap, cpu.effective) {
        Ok(reply) => reply,
        Err(why) => {
            console_error!("the receiver could not answer: {why}");
            let doc = Doc::new(relay::TITLE, relay::PATH).para("The Void could not answer just now.");
            return respond_doc(&doc, 503, v);
        }
    };
    // The question is shown back as plain words on one line, whatever was sent.
    let asked: String = reply.question.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let first = &reply.ranked[0];
    let recording = |media: &str| format!("{}/llm/audio/{media}", v.ctx.origin);
    // A share of the model's preference across every recording. It is not the chance that
    // the answer is right.
    let percent = |share: f64| format!("{:.1}%", share * 100.0);
    let doc = Doc::new(relay::TITLE, relay::PATH)
        .para(if reply.defaulted {
            format!("You sent no question, so the Void was asked what an empty box asks when Send is pressed: {asked}")
        } else {
            format!("You asked: {asked}")
        })
        .para(format!("The Void answered: {}", first.meaning))
        .para(format!(
            "That is channel {} of {}, and it took {} of the model's preference across all of them. Before it answered it was told that the lamp is {}, that {}, that there is {}, and that the processor is {}.",
            first.channel,
            relay::LINES,
            percent(first.share),
            reply.lamp,
            match reply.fog {
                "clear" => "the air is clear",
                "low" => "there is a little fog",
                _ => "the fog is heavy",
            },
            if reply.soap == "on" { "soap" } else { "no soap" },
            match reply.clock {
                "stock" => "at stock speed",
                "warm" => "running warm",
                _ => "running hot",
            }
        ))
        .heading("The recording, and what it nearly said")
        .links(
            reply
                .ranked
                .iter()
                .map(|r| Link::new(r.meaning.clone(), recording(&r.media), format!("channel {}, {}", r.channel, percent(r.share))))
                .collect(),
        )
        .para("It is the same model a browser runs on this site, so it answers in one of its recorded lines and nothing else. Your question was answered and not kept.")
        .links(vec![Link::new(relay::TITLE, relay::PATH, "the receiver, and how it works")]);
    if v.format == Format::Json {
        let mut out = doc.json(&v.ctx);
        // Do not redirect a POST or change the field used by the original clients.
        out[if v.path == "/relay" { "relay" } else { "void" }] = serde_json::json!({
            "question": asked,
            "given": !reply.defaulted,
            "answer": { "channel": first.channel, "meaning": first.meaning, "recording": recording(&first.media), "share": first.share },
            "next": reply.ranked.iter().skip(1).map(|r| serde_json::json!({
                "channel": r.channel, "meaning": r.meaning, "recording": recording(&r.media), "share": r.share,
            })).collect::<Vec<_>>(),
            "told": { "lamp": reply.lamp, "fog": reply.fog, "soap": reply.soap, "clock": reply.clock },
        });
        return respond(out.to_string(), 200, relay::PATH, v);
    }
    respond_doc(&doc, 200, v)
}

/// Every page and the one action. A browser, curl and an MCP client all end up here.
/// `fields` is the body of a POST; a GET has none.
async fn dispatch(v: &mut Visit, fields: Option<HashMap<String, String>>, env: &Env, ctx: &Context) -> Result<Response> {
    // The roofs are one address for each, with no end to them.
    if let Some((n, step)) = site_core::roof::parse(&v.path) {
        return roofs::answer(v, fields, env, n, step).await;
    }
    // One past the last roof there is no roof, and that is said in the roofs' own words: a
    // reader who climbs by adding one has reached the end, and has not mistyped anything.
    if fields.is_none() && site_core::roof::past_the_last(&v.path) {
        return respond_doc(&site_core::roof::open_air(&v.path), 404, v);
    }
    match fields {
        None => match v.path.as_str() {
            "/all" => all(v),
            "/search" => search_page(v),
            "/todo" => todo(v),
            "/files" => stored_files(v),
            "/duck" => duck(v, env).await,
            "/fog" => fog_page(v, env).await,
            "/route" => route_page(v, env).await,
            "/race" => race_page(v, env, ctx).await,
            "/here" => room::here(v, env).await,
            "/plane" | "/plane/catch" | "/jump" => room::needs_post(v),
            "/random" => extras::random_page(v),
            "/guestbook" => guestbook::book(v, env).await,
            "/guestbook/sign" => guestbook::preview(v),
            _ => content_page(v, env, ctx).await,
        },
        Some(fields) => match v.path.as_str() {
            "/guestbook/sign" => guestbook::sign(v, env, &fields).await,
            "/fog" => fog_drop(v, env, fields.get("back").cloned()).await,
            "/plane" => room::throw(v, env).await,
            "/plane/catch" => room::catch(v, env).await,
            relay::PATH | "/relay" => relay_answers(v, &fields),
            // The speed may be in the form or in the address; a script tends to use the address.
            "/jump" => {
                let clock = fields.get("clock").or_else(|| v.query.get("clock")).cloned();
                room::jump(v, env, clock.as_deref()).await
            }
            _ => {
                let doc = Doc::new("Nothing to post here", v.path.clone())
                    .para("This address only answers GET. These addresses take a POST: /guestbook/sign, /fog, /plane, /plane/catch, /jump and /void, and the buttons on the roofs.");
                let mut res = respond_doc(&doc, 405, v)?;
                res.headers_mut().set("allow", allowed(&v.path))?;
                Ok(res)
            }
        },
    }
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
/// The plugs a tool call pulls: the ones an ordinary reader of the same address may pull, for
/// the same one request, and none on anything that is sent.
fn tool_plugs(op: &mcp::Op) -> site_core::hops::Plugs {
    if !op.post && site_core::hops::PLUGGABLE.contains(&op.path.as_str()) {
        let asked = op.fields.iter().find(|(key, _)| key == "without").map(|(_, value)| value.as_str());
        site_core::hops::Plugs::parse(asked)
    } else {
        site_core::hops::Plugs::default()
    }
}

/// The visit a tool call stands for: a reader of Markdown asking for one address. It
/// arrived on the same connection as the call.
fn tool_visit(op: &mcp::Op, origin: &str, fog: fog::Pool, edge: Option<site_core::hops::Edge>) -> Visit {
    let query: HashMap<String, String> = if op.post { HashMap::new() } else { op.fields.iter().cloned().collect() };
    let plugs = tool_plugs(op);
    Visit {
        format: Format::Markdown,
        reason: "asked for through MCP",
        path: op.path.clone(),
        ctx: Ctx {
            origin: origin.to_string(),
            visits: None,
            clock: clock::parse(query.get("clock").map(String::as_str)),
            fog,
            query: kept(&query, plugs),
        },
        query,
        method: if op.post { Method::Post } else { Method::Get },
        sent_from: None,
        edge,
        plugs,
    }
}

async fn mcp_endpoint(req: &mut Request, method: &Method, origin: &str, env: &Env, ctx: &Context) -> Result<Response> {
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
                "This is a Model Context Protocol endpoint. It answers POST with JSON-RPC, protocol revision {}.\nWho this server is and where to connect, as a file a GET can read: {origin}{}\nThe same site is readable without it: {origin}/index.md\n",
                mcp::MODERN,
                mcp::CARD_PATH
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
    match mcp::handle(&raw, &headers, origin) {
        mcp::Outcome::Reply { status, body } => json_response(&body, status),
        mcp::Outcome::Accepted => Ok(Response::empty()?.with_status(202)),
        mcp::Outcome::Run { id, modern, shape, uri, op } => {
            // Whatever is unplugged is not asked anything at all, the dry ice included.
            let pot = if tool_plugs(&op).database { fog::Pool::default() } else { state::fog(env, true).await };
            let mut v = tool_visit(&op, origin, pot, edge_of(req));
            let fields = op.post.then(|| op.fields.iter().cloned().collect::<HashMap<String, String>>());
            let res = if op.path == "/theo.sqlite" {
                files::header_range(v.query.get("range").map_or("", String::as_str))?
            } else if op.path == "/teapot" {
                extras::teapot()?
            } else if op.path == "/receipt" {
                receipt::give(env, origin, &Method::Get, v.query.get("clock").map(String::as_str)).await?
            } else if op.path == "/.well-known/allowed-signers" {
                receipt::signers(env, &Method::Get)?
            } else if let Some(file) = files::serve(&op.path, &v.ctx.origin)? {
                file
            } else if op.post {
                let answered = dispatch(&mut v, fields, env, ctx).await?;
                // A step on the roofs answers with the roof it led to. A tool's caller cannot
                // follow that, so it is followed here and they are given the roof.
                match roofs::led_to(&answered, origin) {
                    Some(roof) => {
                        v = tool_visit(&roof, origin, state::fog(env, false).await, edge_of(req));
                        read(&mut v, env, ctx, true).await?
                    }
                    None => answered,
                }
            } else {
                read(&mut v, env, ctx, true).await?
            };
            let mut res = res;
            let status = res.status_code();
            // An MCP client cannot see response headers, so the ones worth seeing are read out.
            let mut notes = Vec::new();
            if let Some(value) = res.headers().get("x-clue")? {
                notes.push(format!("x-clue: {value}"));
            }
            if let Some(related) =
                res.headers().get("link")?.and_then(|l| l.split(", ").find(|p| p.contains("rel=\"related\"")).map(str::to_string))
            {
                notes.push(format!("link: {related}"));
            }
            // The processor's reading is read out only to a caller who asked for a clock; on
            // every other answer it would be noise whenever there is dry ice in the site.
            // A receipt is signed text. Nothing may be put in front of it, or it would no
            // longer be what was signed.
            if v.query.contains_key("clock") && op.path != "/receipt" {
                for name in [
                    "retry-after",
                    "x-clock-requested",
                    "x-clock-effective",
                    "x-cpu-temp-c",
                    "x-ice-grams",
                    "x-ice-needed-g",
                    "x-clock-state",
                ] {
                    if let Some(value) = res.headers().get(name)? {
                        notes.push(format!("{name}: {value}"));
                    }
                }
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
            Ok(Response::ok("Something broke on my side. It has been logged.\n")?.with_status(500))
        }
    }
}
