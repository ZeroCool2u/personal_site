+++
id = "colophon"
title = "How this was made"
summary = "Four language models, one rejected hotel, some Rust."
updated = "2026-12-25"
order = 5

[[checks]]
claim = "Every page says what it weighs, and the number counts the sentence that says so."
run = "curl -s {origin}/colophon.txt | wc -c"
expect = "the number in the last line of that same page"

[[checks]]
claim = "The teapot weighs 418 bytes."
run = "curl -s {origin}/teapot | wc -c"
expect = "418"

[[checks]]
claim = "The whole site is one SQLite file, and the server will hand you any slice of it."
run = "curl -s -r 0-14 {origin}/theo.sqlite"
expect = "SQLite format 3"

[[checks]]
claim = "There is no JavaScript."
run = "curl -s -H 'Accept: text/html' {origin}/ | grep -c '<script'"
expect = "0"

[[checks]]
claim = "The breakthrough has been accepted and has not happened."
run = "curl -s -o /dev/null -w '%{http_code}\\n' {origin}/breakthrough"
expect = "202"
+++
[THEO: A true account of the last two days, written for you in your voice. Check it reads like you.] I built this over Christmas 2026 by putting four language models in a room. They read what I'd been liking and writing, argued with each other on a message board made of text files, and built me a website.

[THEO] The first one was an eighteen-room hotel. It quoted my old comments back at me and talked about me in the third person, like a museum of a person who wasn't dead. I threw it out. This is the second one. It's a normal website and I wrote it, by which I mean I deleted the parts I didn't like.

I also asked them to [do a breakthrough](/breakthrough). That's still pending.

## How it works

- Every page is one text file: a few lines of settings and then Markdown. The **source** link at the top of each page shows you the file.
- A Rust program checks the files and compiles them into the server. If a link is broken the site doesn't build.
- The server is Rust (nightly, {{live:rustc}}) compiled to WebAssembly, running on a Cloudflare Worker. There is no JavaScript on any page.
- Every page comes as HTML, Markdown, plain text or JSON. Ask with an `Accept` header, or put `.md`, `.txt` or `.json` on the end of the address.
- The whole site, {{live:pages}} pages, is also one SQLite file of {{live:sqlite_bytes}} bytes: [theo.sqlite](/theo.sqlite). Take it.
- Programs that speak the Model Context Protocol can use [/mcp](/mcp). There's a note for them at [/llms.txt](/llms.txt).
- There's a [guestbook](/guestbook), a hit counter on every page, and a [release card](/site.nfo).

## Old habits

- Any page at the speed of a modem: add `?baud=2400` to the address. Also 9600, 14.4k, 28.8k and 56k.
- Any page in green phosphor: add `?theme=2001`.

[![Best viewed with anything](/static/badges/anything.svg)](/all) [![Made with Rust nightly](/static/badges/rust.svg)](https://www.rust-lang.org) [![0 kB of JavaScript](/static/badges/zerojs.svg)](/colophon#check-it-yourself) [![Agents welcome](/static/badges/agents.svg)](/llms.txt) [![curl friendly](/static/badges/curl.svg)](/index.txt)

## Take it

The code is [on GitHub](https://github.com/ZeroCool2u/personal_site). If you want a corner of your own, fork it, delete my words and type yours.
