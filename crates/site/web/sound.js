// Neon and Astra. Procedural bench sounds. No resources, timers or audio on arrival.
const STORE = "corner_sound_on";
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const noise = new WeakMap();
function air(ac) {
  if (!noise.has(ac)) {
    const buffer = ac.createBuffer(1, Math.ceil(ac.sampleRate * .6), ac.sampleRate);
    const data = buffer.getChannelData(0);
    let s = 2463534242;
    for (let i = 0; i < data.length; i++) {
      s ^= s << 13; s ^= s >>> 17; s ^= s << 5;
      data[i] = (s >>> 0) / 2147483648 - 1;
    }
    noise.set(ac,buffer);
  }
  return noise.get(ac);
}

// Also used verbatim by the offline audition. Times in seconds, gains linear.
export function strike(ac, output, kind, value=0) {
  const t = ac.currentTime + .002;
  const shape = (source, node, start, attack, level, span, shoulder=0) => {
    const begin = t + start;
    const g = ac.createGain();
    g.gain.setValueAtTime(.00001, begin);
    g.gain.linearRampToValueAtTime(level, begin+attack);
    if (shoulder) g.gain.exponentialRampToValueAtTime(level*.54,begin+shoulder);
    g.gain.exponentialRampToValueAtTime(.00001,begin+span);
    node.connect(g); g.connect(output);
    source.start(begin); source.stop(begin+span+.002);
  };
  const tone = (hz, endHz, start, attack, level, span, wave="sine", shoulder=0) => {
    const o = ac.createOscillator();
    o.type = wave;
    o.frequency.setValueAtTime(hz,t+start);
    o.frequency.exponentialRampToValueAtTime(endHz,t+start+span*.85);
    shape(o,o,start,attack,level,span,shoulder);
  };
  const rush = (hz, endHz, q, start, attack, level, span, shoulder=0, type="bandpass", dip=0) => {
    const o = ac.createBufferSource(), b = ac.createBiquadFilter();
    o.buffer = air(ac);
    b.type=type; b.Q.value=q;
    b.frequency.setValueAtTime(hz,t+start);
    if (dip) b.frequency.exponentialRampToValueAtTime(dip,t+start+span*.45);
    b.frequency.exponentialRampToValueAtTime(endHz,t+start+span*.93);
    o.connect(b);
    shape(o,b,start,attack,level,span,shoulder);
  };

  if (kind==="set" || kind==="reset") {
    const up = kind==="set", body = up ? 1380 : 840;
    rush(up?3200:2100,up?3200:2100,2.4,0,.0008,.225,.007);
    tone(body,body*.42,0,.001,.115,.018,"triangle");
    tone(up?2100:1280,up?2100:1280,.0055,.0007,.048,.0075);
  } else if (kind==="pellet") {
    // Two contacts on the rim. Leave space for the hiss to develop below them.
    tone(1960,1940,0,.0008,.063,.115);
    tone(3280,3260,0,.0008,.037,.052);
    tone(1960,1940,.030,.0008,.029,.081);
    rush(1850,3700,1.12,.041,.033,.050,.38,.152);
  } else if (kind==="soap") {
    const f=1280-(clamp(value,8,48)-8)*17;
    tone(f,f*.44,0,.0015,.115,.023);
    rush(2400,2400,0,0,.001,.041,.014,0,"highpass");
  } else if (kind==="fan") {
    // The small motor stays below the blades. Cooling reverses the spin.
    const c=Math.sqrt(clamp(Math.abs(value),1,3)), down=value<0;
    const lo=down ? 1.5*c : 1, hi=down ? .67 : c;
    rush(420*lo,625*hi,.82,0,.052,.068,.32,.166);
    rush(166*lo,204*hi,6.2,.006,.047,.085,.31,.156);
    rush(2200*lo,2500*hi,1.45,.014,.075,.018,.31,.135);
  } else if (kind==="throw") {
    // A crease opening, then the air across the wing.
    const speed=clamp(value,1,3);
    rush(3150,1750,1.3,0,.001,.066,.028);
    rush(1000,810,1.55,.009,.032,.062+.010*speed,.174,.064,"bandpass",2140+speed*190);
  } else if (kind==="land") {
    const old=value>3600;
    rush(1650,1480,2.8,0,.004,old ? .099 : .135,.036);
    rush(1280,1210,2.8,old ? .070 : .048,.004,old ? .054 : .081,.035);
  }
}

