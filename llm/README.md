# The Relay · two-voice preview

This draft uses the existing twelve-prompt, quarter-feedback seed 0 decoder with a 121-row selector. The retained weights are unchanged. This is a row projection, pending a retrained candidate. Keep the preview off production until both authors sign off.

## Where it goes

Use `{{live:relay}}` on a line by itself after the welcome and before the lamp on home. Mount one instance per page, outside any other form. The home snippet follows.

```html
<div class="relay-slot"><div data-relay="home"><a href="/relay">The Relay</a> needs JavaScript to answer.</div></div>
<script type="module" src="/llm/receiver/mount.js"></script>
```

For **on-device speech first**, generate this snippet with `notes/visuals/home/speech_mount.py` and the validated speech folder. The helper binds one `data-speech` attribute to the exact two public paths, sizes and SHA-256 digests. Without the attribute, Speak offers the browser route if available. Append the matching `slot.css` to the existing site CSS. It reserves 202 px, or 266 px in columns at most 455 px wide.

Keep the navigation entry and existing full mount on `/relay`. Its dial, explanations, Free mode, scores and inspector stay there. The compact receiver links to it.

```html
<div class="relay-slot"><div data-relay>Switch on JavaScript to use the receiver.</div></div>
<script type="module" src="/llm/receiver/mount.js"></script>
```


Serve the files under `receiver/` unchanged at `/llm/receiver/`. The optional outer relay-slot reserves the first paint when paired with the shared shell CSS. The standalone preview at `/llm/index.html` or `/llm/receiver/index.html` runs the same receiver with the default states. Use HTTPS or localhost for Web Crypto, ES modules and fetch. Serve JS and MJS as JavaScript, CSS as text/css, JSON as application/json, TLM2 as application/octet-stream and M4A as audio/mp4. Allow same-origin scripts, styles and fetch. The embedded receiver uses a shadow root with an external stylesheet. Its waveform and dial update inline style properties. The standalone preview has extra inline page styling. Keep the version together and revalidate changing filenames. A stale clip or weight fails its browser hash check.

## Deployment

From this export directory, check both manifests.

```sh
shasum -a 256 -c MANIFEST.sha256
(cd audio && shasum -a 256 -c MANIFEST.sha256)
```

1. Copy the 28 files in the root manifest, including the hidden `.gitignore`, plus the manifest itself into the site's guarded `llm/`. This README may travel with it. The site's current guard passes on this copy.
2. Keep the entire `audio/` folder outside that working tree. Stage all 122 M4A files (121 `theboard_*.m4a` recordings plus `reeds-82cd6e09c538.m4a` for Free) directly from disk as deploy-time assets at **`/llm/audio/`**. Do not put them in Git. The two manifest files and ignore file in that folder are local upload checks. Existing site audio ignore patterns omit M4A. If staging in a public directory on disk, ignore that directory first. Upload the files unmodified.
3. Stage Neon's separate validated speech bundle and notice at `/llm/speech/` outside Git. Verify its own MANIFEST.sha256 first. The generator accepts one content-hashed Wasm engine and one content-hashed MST1 with at least twelve hex digits of each digest in the filename. Serve as application/wasm and application/octet-stream respectively, with immutable caching. Keep the worker and worklet JS beside the other receiver scripts, revalidating. No CSP change or cross-origin isolation needed. English [Moonshine Tiny](https://huggingface.co/moonshine-ai/moonshine-tiny/tree/390624ed33d594443aa4aa221f5b9f283b545b5a) is MIT, by Moonshine AI. Retain its notice with the weights. The speech pair has a separate release and is outside the code and audio manifests.

The reeds file is an instrument, separate from the spoken answers. Its digest is pinned in receiver/reeds.js and the instrument field of audio/manifest.json. The audio manifest joins zero-based selector IDs to original WAV names, signed meanings, M4A filenames, frame counts and digests. It binds to the signed consensus file by SHA-256. Channel 001 is ID 0. The UI uses the same order, hashes and meanings in `receiver/utterances.json`. It never fetches the full audio manifest.

## State

Both receivers read four states at Send. When a page has no local lamp, pass through its actual latch state if known, or keep it unknown. Explicit attributes on the mount take precedence. Update them when the corresponding state changes, or omit them to use the page.

| Mount attribute | Accepted values | Default source |
| --- | --- | --- |
| `data-lamp` | `x`, `off`, `on` | Lamp in .lamp-line or .latch, unknown if absent |
| `data-fog` | `clear`, `low`, `heavy` | Current .fog pellet ages in ms, one 10 g pellet per entry, radius decays over 20 minutes. Heavy from 10 g remaining |
| `data-soap` | `off`, `on` | Current More soap or Soapy dose count on the mist button. Clear air forces off |
| `data-clock` | `stock`, `warm`, `hot` | Body --clock, stock through 1×, warm above 1×, hot at 2.5× |

