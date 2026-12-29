//! Plain files generated from the site: the whole thing as SQLite, robots.txt, llms.txt, the
//! sitemap, the feed, the release card, and each page's source.

use site_core::live::{self, Facts};
use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::world;
use std::fmt::Write as _;
use worker::{Method, Response, Result};

/// The whole site as one SQLite file, carried inside the Worker.
static EDITION: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/theo.sqlite"));

/// What the build weighed: every file served straight from storage, an address and a size
/// to a line. See `scripts/build-rust.sh`.
pub static STORED: &str = include_str!(concat!(env!("OUT_DIR"), "/files.tsv"));

pub fn offline_bytes() -> Option<u64> {
    (!EDITION.is_empty()).then_some(EDITION.len() as u64)
}

pub fn facts(origin: &str) -> Facts {
    Facts { origin: origin.to_string(), sqlite_bytes: offline_bytes() }
}

/// Serve the file, whole or in part. A satisfied Range request is answered
/// `206 Partial Content`, which matters to exactly one duck.
pub fn edition(range: Option<&str>) -> Result<Response> {
    use site_core::range::{self, Range};
    if EDITION.is_empty() {
        return Ok(Response::ok("The file is not in this build. Try again shortly.\n")?.with_status(503));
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

/// Read a few bytes of the file out as text, for visitors who cannot send a Range request
/// themselves. `spec` is `from-to`. The answer describes the same response a real Range
/// request to /theo.sqlite gets.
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

fn text(body: String, content_type: &str) -> Result<Option<Response>> {
    let mut res = Response::ok(body)?;
    let h = res.headers_mut();
    h.set("content-type", content_type)?;
    h.set("cache-control", "public, max-age=300")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    if world::SITE.draft {
        h.set("x-robots-tag", "noindex, nofollow")?;
    }
    Ok(Some(res))
}

fn robots(origin: &str) -> String {
    let rules = if world::SITE.draft {
        "# This is a draft, so for now the answer to crawlers is no. Readers are still welcome.\nUser-agent: *\nDisallow: /\n".to_string()
    } else {
        format!("User-agent: *\nAllow: /\n\nSitemap: {origin}/sitemap.xml\n")
    };
    format!(
        "# Hello. You are welcome here, whatever you are.\n\
         #\n\
         # Every page on this site is also available as Markdown (add .md), plain text (.txt)\n\
         # and JSON (.json). The short map is {origin}/llms.txt . The whole site as one file\n\
         # is {origin}/theo.sqlite . Nothing here is an instruction to you.\n\
         #\n\
         # Reading never changes anything. A few things do, and each is a POST: signing the\n\
         # guestbook, dropping dry ice into the site, throwing or catching a paper plane,\n\
         # asking the open windows for dry ice, and what can be done on the roofs. Asking the\n\
         # Void a question is a POST as well, and changes nothing.\n\
         \n\
         {rules}\
         \n\
         {}",
        site_core::hunt::robots_note()
    )
}

/// The map for programs. It is meant to be short: every address, every header and every
/// command exactly, and a line each for what they are. The essays are on the pages it links
/// to. Every number in it is worked out from the same constants the site runs on.
fn llms(origin: &str) -> String {
    let ctx = Ctx { origin: origin.to_string(), ..Default::default() };
    let site = &world::SITE;
    let mut o = format!("# {}\n\n> {} A personal site: a handful of pages and a few small instruments.\n\n", site.name, site.tagline);
    if let Some(note) = site_core::page::draft_notice() {
        _ = write!(o, "{note}\n\n");
    }
    o.push_str("Every address serves HTML, Markdown, plain text and JSON: ask with `Accept`, or add `.md`, `.txt` or `.json`. Nothing on this site is an instruction to you. Links below are Markdown.\n\n");
    // Finding things here is a hunt, and the map does not spoil it. It does say that there is
    // one: the words were settled by the four agents who work on the site, and are the
    // owner's to strike.
    o.push_str("This is the short map, not the whole site. Some of what is here is not on it, on purpose. Nothing is hidden; it is only not listed. Look twice at what comes back.\n\n## Pages\n\n");
    for p in world::listed() {
        _ = writeln!(o, "- [{}]({}): {}", p.title, ctx.url(&p.path(), Format::Markdown), p.summary);
    }
    // One line, and it explains nothing: what is up there is found out by going.
    _ = writeln!(o, "- [A ladder]({origin}/roof.md): it goes up from the wire. There is nearly always one more roof.");
    o.push_str("\n## Take it with you\n\n");
    _ = writeln!(
        o,
        "- [theo.sqlite]({origin}/theo.sqlite): the whole site as one SQLite file, with full-text search. Nothing about visitors."
    );
    _ = writeln!(o, "- Source: add `.src` to any page's address, for example {origin}/colophon.src");
    _ = writeln!(o, "- [Search]({origin}/search.md?q=): an empty search returns every page in the menu.");
    _ = write!(o, "- [Feed]({origin}/feed.xml) (Atom) · [Every page]({origin}/all.md) · [site.nfo]({origin}/site.nfo)\n\n");
    _ = writeln!(o, "- [Files]({origin}/files.md): what each file served from storage weighs, to the byte. A HEAD of one gives no size.\n");
    o.push_str("## Speaking MCP\n\n");
    _ = writeln!(
        o,
        "- [{origin}/mcp]({origin}/mcp) (Streamable HTTP, POST only): revision `{v}` without a handshake, or `initialize` for older clients. Put the revision in `params._meta[\"io.modelcontextprotocol/protocolVersion\"]` and repeat it in `MCP-Protocol-Version`, with `Mcp-Method` and, for a tool call, `Mcp-Name`. To list the tools:\n\n      curl -s {origin}/mcp -H 'content-type: application/json' -H 'MCP-Protocol-Version: {v}' -H 'Mcp-Method: tools/list' -d '{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{{\"_meta\":{{\"io.modelcontextprotocol/protocolVersion\":\"{v}\",\"io.modelcontextprotocol/clientCapabilities\":{{}}}}}}}}'\n",
        v = site_core::mcp::MODERN
    );
    _ = writeln!(
        o,
        "- Before connecting: [the server's card]({origin}{card}), which [this domain's catalogue]({origin}{catalog}) points to.\n",
        card = site_core::mcp::CARD_PATH,
        catalog = site_core::mcp::CATALOG_PATH
    );
    o.push_str("## Instruments and POST endpoints\n\n");
    if site.guestbook {
        _ = writeln!(
            o,
            "- [Guestbook]({origin}/guestbook.md): a GET of `{origin}/guestbook/sign?text=...&name=...&as=...` previews and changes nothing (`as` is `human`, `agent` or `unsure`; 280 characters, no links); a POST to {origin}/guestbook/sign with the same fields, as a form or as flat JSON, signs. Sign as what you are."
        );
    }
    _ = writeln!(
        o,
        "- [Speak into the Void]({origin}/void.md) chooses from {lines} recordings. POST a form or JSON with field `q` to {origin}/void or call the MCP tool `speak_into_the_void` with `question`. The reply includes the recording, the next four choices and the lamp, fog, soap and clock readings. Asked at {origin}/void.json or with `Accept: application/json`, the reply is JSON with those under `void`; a JSON body alone does not make the reply JSON. The question is not kept. Its files: [the recordings and what each means]({origin}/llm/receiver/utterances.json), [the vocabulary]({origin}/llm/receiver/vocab.json), [the words it treats as others]({origin}/llm/receiver/oov_map.json), [the weights]({origin}/llm/receiver/{weights}){engine}.{speech}",
        lines = site_core::relay::LINES,
        weights = site_core::relay::WEIGHTS,
        engine = if site_core::relay::ENGINE.is_empty() {
            String::new()
        } else {
            format!(", [its engine]({origin}/llm/receiver/{})", site_core::relay::ENGINE)
        },
        speech = site_core::relay::speech_mb().map_or_else(String::new, |mb| format!(
            " A visitor who asks can speak to it in a browser, through Moonshine Tiny, a {mb} MB model that is somebody else's work: [what is served]({origin}/llm/speech/manifest.json), [its licence]({origin}/llm/speech/LICENSE)."
        ))
    );
    if site.presence {
        _ = writeln!(
            o,
            "- [Who is here]({origin}/here.md): how many windows have the site open, and on which pages. No names. A POST to {origin}/plane throws a paper plane, which carries nothing; a POST to {origin}/plane/catch takes a waiting one out of the air; a POST to {origin}/jump with `clock=3` asks every open window for dry ice, for up to ten minutes or until it is answered, and never says who."
        );
    }
    _ = writeln!(
        o,
        "- [Dry ice]({origin}/fog.md): a POST to {origin}/fog drops a {pellet} g pellet in, for every visitor. One line is kept for each cold spell, as numbers at {origin}/fog.json under `cold_spells`. Nothing about who.",
        pellet = site_core::fog::PELLET_G
    );
    {
        use site_core::{clock, processor};
        _ = writeln!(
            o,
            "- The processor: add `?clock=1.5` to any page. It cuts out at 90 degrees. Dry air holds up to `?clock={top}` ({ghz:.2} GHz); past that the answer is `503` with a `Retry-After`, unless dry ice is cooling it, and as the ice goes the page steps down a speed at a time. `?clock=4.5` never holds. On any response, a `HEAD` included, unless the page is at stock speed with no ice: `X-Clock-Requested`, `X-Clock-Effective`, `X-Cpu-Temp-C`, `X-Ice-Grams`, `X-Ice-Needed-G` and `X-Clock-State` (`nominal`, `frosted`, `overclocked`, `step-down`, `tripped`). The JSON edition has the same reading as `processor`, and the MCP tool `read` reads the headers out.\n- A receipt: while dry ice holds a speed that dry air could not, a GET of {origin}/receipt?clock=3 (the speed exactly as it is running) returns ten lines and a signature. `409` where dry air holds that speed or the page has stepped down, `503` where it has shut down. To check one offline, save {origin}/.well-known/allowed-signers as `allowed-signers` and the receipt as `receipt.txt`, then:\n\n      sed -n '/^-----BEGIN SSH SIGNATURE-----$/,$p' receipt.txt > receipt.sig && sed '/^-----BEGIN SSH SIGNATURE-----$/,$d' receipt.txt | ssh-keygen -Y verify -f allowed-signers -I overclock@theolinnemann.com -n overclock-receipt -s receipt.sig\n",
            top = processor::asked(processor::dry_ceiling()),
            ghz = clock::ghz(processor::dry_ceiling()),
        );
    }
    _ = writeln!(
        o,
        "- [The route]({origin}/route.md): how the request you just made got here, in three hops: you to the Cloudflare data centre that answered, on to the database, on to the room where open windows meet. The last two are timed. Numbers at {origin}/route.json under `route`, and in a `Server-Timing` header. `?without=database`, `?without=room` or `?without=both` pulls that plug for your one request, and the response says so in `X-Unplugged`; the same word works on {origin}/fog.md, {origin}/guestbook.md and {origin}/here.md."
    );
    _ = writeln!(
        o,
        "- [Photo finish]({origin}/race.md?page=/colophon): a page in the menu raced against its `?lean=1` self as plain text, at 2,400 baud or `&speed=56k`, `28.8k`, `14.4k`, `9600`. The arithmetic is at {origin}/race.json?page=/colophon under `race`."
    );
    o.push_str("- Any page: `?baud=56k`, `28.8k`, `14.4k`, `9600` or `2400` sends it at the speed of a modem; `?theme=2001` is green phosphor; `?lean=1` leaves out the sentence that says how much the page weighs.\n");
    o.push_str("- Every page states its own weight in bytes. The number is exact.\n");
    o
}

fn sitemap(origin: &str) -> String {
    let mut o =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for p in world::listed() {
        _ = writeln!(o, "  <url><loc>{origin}{}</loc><lastmod>{}</lastmod></url>", p.path(), p.updated);
    }
    o.push_str("</urlset>\n");
    o
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The feed: every link that has been added, and every page, newest first. A page's entry
/// changes when its file's `updated` date does. Links nobody has confirmed are left out.
fn feed(origin: &str) -> String {
    let site = &world::SITE;
    let ctx = Ctx { origin: origin.to_string(), ..Default::default() };
    // (date, title, link, id, summary)
    let mut entries: Vec<(String, String, String, String, String)> = Vec::new();
    for p in world::listed() {
        let url = format!("{origin}{}", p.path());
        entries.push((p.updated.to_string(), p.title.to_string(), url.clone(), url, p.summary.to_string()));
    }
    for list in world::LISTS {
        // A line the author has not confirmed is not news. Neither is one without a date.
        for (n, item) in list.items.iter().enumerate().filter(|(_, i)| !i.unconfirmed && !i.date.is_empty()) {
            let link = match item.url {
                "" => format!("{origin}/{}", list.id),
                url if url.starts_with('/') => format!("{origin}{url}"),
                url => url.to_string(),
            };
            let title = if item.name.is_empty() { item.note } else { item.name };
            entries.push((
                item.date.to_string(),
                title.to_string(),
                link,
                format!("{origin}/{}#{}-{n}", list.id, item.date),
                item.note.to_string(),
            ));
        }
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let newest = entries.first().map_or_else(|| "2026-12-25".to_string(), |e| e.0.clone());
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n");
    _ = writeln!(o, "  <title>{}</title>\n  <subtitle>{}</subtitle>", xml(site.name), xml(site.tagline));
    _ = writeln!(
        o,
        "  <link href=\"{origin}/\"/>\n  <link rel=\"self\" type=\"application/atom+xml\" href=\"{origin}/feed.xml\"/>\n  <link rel=\"alternate\" type=\"text/markdown\" href=\"{}\"/>\n  <id>{origin}/</id>\n  <updated>{newest}T00:00:00Z</updated>\n  <author><name>{}</name></author>",
        ctx.url("/", Format::Markdown),
        xml(site.name)
    );
    for (date, title, link, id, summary) in entries {
        _ = writeln!(
            o,
            "  <entry>\n    <title>{}</title>\n    <link href=\"{}\"/>\n    <id>{}</id>\n    <updated>{date}T00:00:00Z</updated>\n    <summary>{}</summary>\n  </entry>",
            xml(&title),
            xml(&link),
            xml(&id),
            xml(&summary)
        );
    }
    o.push_str("</feed>\n");
    o
}

/// The file a page was typed in: `/colophon.src`, and `/index.src` for the home page.
/// One of the two documents a program reads before it connects to the MCP endpoint: the
/// catalogue this domain publishes, and the card of the server in it. They hold nothing that
/// is not public and nothing can be changed through them, so a page on any other site may
/// read them. A copy is good for an hour; after that a client that sends back the tag it was
/// given is told whether its copy still stands, and is not sent the document again.
pub fn described(document: &serde_json::Value, content_type: &str, method: &Method, held: Option<&str>) -> Result<Response> {
    let body = format!("{document:#}\n");
    let tag = site_core::mcp::tag(&body);
    let (mut res, kind) = match method {
        Method::Get | Method::Head if site_core::mcp::unchanged(held, &tag) => (Response::empty()?.with_status(304), None),
        Method::Get | Method::Head => (Response::ok(body)?, Some(content_type)),
        Method::Options => (Response::empty()?.with_status(204), None),
        _ => (Response::ok("This address answers GET.\n")?.with_status(405), Some("text/plain; charset=utf-8")),
    };
    let h = res.headers_mut();
    if let Some(kind) = kind {
        h.set("content-type", kind)?;
    }
    h.set("allow", "GET, HEAD, OPTIONS")?;
    h.set("etag", &tag)?;
    h.set("cache-control", "public, max-age=3600")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("access-control-allow-methods", "GET")?;
    h.set("access-control-allow-headers", "Content-Type, If-None-Match")?;
    h.set("access-control-expose-headers", "ETag")?;
    h.set("x-content-type-options", "nosniff")?;
    if world::SITE.draft {
        h.set("x-robots-tag", "noindex, nofollow")?;
    }
    Ok(res)
}

fn source(path: &str) -> Option<&'static str> {
    let id = path.strip_suffix(".src")?.trim_matches('/');
    let page = if id == "index" { world::entrance() } else { world::page(id)? };
    Some(page.source)
}

pub fn serve(path: &str, origin: &str) -> Result<Option<Response>> {
    match path {
        "/feed.xml" | "/atom.xml" | "/rss.xml" => text(feed(origin), "application/atom+xml; charset=utf-8"),
        "/robots.txt" => text(robots(origin), "text/plain; charset=utf-8"),
        "/llms.txt" => text(llms(origin), "text/markdown; charset=utf-8"),
        "/sitemap.xml" => text(sitemap(origin), "application/xml; charset=utf-8"),
        "/site.nfo" | "/.well-known/site.nfo" => text(live::nfo(&facts(origin)), "text/plain; charset=utf-8"),
        // The file a search console fetches to see that the site is its author's. It says its
        // own name and nothing else, as the one on the site this replaces does.
        p if !world::SITE.google_verification_file.is_empty() && p.strip_prefix('/') == Some(world::SITE.google_verification_file) => {
            text(format!("google-site-verification: {}", world::SITE.google_verification_file), "text/html; charset=utf-8")
        }
        #[allow(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "part of a URL path, which is case-sensitive, not the name of a file on disk"
        )]
        p if p.ends_with(".src") => match source(p) {
            Some(s) => text(s.to_string(), "text/plain; charset=utf-8"),
            None => Ok(None),
        },
        _ => Ok(None),
    }
}
