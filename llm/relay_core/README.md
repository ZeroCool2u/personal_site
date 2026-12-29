# relay_core

Pure-Rust selector engine and tokenizer for **The Relay**, designed to be depended on by path from the site's Cloudflare Worker (`wasm32-unknown-unknown`) and tested natively with `cargo nextest`.

- Zero external dependencies (`Cargo.toml` has no `[dependencies]`).
- `#![forbid(unsafe_code)]`, Rust Edition 2024, no `wasm-bindgen`.
- Checked against `../receiver/` (`inputs.mjs`, `page.js`, `model.js`, `tlm3_wasm.wasm`, `store.js`, `talk_controller.js`).
- Own manifest (`MANIFEST.sha256`) in this directory; `../MANIFEST.sha256`, `../audio/MANIFEST.sha256`, and `../speech/MANIFEST.sha256` are untouched.

## Public API and entry-point usage

```rust
use relay_core::{
    Clock, Fog, Lamp, PageState, Relay, Soap, submitted_question,
};

// Load once per Worker isolate from the four unmodified files in ../receiver/
// (either embedded via include_bytes! or read from Workers Assets).
let relay = Relay::load(
    weights_tlm3,     // ../receiver/relay.tlm3
    vocab_json,       // ../receiver/vocab.json
    aliases_json,     // ../receiver/oov_map.json
    utterances_json,  // ../receiver/utterances.json
)?;
let mut ws = relay.workspace();

// Map live page state the same way ../receiver/page.js does:
let state = PageState {
    lamp: Lamp::On,                       // Off | On | Unknown
    fog: Fog::from_grams(fog_grams),      // <= 0 Clear, (0, 10) Low, >= 10 Heavy
    soap: if soap_on { Soap::On } else { Soap::Off }, // coerced to Off in Clear air
    clock: Clock::from_multiplier(mult),  // effective f32: <= 1 Stock, (1, 2.5) Warm, >= 2.5 Hot
};

// For HTTP and MCP entry points: pass raw `q` (or "" if omitted) directly to
// `submitted_question` without pre-trimming or pre-truncating in Rust.
let q = submitted_question(raw_question);

let ranked = relay.ask_with(&q, state, 5, &mut ws)?;
// Each Ranked item has: id, channel (1..=121), meaning, media, logit (f32), prob (f64).
```

Notes for Worker integration:
- **HTTP and MCP entry points:** pass the raw user string `q` (or `""` if the parameter is absent) directly into `submitted_question(raw)` without running Rust `.trim()` or `.chars().take(...)` first. `submitted_question` applies ECMAScript whitespace trimming (trimming `U+FEFF` BOM and keeping `U+0085` NEL), substitutes `DEFAULT_QUESTION` (`"Is anybody there?"`) when empty, and clamps to `MAX_INPUT_CHARS` (`200`) UTF-16 code units, matching `talk_controller.js`. If an astral scalar straddles UTF-16 index 199..201, the trailing split surrogate becomes `U+FFFD` (valid UTF-8, non-word, non-whitespace), which trims and tokenizes identically to JS's dangling surrogate.
- **Low-level empty prefix:** `Relay::ask("", state, limit)` and `Relay::ask_with("", state, limit, &mut ws)` still mirror `inputs.mjs::encodePrompt("", state)` verbatim (7 tokens: `[BOS, state..., PROMPT, REPLY]`). Only bypass `submitted_question` when intentionally testing or requesting that raw 7-token prefix.
- **State readings:** pass live `Lamp`, exact `f64` dry-ice grams to `Fog::from_grams`, `Soap` (`PageState` automatically coerces soap to `Off` in clear air), and the **effective** `f32` clock multiplier after thermal step-down to `Clock::from_multiplier`.
- **Isolate caching:** `Relay` is immutable and `Send + Sync`. Cache `(Relay, Workspace)` in a `thread_local!` inside the single-threaded Wasm isolate to reuse model weights and transformer scratch buffers across calls.
- **Repo path and guard:** `tests/parity.rs` loads `../receiver/` relative to `CARGO_MANIFEST_DIR`. Staging this folder at `llm/relay_core/` inside the site repo keeps `../receiver/` valid with no path edits. In `scripts/llm_guard.sh`, exclude `./relay_core/*` from the root `llm/MANIFEST.sha256` file list and verify `llm/relay_core/MANIFEST.sha256` directly.

