#!/bin/bash
# Build everything the Worker needs:
#   1. run the press over content/ and write the offline copy (target/edition/theo.sqlite)
#   2. compile the Rust Worker (nightly) to WebAssembly
#   3. place the result where the bundler expects it
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

export SNAPSHOT_DATE="${SNAPSHOT_DATE:-$(date -u +%Y-%m-%d)}"
mkdir -p target/edition
cargo run --quiet --release -p press --features export -- export content target/edition
# The Worker carries this file inside itself and serves it, whole or by byte range.
export THEO_SQLITE_PATH="$root/target/edition/theo.sqlite"
THEO_SQLITE_BYTES="$(wc -c < "$THEO_SQLITE_PATH" | tr -d ' ')"

# The dry-ice fog is a small simulation that runs in the visitor's browser. It is fetched
# only while there is dry ice in the site.
cargo build --quiet --release -p fog --target wasm32-unknown-unknown
mkdir -p "$root/public/static/fog"
cp "$root/target/wasm32-unknown-unknown/release/fog.wasm" "$root/public/static/fog/fog.wasm"
cp "$root/crates/fog/web/fog.js" "$root/crates/fog/web/soap.js" "$root/crates/fog/web/receipt.js" "$root/public/static/fog/"
# The live connection behind each page (who else is here, paper planes).
mkdir -p "$root/public/static/live"
cp "$root/crates/site/web/live.js" "$root/crates/site/web/look.js" "$root/crates/site/web/spells.js" "$root/crates/site/web/race.js" "$root/crates/site/web/planet.js" "$root/crates/site/web/roof.js" "$root/public/static/live/"
export SITE_LIVE_V="$(cat "$root/public/static/live/live.js" "$root/public/static/live/look.js" "$root/public/static/live/spells.js" "$root/public/static/live/race.js" "$root/public/static/live/planet.js" "$root/public/static/live/roof.js" | cksum | cut -d' ' -f1)"
# The Relay: the small model and its receiver, delivered whole by their authors in llm/.
# The files are checked against their manifest and copied unchanged. The recordings are
# not in git; they are taken from LLM_AUDIO_DIR (or llm/audio) if it is there.
"$root/scripts/llm_guard.sh"
rm -rf "$root/public/llm"
if [ -f "$root/llm/MANIFEST.sha256" ]; then
  mkdir -p "$root/public/llm/receiver" "$root/public/llm/audio"
  cp "$root/llm/index.html" "$root/public/llm/index.html"
  cp "$root"/llm/receiver/* "$root/public/llm/receiver/"
  audio="${LLM_AUDIO_DIR:-$root/llm/audio}"
  if ls "$audio"/*.m4a >/dev/null 2>&1; then
    # Only the files the delivery names: each recording in its index, and its instrument.
    named="$( (grep -o '"media":"[^"]*"' "$root/llm/receiver/utterances.json" | cut -d'"' -f4; grep -oh 'reeds-[0-9a-f]*\.m4a' "$root"/llm/receiver/*.js) | sort -u)"
    missing=0
    for f in $named; do
      if [ -f "$audio/$f" ]; then cp "$audio/$f" "$root/public/llm/audio/$f"; else echo "relay: $f is named by the delivery but is not in $audio" >&2; missing=1; fi
    done
    [ "$missing" = 0 ] || { echo "relay: the audio folder does not match the delivery" >&2; exit 1; }
    echo "relay: $(ls "$root/public/llm/audio" | wc -l | tr -d ' ') audio files staged, as the delivery names them"
  else
    echo "relay: no recordings found; the receiver will speak every line in its own voice"
  fi
fi
# A speech model for the Relay, if one has been released: outside git, in its own folder
# with its own manifest. Only the files that manifest names are staged, and the entrance's
# mount is regenerated with their addresses and checksums bound in. Without LLM_SPEECH_DIR
# the receiver falls back to what the browser itself offers.
unset SITE_RELAY_HOME_MOUNT
# The site may not credit a speech model it is not serving.
if [ -z "${LLM_SPEECH_DIR:-}" ] && grep -q "/llm/speech/" "$root"/content/pages/*.md; then
  echo "speech: a page credits the speech model, but LLM_SPEECH_DIR is not set, so it would not be served" >&2; exit 1
fi
if [ -n "${LLM_SPEECH_DIR:-}" ]; then
  [ -f "$LLM_SPEECH_DIR/MANIFEST.sha256" ] || { echo "speech: $LLM_SPEECH_DIR has no manifest" >&2; exit 1; }
  (cd "$LLM_SPEECH_DIR" && shasum -a 256 -c MANIFEST.sha256 --quiet) || { echo "speech: the folder does not match its manifest" >&2; exit 1; }
  mkdir -p "$root/public/llm/speech"
  while read -r _ name; do
    name="${name#\*}"; name="${name#./}"
    case "$name" in */*|"") echo "speech: unexpected name in the manifest: $name" >&2; exit 1;; esac
    cp "$LLM_SPEECH_DIR/$name" "$root/public/llm/speech/$name"
  done < "$LLM_SPEECH_DIR/MANIFEST.sha256"
  SITE_RELAY_HOME_MOUNT="$(python3 -I "$root/scripts/relay_home/speech_mount.py" "$LLM_SPEECH_DIR")"
  export SITE_RELAY_HOME_MOUNT
  echo "speech: $(ls "$root/public/llm/speech" | wc -l | tr -d ' ') files staged, as their manifest names them"