For a custom shell, import `mountRelay` from `/llm/receiver/relay.js` instead of loading mount.js. Pass a synchronous `readState` callback. The resolved return value is an optional teardown function for a page that unmounts the receiver.

```js
const dispose = await mountRelay(element, {
  readState: () => ({lamp:'x', fog:'clear', soap:'off', clock:'stock'})
});
```

## A question on home

Typing, clicking in the question box and focusing Speak do no network work. Send or Enter starts the audio context in the initiating gesture. It loads the local language model and reply metadata in parallel. Empty Send asks the placeholder question. The best of five choices plays aloud with its caption. Next plays another choice. Stop cancels and Play replays. Typing a new question also cancels a pending answer. The input gets no focus on page load. The header Sound switch continues to govern site effects alone.

Speak loads the speech controls on demand. With a supported and configured local engine, the visitor sees the combined size of the two binaries in decimal MB, rounded up to the next tenth. **Load speech** starts their download and checksum verification in a same-origin module worker. **Start mic** is a separate gesture. The local engine listens for one English question, then ends on silence, Done or a 12-second cap. It releases the microphone before transcription. A final, nonempty transcript fills the question box and triggers Send. Escape, Cancel, editing the question or hiding the tab cancels the session. Reduced motion suppresses the level meter and playback tracking.

Browser is an optional fallback for a visitor declining a download, a missing or incompatible model, or a failed load. The page prefers an installed local English recognizer where the browser can enforce that mode. A stalled capability probe expires in 1.5 seconds. No language pack is installed. For every use of a recognizer that might send audio away, the page first says “Your browser may send your voice to its speech service. Speak once. The reply plays aloud.” Only **Use browser mic** starts that one request. No previous audio is passed to the fallback. Interim text never triggers a reply. A final browser result waits for the end of the speech session. A denied mic or unsupported service leaves typing usable.

Typed prompts and transcripts stay in the tab. Playback requests a recording by filename. It sends no question text, form data or recording of the visitor to this site. Physical microphones and iPhone Safari are unverified.


## What a visitor downloads

| Step | Bytes | Independent gzip estimate |
| --- | ---: | ---: |
| Home arrival, four JS modules and a stylesheet | 24,960 | 9,846 |
| Home first answer, additional modules and metadata | 139,660 | 54,866 |
| Home Speak, controls and browser adapter | 16,873 | 5,357 |
| Configured local option, additional mic and client code | 10,346 | 3,827 |
| Worker and worklet JS on local use | 4,446 | 1,841 |
| Full /relay arrival, dial and all 121 waveforms | 164,504 | 64,611 |
| Language model on first Send, final speech, sample or Free | 610,164 | 579,447 |
| Play one recording | 29,479 to 115,866 | Already AAC |
| First Free playback | 721,438 | One shared AAC instrument |
| Complete bank on disk, just the M4A files | 7,654,262 | Never fetched as a group |

The separately staged speech pair is additional only after explicit approval. The root code manifest covers 831,347 bytes, including the two preview documents and the ignore file. Actual transfer depends on host compression and caching.

## Full receiver and limits

Recorded scores exactly 121 choices. The dial, Send and Next signal share that order. Percentages use the new 121-way denominator. The old channel numbers after 024 have changed. Match an old file by name or by the zero-based source_id in the local audio manifest. Stage into an empty audio directory and invalidate stale audio and receiver assets together. No removed files belong in the deployed directory.

Free samples words locally. Its first playback loads one verified stereo AAC instrument, the draft's 32 body sounds and 16 releases cut from 26 original WAVs. The receiver joins, pitches and times the sounds while lighting up the caption. It keeps about 17.4 MB of decoded audio in memory at 48 kHz. Captions convey meaning. The sound is abstract.

The receiver starts silent. The first Send, including Enter in the question field, opens audio in the same gesture before fetching the model. Its answer plays as soon as it is ready. Every subsequent reply plays too, including sample questions, a new answer from Free or Recorded, Next signal and a recording chosen inside the receiver. The site's separate Sound switch controls page effects only.

The tuning dial and its plus and minus keys browse silently. Play starts or replays the selected line. Stop, changing channels and leaving the tab cancel playback. If the browser blocks audio, the reply stays visible with a Play retry. Reduced motion suppresses tracking and highlights. Typed questions stay in the tab. Playing a recording requests its filename from the host. Free requests the same asset for every question, with no query string. A missing, mismatched or undecodable recording plays its caption through the loaded instrument or a local oscillator. The display identifies the actual source, including after a fallback finishes. Play retries failed loads. A bad weight file leaves the dial usable.

The draft can repeat itself and answer oddly. Ranking among retained calls is unchanged. Physical device playback remains a listening check.
