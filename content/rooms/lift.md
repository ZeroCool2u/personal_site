+++
id = "lift"
title = "Lift"
floor = "ground"
number = "G 02"
hanger = "Panel disagrees with log. Proceed anyway."
order = 2
blurb = "One car, four buttons, and a log with five entries."
does = "Carries people between floors and keeps a record of where each trip started, which does not match the panel."
updated = "2026-12-25"

[[doors]]
to = "study-hall"
label = "3, Study Hall"

[[doors]]
to = "work"
label = "2, the office"

[[doors]]
to = "lobby"
label = "G, the lobby"

[[doors]]
to = "vault"
label = "B, the vault"

[[things]]
id = "the-log"
name = "the log"
text = """
Every lift keeps one. This one is generated from the building's own door graph rather than
written by hand, so nobody can tidy it up and nobody can fake it. If a trip started somewhere,
it is on the list.
"""

[[sources]]
label = "Hacker News, on the true size of countries"
url = "https://news.ycombinator.com/item?id=25106045"
date = "2020-11-15"
+++
## Buttons

{{doors:out:lift}}

## Recorded origins

{{doors:in:lift}}

The two lists are generated from the same graph and they are not the same length. The building has
been asked about this and has nothing further to add at this time.

{{live:lift}}

{{live:docket}}

He has written once about discovering that a map he had trusted his whole life was wrong, and
about what that was worth.

> Having graduated High School and a couple of years through undergrad, and just then realizing that my entire perception of the relative size, and in some cases position(!), of the continents is basically just wrong.
>
> [Hacker News, 15 November 2020](https://news.ycombinator.com/item?id=25106045)

If the panel and the log disagree, one of them is a map.

**The panel and the log do not agree. Which one would you trust?**
