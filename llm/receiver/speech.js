// Browser speech-to-text adapter for Speak into the Void.
// Zero work, zero network, and zero permission prompts on import or page load.
// Prefers on-device recognition (`processLocally = true`) wherever supported,
// enforces half-duplex ordering (`onend` before `onFinal`) for iOS Safari audio-session safety,
// and never opens a vendor/cloud recognizer without explicit caller acknowledgement.

const ERROR_COPY = {
  'not-allowed': 'Microphone permission was blocked. Allow microphone access or type your message.',
  'service-not-allowed': 'Speech recognition is not allowed in this browser or needs an on-device pack. Type your message instead.',
  'no-speech': 'No speech heard. Try speaking again or type your message.',
  'audio-capture': 'No working microphone was found. Type your message instead.',
  'network': 'Speech recognition could not reach its service. Type your message instead.',
  'language-not-supported': 'English speech recognition is not available here. Type your message instead.',
  'aborted': '',
};

export function getRecognitionCtor(win = globalThis) {
  return win?.SpeechRecognition || win?.webkitSpeechRecognition || null;
}

/** Pure, synchronous feature check. Never allocates a recognizer or prompts. */
export function detectSpeech(win = globalThis) {
  const Ctor = getRecognitionCtor(win);
  if (!Ctor) {
    return {
      supported: false,
      prefixed: false,
      supportsProcessLocally: false,
      supportsAvailable: false,
      supportsInstall: false,
    };
  }
  const proto = Ctor.prototype || {};
  const supportsProcessLocally = 'processLocally' in proto;
  return {
    supported: true,
    prefixed: !win?.SpeechRecognition && !!win?.webkitSpeechRecognition,
    supportsProcessLocally,
    supportsAvailable: typeof Ctor.available === 'function',
    supportsInstall: typeof Ctor.install === 'function',
  };
}

/**
 * Bounded-timeout probe for on-device recognition capability.
 * Chrome desktop (observed in Chromium 152) can stall on `available({ processLocally: true })`
 * when offline or before SODA initializes; racing with a timeout prevents UI deadlock.
 */
export async function probeLocalCapability({
  lang = 'en-US',
  timeoutMs = 1500,
  win = globalThis,
} = {}) {
  const caps = detectSpeech(win);
  if (!caps.supported) {
    return { supported: false, mode: 'unsupported', rawStatus: null, caps };
  }
  const Ctor = getRecognitionCtor(win);
  if (!caps.supportsProcessLocally || !caps.supportsAvailable) {
    return { supported: true, mode: 'browser-service', rawStatus: null, caps };
  }
  let timer;
  const timedOut = Symbol('timeout');
  try {
    const status = await Promise.race([
      Ctor.available({ langs: [lang], processLocally: true }),
      new Promise(resolve => { timer = setTimeout(() => resolve(timedOut), timeoutMs); }),
    ]);
    if (status === 'available') {
      return { supported: true, mode: 'local-ready', rawStatus: status, caps };
    }
    if ((status === 'downloadable' || status === 'downloading') && caps.supportsInstall) {
      return { supported: true, mode: 'local-downloadable', rawStatus: status, caps };
    }
    return {
      supported: true,
      mode: 'browser-service',
      rawStatus: status === timedOut ? 'timeout' : String(status),
      caps,
    };
  } catch {
    return { supported: true, mode: 'browser-service', rawStatus: 'error', caps };
  } finally {
    clearTimeout(timer);
  }
}

/** Plain-English privacy notice shown before opening the microphone. */
export function disclosureText(mode) {
  switch (mode) {
    case 'local-ready':
      return 'Voice stays on this device in your browser.';
    case 'local-downloadable':
      return 'Your browser can download its own on-device English speech pack so voice stays on this device.';
    case 'browser-service':
      return 'Typing stays on this device. Voice uses your browser\'s speech recognition, which may send audio to Apple or Google.';
    default:
      return 'Voice input is not available in this browser. Type your message instead.';
  }
}

