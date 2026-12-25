#!/bin/bash
# Compile the Rust Worker (nightly) to WebAssembly and place it where the bundler expects it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/crates/site"
worker-build --release
rm -rf "$root/worker/pkg"
mkdir -p "$root/worker/pkg"
cp -R build/index.js build/index_bg.js build/index_bg.wasm build/snippets "$root/worker/pkg/"
# worker-build emits a source-phase import; Cloudflare's Vite plugin wants a plain module import.
sed -i.bak 's/^import source wasmModule from "\.\/index_bg\.wasm";/import wasmModule from ".\/index_bg.wasm";/' "$root/worker/pkg/index_bg.js"
rm -f "$root/worker/pkg/index_bg.js.bak"
grep -q '^import wasmModule from "./index_bg.wasm";' "$root/worker/pkg/index_bg.js" || { echo "wasm import patch did not apply" >&2; exit 1; }
echo "rust worker ready: $(wc -c < "$root/worker/pkg/index_bg.wasm" | tr -d ' ') bytes of wasm"
