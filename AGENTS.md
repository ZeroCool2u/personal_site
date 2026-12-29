# Working on this repository

This is Theo Linnemann's personal site. It is small, it is his, and it is meant to be a
pleasure for two kinds of visitor: people, and programs that read the web. If you are an
agent about to change something here, read this first. `README.md` says how the site
works; this file says how to work on it.

## Whose it is

- **The site speaks as Theo, in the first person.** Never write about him in the third
  person, and never publish words in his name that he has not confirmed. A paragraph you
  draft for him starts with `[THEO]` (or `[THEO: a note to him]`) in `content/`. The site
  shows it as not confirmed and lists it at `/todo`, and the build refuses `draft = false`
  while any are left. Only he removes that marker.
- **He steers.** Show a small thing and ask. Do not build a large thing unprompted, and do
  not reopen a decision he has made.
- **Translate, don't transcribe.** Nothing about him is reproduced on the site: no
  quotations from his posts, no photographs, no personal facts beyond what his own text
  says. If something about him suggests a feature, turn it into how the site *behaves*.
  Dry ice became fog you can pour. If an idea is literally the thing that inspired it, it
  is not there yet.
- **Other people are not on the site.** No names, and nothing about his family.
- **This repository is public, and so is every page's source** (`/<page>.src`). Nothing
  private goes into a file, a comment, a commit message or a `[THEO: ...]` note. Research
  about him is kept outside this repository and stays there.

## Who does what

These are the owner's assignments, not suggestions.

- **How anything looks is led by the ChatGPT agent.** Others build plumbing and put its
  files in unchanged. If you are not that agent and a change needs a visual decision, ask
  for one; do not improvise it. That covers what a reader of text is shown as well: the
  plain-text edition is designed, and the drawings in it are that agent's.
- **The language model in `llm/` is the work of the ChatGPT and Gemini agents and nobody
  else.** That covers its data, training, architecture, weights, receiver and voice, and
  any analysis of its audio: how the voice sounds, and why, is theirs to measure and to
  judge. **No Claude model, of any version, may modify anything in `llm/` or do any of
  that work.** A Claude model may copy a delivery from its authors into `llm/` unchanged and
  wire a page around it, and that is all. `scripts/llm_guard.sh` fails the build if
  `llm/` differs from the manifest its authors delivered.
- Anything any agent ships should be checkable without trusting that agent: a manifest, a
  test, a command a reader can run.

## The rules of the code

- Rust, nightly (`rust-toolchain.toml`). The server is Rust compiled to WebAssembly on a
  Cloudflare Worker; the pieces that run in the browser are Rust compiled to WebAssembly
  or small hand-written modules with no dependencies.
- **Tests run under cargo-nextest:** `cargo nextest run -p press -p core -p fog`.
- **Clippy is pedantic and clean**, set once in the workspace `Cargo.toml`. Run
  `cargo clippy --workspace --exclude site --all-targets` and
  `cargo clippy -p site --target wasm32-unknown-unknown`. Fix what it finds. Where a lint
  really does not apply, allow it at that one place with `reason = "..."`.
- `cargo fmt` before committing. `rust-analyzer` and `rust-src` are in the toolchain file;
  use the language server.
- Go to the source for technical details: the provider's own documentation, the crate's
  own code. Install tools and agent skills only from first parties.

## Where things are

