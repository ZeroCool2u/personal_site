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
