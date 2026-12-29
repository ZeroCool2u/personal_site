# theolinnemann.com

A small personal site: a handful of pages written in the first person, served by a Rust
(nightly) program compiled to WebAssembly and run on a Cloudflare Worker. A page carries two
small scripts (who else is here, and sounds that stay off until asked for) and a third only
while somebody's dry ice is in the site.

If you are an agent about to change something here, read `AGENTS.md` first.

## Changing what it says

Every word a visitor reads is in `content/`.

- `content/pages/*.md` — one file per page: a few lines of settings between `+++` lines, then Markdown. The home page is the 2019 site's text, brought up to date.
- `content/lists/log.toml` — the log. An entry is a date and a note; it can also carry a link, pictures (with alt text), a series name and a correction. The newest three show on the home page, every entry goes in the feed, and entries that share a series also get a page of their own, oldest first. The file's comments show each form.
- `content/site.toml` — name, tagline, the links in the footer, and the switches (`draft`, `guestbook`, `presence`, `sound`).
- `content/site.nfo` — the release card at `/site.nfo`.

A paragraph that begins with `[THEO]` or `[THEO: a note]` was drafted by somebody else and is
waiting for its author. On the site it is marked "not confirmed". To keep it, delete the
marker. To drop it, delete the paragraph. The first command below lists the ones still waiting.

```sh
cargo run -p press --features export -- todo content    # what is still waiting
cargo run -p press --features export -- check content   # is the content sound
```

While `draft = true` the site says it is a draft on every page and asks not to be indexed.
The build refuses `draft = false` while anything is still waiting, so nothing unconfirmed
can be published by accident.

## What a page gets for free

- Four renderings: HTML, Markdown (`.md`), plain text (`.txt`) and JSON (`.json`), chosen by the `Accept` header or the suffix.
- Its source at `.src`, exactly as typed.
- Its own weight in bytes, stated on the page and counted to the byte, with an offer to optimise it away.
- A hit counter.
- A place in `/theo.sqlite` (the whole site as one SQLite file, served with Range support), the feed, the sitemap, `llms.txt`, and the MCP endpoint at `/mcp`. A program that knows only the domain finds that endpoint from `/.well-known/ai-catalog.json`, which points to its card at `/mcp/server-card`.
- `?baud=2400` (the page at modem speed) and `?theme=2001` (green phosphor).

One page is not prose: `/bit` is an SR latch (two cross-coupled NOR gates) simulated one
gate delay at a time. Its whole state is the history of moves in the address (`/bit?h=SsRr`),
so nothing is stored and an address is a bit.

## Layout

- `crates/press` — reads `content/`, checks it (broken links, missing pages, voice rules, the draft rule), renders it, and writes the SQLite file. Runs at build time.
- `crates/core` — everything about the site that is not I/O: renderers, content negotiation, MCP, the guestbook's rules, the arithmetic of a page that states its own weight, and the roofs (`roof.rs` is the one place their rules are written down; the pages themselves explain nothing). Plain Rust; `cargo test` runs it on a laptop.
- `crates/site` — the Worker: routing, D1 (hit counts, the guestbook, the dry ice, one line per cold spell, and where each thing on the roofs is), headers, and the room where open windows meet.
- `crates/fog` — the dry-ice fog: a small heavy-gas simulation compiled to WebAssembly for the browser. Anyone can drop a pellet into the site (`POST /fog`); while there is any, fog pours down every page for every visitor.
- `crates/site/web`, `crates/fog/web` — the modules that run in the browser: presence and paper planes, sound, the fog's renderer and its soap.
- `llm/` — Speak into the Void, a small language model and its receiver, delivered whole by their authors and checked against their manifest at every build. Its recordings are not in git.
- `legacy/` — the 2019 site, kept for reference.

## Building and deploying

```sh
cargo nextest run -p press -p core -p fog     # the tests (cargo-nextest)
cargo clippy --workspace --all-targets          # pedantic; each exception says why
./scripts/build-rust.sh                                   # press, SQLite file, wasm
# A draft is built with the address it will be served from, so that the SQLite copy and the
# commands inside it name the draft and not the real site:
EDITION_ORIGIN=https://corner.theo.workers.dev ./scripts/build-rust.sh
WORKER_NAME=corner npx cf deploy --secrets-file .secrets.env   # a draft, beside the real site
```

`ADMIN_SECRET` lets the owner remove a guestbook entry:

```sh
curl -X POST https://HOST/guestbook/remove -H "Authorization: Bearer $ADMIN_SECRET" -d 'n=12&reason=spam'
```
