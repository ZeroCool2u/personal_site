// Static same-origin AudioWorkletProcessor (no blob: URL).
// Copies mono microphone chunks to the main thread for 16 kHz resampling and VAD.
class RelayPcmWorklet extends AudioWorkletProcessor {
  process(inputs) {
    const ch = inputs[0]?.[0];
    if (ch && ch.length) {
      const copy = new Float32Array(ch.length);
      copy.set(ch);
      this.port.postMessage(copy, [copy.buffer]);
    }
    return true;
  }
}

registerProcessor('relay-pcm-worklet', RelayPcmWorklet);
