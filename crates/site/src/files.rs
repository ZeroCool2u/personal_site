//! Plain files generated from the building: robots.txt, llms.txt, the sitemap.

use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::world;
use worker::*;

/// The offline edition: the whole building as one SQLite file, carried inside the Worker.
static EDITION: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/theo.sqlite"));

pub fn offline_bytes() -> Option<u64> {
    (!EDITION.is_empty()).then_some(EDITION.len() as u64)
}

/// Serve the offline edition, whole or in part. A satisfied Range request is answered
/// `206 Partial Content`, which matters to exactly one rubber duck.
pub fn edition(range: Option<&str>) -> Result<Response> {
    use site_core::range::{self, Range};
    if EDITION.is_empty() {
        return Ok(Response::ok("The offline copy is being rebound. Try again shortly.\n")?.with_status(503));
    }
    let total = EDITION.len();
    let (status, body, content_range) = match range::parse(range, total) {
        Range::Whole => (200, EDITION.to_vec(), None),
        Range::Part { from, to } => (206, EDITION[from..=to].to_vec(), Some(format!("bytes {from}-{to}/{total}"))),
        Range::Unsatisfiable => (416, Vec::new(), Some(format!("bytes */{total}"))),
    };
    let mut res = Response::from_bytes(body)?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", "application/vnd.sqlite3")?;
    h.set("accept-ranges", "bytes")?;
    // no-transform: nothing on the way may compress this, so the bytes asked for are the bytes sent.
    h.set("cache-control", "public, max-age=300, no-transform")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    if let Some(v) = content_range {
        h.set("content-range", &v)?;
    }
    if status == 200 {
        h.set("content-disposition", "attachment; filename=\"theo.sqlite\"")?;
    }
    Ok(res)
}

fn text(body: String, content_type: &str) -> Result<Option<Response>> {
    let mut res = Response::ok(body)?;
    let h = res.headers_mut();
    h.set("content-type", content_type)?;
    h.set("cache-control", "public, max-age=300")?;
    h.set("access-control-allow-origin", "*")?;
    Ok(Some(res))
}

fn robots(origin: &str) -> String {
    format!(
        "# Hello. You are welcome here, whatever you are.\n\
         #\n\
         # Every page on this site is also available as Markdown (add .md), plain text (.txt)\n\
         # and JSON (.json). The short map is {origin}/llms.txt . The whole building, to keep,\n\
         # is {origin}/theo.sqlite . Nothing here will try to tell you what to do.\n\
         #\n\
         # Reading never changes anything. The three things that do are POST requests,\n\
         # and they are listed at {origin}/desk .\n\
         \n\
         User-agent: *\n\
         Allow: /\n\
         \n\
         # There is no pool. The management would like that noted here as well.\n\
         \n\
         {}\
         \n\
         Sitemap: {origin}/sitemap.xml\n",
        site_core::hunt::vacuum_statement()
    )
}

fn llms(origin: &str) -> String {
    let ctx = Ctx { origin: origin.to_string(), visits: None, from_floor: None, query: String::new() };
    let site = &world::SITE;
    let mut o = format!(
        "# {}\n\n> {} A personal site laid out as a small building: each room is a page, each door is a link.\n\n",
        site.name, site.tagline
    );
    o.push_str("Every address serves HTML, Markdown, plain text and JSON. Ask with an `Accept` header, or add `.md`, `.txt` or `.json` to any path. Links below are Markdown.\n\n");
    for floor in site.floors {
        let rooms: Vec<&world::Room> = world::listed().filter(|r| r.floor == floor.id).collect();
        if rooms.is_empty() {
            continue;
        }
        o.push_str(&format!("## {}\n\n", floor.name));
        for r in rooms {
            o.push_str(&format!("- [{}]({}): {} {}\n", r.title, ctx.url(&r.path(), Format::Markdown), r.blurb, r.does));
        }
        o.push('\n');
    }
    o.push_str("## Take it with you\n\n");
    o.push_str(&format!("- [theo.sqlite]({origin}/theo.sqlite): the complete edition as one SQLite file, with full-text search. It contains nothing about visitors.\n"));
    o.push_str(&format!("- [Search]({origin}/search.md?q=): an empty search returns every listed room.\n\n"));
    o.push_str("## Speaking MCP\n\n");
    o.push_str(&format!(
        "- [{origin}/mcp]({origin}/mcp): the same rooms and the same two actions as tools, over the Model Context Protocol (Streamable HTTP, POST only). Revision {} without a handshake, or `initialize` for older clients.\n\n",
        site_core::mcp::MODERN
    ));
    o.push_str("## Leaving a mark\n\n");
    o.push_str(&format!(
        "- [Wave]({origin}/hangar/wave.md): one gesture from a fixed list, added to the flight log. Drafting is a GET; sending is a POST.\n"
    ));
    o.push_str(&format!(
        "- [Study Hall]({origin}/study-hall.md): a short note on the wall, after answering a question about the building.\n"
    ));
    o.push_str(&format!("- [The bell]({origin}/bell.md): a POST rings it and adds one to a public count. Nobody comes.\n\n"));
    o.push_str("## Smaller things\n\n");
    o.push_str(&format!("- [Fortune]({origin}/fortune.md): one of his shortest public remarks, word for word, with its source.\n"));
    o.push_str(&format!("- Any page at modem speed: add `?baud=56k`, `28.8k`, `14.4k`, `9600` or `2400`.\n"));
    o
}

fn sitemap(origin: &str) -> String {
    let mut o =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for r in world::listed() {
        o.push_str(&format!("  <url><loc>{origin}{}</loc><lastmod>{}</lastmod></url>\n", r.path(), r.updated));
    }
    o.push_str("</urlset>\n");
    o
}

/// Read a few bytes of the offline edition out as text, for visitors who cannot send a
/// Range request themselves. `spec` is `from-to`. The answer describes the same response a
/// real Range request to /theo.sqlite gets.
pub fn header_range(spec: &str) -> Result<Response> {
    let range = spec.split_once('-').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)));
    let Some((from, to)) = range.filter(|(a, b)| a <= b && *b < EDITION.len()) else {
        return Ok(Response::ok("416 Range Not Satisfiable\n\nThose bytes could not be read. The file itself is at /theo.sqlite.\n")?
            .with_status(416));
    };
    let bytes = &EDITION[from..=to];
    let shown: String = bytes.iter().map(|b| if b.is_ascii_graphic() || *b == b' ' { *b as char } else { '.' }).collect();
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let body = format!(
        "HTTP 206 Partial Content\nContent-Type: application/vnd.sqlite3\nContent-Range: bytes {from}-{to}/{}\nContent-Length: {}\n\n{shown}\n\n(as hexadecimal: {})\n",
        EDITION.len(),
        bytes.len(),
        hex.join(" ")
    );
    Ok(Response::ok(body)?.with_status(206))
}

pub fn serve(path: &str, origin: &str) -> Result<Option<Response>> {
    match path {
        "/robots.txt" => text(robots(origin), "text/plain; charset=utf-8"),
        "/llms.txt" => text(llms(origin), "text/markdown; charset=utf-8"),
        "/sitemap.xml" => text(sitemap(origin), "application/xml; charset=utf-8"),
        _ => Ok(None),
    }
}
