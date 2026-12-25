//! The Worker. Everything interesting lives in the `core` crate; this file routes requests,
//! talks to storage, and sets headers.

use site_core::negotiate::{self, Format};
use site_core::page::{self, Ctx};
use site_core::{html, world};
use worker::*;

mod state;

fn origin_of(url: &Url) -> String {
    match url.port() {
        Some(port) => format!("{}://{}:{port}", url.scheme(), url.host_str().unwrap_or("")),
        None => format!("{}://{}", url.scheme(), url.host_str().unwrap_or("")),
    }
}

/// Build a response with the headers every page carries.
fn respond(
    body: String,
    format: Format,
    status: u16,
    path: &str,
    reason: &str,
    ctx: &Ctx,
) -> Result<Response> {
    let mut res = Response::ok(body)?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", format.content_type())?;
    h.set("vary", "Accept")?;
    h.set("cache-control", "no-cache")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    h.set("referrer-policy", "no-referrer")?;
    // Say plainly which rendering was chosen and why, and where the others are.
    h.set(
        "x-served-as",
        &format!("{} ({reason})", format.media_type()),
    )?;
    let alternates: Vec<String> = Format::ALL
        .iter()
        .filter(|f| **f != format)
        .map(|f| {
            format!(
                "<{}>; rel=\"alternate\"; type=\"{}\"",
                ctx.url(path, *f),
                f.media_type()
            )
        })
        .collect();
    h.set("link", &alternates.join(", "))?;
    if format == Format::Html {
        h.set("content-security-policy", "default-src 'none'; style-src 'unsafe-inline'; img-src 'self' data:; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'")?;
    }
    Ok(res)
}

fn not_found(path: &str, format: Format, reason: &str, ctx: &Ctx) -> Result<Response> {
    let rooms: Vec<&world::Room> = world::listed().collect();
    let body = match format {
        Format::Html => {
            let mut list = String::from("<p>There is no room at this address. These exist:</p>\n<ul>\n");
            for r in &rooms {
                list.push_str(&format!("<li><a href=\"{}\">{}</a>: {}</li>\n", html::escape(&r.path()), html::escape(r.title), html::escape(r.blurb)));
            }
            list.push_str("</ul>\n");
            html::plain_page("No such room", "There is no room at this address.", path, &list, ctx)
        }
        Format::Json => serde_json::json!({
            "error": "no such room", "path": path,
            "rooms": rooms.iter().map(|r| serde_json::json!({ "id": r.id, "title": r.title, "url": ctx.url(&r.path(), Format::Json) })).collect::<Vec<_>>(),
        })
        .to_string(),
        Format::Markdown | Format::Text => {
            let mut o = format!("# No such room\n\nThere is no room at `{path}`. These exist:\n\n");
            for r in &rooms {
                o.push_str(&format!("- [{}]({}): {}\n", r.title, ctx.url(&r.path(), format), r.blurb));
            }
            o
        }
    };
    respond(body, format, 404, path, reason, ctx)
}

fn directory(format: Format, ctx: &Ctx) -> String {
    match format {
        Format::Json => serde_json::json!({
            "kind": "directory",
            "floors": world::SITE.floors.iter().map(|f| serde_json::json!({
                "id": f.id, "name": f.name,
                "rooms": world::listed().filter(|r| r.floor == f.id).map(|r| serde_json::json!({
                    "id": r.id, "title": r.title, "blurb": r.blurb, "does": r.does, "url": ctx.url(&r.path(), Format::Json),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "offline_copy": format!("{}/theo.sqlite", ctx.origin),
        })
        .to_string(),
        Format::Html => {
            let mut o = String::new();
            for f in world::SITE.floors {
                let rooms: Vec<&world::Room> = world::listed().filter(|r| r.floor == f.id).collect();
                if rooms.is_empty() {
                    continue;
                }
                o.push_str(&format!("<h2>{}</h2>\n<table>\n<thead><tr><th>Room</th><th>What is in it</th><th>What it does</th></tr></thead>\n<tbody>\n", html::escape(f.name)));
                for r in rooms {
                    o.push_str(&format!("<tr><td><a href=\"{}\">{}</a></td><td>{}</td><td>{}</td></tr>\n", html::escape(&r.path()), html::escape(r.title), html::escape(r.blurb), html::escape(r.does)));
                }
                o.push_str("</tbody>\n</table>\n");
            }
            html::plain_page("Directory", "Every room in the building.", "/directory", &o, ctx)
        }
        Format::Markdown | Format::Text => {
            let mut o = String::from("# Directory\n\n");
            for f in world::SITE.floors {
                let rooms: Vec<&world::Room> = world::listed().filter(|r| r.floor == f.id).collect();
                if rooms.is_empty() {
                    continue;
                }
                o.push_str(&format!("## {}\n\n", f.name));
                for r in rooms {
                    o.push_str(&format!("- [{}]({}): {} {}\n", r.title, ctx.url(&r.path(), format), r.blurb, r.does));
                }
                o.push('\n');
            }
            o.push_str(&format!("The whole place, to keep: {}/theo.sqlite\n", ctx.origin));
            o
        }
    }
}

async fn route(req: Request, env: Env) -> Result<Response> {
    let url = req.url()?;
    let method = req.method();
    if !matches!(method, Method::Get | Method::Head) {
        let mut res = Response::ok("This address answers GET and HEAD.\n")?.with_status(405);
        res.headers_mut().set("allow", "GET, HEAD")?;
        return Ok(res);
    }
    let format_param = url
        .query_pairs()
        .find(|(k, _)| k == "format")
        .map(|(_, v)| v.to_string());
    let accept = req.headers().get("accept")?;
    let user_agent = req.headers().get("user-agent")?;
    let raw_path = url.path().to_string();
    let choice = negotiate::choose(
        &raw_path,
        format_param.as_deref(),
        accept.as_deref(),
        user_agent.as_deref(),
    );
    let (format, reason, path) = (
        choice.format,
        choice.reason.as_str(),
        choice.path.to_string(),
    );
    let mut ctx = Ctx {
        origin: origin_of(&url),
        visits: None,
    };

    if path == "/directory" {
        return respond(directory(format, &ctx), format, 200, &path, reason, &ctx);
    }
    let Some((room, thing)) = world::resolve(&path) else {
        return not_found(&path, format, reason, &ctx);
    };
    if method == Method::Get {
        ctx.visits = state::visit(&env, room.id).await;
    }
    let canonical = match thing {
        Some(t) => format!(
            "{}/{}",
            if room.id == world::ENTRANCE {
                format!("/{}", room.id)
            } else {
                room.path()
            },
            t.id
        ),
        None => room.path(),
    };
    let body = match (format, thing) {
        (Format::Html, None) => html::room(room, &ctx),
        (Format::Html, Some(t)) => html::thing(room, t, &ctx),
        (Format::Markdown, t) => page::markdown(room, t, &ctx),
        (Format::Text, t) => page::text(room, t, &ctx),
        (Format::Json, t) => page::json(room, t, &ctx).to_string(),
    };
    respond(body, format, 200, &canonical, reason, &ctx)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    match route(req, env).await {
        Ok(res) => Ok(res),
        Err(e) => {
            console_error!("request failed: {e}");
            Ok(
                Response::ok("Something broke on our side. It has been logged.\n")?
                    .with_status(500),
            )
        }
    }
}