| Path | What it is |
| --- | --- |
| `content/` | Every word a visitor reads. Pages are Markdown with a few settings on top; `site.toml` holds the switches (`draft`, `guestbook`, `presence`, `sound`). |
| `crates/press` | Build-time: reads `content/`, checks it (links, voice, the draft rule), renders it, writes the SQLite file. |
| `crates/core` | Everything that is not I/O: the four renderings, content negotiation, MCP, the latch, the fog's arithmetic, the record of cold spells, the route, the roofs, presence and planes, the clock. Plain Rust, fully tested. |
| `crates/site` | The Worker: routing, D1, headers, and the room (one Durable Object holding every open window's WebSocket). |
| `crates/fog` | The dry-ice fog: a heavy-gas simulation for the browser. Its look belongs to its author. |
| `crates/core/src/ring/` | The brass ring for a reader of text: four drawings and their words, their designer's, copied in unchanged with the manifest they came with. `ring.rs` beside it only chooses which drawing a reader is owed; a test checks the files against the manifest and the JSON against the designer's own examples. |
| `crates/site/web`, `crates/fog/web` | Browser modules: `live.js` is the wire for presence and planes; `look.js`, `spells.js`, `planet.js`, `race.js`, `sound.js`, `fog.js`, `soap.js`, `receipt.js` are their designer's and go in unchanged. |
| `llm/` | The Relay: a small language model and its receiver. See above before touching it. `llm/relay_core/` is its authors' Rust engine, with its own manifest; the site depends on it by path so that a program can ask the same model (`POST /relay`), and edits nothing in it. |
| `scripts/build-rust.sh` | Builds everything and stages the browser files under `public/` (those copies are not in git). |

Markers in a page's Markdown are filled in when it is served: `{{live:lamp}}`,
`{{live:latch}}`, `{{live:fog}}`, `{{live:relay}}`, and a few facts such as
`{{live:rustc}}`. `{{list:log}}` expands a list at build time. `{{live:relay}}` means
two things: on the home page it is the small receiver (a question box; its mount is
`scripts/relay_home/mount.html`, its authors' own), and anywhere else the whole one.

## Things that must stay true

The site makes claims about itself, and the colophon carries commands that check them.
If you change behaviour, keep the claim true or change the claim in the same commit.

- **Every page comes in four renderings** (HTML, Markdown, plain text, JSON), by `Accept`
  header or suffix, plus its source at `.src`. A new page or feature works in all of them,
  and says something useful to a reader who cannot run JavaScript.
- **Every page states its own weight, exactly.** The tests count the bytes.
- **Agents are first-class visitors.** `llms.txt`, `/mcp`, the SQLite file and plain HTTP
  give a program everything a browser gets. A new feature gets a way in for programs too
  (`/here` and `POST /plane` are the pattern).
- **A program can find the MCP server before it connects.** `/.well-known/ai-catalog.json`
  (AI Catalog 0.9) points to `/mcp/server-card` (Server Card schema v1). Both are built in
  `crates/core/src/mcp.rs` from the same values `server/discover` and `initialize` answer
  with, and a test holds them to it: change who the server says it is in one place only.
- **`llms.txt` is the short map.** One line for each thing, with its address, its headers and
  its command exactly; the essays stay on the pages it links to. Its numbers are worked out
  from the constants the site runs on, never typed in. The ladder is one line in its first
  list. If it grows past the colophon again, it has stopped being the short map.
- **A text edition opens with what a program can do.** On the home page the line that a
  ladder goes up sits under the lamp, near the top.
- **The ring on the wire can be pulled by a reader of text.** Where the wire hangs, the
  text, Markdown and JSON editions of the home page show a ring on a wire and one link.
  `?ring=1` is the ring pulled: a small city under glass, whose twelve windows show the
  page's one bit as its history in `?h=` has it (lit, dark, or unknown). Nothing is stored;
  the address is the whole state, and can be handed to somebody. The ring stays down while
  the lamp's switches are worked, and letting go keeps the history. The city is not
  described anywhere a reader sees before pulling: it is found by pulling. The picture never
  decides the bit; the bit decides the picture.
- **Reading changes nothing.** Anything that changes state is a `POST`, refuses requests
  sent from other sites, and is rate limited. Three tallies of reading itself are the only
  exceptions: a page's count of requests; while there is dry ice, the fastest speed a page
  has been served at during the cold spell under way; and how many readers have asked for
  the way to the duck.
- **No third parties.** No external scripts, fonts, analytics or requests. The content
  security policy is strict; widen it only as far as a feature needs.
- **Quiet by default.** Sound waits for the reader to ask. Motion respects
  `prefers-reduced-motion`. Nothing is kept about a visitor: no names, no addresses, no
  cookies. Presence shows positions on a page and nothing else.
- **Accessibility is not optional.** Lighthouse's accessibility score is 100 on every page;
  keep it there, and fix what it lists even when the score does not move.
- **Audio is never committed.** Recordings are staged from disk at build time
  (`LLM_AUDIO_DIR`); `.gitignore` covers the formats. Do not `git add -f` around it.
- **Nothing heavy loads until a visitor asks for it.** The home page fetches the
  receiver's small entry and nothing else; the language model arrives with the first
  question. A speech model, when one is released, is staged the same way as the audio
  (`LLM_SPEECH_DIR`: its own folder and manifest, outside git, one file at most 25 MiB)
  and is downloaded only by a visitor who chooses it, after being told its size.
- **A question put to the Relay is made ready by its authors' function and no other**
  (`relay_core::submitted_question`). Trimming or cutting it first gives a different
  question from the one a browser would ask, and a different answer.
- **A cold spell leaves one line, and the line is a record.** A spell runs from a pellet
  going into a dry pot until the last pellet in it has gone (`site_core::spells`, table
  `spells`). Its line holds times, a count of pellets, grams and a speed, stored as they
  were on the day, and never anything about a visitor: not who dropped a pellet, not who
  read a page, not how many readers there were. The list on `/fog` is bounded; the count of
  spells it states never is.
- **The race is arithmetic, and its lanes are a replay.** `/race` weighs a page's
  plain-text edition as it is and optimised, without counting either as a reading, and
  gives the times a modem would have taken. In a browser `race.js` asks once for the
  numbers with the two editions they are of (`/race.json` with `lanes=1`) and plays those,
  so what is played is what was weighed. It never uses `?baud=`: a page sent by modem is not
  weighed, so the two would be the same. The stated margin is the difference between the
  two stated times.
- **`/route` shows a connection and keeps nothing.** It reads five things Cloudflare says
  about the request (data centre, HTTP version, TLS version, cipher, and the round trip it
  measures on the connection) and times two calls. Never add what Cloudflare says about the
  reader (address, network, city, country), and never store any of it.
- **A pulled plug is real.** `?without=database`, `room` or `both` on a GET of one of the
  pages in `hops::PLUGGABLE` means nothing in that response asks what is unplugged:
  check `v.plugs` before any call to the database or the room on those pages, and say in the
  page's own words what it cannot tell. Other pages ignore the word. A plug changes nothing
  for anybody else and nothing is stored.
- **A receipt is never signed from memory.** The dry ice is read from the database at the
  moment of signing, and if it cannot be read there is no receipt. The signing key is a
  secret (`RECEIPT_KEY`); the draft's and the real site's are different keys.
- **The roofs explain nothing.** `/roof/N` is a roof for every N, and what can be done up
  there is found out by doing it. The rules are written in one place, the top of
  `crates/core/src/roof.rs`, and nowhere a visitor reads: not on a roof, not in the colophon,
  not in `llms.txt` (which has one line: there is a ladder). A sentence on a roof may say what
  happened and never why. A test holds the roof's own sentences to that.
- **A thing on the roofs is the thing itself.** Each is known by the roof it began on and is
  in exactly one place: lying on a roof, or in one hand. Every step that moves one
  (`crates/site/src/roofs.rs`) is one transaction, and begins by letting go of whatever
  stopped carriers still hold. A step that has to read before it can decide (a run, a blow)
  then names what it decided on in every statement it writes: the ticket, the very roof, the
  very thing. If any of that changed in between, the statement does nothing and the reader
  is told their hands are empty. Keep it so. Two readers reaching for one thing cannot both
  get it, a thing put down is never in two places, and the record's own index refuses a
  ticket that would hold two. Nothing moves by itself and nothing is tidied away. A
  landmark's thing is part of its roof.
- **A thing lying off its own roof says which roof it began on**, and on roof 1 it hangs.
  That number is how far somebody carried it, and it is the only thing the roofs say about
  anybody. What hangs on roof 1 stays: to hang a thing is to give it to the roof, so nobody
  can undo a stranger's walk. The hooks are a record: the few that came furthest first, then
  the latest. The hourly limit on steps counts only steps that changed something, so a request
  that changes nothing cannot shut the roofs for everybody else.
- **The roofs keep things, not people.** The record has a line per displaced thing: its roof,
  the ticket of the hand it is in, when it last moved, whether it is dented, and what kind of
  thing it was when it was first touched. That last is why the tables and `roof::kind` can
  still change: a thing nobody has touched is whatever its roof would begin with today, and
  a thing somebody has carried stays what it was. Do not remove a kind that a line may name;
  if one must go, a line that names it falls back to what its roof begins with. A ticket is a
    random number that rides in the address. Never store who took what, an address, or a count
  of anybody, and never show how many have been up there. Nothing can be written on a roof:
  the things are a closed list, so there is nothing to moderate.
- **A carpet is only a kindness.** Past a wide gap anybody can pin the carpet down across it
  (`POST /roof/N/stamp`): no ticket, no hand, no cost, nothing gained. It carries the next dry
  run over, once, and rolls up behind that runner, who is told so. A run with ice clears the
  gap by itself and leaves the carpet for somebody who needs it. Do not make a carpet
  permanent, and do not reward pinning one: with either, the first person to cross a gap would
  be the last who could be kind there. What stays is the lip's sole prints: the record counts
  how many times a carpet has been pinned across each gap (`roof_carpets.times`) and shows at
  most twelve (`roof::PRINTS`), as prints and as two bands of words, never as a figure of how
  busy the roofs are. That count is the one exception to the rule above.
- **A roof can have nothing on it.** A landmark row with no thing is a roof where nothing
  began: nothing to take, nothing to poke, and it is not a stripped roof. What strangers
  leave there lies there like anywhere else.
- **A wave carries nothing.** A window on the roofs can wave, and the other windows on the
  roofs are told that somebody did (`live:wave`, `live:waved`): not who, not from which roof,
  no text, nothing kept. Do not give it a payload.
- **A window on the roofs is told when something lying on a roof has changed**: which roofs,
  and nothing else (`live:roof`). Not what was done and nothing about who. A thing in a hand
  is on no roof, so carrying one past tells nobody anything.
- **There are two ways up and neither says where it goes.** The ladder on the wire is where
  the owner put the wire. The small ladder beside the greeting on the home page is its
  designer's answer to a visitor who never scrolls that far. Neither carries a word about what
  is up there, and the menu does not name the roofs: whether it should is the owner's call.
- **Reading a roof changes nothing**, like reading anything else here. A thing in hand is on
  the roof its carrier last stepped to; a reader who carries something crosses with a POST
  (`/roof/N/cross`, `/roof/N/back`), and that is what moves it. A reader who arrives by a
  link or a typed address has not brought it, and the page says where it still is.
- **The roof's words are their author's.** `crates/core/src/roof/*.tsv` (the things, the
  districts, the landmarks, what a stripped roof has, and the roof's own sentences) are
  written by the Gemini agent and copied in unchanged. Ask for a change; do not reword a
  cell. How the roofs look is the ChatGPT agent's, like everything else that is drawn.
- There are a few things on the site for a curious program to find. Keep them working,
  and do not explain them in anything a visitor reads, with one exception: a reader who
  asks (`/duck?stuck`) is given the whole way, without fuss.

## Building, checking, deploying

```sh
cargo nextest run -p press -p core -p fog
cargo run -p press --features export -- check content   # is the content sound
cargo run -p press --features export -- todo content    # what waits for its author
./scripts/build-rust.sh                                  # everything, staged under public/
WORKER_NAME=corner npx cf deploy --secrets-file .secrets.env   # a draft, beside the real site
```

- **Only ever deploy the draft** (`WORKER_NAME=corner`). Production, DNS and
  `draft = false` are the owner's to do or to ask for, each time.
- **Build a draft with `EDITION_ORIGIN` set to the address it is served from**
  (`EDITION_ORIGIN=https://… ./scripts/build-rust.sh`). The offline copy and the commands it
  carries then name that address. Without it they name the real site, which until the
  draft is published is still the old one, and a reader who runs them is checking that.
- **Do not merge to `master`.** `master` deploys the old site's `public/` directory to
  the live domain; merging this branch would replace it.
- **What the old site proves to Google, this one proves too.** The site this one replaces
  shows Search Console that it is its author's in two ways: a tag in the home page's head
  and a file at the root. The domain has no DNS record that does the same, so on the day of
  the cutover those two are the whole proof. Both are carried over as settings in
  `content/site.toml` (`google_verification`, `google_verification_file`), and a test fails
  if the tag goes missing. Its five older icon addresses (`/favicon-16x16.png`,
  `/favicon-32x32.png`, the two `/android-chrome-*.png` and `/site.webmanifest`) are kept
  alive too, with this site's artwork, their designer's, for whoever put the old site on a
  home screen. Nothing else the old site serves is kept: its stylesheets, scripts, fonts
  and pictures answer "not found" here, by design.
- The owner keeps a private check outside this repository that must pass before any
  deploy. If you do not have it, do not deploy.
- `.secrets.env` is never committed, printed or copied.
- After a deploy the old version can answer for up to half a minute. Wait before testing.
- **A file in `public/` is served only if `cloudflare.config.ts` names it.** The Worker
  answers every address first (`runWorkerFirst`), so a new stored file that is not listed
  there is uploaded and then answers "not found". Check the address after deploying.
- Test against the real thing: the stated page weights, the four renderings, the MCP
  endpoint, and a browser that is actually drawing frames. A hidden or background browser
  pane reports itself visible and still delivers almost no animation frames, so anything
  animated looks frozen there. Count the frames before believing it.

## Commits

Write the message for someone reading the history later: what changed for a visitor or a
maintainer, and why, in plain sentences. No attribution lines, no tool or model names, no
co-author trailers. One change per commit where that is practical.

## What is not done

- The site is a draft and its author has not accepted it.
- A real iPhone has been tried once, by the owner, in Safari and in Chrome. The Relay made
  no sound there until the receiver asked the phone for media playback; after that he heard
  it with no change to his phone's settings. He reported nothing else wrong, and nothing
  else was checked systematically. Everything else about phones still rests on Playwright's
  WebKit build under an iPhone profile, which is the same engine and not the same thing.
  Sound can only ever be confirmed by a person listening on the device.
- **The roofs before they are public.** The record of things on the draft holds what tests
  and the agents' own visits left; decide what of it stays.

- The log is empty; its entries are the author's to write.
- The page at `/route` is a plain list in the site's own type. How it should look is its
  designer's to decide.
- The Relay's model, voice and engine are still being worked on by their authors.
- Speech has been checked with recorded clips and a simulated microphone, never with a
  real one, and its accuracy was measured on clean recordings only.
- A check that counts windows or throws planes assumes nobody else has the draft open.
  When somebody does, it fails for that reason and its planes land in their windows.