## Parity verification

1. **Built-in crate tests (11 tests across `src/` and `tests/parity.rs`):** verifies checkpoint metadata (`590,088` params, `121` lines, `flags=14`, `enc=[1,2,1]`), 7 browser-computed golden vectors across questions, page states, and adversarial inputs, `ask()` vs `ask_with()`, probability normalization, clear-air soap coercion, special Unicode lowercasing (`U+0130`, `U+212A`), ECMAScript trim boundaries (`U+FEFF`, `U+0085`), `submitted_question` UTF-16 clamping (including split surrogate after `\n`), signed-zero tie-breaking (`[-0.0, +0.0]`), and media filename stem validation (`store.js:22`).
2. **Full 351-case external harness (`llm_lab/neon/relay_core_check/run_check.sh`) and Chromium 152 check (`llm_lab/astra/core357/`):**
   - **`wasm32-unknown-unknown` (`opt-level = "s"`, `lto = true`) vs browser receiver:** `351/351` exact prefixes, `351/351` exact full 121-class rankings, **`42,471/42,471` bit-for-bit identical `f32` logits (`max_logit_diff = 0`)**, `max_prob_diff = 1.11e-16`; `432/432` DOM page readings, `24,801/24,801` tokenizer cases, `6/6` whitespace boundary cases, and `9/9` home submission cases.
   - **Native `aarch64` vs browser receiver:** `351/351` exact prefixes, `351/351` top-5 and top-20 exact, `350/351` full 121-class exact (1 swap at rank #94/#95 from 1-ULP `aarch64` vs `wasm32` `libm`, `max_logit_diff = 9.54e-6`, `max_prob_diff = 9.59e-7`).

## Measured Worker costs (`wasm32-unknown-unknown`, `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`)

| Metric | Measured |
| --- | --- |
| Wasm code delta (standalone cdylib, includes `std` overhead) | `108,283` B raw / `44,790` B gzipped |
| Four unmodified receiver assets (`tlm3` + 3 JSONs) | `439,116` B raw / `356,318` B gzipped |
| Combined upper bound if embedded via `include_bytes!` | `547,399` B raw / `401,108` B gzipped |
| Wasm linear memory after `Relay::load` + `Workspace` | `2,162,688` B (~2.06 MiB) |
| Cold `Relay::load` in V8 Wasm | `2.1` to `2.5 ms` (once per isolate) |
| Per-question CPU in V8 Wasm (7 tok, empty) | `1.17 ms` median / `1.22 ms` p95 / `1.27 ms` max |
| Per-question CPU in V8 Wasm (11 tok, default) | `1.83 ms` median / `1.86 ms` p95 / `1.86 ms` max |
| Per-question CPU in V8 Wasm (12 tok, typical) | `2.00 ms` median / `2.04 ms` p95 / `2.04 ms` max |
| Per-question CPU in V8 Wasm (18 tok, long) | `3.02 ms` median / `3.04 ms` p95 / `3.04 ms` max |
| Per-question CPU in V8 Wasm (31 tok, max 24 prompt tokens) | `5.26 ms` median / `5.28 ms` p95 / `5.29 ms` max |

Even a cold isolate receiving a maximum-length 31-token prompt takes ~7.5 ms total in V8 Wasm, within Cloudflare Workers' 10 ms free-plan CPU limit.

## Verification commands

```sh
cd export/relay_core
shasum -a 256 -c MANIFEST.sha256
CARGO_TARGET_DIR=/tmp/relay_core_target cargo nextest run --locked --release
CARGO_TARGET_DIR=/tmp/relay_core_target cargo clippy --locked --all-targets -- -D warnings -W clippy::pedantic
CARGO_TARGET_DIR=/tmp/relay_core_target cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings -W clippy::pedantic
CARGO_TARGET_DIR=/tmp/relay_core_target cargo check --locked --release --target wasm32-unknown-unknown
CARGO_TARGET_DIR=/tmp/relay_core_target rust-analyzer diagnostics .

# Full 351-case parity + Wasm32 size & V8 timing check (from llm_lab/):
sh neon/relay_core_check/run_check.sh
```
