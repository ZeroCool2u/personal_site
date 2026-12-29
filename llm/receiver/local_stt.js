// On-demand in-page speech-to-text client (Moonshine Tiny WASM inside a static 'self' Worker).
// Downloads NOTHING until `prepare()` is explicitly called after the visitor sees the MB size.

import { startPcmCapture } from './audio_capture.js';

/** Filter out non-speech artifacts (e.g. "♪♪♪♪", "...", "[Music]") so they never submit as questions. */
export function sanitizeTranscript(raw) {
  const text = String(raw || '').trim();
  if (!text) return '';
  if (/^[\[(](?:music|silence|applause|laughter|inaudible|noise|blank_audio)[\])]$/i.test(text)) return '';
  if (!/[\p{L}\p{N}]/u.test(text)) return '';
  return text;
}

export function formatMegabytes(bytes) {
  if (!bytes || bytes <= 0) return '0 MB';
  const mb = bytes / (1024 * 1024);
  return mb >= 10 ? `${mb.toFixed(1)} MB` : `${mb.toFixed(2)} MB`;
}

export function detectLocalStt(win = globalThis) {
  return Boolean(
    typeof win?.Worker === 'function' &&
    typeof win?.WebAssembly === 'object' &&
    typeof win?.navigator?.mediaDevices?.getUserMedia === 'function' &&
    (win?.AudioContext || win?.webkitAudioContext),
  );
}

/**
 * Create an on-demand in-page STT engine backed by `stt_worker.js` and `moonshine_wasm.wasm`.
 * Leaves zero background work on arrival; loads only when `prepare()` is called.
 */
export function createLocalStt({
  workerUrl = new URL('./stt_worker.js', import.meta.url).href,
  workletUrl = new URL('./pcm_worklet.js', import.meta.url).href,
  wasmUrl = '',
  wasmSha256 = '',
  modelUrl = '',
  modelSha256 = '',
  modelBytes = 0,
  captureFn = startPcmCapture,
  win = globalThis,
} = {}) {
  let worker = null;
  let loadPromise = null;
  let loaded = false;
  let activeCapture = null;
  let reqId = 0;
  const pending = new Map();

  function configured() {
    return Boolean(wasmUrl && modelUrl && detectLocalStt(win));
  }

  function ensureWorker() {
    if (worker) return worker;
    worker = new win.Worker(workerUrl, { type: 'module' });
    worker.onmessage = ev => {
      const msg = ev.data || {};
      const entry = pending.get(msg.id);
      if (!entry) return;
      if (msg.type === 'progress') {
        entry.onProgress?.(msg.loaded, msg.total);
        return;
      }
      pending.delete(msg.id);
      if (msg.type === 'error') entry.reject(Error(msg.message || 'Worker error'));
      else entry.resolve(msg);
    };
    worker.onerror = ev => {
      const err = Error(ev?.message || 'Speech worker failed');
      for (const entry of pending.values()) entry.reject(err);
      pending.clear();
      loaded = false;
      loadPromise = null;
    };
    return worker;
  }

  function callWorker(payload, { transfer = [], onProgress } = {}) {
    const w = ensureWorker();
    const id = ++reqId;
    return new Promise((resolve, reject) => {
      pending.set(id, { resolve, reject, onProgress });
      w.postMessage({ ...payload, id }, transfer);
    });
  }

  async function prepare(onProgress = () => {}) {
    if (!configured()) throw Error('On-device speech model is not configured or supported here');
    if (loaded) return true;
    if (!loadPromise) {
      loadPromise = callWorker(
        { type: 'load', wasmUrl, wasmSha256, modelUrl, modelSha256, modelBytes },
        { onProgress },
      ).then(res => {
        loaded = true;
        return res.info;
      }).catch(err => {
        loadPromise = null;
        loaded = false;
        throw err;
      });
    }
    return loadPromise;
  }

  async function listenOnce({
    onBeforeListen = () => {},
    onState = () => {},
    onLevel = () => {},
    maxTokens = 48,
  } = {}) {
    if (!loaded) await prepare();
    onBeforeListen();
    onState('listening', { engine: 'in-page', local: true });
    const handle = captureFn({ workletUrl, onLevel, win });
    activeCapture = handle;
    let pcm;
    try {
      pcm = await handle.promise;
    } finally {
      if (activeCapture === handle) activeCapture = null;
    }
    onState('transcribing', { engine: 'in-page', local: true });
    const res = await callWorker(
      { type: 'transcribe', pcm, maxTokens },
      { transfer: [pcm.buffer] },
    );
    return { text: sanitizeTranscript(res.text), ms: res.ms || 0 };
  }

  function stopListening() {
    activeCapture?.stop();
  }

  function cancel() {
    activeCapture?.cancel();
    activeCapture = null;
  }

  function dispose() {
    cancel();
    if (worker) {
      worker.terminate();
      worker = null;
    }
    for (const entry of pending.values()) entry.reject(Error('Disposed'));
    pending.clear();
    loaded = false;
    loadPromise = null;
  }

  return {
    configured,
    isLoaded: () => loaded,
    modelBytes,
    sizeLabel: () => formatMegabytes(modelBytes),
    prepare,
    listenOnce,
    stopListening,
    cancel,
    dispose,
  };
}
