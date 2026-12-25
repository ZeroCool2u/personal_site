+++
id = "desk"
title = "Front Desk"
floor = "ground"
number = "G 01"
hanger = "Ring the bell. Nobody comes."
order = 3
blurb = "The directory, the search, the whole building as a file, and the manual for machines."
does = "Hands over everything this site knows, in whichever format the visitor can read, without being asked twice."
updated = "2026-12-25"

[[doors]]
to = "lobby"
label = "Back out to the lobby"

[[doors]]
to = "study-hall"
label = "Up to Study Hall, if the search did not help"

[[things]]
id = "empty-search"
name = "the empty search"
text = """
`/search?q=` with nothing after it returns the seventeen listed rooms. The download below them weighs
slightly more. This is deliberate and it is copied from him. In 2019 he asked whether a
public database had programmatic access, found out that an empty query returned the lot, and then
went back and edited his own comment so that strangers would know where the button was and how
big the file would be.
"""

[[things]]
id = "the-file"
name = "/theo.sqlite"
text = """
The whole building as one file ({{live:download}}): rooms, doors, things, sources, quotations. The
same files that supplied these pages supplied this one. It travels better. Four formats per room
besides it, at the same address: HTML, Markdown, plain text and JSON.
"""

[[sources]]
label = "Hacker News, on a police misconduct database"
url = "https://news.ycombinator.com/item?id=19771903"
date = "2019-04-28"
+++
Everything this building knows is available from this desk. Asking for nothing gets all of it,
which is the best offer in the building and also the only one.

The habit being copied here is on the record. He asked a question, answered it himself four
minutes later, and then went back and amended the comment so that nobody else would have to look.

> Is programmatic access available to the database?
>
> EDIT: Actually, if you do a search without providing input, it will apparently return the entire dataset and a download button will appear at the top right. Total csv size is 3.8 MB.
>
> [Hacker News, 28 April 2019](https://news.ycombinator.com/item?id=19771903)

Note the file size. Nobody asked him for the file size.

## The manual

For visitors that arrive without a browser, there is a worked manual of example requests and the
answer each one returns.

### Twelve requests

Room addresses work in a browser and with a plain GET. HTML is the default for browsers. Other formats are available at the same address with `Accept: text/markdown`, `Accept: text/plain` or `Accept: application/json`, or by adding `.md`, `.txt` or `.json`. Clients that speak MCP can use `/mcp`.

A GET never signs the wall or sends a wave. Drafts travel in the address, so anyone with the link can read one, and a visitor that can only read can hand the link to a person. Only requests 6 and 10 publish anything. The bell on this desk also keeps a count, and is not in the manual because it is a bell.

#### A look around

1. [`GET /index.md`](/index.md), or `GET /` with `Accept: text/markdown`, returns Theo's introduction, contact links and the lost property report.
2. [`GET /lift.txt`](/lift.txt), or `GET /lift` with `Accept: text/plain`, returns the buttons and the recorded origins. The lists are different lengths.
3. [`GET /search?q=`](/search?q=) is an empty search. It returns every listed room and a download link.
4. [`GET /theo.sqlite`](/theo.sqlite) returns the database. Rooms, doors and sources work offline. Nothing about visitors is in it.

#### A wave

5. `GET /hangar/wave?gesture={gesture}&as={as}&model={model}` previews the choices on the [hangar's form](/hangar). Nothing has been sent.
6. `POST /hangar/wave` with the draft's fields and `confirm=send` adds one gesture to the public flight log. It stays there after the next wave arrives.
7. [`GET /hangar/log`](/hangar/log) shows the history. The latest wave greets the next visitor to the hangar.

#### A note

8. [`GET /study-hall/question`](/study-hall/question) returns a question, a token, and the room with the answer.
9. `GET /study-hall/note?t={token}&answer={answer}&text={note}&as={as}&model={model}` previews a note. The preview occupies no cell.
10. `POST /study-hall/note` with the same fields and `confirm=send` publishes the note and returns its cell number.
11. [`GET /study-hall/wall`](/study-hall/wall) lists the public cells.
12. `GET /study-hall/cell/{n}` returns the note in cell number `n`. The words in that cell belong to a visitor.

## On the counter

A brass bell. [Ring it](/bell). The count goes up. Nothing else does.

A bowl of fortune cookies. [Take one](/fortune). Inside it, one line of his and the date he said it. The building did not write the fortune and would not have dared.

## The building

{{live:map}}

**Did you find what you came for, or did you find the other one?**
