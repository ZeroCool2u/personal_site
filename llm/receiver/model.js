// Drop-in browser/Node ES module wrapper for `tlm3_wasm.wasm`.
// Matches `export/receiver/model.js`'s `createEngine` interface (`listen`, `compose`),
// returning raw N-way probabilities (121 active classes for deep121, or whatever header n_lines specifies).

const MAX = 64;
const V = 512;

function check(ok, msg = 'Invalid Relay TLM3 input') {
  if (!ok) throw Error(msg);
}

function softmaxRanked(logits, valid = () => true) {
  const rows = [];
  for (let i = 0; i < logits.length; i++) {
    if (valid(i)) rows.push({ id: i, logit: logits[i] });
  }
  rows.sort((a, b) => b.logit - a.logit || a.id - b.id);
  const top = rows[0].logit;
  let z = 0;
  for (const r of rows) z += Math.exp(r.logit - top);
  for (const r of rows) r.prob = Math.exp(r.logit - top) / z;
  return rows;
}

// Astra's structural validator for Free mode (from astra/short/format.mjs).
export function fitsFree(ids, id, remaining) {
  const word = id >= 27 && id < V;
  if (!ids.length) return (word && remaining >= 2) || (id === 7 && remaining >= 6);
  const last = ids.at(-1);
  if (ids[0] === 7) {
    if (last === 8) return id === 10;
    if (last === 10) return id === 2;
    if (last === 7 || last === 9) return word;
    if (ids.includes(9)) return id === 8 || (word && remaining > 2);
    return id === 9 || (word && remaining > 4);
  }
  if (last === 10) return id === 2 || (word && remaining >= 2 && ids.indexOf(10) === ids.length - 1 && !ids.includes(14));
  if (last === 14 || last === 11) return word;
  if (ids.includes(14) && !ids.includes(11)) return id === 11 || (word && remaining > 3);
  if (id === 14) return remaining >= 5 && !ids.includes(14) && !ids.includes(10);
  return id === 10 || (word && remaining > 1);
}

function isValidCompleteFree(ids) {
  if (!ids.length || ids.length > 18) return false;
  const built = [];
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i];
    if (i >= 2 && ids[i - 1] === id && ids[i - 2] === id) return false;
    if (!fitsFree(built, id, 18 - i)) return false;
    built.push(id);
  }
  return fitsFree(built, 2, Math.max(1, 18 - built.length));
}

export async function createWasmEngine(wasmBytes, modelBytes, { boundedBracketRetry = false } = {}) {
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const ex = instance.exports;
  const raw = modelBytes instanceof Uint8Array ? modelBytes : new Uint8Array(modelBytes);
  const ptr = ex.alloc(raw.length);
  new Uint8Array(ex.memory.buffer, ptr, raw.length).set(raw);
  const rc = ex.load_tlm3(ptr, raw.length);
  ex.dealloc(ptr, raw.length);
  check(rc === 0, 'Invalid Relay TLM3 weight file');

  const info = {
    d: ex.model_info(0),
    heads: ex.model_info(1),
    ffn: ex.model_info(2),
    nPhys: ex.model_info(3),
    visits: ex.model_info(4),
    flags: ex.model_info(5),
    enc: [ex.model_info(6), ex.model_info(7), ex.model_info(8)],
    params: ex.model_info(9),
    nLines: ex.model_info(10),
  };
  const C = info.nLines;
  check(C > 0 && C <= 256, 'Invalid selector class count');

  function runPrefix(prefix) {
    check(prefix.length <= 31 && prefix.at(-1) === 5 && prefix[0] === 1, 'Invalid prefix');
    ex.reset();
    for (const tok of prefix) {
      check(Number.isInteger(tok) && tok >= 0 && tok < V, 'Token out of range');
      check(ex.step_token(tok) === 0, 'step_token failed');
    }
  }

  function sampleOnce(prefix, random, forceOpeningBracket = false, greedy = false) {
    runPrefix(prefix);
    const ids = [];
    const trace = [];
    for (let t = prefix.length; t < MAX; t++) {
      const lptr = ex.eval_lm();
      const lm = new Float32Array(ex.memory.buffer, lptr, V);
      let id;
      if (forceOpeningBracket && ids.length === 0) {
        const choices = softmaxRanked(lm, i => i === 2 || (i >= 7 && i < 16) || i >= 27).slice(0, 5);
        trace.push(choices);
        id = 7;
      } else {
        const choices = softmaxRanked(lm, i => i === 2 || (i >= 7 && i < 16) || i >= 27).slice(0, 8);
        if (greedy) {
          id = choices[0].id;
        } else {
          const weights = choices.map(w => Math.exp((w.logit - choices[0].logit) / 0.72));
          let dart = random() * weights.reduce((s, n) => s + n, 0);
          id = choices[0].id;
          for (let i = 0; i < choices.length; i++) {
            if ((dart -= weights[i]) <= 0) { id = choices[i].id; break; }
          }
        }
        if (id === 2) break;
        trace.push(choices.slice(0, 5));
      }
      ids.push(id);
      check(ex.step_token(id) === 0, 'step_token failed');
    }
    return { ids, trace };
  }

  return {
    info,
    listen(prefix, limit = 5) {
      runPrefix(prefix);
      const lptr = ex.eval_selector();
      const logits = new Float32Array(ex.memory.buffer, lptr, C);
      return softmaxRanked(logits).slice(0, Math.min(C, Math.max(1, limit)));
    },
    compose(prefix, random = Math.random) {
      const first = sampleOnce(prefix, random, false, false);
      if (!boundedBracketRetry || isValidCompleteFree(first.ids)) return first;
      const second = sampleOnce(prefix, random, false, false);
      if (isValidCompleteFree(second.ids)) return {...second,recovery:'unforced'};
      const third = sampleOnce(prefix, random, true, true);
      if (isValidCompleteFree(third.ids)) return {...third,recovery:'bracket'};
      return { ids: [], trace: [] };
    },
  };
}