fi
# Small sounds a reader can turn on.
mkdir -p "$root/public/static/sound"
cp "$root/crates/site/web/sound.js" "$root/public/static/sound/sound.js"
export SITE_SOUND_V="$(cksum < "$root/public/static/sound/sound.js" | cut -d' ' -f1)"
# What the release card says every page carries in scripts.
export SITE_JS_BYTES="$(cat "$root/public/static/live/live.js" "$root/public/static/live/look.js" "$root/public/static/sound/sound.js" | wc -c | tr -d ' ')"
# Its address changes whenever it does, so it can be cached for good.
export SITE_FOG_V="$(cat "$root/public/static/fog/fog.wasm" "$root/public/static/fog/fog.js" "$root/public/static/fog/soap.js" "$root/public/static/fog/receipt.js" | cksum | cut -d' ' -f1)"

# What the site serves straight from storage, and what each file weighs. A page states its
# own weight; a stored file cannot be weighed without taking all of it, so every one is
# weighed here, now that all of them are in place, for /files. The addresses are the ones
# cloudflare.config.ts leaves to storage, so the list and the hosting cannot come to disagree.
for served in $(grep -o '"!/[^"]*"' "$root/cloudflare.config.ts" | tr -d '"!'); do
  case "$served" in
    */\*) if [ -d "$root/public${served%/\*}" ]; then (cd "$root/public" && find ".${served%/\*}" -type f ! -name '.*' | sed 's|^\.||'); fi ;;
    *) if [ -f "$root/public$served" ]; then echo "$served"; fi ;;
  esac
done | LC_ALL=C sort -u | while IFS= read -r f; do printf '%s\t%s\n' "$f" "$(wc -c < "$root/public$f" | tr -d ' ')"; done > "$root/target/edition/files.tsv"
[ -s "$root/target/edition/files.tsv" ] || { echo "files: no stored file was listed; has cloudflare.config.ts changed shape?" >&2; exit 1; }
export SITE_FILES_PATH="$root/target/edition/files.tsv"
echo "files: $(wc -l < "$SITE_FILES_PATH" | tr -d ' ') stored files weighed"

cd "$root/crates/site"
worker-build --release
rm -rf "$root/worker/pkg"
mkdir -p "$root/worker/pkg"
cp -R build/index.js build/index_bg.js build/index_bg.wasm build/snippets "$root/worker/pkg/"
# worker-build emits a source-phase import; Cloudflare's Vite plugin wants a plain module import.
sed -i.bak 's/^import source wasmModule from "\.\/index_bg\.wasm";/import wasmModule from ".\/index_bg.wasm";/' "$root/worker/pkg/index_bg.js"
rm -f "$root/worker/pkg/index_bg.js.bak"
grep -q '^import wasmModule from "./index_bg.wasm";' "$root/worker/pkg/index_bg.js" || { echo "wasm import patch did not apply" >&2; exit 1; }
echo "rust worker ready: $(wc -c < "$root/worker/pkg/index_bg.wasm" | tr -d ' ') bytes of wasm; offline copy: $THEO_SQLITE_BYTES bytes"
