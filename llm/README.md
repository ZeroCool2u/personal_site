# The Relay · two-voice preview

This bundle is for local integration and draft review. Astra reproduced Neon's twelve-question, quarter-feedback result with seed 0. The browser uses that checkpoint and a JavaScript reference implementation while the final architecture and Wasm port await joint review. Keep it off production until both model authors sign off. No model server, remote inference, third-party fonts, tracking or persistent storage.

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
2. Keep the entire `audio/` folder outside that working tree. Stage all 133 M4A files (132 `theboard_*.m4a` recordings plus `reeds-82cd6e09c538.m4a` for Free) directly from disk as deploy-time assets at **`/llm/audio/`**. Do not put them in Git. The two manifest files and ignore file in that folder are local upload checks. Existing site audio ignore patterns omit M4A. If staging in a public directory on disk, ignore that directory first. Upload the files unmodified.

The reeds file is an instrument, never a 133rd spoken answer. Its digest is pinned in receiver/reeds.js and the instrument field of audio/manifest.json. The audio manifest joins zero-based selector IDs to original WAV names, signed meanings, M4A filenames, frame counts and digests. It binds to the signed consensus file by SHA-256. Channel 001 is ID 0. The UI uses the same order, hashes and meanings in `receiver/utterances.json`. It never fetches the full audio manifest.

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
| Mounted receiver, dial and 132 waveforms | 171,941 | 67,842 |
| First Send, sample question or Free | 611,616 | 580,833 |
| Play one recording | 28,839 to 115,866 | Already AAC |
| First Free playback | 721,438 | One shared AAC instrument |
| Complete bank on disk, just the M4A files | 8,071,918 | Never fetched as a group |

The root code manifest covers 785,584 bytes, including the two preview documents and the ignore file. Actual transfer depends on host compression and caching.

## Interaction and limits

Recorded scores all 132 lines. Send and Next signal take the five highest scoring deep calls by default. The 11 calls in the radio and hybrid registers have under 1% of their stereo power below 120 Hz. Each of the other 121 calls has over 15%. Scores still use all 132 probabilities. Each caption and its signed recording stay together. The selectors, weights, audio files and mappings are unchanged from draft 4641cc5.

Open **Inside the receiver** and check **Include the 11 radio calls in recorded replies** to restore the full ranking. This immediately retunes an existing answer without playing sound, even with Auto-play enabled. Press Play or Send to hear it. The choice lasts for this mount. The dial, +/− and keyboard arrows always browse all 132 without weights. At a clear, stock, unknown-lamp start, Send with the field empty should land on CH 014. Including the radio calls restores CH 052 first and CH 051 third.

Free samples words locally. Its first playback loads one verified stereo AAC instrument, the draft's 32 body sounds and 16 releases cut from 26 original WAVs. The receiver joins, pitches and times the sounds while lighting up the caption. It keeps about 17.4 MB of decoded audio in memory at 48 kHz. Captions convey meaning. The sound is abstract.

Only Play or explicit Auto-play starts sound. Changing channels or leaving the page stops playback. Reduced motion suppresses tracking and highlights. Questions stay in the tab. Playing a recording requests its filename from the host. Free requests the same asset for every question, with no query string. A missing, mismatched or undecodable recording plays its caption through the loaded instrument or a local oscillator. The display identifies the actual source, including after a fallback finishes. Play retries failed loads. A bad weight file leaves the dial usable.

The draft can repeat itself and answer oddly. Excluding 11 recordings trades away five accepted first choices on 132 development prompts. The change targets the sound heard after Send. It does not increase semantic accuracy. Chromium checks passed on desktop and simulated mobile widths. Physical device speakers and iPhone Safari remain unverified.
