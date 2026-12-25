+++
id = "wire"
title = "The Wire"
floor = "basement"
number = "B 02"
hanger = "Dial up available on request."
order = 2
blurb = "The network closet. Five gigabits, and the name on the door."
does = "Says what is known about the name on the door, and how this site is served."
updated = "2026-12-25"

[[doors]]
to = "vault"
label = "Further along the basement"

[[doors]]
to = "lobby"
label = "Back up to the lobby"

[[things]]
id = "the-handle"
name = "ZeroCool2u"
text = """
The name on his Hacker News account, opened in 2014, and on his GitHub account. Zero Cool is a
character in the 1995 film *Hackers*. When a messaging company publicly took apart a forensics
vendor in 2021, he filed the only review that mattered to him.
"""

[[things]]
id = "the-short-ones"
name = "three comments, complete"
text = """
Nothing was cut from any of these. They are the whole thing he wrote.
"""

[[sources]]
label = "Hacker News, on fibre coverage in France"
url = "https://news.ycombinator.com/item?id=49451560"
date = "2026-08-26"

[[sources]]
label = "Hacker News, on exploiting Cellebrite"
url = "https://news.ycombinator.com/item?id=26898207"
date = "2021-04-22"

[[sources]]
label = "Hacker News, on the HP Elite Slice"
url = "https://news.ycombinator.com/item?id=14829667"
date = "2017-07-22"

[[sources]]
label = "Hacker News, on understanding word vectors"
url = "https://news.ycombinator.com/item?id=16524692"
date = "2018-03-05"

[[sources]]
label = "Hacker News, on the Massgate server for World in Conflict"
url = "https://news.ycombinator.com/item?id=15984884"
date = "2017-12-22"
+++
The connection, and the thing it is measured against.

> I have 5 Gbps symmetric fiber in NYC with a Google Fi data only sim as a built-in failover to 5G on my router. It did require some specialized hardware, but it's truly a wonder coming from a kid that experienced dial up.
>
> [Hacker News, 26 August 2026](https://news.ycombinator.com/item?id=49451560)

There is a character called Zero Cool in a 1995 film about teenagers and a modem. Twenty-six years
later a security company
published a takedown of a forensics vendor, and he reviewed it in one sentence.

> The video made my inner child feel truly vindicated with my choice of username.
>
> [Hacker News, 22 April 2021](https://news.ycombinator.com/item?id=26898207)

Three complete comments, filed here because they are the shortest things he has ever published and
because each of them is a whole position. Combined length, twelve words. Combined cost to the
reader, none.

On a computer that promises to repair its own firmware every fifteen minutes, when asked what
happens if it is corrupted inside the window.

> gg no re
>
> [Hacker News, 22 July 2017](https://news.ycombinator.com/item?id=14829667)

On being asked what it is like to be a software developer in North Korea, because his employer
blocked a code hosting site.

> The cabbage is subpar.
>
> [Hacker News, 5 March 2018](https://news.ycombinator.com/item?id=16524692)

On somebody wondering how anyone remembers all of it.

> Your linter remembers for you.
>
> [Hacker News, 22 December 2017](https://news.ycombinator.com/item?id=15984884)

## Dial up

This page can be served at the speed he grew up on. Add `?baud=56k` to any address in the building, or `28.8k`, or `14.4k`, or `2400` if there is something else to be getting on with. It works in a browser and it works with `curl -N`. Nothing here is simulated. The server is holding the bytes back by hand, which is the only honest way to do it. Go and make a cup of tea. [Not here, obviously](/teapot).

- [This page at 56k](/wire?baud=56k)
- [This page at 14.4k](/wire?baud=14.4k)
- [The lobby at 2400 baud](/?baud=2400)

## The 2001 edition

For a short while around the turn of the century, everyday interfaces looked like the controls of an alien submarine. This building can be read that way: [switch to the 2001 edition](/wire?theme=2001). It follows a visitor from room to room until they ask to come back, it needs no script, and it remembers nothing.

## Colophon

{{live:colophon}}

**He has five gigabits and still remembers dial up. What was your first connection?**
