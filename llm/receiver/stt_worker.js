// Static same-origin Web Worker for single-threaded Moonshine Tiny WASM transcription.
// Zero blob: URLs, zero SharedArrayBuffer, zero external origins (`connect-src 'self'`).
// Downloads and SHA-256 verifies the `.wasm` and `.mst1` weight files ONLY when asked.

let wasmExports = null;
let loadedModelUrl = '';

async function sha256Hex(bytes) {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  return Array.from(digest, b => b.toString(16).padStart(2, '0')).join('');
}

async function fetchChecked(url, expectedSha, onProgress) {
  const resp = await fetch(url, { credentials: 'omit', referrerPolicy: 'no-referrer' });
  if (!resp.ok) throw Error('Missing asset ' + url);
  const total = Number(resp.headers.get('content-length')) || 0;
  let bytes;
  if (resp.body?.getReader) {
    const reader = resp.body.getReader();
    const parts = [];
    let loaded = 0;
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      parts.push(value);
      loaded += value.byteLength;
      onProgress?.(loaded, total);
    }
    bytes = new Uint8Array(loaded);
    let off = 0;
    for (const p of parts) {
      bytes.set(p, off);
      off += p.byteLength;
    }
  } else {
    bytes = new Uint8Array(await resp.arrayBuffer());
    onProgress?.(bytes.byteLength, bytes.byteLength);
  }
  if (expectedSha) {
    const actual = await sha256Hex(bytes);
    if (actual !== expectedSha) throw Error('Checksum mismatch for ' + url);
  }
  return bytes;
}

self.onmessage = async ev => {
  const msg = ev.data || {};
  const id = msg.id;
  try {
    if (msg.type === 'load') {
      if (wasmExports && loadedModelUrl === msg.modelUrl) {
        self.postMessage({ id, type: 'loaded', info: readInfo(wasmExports) });
        return;
      }
      const [wasmBytes, modelBytes] = await Promise.all([
        fetchChecked(msg.wasmUrl, msg.wasmSha256),
        fetchChecked(msg.modelUrl, msg.modelSha256, (loaded, total) => {
          self.postMessage({ id, type: 'progress', loaded, total: total || msg.modelBytes || 0 });
        }),
      ]);
      const { instance } = await WebAssembly.instantiate(wasmBytes, {});
      const ex = instance.exports;
      const ptr = ex.alloc(modelBytes.byteLength);
      new Uint8Array(ex.memory.buffer, ptr, modelBytes.byteLength).set(modelBytes);
      const rc = ex.load_mst1(ptr, modelBytes.byteLength);
      ex.dealloc(ptr, modelBytes.byteLength);
      if (rc !== 0) throw Error('Invalid MST1 speech model (' + rc + ')');
      wasmExports = ex;
      loadedModelUrl = msg.modelUrl;
      self.postMessage({ id, type: 'loaded', info: readInfo(ex) });
      return;
    }

    if (msg.type === 'transcribe') {
      if (!wasmExports) throw Error('Speech model not loaded');
      const pcm = msg.pcm instanceof Float32Array ? msg.pcm : new Float32Array(msg.pcm);
      const byteLen = pcm.byteLength;
      const ptr = wasmExports.alloc(byteLen);
      new Float32Array(wasmExports.memory.buffer, ptr, pcm.length).set(pcm);
      const t0 = performance.now();
      const outLen = wasmExports.transcribe(ptr, pcm.length, msg.maxTokens || 48);
      wasmExports.dealloc(ptr, byteLen);
      const ms = performance.now() - t0;
      if (outLen < 0) throw Error('Transcription failed (' + outLen + ')');
      const outPtr = wasmExports.output_ptr();
      const text = new TextDecoder().decode(new Uint8Array(wasmExports.memory.buffer, outPtr, outLen));
      self.postMessage({ id, type: 'result', text, ms });
    }
  } catch (err) {
    self.postMessage({ id, type: 'error', message: String(err?.message || err) });
  }
};

function readInfo(ex) {
  return {
    d: ex.model_info(0),
    heads: ex.model_info(1),
    ffn: ex.model_info(2),
    encLayers: ex.model_info(3),
    decLayers: ex.model_info(4),
    vocabSize: ex.model_info(5),
    encQ: ex.model_info(6),
    decQ: ex.model_info(7),
    embQ: ex.model_info(8),
    params: ex.model_info(9),
  };
}
