/**
 * voice_audio.js — Swappable Board-style Web Audio engine for tiny_lm.
 *
 * Zero copyrighted game files. Two interchangeable backends:
 *   1. Default public voice: 100% original procedural reversed-formant synthesis
 *      through a generated resonant metallic-chamber convolver + soft sub-hum.
 *   2. Optional local BYO-Pack: user drops their own local .wav/.ogg/.mp3 folder
 *      via <input type="file" webkitdirectory> (stays strictly in local browser
 *      memory via decodeAudioData; never uploaded or hosted).
 *
 * Safari / iOS note: call `await voice.unlock()` inside a click/touchend handler.
 */

export class BoardVoice {
  constructor(voiceMap) {
    this.voiceMap = voiceMap; // { slots: {v00..v31}, tokens: [{token, clips, pitch, pause_ms}] }
    this.ctx = null;
    this.master = null;
    this.convolver = null;
    this.dryGain = null;
    this.wetGain = null;
    this.droneOsc = null;
    this.droneGain = null;
    this.synthBuffers = new Map(); // slot -> AudioBuffer (procedural original grains)
    this.customBuffers = new Map(); // slot -> AudioBuffer (optional local user clips)
    this.muted = false;
  }

  /** Must be called from a user gesture (click / tap) so iPhone Safari unlocks audio. */
  async unlock() {
    if (!this.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      this.ctx = new AC();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0.65;

      this.dryGain = this.ctx.createGain();
      this.dryGain.gain.value = 0.55;

      this.wetGain = this.ctx.createGain();
      this.wetGain.gain.value = 0.55;

      this.convolver = this.ctx.createConvolver();
      this.convolver.buffer = this._makeChamberImpulse(1.35, 2.8);

      this.dryGain.connect(this.master);
      this.convolver.connect(this.wetGain);
      this.wetGain.connect(this.master);
      this.master.connect(this.ctx.destination);

      this._prebakeProceduralBank();
    }
    if (this.ctx.state === "suspended") {
      await this.ctx.resume();
    }
  }

  setMuted(flag) {
    this.muted = !!flag;
    if (this.master && this.ctx) {
      this.master.gain.setTargetAtTime(this.muted ? 0 : 0.65, this.ctx.currentTime, 0.03);
    }
  }

  /**
   * Load local user-supplied audio clips (never uploaded; decoded strictly client-side).
   * Matches files named `v00.wav`..`v31.ogg` directly, or maps arbitrary clips round-robin
   * across all 32 slots so any extracted clip folder works immediately without retraining.
   */
  async loadLocalFiles(fileList) {
    await this.unlock();
    const files = Array.from(fileList)
      .filter((f) => /\.(wav|ogg|mp3|m4a|flac|webm)$/i.test(f.name))
      .sort((a, b) => a.name.localeCompare(b.name));
    if (!files.length) return 0;

    const named = new Map(), pool = [];
    const slots = Object.keys(this.voiceMap.slots).sort();
    let count = 0;
    // Decode one file at a time. Retain only short grains, even with a large folder.
    for (const file of files) {
      const match = /^(v[0-9]{2})\./i.exec(file.name);
      const slot = match && match[1].toLowerCase();
      const direct = slot && slots.includes(slot);
      if (!direct && pool.length >= slots.length) continue;
      try {
        const buf = await this.ctx.decodeAudioData(await file.arrayBuffer());
        if (direct) named.set(slot, this._extractGrain(buf, 0));
        else {
          const n = Math.min(4, Math.max(1, Math.floor(buf.duration / 0.55)));
          for (let j = 0; j < n && pool.length < slots.length; j++)
            pool.push(this._extractGrain(buf, j, n));
        }
        count++;
      } catch (_) { /* Skip unreadable files. */ }
    }
    // An explicit v01.wav changes only v01. Other slots retain the original
    // synth or their earlier local override. Unnamed files form a new bank.
    if (pool.length) {
      this.customBuffers.clear();
      slots.forEach((name, i) => this.customBuffers.set(name, pool[i % pool.length]));
    }
    for (const [slot, grain] of named) this.customBuffers.set(slot, grain);
    return count;
  }

