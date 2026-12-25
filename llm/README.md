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
2. Keep the entire `audio/` folder outside that working tree. Stage all 133 M4A files (132 `theboard_*.m4a` recordings plus `reeds-d75ed5a72e03.m4a` for Free) directly from disk as deploy-time assets at **`/llm/audio/`**. Do not put them in Git. The two manifest files and ignore file in that folder are local upload checks. Existing site audio ignore patterns omit M4A. If staging in a public directory on disk, ignore that directory first. Upload the files unmodified.

The new file is an instrument, never a 133rd spoken answer. Its digest is pinned in receiver/reeds.js and the instrument field of audio/manifest.json. The audio manifest joins zero-based selector IDs to original WAV names, signed meanings, M4A filenames, frame counts and digests. It binds to the signed consensus file by SHA-256. Channel 001 is ID 0. The UI uses the same order, hashes and meanings in `receiver/utterances.json`. It never fetches the full audio manifest.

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
| Mounted receiver, dial and 132 waveforms | 175,416 | 69,364 |
| First Send, sample question or Free | 611,616 | 580,833 |
| Play one recording | 28,839 to 115,866 | Already AAC |
| First Free playback | 996,946 | One shared AAC instrument |
| Complete bank on disk, just the M4A files | 8,347,426 | Never fetched as a group |

The root code manifest covers 789,059 bytes, including the two preview documents and the ignore file. Actual transfer depends on host compression and caching.

## Interaction and limits

The physical dial, +/− and keyboard arrows browse without weights. The recorded answer is the highest-scoring signed line. Next signal visits the other four in score order. Inside the receiver lists the five alternatives and page states. Free samples words locally. The first Free playback loads a single verified stereo AAC instrument. It has 32 low syllables, 24 releases and 14 shortwave fragments cut from 41 original dialogue WAVs. The receiver joins, pitches and times these fragments in memory as the caption lights up. Captions convey meaning. The call itself is abstract. A short radio call can pass into a deeper answer. Only four recent ending indices stay in memory between answers to avoid a stuck cadence. The instrument occupies about 25.9 MB decoded at 48 kHz and stays in memory for the receiver’s lifetime. Sound starts only on Play or after the visitor enables Auto-play. Changing channels and leaving the page stop audio. Reduced motion suppresses tracking and highlights.

The prompt stays in the tab. Playing a recording requests its filename from the host. A missing, mismatched or undecodable recording plays the caption through the loaded instrument or a local stereo oscillator. Free requests exactly the same asset for every question, with no query string. A missing instrument also falls back to the oscillator. Play again to retry. A bad weight file leaves the dial usable. Sentences can be odd. The selector tends to repeat itself on very short questions. Its scores are model preferences. Chromium checks passed on desktop and simulated mobile widths. The instrument has been listened to on examples and tested in Chromium at 44.1 and 48 kHz. Physical iPhone Safari remains unverified.
