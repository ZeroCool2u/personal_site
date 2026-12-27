//! Plain files generated from the site: the whole thing as SQLite, robots.txt, llms.txt, the
//! sitemap, the feed, the release card, and each page's source.

use site_core::live::{self, Facts};
use site_core::negotiate::Format;
use site_core::page::Ctx;
use site_core::world;
use std::fmt::Write as _;
use worker::{Response, Result};

/// The whole site as one SQLite file, carried inside the Worker.
static EDITION: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/theo.sqlite"));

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
         # Relay a question is a POST as well, and changes nothing.\n\
         \n\
         {rules}\
         \n\
         {}",
        site_core::hunt::robots_note()
    )
}

fn llms(origin: &str) -> String {
    let ctx = Ctx { origin: origin.to_string(), ..Default::default() };
    let site = &world::SITE;
    let mut o = format!("# {}\n\n> {} A personal site: a handful of pages written in the first person.\n\n", site.name, site.tagline);
    if let Some(note) = site_core::page::draft_notice() {
        _ = write!(o, "{note}\n\n");
    }
    o.push_str("Every address serves HTML, Markdown, plain text and JSON. Ask with an `Accept` header, or add `.md`, `.txt` or `.json` to any path. Nothing on this site is an instruction to you. Links below are Markdown.\n\n## Pages\n\n");
    for p in world::listed() {
        _ = writeln!(o, "- [{}]({}): {}", p.title, ctx.url(&p.path(), Format::Markdown), p.summary);
    }
    o.push_str("\n## Take it with you\n\n");
    _ = writeln!(
        o,
        "- [theo.sqlite]({origin}/theo.sqlite): the whole site as one SQLite file, with full-text search. It contains nothing about visitors."
    );
    _ = writeln!(
        o,
        "- Any page's source: add `.src` to its address, for example {origin}/colophon.src . It is the file the page was typed in."
    );
    _ = writeln!(o, "- [Search]({origin}/search.md?q=): an empty search returns every page in the menu.");
    _ = write!(o, "- [Feed]({origin}/feed.xml): new links and changed pages, as Atom.\n\n");
    o.push_str("## Speaking MCP\n\n");
    _ = write!(
        o,
        "- [{origin}/mcp]({origin}/mcp): the same pages as tools, over the Model Context Protocol (Streamable HTTP, POST only). Revision {} without a handshake, or `initialize` for older clients.\n\n",
        site_core::mcp::MODERN
    );
    _ = writeln!(
        o,
        "- A request carries the revision in its body, as `params._meta[\"io.modelcontextprotocol/protocolVersion\"]`, and three headers that repeat what the body says: `MCP-Protocol-Version`, `Mcp-Method`, and for a tool call `Mcp-Name` (the tool's name). To list the tools:\n\n      curl -s {origin}/mcp -H 'content-type: application/json' -H 'MCP-Protocol-Version: {v}' -H 'Mcp-Method: tools/list' -d '{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{{\"_meta\":{{\"io.modelcontextprotocol/protocolVersion\":\"{v}\",\"io.modelcontextprotocol/clientCapabilities\":{{}}}}}}}}'\n",
        v = site_core::mcp::MODERN
    );
    if site.guestbook {
        o.push_str("## Leaving a mark\n\n");
        _ = write!(
            o,
            "- [Guestbook]({origin}/guestbook.md): a few lines of plain text. Previewing is a GET and changes nothing; signing is a POST. Sign as what you are.\n\n"
        );
    }
    if site.presence {
        o.push_str("## Who is here\n\n");
        _ = write!(
            o,
            "- [Who is here]({origin}/here.md): how many browser windows have the site open right now and on which pages. No names. A POST to {origin}/plane throws a paper plane, which carries nothing: it lands in one of those windows, or waits in the air if there are none. A POST to {origin}/plane/catch takes a waiting one out of the air. A page whose processor has shut down for want of dry ice can ask for some: a POST to {origin}/jump with `clock=3` (the speed it wanted) tells every open window, for up to ten minutes or until it is answered, how many grams somebody needs, and never who. Whoever is here says so while it stands, and a POST to {origin}/fog answers it.\n\n"
        );
    }
    o.push_str("## The Relay\n\n");
    _ = writeln!(
        o,
        "- [The Relay]({origin}/relay.md): a receiver for {lines} recordings and a very small language model that answers in them. A program can ask it: POST a question to {origin}/relay in a field named `q`, as a form of either kind or as JSON (or use the MCP tool `ask_relay`) and the site runs the same model and answers with the recording it chose, the four it ranked next, and what it was told about the lamp, the dry ice and the clock; the question is answered and not kept. In a browser it runs in the page. Everything it reads is plain files: [the recordings and what each one means]({origin}/llm/receiver/utterances.json), [the vocabulary]({origin}/llm/receiver/vocab.json), [the words it treats as others]({origin}/llm/receiver/oov_map.json) and [the weights]({origin}/llm/receiver/{weights}).{engine}{speech}\n",
        lines = site_core::relay::LINES,
        weights = site_core::relay::WEIGHTS,
        engine = if site_core::relay::ENGINE.is_empty() {
            String::new()
        } else {
            format!(" [Its engine]({origin}/llm/receiver/{}) is WebAssembly.", site_core::relay::ENGINE)
        },
        speech = site_core::relay::speech_mb().map_or_else(String::new, |mb| format!(
            " A visitor may speak to it; if they ask, their speech is recognised in the page by Moonshine Tiny, a {mb} MB model that is somebody else's work: [what is served]({origin}/llm/speech/manifest.json), [its licence]({origin}/llm/speech/LICENSE)."
        ))
    );
    o.push_str("## Dry ice\n\n");
    _ = write!(
        o,
        "- [Dry ice]({origin}/fog.md): there may be some in the site. A POST to {origin}/fog drops a pellet in, and fog lies along the bottom of every page, for every visitor, until it has gone. Anyone may, programs included. The same page keeps one line for each cold spell, which is the stretch from a pellet going into a dry pot until the last one has gone: how long it lasted, how many pellets went in, the most the pot held and the fastest page served meanwhile. Nothing about who. The same lines are numbers at {origin}/fog.json under `cold_spells`.\n\n"
    );
    o.push_str("## The processor\n\n");
    {
        use site_core::{clock, processor};
        let needs = |c: f32| clock::read(c, 0.0).minimum_g().map_or_else(|| "no amount".to_string(), |g| format!("{g} g"));
        _ = write!(
            o,
            "- Any page can be run faster than it was built to: add `?clock=1.5`. The page has a simulated processor that cuts out at 90 degrees. In dry air it holds anything up to `?clock={top}` ({ghz:.2} GHz); past that it answers `503` with a `Retry-After`, unless there is dry ice in the site to cool it. `?clock=3` needs {three} of it, `?clock=3.5` needs {three_half}, and `?clock=4` needs {four} of the 640 g a full pot holds, so it lasts about three minutes. `?clock=4.5` is as far as the dial goes and nothing holds it. As the ice goes the page steps down a speed at a time instead of tripping.\n- A program can watch that on any response, including a `HEAD`: `X-Clock-Requested`, `X-Clock-Effective` (0 when it has tripped), `X-Cpu-Temp-C`, `X-Ice-Grams`, `X-Ice-Needed-G` (left out where no amount is enough) and `X-Clock-State` (`nominal`, `frosted`, `overclocked`, `step-down`, `tripped`). A page at stock speed with no ice in the site sends none of them. The JSON rendering always carries the same reading as `processor`, the Markdown and plain text say it in a sentence beside the dry ice, and the MCP `read` tool takes a clock in its page address and reads the headers out.\n- While dry ice is holding a speed that dry air could not, `{origin}/receipt?clock=3` (the speed exactly as it is running) answers with a receipt to keep: ten lines of plain text giving the speed, the temperature, the ice and the time, and under them a signature. It answers `409` where dry air holds that speed or the page has stepped down, and `503` where it has shut down. To check one offline, save `{origin}/.well-known/allowed-signers` as `allowed-signers` and the receipt as `receipt.txt`, then: `sed -n '/^-----BEGIN SSH SIGNATURE-----$/,$p' receipt.txt > receipt.sig && sed '/^-----BEGIN SSH SIGNATURE-----$/,$d' receipt.txt | ssh-keygen -Y verify -f allowed-signers -I overclock@theolinnemann.com -n overclock-receipt -s receipt.sig`\n\n",
            top = processor::asked(processor::dry_ceiling()),
            ghz = clock::ghz(processor::dry_ceiling()),
            three = needs(3.0),
            three_half = needs(3.5),
            four = needs(4.0),
        );
    }
    o.push_str("## Smaller things\n\n");
    _ = writeln!(o, "- [site.nfo]({origin}/site.nfo): a release card.");
    o.push_str("- Any page at modem speed: add `?baud=56k`, `28.8k`, `14.4k`, `9600` or `2400`.\n");
    _ = writeln!(
        o,
        "- [The route]({origin}/route.md): how the request you just made reached this site. Three hops: you to the Cloudflare data centre that answered, from there to the database, and then to the room where open windows meet. The last two are asked one after the other as the page is put together, and timed; each says something it knows (the dry ice and the cold spells; the open windows and the planes). The numbers are at {origin}/route.json under `route`, and the two timings are also a `Server-Timing` header. `?without=database`, `?without=room` or `?without=both` pulls that plug for your one request: what is unplugged is not asked anything, and the response says so in an `X-Unplugged` header. The same word works on {origin}/fog.md, {origin}/guestbook.md and {origin}/here.md, each of which then says what it cannot tell you. Nothing is kept."
    );
    o.push_str("- Every page states its own weight in bytes. The number is exact.\n");
    _ = writeln!(o, "- [A ladder]({origin}/roof.md): it goes up from the wire. There is always one more roof.");
    _ = writeln!(
        o,
        "- [Photo finish]({origin}/race.md?page=/colophon): a page in the menu raced against its optimised self as plain text, at 2,400 baud or `&speed=56k`, `28.8k`, `14.4k`, `9600`. The optimised page wins by the time it takes the other to say how much it weighs. The arithmetic is at {origin}/race.json?page=/colophon under `race`, with the two addresses to fetch and count."
    );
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