  /** Slice a clean ~180 ms energetic grain with 16 ms cosine fade-in/out from a longer clip. */
  _extractGrain(buf, sliceIdx = 0, totalSlices = 1) {
    if (buf.duration <= 0.45) return buf;
    const sr = buf.sampleRate;
    const ch0 = buf.getChannelData(0);
    const grainLen = Math.min(buf.length, Math.floor(sr * (0.15 + (sliceIdx % 3) * 0.035)));
    const regionStart = Math.floor((buf.length * sliceIdx) / Math.max(1, totalSlices));
    const regionEnd = Math.min(buf.length - grainLen, Math.floor((buf.length * (sliceIdx + 1)) / Math.max(1, totalSlices)));

    // Find highest-energy non-silent window in this slice
    let bestPos = Math.min(regionStart, Math.max(0, buf.length - grainLen));
    let bestE = -1;
    const hop = Math.max(256, Math.floor(sr * 0.02));
    for (let p = regionStart; p <= regionEnd; p += hop) {
      let e = 0;
      for (let i = 0; i < grainLen; i += 16) {
        const v = ch0[p + i];
        e += v * v;
      }
      if (e > bestE) {
        bestE = e;
        bestPos = p;
      }
    }

    const out = this.ctx.createBuffer(buf.numberOfChannels, grainLen, sr);
    const fade = Math.min(Math.floor(grainLen / 4), Math.floor(sr * 0.016));
    for (let c = 0; c < buf.numberOfChannels; c++) {
      const src = buf.getChannelData(c);
      const dst = out.getChannelData(c);
      for (let i = 0; i < grainLen; i++) {
        let gain = 1;
        if (i < fade) gain = 0.5 - 0.5 * Math.cos((Math.PI * i) / fade);
        else if (i > grainLen - fade) gain = 0.5 - 0.5 * Math.cos((Math.PI * (grainLen - i)) / fade);
        dst[i] = src[bestPos + i] * gain;
      }
    }
    return out;
  }

  clearLocalFiles() {
    this.customBuffers.clear();
  }

  /** Speak one token ID and return how many milliseconds to wait before the next token. */
  speakToken(tokenId) {
    const entry = this.voiceMap.tokens[tokenId];
    if (!entry) return 60;
    const clips = entry.clips || [];
    const pitch = entry.pitch || 1.0;
    const pauseMs = entry.pause_ms ?? 55;

    if (!this.ctx || this.muted || !clips.length) {
      return Math.max(45, pauseMs + clips.length * 95);
    }

    let offset = 0;
    const now = this.ctx.currentTime + 0.01;
    for (const slot of clips) {
      const buf = this.customBuffers.get(slot) || this.synthBuffers.get(slot);
      if (!buf) continue;
      const src = this.ctx.createBufferSource();
      src.buffer = buf;
      src.playbackRate.value = pitch * (0.97 + Math.random() * 0.06);

      const g = this.ctx.createGain();
      g.gain.value = slot === "v28" ? 0.45 : slot === "v31" ? 0.4 : 0.72;

      src.connect(g);
      g.connect(this.dryGain);
      g.connect(this.convolver);
      src.start(now + offset);

      // Overlap slightly for eerie reversed Board cadence
      const dur = Math.min(0.28, buf.duration / src.playbackRate.value);
      offset += dur * 0.72;
    }

    return Math.round(offset * 1000 + pauseMs);
  }

  /** Subtle subterranean Board carrier hum during an active transmission. */
  startHum() {
    if (!this.ctx || this.muted || this.droneOsc) return;
    const osc = this.ctx.createOscillator();
    const sub = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    osc.type = "sine";
    osc.frequency.value = 58.27; // Bb1
    sub.type = "triangle";
    sub.frequency.value = 87.31; // F2 fifth
    gain.gain.setValueAtTime(0.0001, this.ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.055, this.ctx.currentTime + 0.35);

    const filt = this.ctx.createBiquadFilter();
    filt.type = "lowpass";
    filt.frequency.value = 180;

    osc.connect(filt);
    sub.connect(filt);
    filt.connect(gain);
    gain.connect(this.master);
    osc.start();
    sub.start();
    this.droneOsc = [osc, sub];
    this.droneGain = gain;
  }

  stopHum() {
    if (!this.ctx || !this.droneOsc || !this.droneGain) return;
    const t = this.ctx.currentTime;
    this.droneGain.gain.cancelScheduledValues(t);
    this.droneGain.gain.setTargetAtTime(0.0001, t, 0.14);
    const oscs = this.droneOsc;
    this.droneOsc = null;
    this.droneGain = null;
    setTimeout(() => oscs.forEach((o) => { try { o.stop(); } catch (_) {} }), 650);
  }

