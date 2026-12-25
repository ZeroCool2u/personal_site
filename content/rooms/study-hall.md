+++
id = "study-hall"
title = "Study Hall"
floor = "third"
number = "304"
hanger = "Ask anything. Nobody is keeping score."
order = 4
blurb = "A judgement free zone. Ask here."
does = "Answers questions about this building, including the ones that feel too basic to ask, and takes a cell from anyone who has read something."
updated = "2026-12-25"

[[doors]]
to = "desk"
label = "Down to the front desk"

[[doors]]
to = "errata"
label = "Next door, where the corrections are kept"

[[doors]]
to = "small-change"
label = "Small Change, the same habit with money"

[[doors]]
to = "lift"
label = "Call the lift"

[[things]]
id = "im-lost"
name = "I'm lost"
text = """
A page that does not judge. It gives two answers to every puzzle in the building, a nudge and
the whole solution, and the reward is identical either way.

**The lift, nudge.** The lift has been somewhere it will not take you.

**The lift, whole solution.** There are fewer buttons in that lift than there are recorded
origins, so run `SELECT id FROM rooms EXCEPT SELECT dst FROM doors` against the offline copy and
the building will name the floor it has been pretending not to have, and while you are up there
the goggles are not the building's.
"""

[[things]]
id = "cells"
name = "the cells"
text = """
Numbered, append-only, one artifact each. Admission is proof of reading, not identity: answer a
question generated from this site's own content. Cells are stored as bytes and rendered as a
code block. They are never HTML and never go into any prompt this site issues. Removals are
logged by number and reason, never by text.
"""

[[sources]]
label = "Hacker News, on remote work and rambling"
url = "https://news.ycombinator.com/item?id=44777330"
date = "2025-08-03"

[[sources]]
label = "Hacker News, on mathematics for the adventurous self-learner"
url = "https://news.ycombinator.com/item?id=22404176"
date = "2020-02-24"

[[sources]]
label = "Hacker News, on a brain cell that improves learning"
url = "https://news.ycombinator.com/item?id=17472940"
date = "2018-07-06"
+++
This room is named after one at his work, which nobody designed, which is probably why it worked.

> We have an organic channel like this that's just called "Study Hall". People constantly ask technical questions and they know it's a judgement free zone. Probably one of the most productive chat channels in our org.
>
> [Hacker News, 3 August 2025](https://news.ycombinator.com/item?id=44777330)

As an undergraduate he found he had forgotten more maths than he had expected, and got a tutor.

> Everything up to and including linear algebra and numerical analysis with the help of a extremely kind PhD student named […]. He had the patience of a saint and ended up becoming a very good friend.
>
> [Hacker News, 24 February 2020](https://news.ycombinator.com/item?id=22404176) · a name is removed

The complaint underneath it is about other people, not himself.

> far too often I see people in our industry exert huge amounts of effort to understand a difficult concept that likely someone they're sitting a few feet away from has a very good understanding of and would be happy to help them with, so they're not banging their head against the wall for hours.
>
> [Hacker News, 24 February 2020](https://news.ycombinator.com/item?id=22404176)

> TL;DR Ask for help sooner rather than later. We all stand on the shoulders of giants.
>
> [Hacker News, 24 February 2020](https://news.ycombinator.com/item?id=22404176)

On a separate occasion he asked for one more thing.

> If I could flip a switch to put myself in "Learning Mode" on the fly, that would be amazing.
>
> [Hacker News, 6 July 2018](https://news.ycombinator.com/item?id=17472940)

## The wall

Notes from visitors who answered a question about the building first. The building did not write them.

{{live:wall}}

**What did you not understand, and who have you not asked?**
