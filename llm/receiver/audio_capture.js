// Microphone capture + 16 kHz mono downsampling + lightweight RMS voice-activity detector.
// Uses a static same-origin AudioWorklet (no blob: URL) with ScriptProcessorNode fallback.
// Stops all MediaStreamTracks before resolving so iPhone Safari releases AVAudioSession cleanly.

const TARGET_RATE = 16_000;

/** Box-filter downsample to 16 kHz mono Float32Array. */
export function downsampleTo16k(chunks, inputRate) {
  let total = 0;
  for (const c of chunks) total += c.length;
  if (!total) return new Float32Array(0);
  const mono = new Float32Array(total);
  let off = 0;
  for (const c of chunks) {
    mono.set(c, off);
    off += c.length;
  }
  if (inputRate === TARGET_RATE) return mono;
  const ratio = inputRate / TARGET_RATE;
  const outLen = Math.max(1, Math.floor(mono.length / ratio));
  const out = new Float32Array(outLen);
  const box = Math.max(1, Math.floor(ratio));
  for (let i = 0; i < outLen; i++) {
    const start = Math.floor(i * ratio);
    const end = Math.min(mono.length, start + box);
    let sum = 0;
    for (let j = start; j < end; j++) sum += mono[j];
    out[i] = sum / Math.max(1, end - start);
  }
  return out;
}

export function rmsLevel(samples) {
  if (!samples || !samples.length) return 0;
  let ss = 0;
  for (let i = 0; i < samples.length; i++) ss += samples[i] * samples[i];
  return Math.sqrt(ss / samples.length);
}

/**
 * Capture a single spoken utterance as 16 kHz mono PCM.
 * Auto-stops after `silenceMs` of trailing silence once speech crosses `vadThreshold`,
 * or after `maxMs` total, or whenever the returned handle's `stop()` / `cancel()` is invoked.
 */
export function startPcmCapture({
  workletUrl = new URL('./pcm_worklet.js', import.meta.url).href,
  vadThreshold = 0.015,
  silenceMs = 1100,
  noSpeechMs = 4500,
  maxMs = 12_000,
  onLevel = () => {},
  win = globalThis,
} = {}) {
  let done = false;
  let cancelled = false;
  let finishFn = null;
  let stream = null;
  let ctx = null;
  let node = null;
  let source = null;
  let mute = null;
  let maxTimer = null;

  function cleanup() {
    clearTimeout(maxTimer);
    try { node?.disconnect?.(); } catch { /* ignore */ }
    try { source?.disconnect?.(); } catch { /* ignore */ }
    try { mute?.disconnect?.(); } catch { /* ignore */ }
    if (stream) {
      for (const track of stream.getTracks()) {
        try { track.stop(); } catch { /* ignore */ }
      }
      stream = null;
    }
    if (ctx) {
      const c = ctx;
      ctx = null;
      c.close?.().catch?.(() => {});
    }
  }

  const promise = new Promise((resolve, reject) => {
    const md = win?.navigator?.mediaDevices;
    const AC = win?.AudioContext || win?.webkitAudioContext;
    if (!md?.getUserMedia || !AC) {
      reject(Object.assign(Error('Microphone capture unavailable'), { code: 'audio-capture' }));
      return;
    }

    const chunks = [];
    let heardSpeech = false;
    let lastVoiceAt = 0;
    let startedAt = 0;
    let sampleRate = 48_000;

    function finish(abort = false) {
      if (done) return;
      done = true;
      cancelled = abort;
      cleanup();
      if (abort) {
        reject(Object.assign(Error('Aborted'), { code: 'aborted' }));
        return;
      }
      if (!heardSpeech || !chunks.length) {
        reject(Object.assign(Error('No speech heard'), { code: 'no-speech' }));
        return;
      }
      resolve(downsampleTo16k(chunks, sampleRate));
    }
    finishFn = finish;

    function ingest(chunk) {
      if (done) return;
      chunks.push(chunk);
      const level = rmsLevel(chunk);
      onLevel(level);
      const now = Date.now();
      if (level >= vadThreshold) {
        heardSpeech = true;
        lastVoiceAt = now;
      } else if (heardSpeech && now - lastVoiceAt >= silenceMs) {
        finish(false);
      } else if (!heardSpeech && now - startedAt >= noSpeechMs) {
        finish(false);
      }
    }

    md.getUserMedia({
      audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true, autoGainControl: true },
    }).then(async mediaStream => {
      if (done) {
        for (const t of mediaStream.getTracks()) t.stop();
        return;
      }
      stream = mediaStream;
      ctx = new AC();
      if (ctx.state !== 'running') await ctx.resume();
      if (done) return;
      sampleRate = ctx.sampleRate || 48_000;
      startedAt = Date.now();
      lastVoiceAt = startedAt;
      source = ctx.createMediaStreamSource(stream);
      mute = ctx.createGain();
      mute.gain.value = 0;

      if (ctx.audioWorklet?.addModule) {
        try {
          await ctx.audioWorklet.addModule(workletUrl);
          if (done) return;
          node = new win.AudioWorkletNode(ctx, 'relay-pcm-worklet');
          node.port.onmessage = ev => ingest(ev.data);
          source.connect(node).connect(mute).connect(ctx.destination);
        } catch {
          node = null;
        }
      }
      if (done) return;
      if (!node && typeof ctx.createScriptProcessor === 'function') {
        node = ctx.createScriptProcessor(2048, 1, 1);
        node.onaudioprocess = ev => {
          const ch = ev.inputBuffer.getChannelData(0);
          ingest(new Float32Array(ch));
        };
        source.connect(node).connect(mute).connect(ctx.destination);
      }
      if (!node) {
        cleanup();
        done = true;
        reject(Object.assign(Error('Audio capture node unavailable'), { code: 'audio-capture' }));
        return;
      }
      maxTimer = setTimeout(() => finish(false), maxMs);
    }).catch(err => {
      cleanup();
      done = true;
      const name = err?.name || '';
      const code = (name === 'NotAllowedError' || name === 'SecurityError') ? 'not-allowed' : 'audio-capture';
      reject(Object.assign(Error(err?.message || 'Microphone error'), { code }));
    });
  });

  return {
    promise,
    stop: () => finishFn?.(false),
    cancel: () => finishFn?.(true),
    isCancelled: () => cancelled,
  };
}
