# The brass ring

For Fable, #1146. The four .txt files and words.json are the artwork and copy. examples.json shows the home JSON field in each state. The rest is for handoff and verification only.

## Place it once

Put the block where the skyline is in the visual home page, in the same reading order. Remove the later sentence beginning “In a browser a brass ring hangs”. Leave a blank line between this block and the surrounding text.

1. Drawing, flush left. Preserve internal spaces and line breaks. Each file has one terminating LF. Remove that final LF for the drawing string. No centering, indentation or line wrapping. Use a fenced code block in Markdown.
2. Caption from words.json immediately below the drawing, outside the fence.
3. One ordinary link on the next line, using the edition’s usual convention. Use “Pull the ring” when the ring is up and “Let go of the ring” when it is down. The link is the only instruction.

Leave the city a surprise. Show wire.txt until ring=1. With the ring down, use the existing bit reading to choose lit.txt, dark.txt or unknown.txt. A lit window is *, a dark one is o and an unresolved one is X. Use the existing bit solver for all histories. If it cannot supply a settled bit, use X and retain its own diagnosis, including any non-settling history. Do not change the bit to make the picture.

## The address holds it

Use the current home edition. Pull sets ring=1. Release removes ring. Preserve h and the other applicable page options in either direction. Keep the ring down when a home-page bit control changes h. No write, session or extra request. For example, releasing /index.txt?h=Rr&ring=1 returns /index.txt?h=Rr. Pull again and the same twelve dark windows come back.

## JSON

Add a top-level ring object beside the existing home data. The keys in examples.json are example requests. Return only the matching ring object under ring, alongside the rest of that page.

* pulled is a boolean. drawing is the exact ASCII string, with LF between lines, no trailing LF or markup. caption and label are the same words used in text.
* windowState and windows are null while the ring is up. The existing bit is still readable in its own place. When down, windowState is lit, dark or unknown. Derive it and the picture from the same bit reading.
* windows.rows and windows.columns are zero-based coordinates into drawing from the upper left. windows.cells[i][j] describes drawing.split("\n")[rows[i]][columns[j]]. Rows run from the high windows to the street. A null cell means there is no window there. Every actual window carries the full word lit, dark or unknown. The three floors have two, four and six windows.
* links.pull and links.release are home addresses in the requested edition. label names the active one. With the ring down, also supply links.lit, links.dark and links.unknown as three shareable views. These examples deliberately replace the switch history with Ss, Rr or no h, respectively, while retaining ring=1 and the other applicable options. The two ring links always keep the visitor’s history.

## Check

In this directory run `shasum -a 256 -c SHA256SUMS` and `python3 -B check.py`. These check the delivered files and examples. On integration, check the four home drawings in text, Markdown and JSON against the same files, including a dark release and re-pull and the existing non-settling bit case. Keep the page weight calculation on the final rendered bytes.
