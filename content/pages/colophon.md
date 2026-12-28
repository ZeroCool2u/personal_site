+++
id = "colophon"
title = "How this was made"
summary = "How the site works, and how to check that it does."
updated = "2026-12-27"
order = 5

[[checks]]
claim = "Every page says what it weighs, as HTML, Markdown or plain text, and the number counts the sentence that says so."
label = "Weigh this page"
run = "curl -s {origin}/colophon.txt -o page.txt; tail -1 page.txt | tr -dc '0-9\\n'; wc -c < page.txt; rm page.txt"
expect = "the same number twice"

[[checks]]
claim = "The teapot weighs 418 bytes."
label = "Weigh the teapot"
run = "curl -s {origin}/teapot | wc -c"
expect = "418"

[[checks]]
claim = "The whole site is one SQLite file, and the server will hand you any slice of it."
label = "Read the first fifteen bytes"
run = "curl -s -r 0-14 {origin}/theo.sqlite"
expect = "SQLite format 3"

[[checks]]
claim = "A page carries two script tags: one for who else is here and paper planes, one for sound, which stays silent until it is turned on. A page fetched while somebody's dry ice is in the site carries one more, for the fog, and the home page and Speak into the Void each carry one more, for the receiver. A window that was already open when the ice went in fetches the fog's script without a tag."
label = "Count the script tags"
run = "curl -s -H 'Accept: text/html' {origin}/colophon | grep -c '<script'"
expect = "2 when the site is clear, 3 while there is dry ice in it"

[[checks]]
claim = "The breakthrough has been accepted and has not happened."
label = "Ask for the status"
run = "curl -s -o /dev/null -w '%{http_code}\\n' {origin}/breakthrough"
expect = "202"
+++
## How it works

- Every page is one text file: a few lines of settings and then Markdown. The **source** link at the top of each page shows the file.
- A Rust program checks the files and compiles them into the server. If a link is broken the site doesn't build.
- The server is Rust (nightly, {{live:rustc}}) compiled to WebAssembly, running on a Cloudflare Worker.
- There may be [dry ice](/fog) in the site. Anyone can drop a pellet in, and while there is any, fog pours down every page for every visitor. The fog is a small heavy-gas simulation, also Rust, that runs in the browser. Its script is sent only while there is ice. While there is fog, anyone can add soap: bubbles grow along the top of it, each with the buoy's lantern upside down inside, and a popped one drops its gas back into the fog. When the last pellet has gone, that page keeps one line for the cold spell it made: how long it lasted, how many pellets went in, the most the pot held and the fastest page served meanwhile. Nothing about who dropped a pellet or who read a page.
- [Speak into the Void](/void) uses a language model of about 590,000 parameters that runs in the page. A program can ask it too. Send a POST to `/void` and the same model runs on the server and answers with the same recording. The question box on the home page takes about 26 KB and the whole receiver on its own page about 173 KB. Nothing else is fetched until it is used: the first question fetches another 356 KB of weights and a 56 KB engine, and each recording played is fetched by itself. Those two pages carry one more script tag than the others. Every file is checked against a hash before it is used.
- You can speak into the Void instead of typing. If you choose that, your speech is recognised on your own device by [Moonshine Tiny](https://huggingface.co/moonshine-ai/moonshine-tiny), a model made by Useful Sensors (Moonshine AI) and used under [its MIT licence](/llm/speech/LICENSE), run by an engine written for this site. It is a download of about 24 MB that happens only when you ask for it, and the microphone stays off until you start it. If you would rather not download it, your browser's own speech recognition can be used instead, and the page says first when that may send your voice to the browser's maker.
- There is sound, and it is off until you turn it on with the button at the top: the switch clicks, a pellet rings and hisses, a bubble pops, the fan breathes, a paper plane lands. No audio files; each sound is made in the browser when it is needed. The choice is kept for the tab and nowhere else.
- Each page shows the other windows that have it open as swallows on a wire, each perched as far along it as its reader is down the page. No names, nothing to type, nothing kept. Anyone can throw a paper plane, which lands in somebody else's window; thrown at an empty site, it waits in the air for whoever comes next. [Who is here](/here) says the same to a program, which can throw and catch too.
- Every page comes as HTML, Markdown, plain text or JSON. Ask with an `Accept` header, or put `.md`, `.txt` or `.json` on the end of the address.
- The whole site is also one SQLite file of {{live:sqlite_bytes}} bytes: [theo.sqlite](/theo.sqlite).
- Programs that speak the Model Context Protocol can use `/mcp`. There's a note for them at [/llms.txt](/llms.txt).
- Every page says what it weighs and offers to optimise itself by not saying it. [Photo finish](/race?page=/colophon) races the two as plain text at the speed of a modem, and the optimised page wins by the time it takes the other to say how much it weighs.
- [The route](/route) shows how the request you just made got here: which of Cloudflare's data centres answered it, and how long the database and the room took, timed while the page was put together.
- There's a [guestbook](/guestbook), a hit counter on every page, a [release card](/site.nfo), and [one bit of memory](/bit).
- The code is in [this repository](https://github.com/ZeroCool2u/personal_site/tree/corner).

## Old habits

- Any page at the speed of a modem: add `?baud=2400` to the address. Also 9600, 14.4k, 28.8k and 56k.
- Any page in green phosphor: add `?theme=2001`.
- Any page run faster than it was built to run: add `?clock=1.5`. At `?clock=3` its processor reaches 90 °C and shuts down to cool, with a `503` and a `Retry-After`. Try that again with two fresh pellets of dry ice in the site. Six will get you to 7.10 GHz at `?clock=3.5`, and you can watch the clock step down as the ice goes.
- While dry ice is holding the processor faster than dry air could, `/receipt?clock=3` gives you a signed record of it to keep: the speed, the temperature, the ice in the pot and the time. Anyone can check one with `ssh-keygen`, against [the key this site publishes](/.well-known/allowed-signers). Change one digit and the check fails. In a browser the receipt checks itself against the same key and lets you try: change a digit on the slip and it stops matching.

[![Best viewed with anything](/static/badges/anything.svg)](/all) [![Made with Rust nightly](/static/badges/rust.svg)](https://www.rust-lang.org) [![Agents welcome](/static/badges/agents.svg)](/llms.txt) [![curl friendly](/static/badges/curl.svg)](/index.txt)
