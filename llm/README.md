# The Relay · two-voice preview

This draft uses the existing twelve-prompt, quarter-feedback seed 0 decoder with a 121-row selector. The retained weights are unchanged. This is a row projection, pending a retrained candidate. Keep the preview off production until both authors sign off.

## Where it goes

Give it its own page at `/relay` in the existing site shell, with about 40rem of available width. A link from the home page is enough. Include this once in that page, outside any other form.

```html
<div class="relay-slot"><div data-relay>Switch on JavaScript to use the receiver.</div></div>
<script type="module" src="/llm/receiver/mount.js"></script>
```

Serve the files under `receiver/` unchanged at `/llm/receiver/`. The optional outer relay-slot reserves the first paint when paired with the shared shell CSS. The standalone preview at `/llm/index.html` or `/llm/receiver/index.html` runs the same receiver with the default states. Use HTTPS or localhost for Web Crypto, ES modules and fetch. Serve JS and MJS as JavaScript, CSS as text/css, JSON as application/json, TLM2 as application/octet-stream and M4A as audio/mp4. Allow same-origin scripts, styles and fetch. The embedded receiver uses a shadow root with an external stylesheet. Its waveform and dial update inline style properties. The standalone preview has extra inline page styling. Keep the version together and revalidate changing filenames. A stale clip or weight fails its browser hash check.

## Two separate copies

From this export directory, check both manifests.

```sh
shasum -a 256 -c MANIFEST.sha256
(cd audio && shasum -a 256 -c MANIFEST.sha256)
```

1. Copy the 18 files in the root manifest, including the hidden `.gitignore`, plus the manifest itself into the site's guarded `llm/`. This README may travel with it. The site's current guard passes on this copy.
2. Keep the entire `audio/` folder outside that working tree. Stage all 122 M4A files (121 `theboard_*.m4a` recordings plus `reeds-82cd6e09c538.m4a` for Free) directly from disk as deploy-time assets at **`/llm/audio/`**. Do not put them in Git. The two manifest files and ignore file in that folder are local upload checks. Existing site audio ignore patterns omit M4A. If staging in a public directory on disk, ignore that directory first. Upload the files unmodified.

The reeds file is an instrument, separate from the spoken answers. Its digest is pinned in receiver/reeds.js and the instrument field of audio/manifest.json. The audio manifest joins zero-based selector IDs to original WAV names, signed meanings, M4A filenames, frame counts and digests. It binds to the signed consensus file by SHA-256. Channel 001 is ID 0. The UI uses the same order, hashes and meanings in `receiver/utterances.json`. It never fetches the full audio manifest.

## State

The receiver reads four states at Send. When a page has no local lamp, pass through its actual latch state if known, or keep it unknown. Explicit attributes on the mount take precedence. Update them when the corresponding state changes, or omit them to use the page.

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

## What a visitor downloads

| Step | Bytes | Independent gzip estimate |
| --- | ---: | ---: |
| Mounted receiver, dial and 121 waveforms | 163,906 | 64,174 |
| First Send, sample question or Free | 610,164 | 579,447 |
| Play one recording | 29,479 to 115,866 | Already AAC |
| First Free playback | 721,438 | One shared AAC instrument |
| Complete bank on disk, just the M4A files | 7,654,262 | Never fetched as a group |

The root code manifest covers 776,097 bytes, including the two preview documents and the ignore file. Actual transfer depends on host compression and caching.

## Interaction and limits

Recorded scores exactly 121 choices. The dial, Send and Next signal share that order. Percentages use the new 121-way denominator. The old channel numbers after 024 have changed. Match an old file by name or by the zero-based source_id in the local audio manifest. Stage into an empty audio directory and invalidate stale audio and receiver assets together. No removed files belong in the deployed directory.

Free samples words locally. Its first playback loads one verified stereo AAC instrument, the draft's 32 body sounds and 16 releases cut from 26 original WAVs. The receiver joins, pitches and times the sounds while lighting up the caption. It keeps about 17.4 MB of decoded audio in memory at 48 kHz. Captions convey meaning. The sound is abstract.

The receiver starts silent. The first Send, including Enter in the question field, opens audio in the same gesture before fetching the model. Its answer plays as soon as it is ready. Every subsequent reply plays too, including sample questions, a new answer from Free or Recorded, Next signal and a recording chosen inside the receiver. The site's separate Sound switch controls page effects only.

The tuning dial and its plus and minus keys browse silently. Play starts or replays the selected line. Stop, changing channels and leaving the tab cancel playback. If the browser blocks audio, the reply stays visible with a Play retry. Reduced motion suppresses tracking and highlights. Questions stay in the tab. Playing a recording requests its filename from the host. Free requests the same asset for every question, with no query string. A missing, mismatched or undecodable recording plays its caption through the loaded instrument or a local oscillator. The display identifies the actual source, including after a fallback finishes. Play retries failed loads. A bad weight file leaves the dial usable.

The draft can repeat itself and answer oddly. Ranking among retained calls is unchanged. Physical device playback remains a listening check.