  /** Generate an inverted-cavity metallic hall impulse response (100% original). */
  _makeChamberImpulse(seconds, decay) {
    const sr = this.ctx.sampleRate;
    const len = Math.floor(sr * seconds);
    const buf = this.ctx.createBuffer(2, len, sr);
    for (let ch = 0; ch < 2; ch++) {
      const data = buf.getChannelData(ch);
      for (let i = 0; i < len; i++) {
        const t = i / len;
        const env = Math.pow(1 - t, decay);
        // Subtle metallic ring modes at 210 Hz & 540 Hz blended with diffuse noise
        const ring = 0.18 * Math.sin(2 * Math.PI * (210 + ch * 11) * (i / sr))
                   + 0.10 * Math.sin(2 * Math.PI * 540 * (i / sr));
        data[i] = ((Math.random() * 2 - 1) * 0.8 + ring) * env;
      }
    }
    return buf;
  }

  /**
   * Synthesize 32 original reversed-formant syllables into AudioBuffers.
   * Reversing the envelope & pitch glide creates the signature inverted-speech uncanny timbre.
   */
  _prebakeProceduralBank() {
    const sr = this.ctx.sampleRate;
    const formants = {
      low:  [[280, 680, 2100], [340, 760, 2200], [300, 620, 1950], [390, 820, 2300]],
      mid:  [[520, 1180, 2450], [480, 1340, 2500], [600, 1120, 2380], [450, 1480, 2600]],
      high: [[310, 2150, 2900], [420, 1920, 2750], [360, 2050, 2850], [500, 1780, 2650]],
    };

    const makeGrain = (dur, f0Start, f0End, fPair, noisy, reverse) => {
      const n = Math.floor(sr * dur);
      const buf = this.ctx.createBuffer(1, n, sr);
      const out = buf.getChannelData(0);
      let phase = 0;
      const [f1, f2, f3] = fPair;
      for (let i = 0; i < n; i++) {
        const u = i / n;
        const f0 = f0Start + (f0End - f0Start) * u;
        phase += (2 * Math.PI * f0) / sr;
        // Glottal-like harmonic pulse shaped by three formant resonances
        const src = Math.sin(phase) * 0.45
          + Math.sin(phase * 2) * 0.25
          + Math.sin(2 * Math.PI * f1 * (i / sr)) * 0.35
          + Math.sin(2 * Math.PI * f2 * (i / sr)) * 0.22
          + Math.sin(2 * Math.PI * f3 * (i / sr)) * 0.08
          + (noisy ? (Math.random() * 2 - 1) * 0.45 : (Math.random() * 2 - 1) * 0.06);
        // Fast attack, exponential decay — then reversed so sound swells backward and snaps shut!
        const env = Math.min(1, u * 18) * Math.pow(1 - u, 1.8);
        const idx = reverse ? n - 1 - i : i;
        out[idx] = Math.tanh(src * env * 1.15) * 0.65;
      }
      return buf;
    };

    for (let i = 0; i < 8; i++) {
      this.synthBuffers.set(`v0${i}`, makeGrain(0.14 + (i % 3) * 0.03, 95 + i * 4, 72 + i * 2, formants.low[i % 4], false, true));
    }
    for (let i = 0; i < 8; i++) {
      const id = `v${String(8 + i).padStart(2, "0")}`;
      this.synthBuffers.set(id, makeGrain(0.12 + (i % 3) * 0.025, 130 + i * 5, 108 + i * 3, formants.mid[i % 4], false, true));
    }
    for (let i = 0; i < 8; i++) {
      const id = `v${String(16 + i).padStart(2, "0")}`;
      this.synthBuffers.set(id, makeGrain(0.10 + (i % 2) * 0.03, 175 + i * 6, 150 + i * 4, formants.high[i % 4], false, true));
    }
    for (let i = 0; i < 4; i++) {
      const id = `v${24 + i}`;
      this.synthBuffers.set(id, makeGrain(0.09 + i * 0.015, 160, 120, formants.high[i], true, true));
    }
    // v28: slash double-speak harmonic split click
    this.synthBuffers.set("v28", makeGrain(0.08, 320, 190, [620, 1400, 2800], false, true));
    // v29: phrase-end low cavern drop
    this.synthBuffers.set("v29", makeGrain(0.22, 110, 58, [260, 580, 1600], false, false));
    // v30: question upward hollow bend
    this.synthBuffers.set("v30", makeGrain(0.19, 115, 185, [420, 1100, 2200], false, true));
    // v31: opening Board resonant swell
    this.synthBuffers.set("v31", makeGrain(0.26, 70, 92, [240, 520, 1200], false, true));
  }
}
