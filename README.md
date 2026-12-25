# theolinnemann.com

Theo Linnemann's personal site, built as a small imaginary hotel. Each room is a page, each
door is a link, and everything he says in it is quoted word for word with a dated link to
where he said it.

It is written in Rust (nightly), compiled to WebAssembly and served by one Cloudflare Worker.
Pages need no JavaScript. Every address answers in HTML, Markdown, plain text or JSON, and
the same rooms are available to agents over the Model Context Protocol at `/mcp`.

## Layout

| Path | What it is |
|---|---|
| `content/` | The building. One Markdown file per room, with its doors, things and sources in the header. This is the only place the site's words live. |
| `crates/press` | Reads `content/`, checks it, and renders it. The build fails if a room cannot be reached, if a quotation has no dated source, or if the building's own prose slips into the first person. Also writes the offline edition, `theo.sqlite`. |
| `crates/core` | Everything that is not I/O: content negotiation, the four renderings, the lift diagram, the MCP protocol, the fortune bowl, the modem arithmetic. Plain Rust, tested with `cargo test`. |
| `crates/site` | The Worker: routing, headers, and a small D1 database for the flight log, the Study Hall wall and the counters. |
| `worker/`, `vite.config.ts`, `cloudflare.config.ts` | The two-line shim and configuration that hand the compiled module to Cloudflare. |
| `legacy/` | The 2019 site, kept because the new one quotes it. |

## Working on it

```bash
cargo test                      # the press and the core, on your own machine
cargo run -p press -- check content
cargo run -p core --example preview -- target/preview   # every room as a static HTML file
./scripts/build-rust.sh         # offline edition, then the Worker as WebAssembly
cf deploy --secrets-file .secrets.env
```

`.secrets.env` holds `TOKEN_SECRET` (signs Study Hall question tokens) and `ADMIN_SECRET`
(removes a note from the wall). It is not in the repository.

## Rules the build enforces

- Exactly one room has no door leading to it, and it is the only room missing from the directory.
- Every other room can be reached from the lobby and can get back to it.
- Every quotation ends with a dated link. Typos in quotations are his and are kept.
- The building speaks in the third person. Only he says "I", and only inside quotation marks.
- A GET never publishes anything. The four things that change something (a wave in the
  hangar, a note in Study Hall, the front desk bell, the balcony's like button) are POSTs, or
  MCP tools that say so.
- The offline edition is reopened after it is written and compared with the site, room by room.

## Things to try

```bash
curl https://www.theolinnemann.com/                 # Markdown, by default, for anything that is not a browser
curl -i https://www.theolinnemann.com/ | head -20   # read the headers
curl https://www.theolinnemann.com/fortune
curl -N 'https://www.theolinnemann.com/wire?baud=14.4k'
curl -sO https://www.theolinnemann.com/theo.sqlite && sqlite3 theo.sqlite 'SELECT readme FROM edition'
```