let ac, output, button, enabled=false, epoch=0, lastPop=-Infinity, lastLand=-Infinity;
function saved() {
  try { return sessionStorage.getItem(STORE)==="1"; } catch { return false; }
}
function hush() {
  epoch++;
  if (output) { output.disconnect(); output=null; }
  if (ac) {
    const old=ac; ac=null;
    try { old.close().catch(()=>{}); } catch {}
  }
}
function update() {
  button.title="Site sound effects";
  button.textContent=enabled?"Sounds: on":"Sounds: off";
  button.setAttribute("aria-pressed",String(enabled));
}
function fail() {
  hush(); enabled=false; update();
  button.textContent="No sound";
  button.title="Sound unavailable";
  try { sessionStorage.removeItem(STORE); } catch {}
}
function play(kind, value=0) {
  if (!enabled || document.hidden || !output || ac?.state!=="running") return;
  const now=performance.now();
  if (kind==="soap") { if (now-lastPop<70) return; lastPop=now; }
  if (kind==="land") { if (now-lastLand<300) return; lastLand=now; }
  strike(ac,output,kind,Number.isFinite(value)?value:0);
}
// Only gestures can create or resume a context. Never queue ambient events while suspended.
function arm(confirm=false) {
  if (!enabled || document.hidden) return;
  const id=epoch;
  try {
    if (!ac) {
      ac = new (window.AudioContext || window.webkitAudioContext)();
      output=ac.createGain();
      output.connect(ac.destination);
    }
    if (ac.state==="running") { if (confirm) play("set"); return; }
    const at=performance.now();
    ac.resume().then(()=>{
      if (confirm && id===epoch && performance.now()-at<250) play("set");
    },()=>{ if (id===epoch) fail(); });
  } catch { fail(); }
}
export function initSound() {
  if (button || !(window.AudioContext || window.webkitAudioContext)) return;
  const host=document.querySelector(".bench > span:nth-child(2)") || document.querySelector(".bench");
  if (!host) return;
  enabled=saved();
  button=host.querySelector("button[data-sound]")||document.createElement("button");
  button.type="button";
  button.className="mist-hold";
  button.disabled=false;
  update();
  if(!button.parentNode) host.append(" ",button);
  button.addEventListener("click",()=>{
    enabled=!enabled;
    try { sessionStorage.setItem(STORE,enabled?"1":"0"); } catch {}
    update();
    if (enabled) arm(true); else hush();
  });
  const unlock=e=>{if(e.isTrusted && e.target!==button && (!ac || ac.state!=="running"))arm();};
  for(const type of ["pointerdown","pointerup","keydown","click"])
    window.addEventListener(type,unlock,{capture:true,passive:true});
  document.addEventListener("visibilitychange",()=>{if(document.hidden) hush();});
  window.addEventListener("pagehide",hush);
  window.addEventListener("pageshow",e=>{if(e.persisted){enabled=saved();update();}});
  // Sound the local action once. A new document never replays it.
  document.addEventListener("click",e=>{
    if (!enabled || e.defaultPrevented || e.button || e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) return;
    const a=e.target.closest?.("a");
    if (!a || a.classList.contains("quiet")) return;
    if (a.matches(".lamp-line a.move, .bit a.move")) {
      const label=a.textContent.trim();
      if (/\breset\b/i.test(label)) play("reset");
      else if (/\bset\b/i.test(label)) play("set");
    } else if (a.matches(".cpu-up, .cpu-reset")) {
      const current=parseFloat(getComputedStyle(document.body).getPropertyValue("--clock"))||1;
      const next=Number(new URL(a.href).searchParams.get("clock"))||1;
      play("fan",a.matches(".cpu-reset")?-current:next);
    }
  });
  document.addEventListener("submit",e=>{
    if (!e.defaultPrevented && e.target.matches("form.fog-line")) play("pellet");
  });
  document.addEventListener("soap:pop",e=>{
    if (e.detail?.cause==="pointer") play("soap",e.detail.r);
  });
  document.addEventListener("live:throw",e=>play("throw",e.detail?.v));
  document.addEventListener("live:land",e=>play("land",e.detail?.waited_s));
}
if(typeof document!=="undefined") {
  if(document.readyState==="loading") document.addEventListener("DOMContentLoaded",initSound,{once:true});
  else initSound();
}