export function describeSpeechError(code) {
  if (!code) return 'Speech recognition stopped unexpectedly. Type your message instead.';
  if (Object.hasOwn(ERROR_COPY, code)) return ERROR_COPY[code];
  return 'Speech recognition could not complete. Type your message instead.';
}

/**
 * Half-duplex SpeechRecognition session controller.
 *
 * Key guarantees:
 * 1. Never opens a browser/cloud recognizer unless `privacyPolicy === 'prefer-local'`
 *    AND the caller explicitly passes `{ allowBrowserService: true }` (after showing disclosure).
 * 2. Calls `onBeforeListen()` synchronously before `rec.start()` so any active Web Audio
 *    playback stops first (prevents acoustic feedback and iOS Safari audio-session collision).
 * 3. Delivers `onFinal(transcript)` ONLY inside `rec.onend`, after the OS microphone session
 *    has closed (required on iPhone Safari before resuming AudioContext for the spoken reply).
 */
export function createSpeechInput({
  lang = 'en-US',
  privacyPolicy = 'prefer-local', // 'prefer-local' | 'local-only'
  probeTimeoutMs = 1500,
  capability = null,
  onBeforeListen = () => {},
  onState = () => {},
  onInterim = () => {},
  onFinal = () => {},
  onError = () => {},
  win = globalThis,
  doc = globalThis.document,
} = {}) {
  const events = new AbortController();
  let session = 0;
  let active = null;
  let listening = false;
  let installing = false;
  let cachedProbe = capability;
  let disposed = false;

  function setState(state, detail = {}) {
    if (disposed) return;
    onState(state, detail);
  }

  async function probe(force = false) {
    if (!force && cachedProbe) return cachedProbe;
    cachedProbe = await probeLocalCapability({ lang, timeoutMs: probeTimeoutMs, win });
    return cachedProbe;
  }

  function finishActive(abort = false) {
    const rec = active;
    active = null;
    listening = false;
    if (!rec) return;
    try {
      if (abort) rec.abort();
      else rec.stop();
    } catch {
      // Ignore InvalidStateError if already stopped.
    }
  }

  function cancel(silent = true) {
    if (!listening && !installing) return;
    session++;
    installing = false;
    finishActive(true);
    setState('idle', { cancelled: true, silent });
  }

  function stop() {
    if (!listening || !active) return;
    try {
      active.stop();
    } catch {
      cancel(true);
    }
  }

  async function start({ allowBrowserService = false } = {}) {
    if (disposed) return { started: false, reason: 'disposed' };
    if (listening) {
      stop();
      return { started: false, reason: 'stopped' };
    }
    const Ctor = getRecognitionCtor(win);
    if (!Ctor) {
      const msg = disclosureText('unsupported');
      onError('unsupported', msg);
      return { started: false, reason: 'unsupported' };
    }

    const mySession = ++session;
    const info = cachedProbe || await probe();
    if (disposed || mySession !== session) return { started: false, reason: 'cancelled' };

    let useLocal = false;

    if (info.mode === 'local-ready') {
      useLocal = true;
    } else if (info.mode === 'local-downloadable') {
      installing = true;
      setState('installing', { mode: info.mode });
      let ok = false;
      try {
        ok = Boolean(await Ctor.install({ langs: [lang], processLocally: true }));
      } catch {
        ok = false;
      }
      installing = false;
      if (disposed || mySession !== session) return { started: false, reason: 'cancelled' };
      if (ok) {
        cachedProbe = { ...info, mode: 'local-ready', rawStatus: 'available' };
        useLocal = true;
      } else if (privacyPolicy === 'local-only') {
        const msg = 'On-device speech pack could not be installed. Type your message instead.';
        setState('idle', { reason: 'install-failed' });
        onError('service-not-allowed', msg);
        return { started: false, reason: 'install-failed' };
      } else if (!allowBrowserService) {
        setState('needs-consent', { mode: 'browser-service', notice: disclosureText('browser-service') });
        return { started: false, reason: 'needs-consent', mode: 'browser-service' };
      }
    } else {
      // mode === 'browser-service'
      if (privacyPolicy === 'local-only') {
        const msg = 'On-device speech recognition is not available in this browser. Type your message instead.';
        setState('idle', { reason: 'local-unavailable' });
        onError('service-not-allowed', msg);
        return { started: false, reason: 'local-unavailable' };
      }
      if (!allowBrowserService) {
        setState('needs-consent', { mode: 'browser-service', notice: disclosureText('browser-service') });
        return { started: false, reason: 'needs-consent', mode: 'browser-service' };
      }
    }

    // Stop any playing receiver audio synchronously before taking the microphone.
    onBeforeListen();
    if (disposed || mySession !== session) return { started: false, reason: 'cancelled' };

    const rec = new Ctor();
    rec.lang = lang;
    rec.continuous = false;
    rec.interimResults = true;
    rec.maxAlternatives = 1;
    if (useLocal) {
      rec.processLocally = true;
      if (rec.processLocally !== true) {
        onError('service-not-allowed', 'On-device speech is unavailable here. Try typing.');
        return { started:false, reason:'not-local' };
      }
    }

    active = rec;
    listening = true;
    let finalText = '';
    let lastInterim = '';
    let errorCode = null;
    let ended = false;

    setState('listening', { local: useLocal, mode: useLocal ? 'local-ready' : 'browser-service' });

    rec.onresult = event => {
      if (mySession !== session || disposed) return;
      let committed = '';
      let interim = '';
      const results = event?.results;
      if (!results) return;
      for (let i = 0; i < results.length; i++) {
        const res = results[i];
        const text = res?.[0]?.transcript || '';
        if (res?.isFinal) committed += text;
        else interim += text;
      }
      if (committed.trim()) finalText = committed.trim();
      lastInterim = (committed + interim).trim();
      if (lastInterim) onInterim(lastInterim, { isFinal: Boolean(committed.trim() && !interim.trim()) });
      if (committed.trim() && !interim.trim()) {
        // Explicit stop releases the iOS audio session cleanly before onend fires.
        try { rec.stop(); } catch { /* already stopping */ }
      }
    };

    rec.onerror = event => {
      if (mySession !== session || disposed) return;
      errorCode = event?.error || 'unknown';
      if (errorCode === 'service-not-allowed' && useLocal) {
        // Invalidate cached probe if OS removed the local pack.
        cachedProbe = null;
      }
    };

    rec.onend = () => {
      if (ended || mySession !== session || disposed) return;
      ended = true;
      if (active === rec) active = null;
      listening = false;
      if (mySession !== session || disposed) return;

      const spoken = errorCode ? '' : finalText.trim();
      setState('idle', { local: useLocal, spoken: Boolean(spoken), error: errorCode });

      if (spoken) {
        onFinal(spoken, { local: useLocal });
        return;
      }
      if (errorCode) {
        onError(errorCode, describeSpeechError(errorCode));
        return;
      }
      if (!errorCode) {
        onError('no-speech', describeSpeechError('no-speech'));
      }
    };

    try {
      rec.start();
      return { started: true, local: useLocal };
    } catch {
      active = null;
      listening = false;
      setState('idle', { error: 'start-failed' });
      onError('audio-capture', 'Could not start the microphone. Type your message instead.');
      return { started: false, reason: 'start-failed' };
    }
  }

  if (doc?.addEventListener) {
    doc.addEventListener('visibilitychange', () => {
      if (doc.hidden) cancel(true);
    }, { signal: events.signal });
  }
  if (win?.addEventListener) {
    win.addEventListener('pagehide', () => cancel(true), { signal: events.signal });
  }

  return {
    detect: () => detectSpeech(win),
    probe,
    disclosureText,
    isListening: () => listening,
    isInstalling: () => installing,
    start,
    stop,
    cancel,
    dispose() {
      disposed = true;
      cancel(true);
      events.abort();
    },
  };
}
