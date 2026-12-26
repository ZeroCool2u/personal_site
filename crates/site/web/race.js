// A photo finish over the river. Both editions travel in a single answer with
// their own timings. No clocks run on the server and a replay asks for nothing.
const clock = ms => Math.floor(ms/1000) + "." + String(ms%1000).padStart(3,"0");
const number = new Intl.NumberFormat("en-US");
const group = n => number.format(n);
const list = document.getElementById("race");
if (list) start(list);

function start(list) {
  if (!window.ResizeObserver || !window.TextEncoder || !window.TextDecoder) return;
  const rate = Number(list.dataset.rate) || 240;
  const items = [...list.querySelectorAll("li[data-lane]")];
  if (items.length !== 2) return;
  const lanes = items.map(li => ({li, label:li.textContent.split(" · ")[0].trim()}));
  const verdict = list.nextElementSibling?.matches("p") ? list.nextElementSibling : null;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const box = document.createElement("div");
  box.className = "race";
  const style = document.createElement("style");
  style.textContent = `
  .race{margin:1rem 0;--case:#192f32;--face:#112126;--text:#f5f2da;--stock:#fcf4dd;--type:#233336;--fire:#ffac75;--sea:#82f1cd;--paint:#244144;font:.8125rem/1.3 var(--mono);container-type:inline-size}
  .race-desk{border:1px solid #0c181b;border-radius:9px;background:var(--case);padding:6px;box-shadow:inset 0 1px #ffffff54,0 2px 0 #0007,0 4px 9px #13221f1f;color:var(--text)}
  .race-view{position:relative;isolation:isolate;height:160px;height:clamp(141px,28cqw,224px);overflow:hidden;border-radius:4px 4px 0 0;outline:1px solid #081417;background:#142534}
  .race-view svg{display:block;width:100%;height:100%;font:bold 13px var(--mono);forced-color-adjust:none}
  .race-view span{position:absolute;top:5px;left:10px;display:flex;align-items:center;gap:7px;font:700 11px/1.2 var(--mono);color:#fff7df;letter-spacing:.06em;text-transform:uppercase;background:#102231cf;padding:3px 6px;border-radius:2px}
  .race-view span::before{content:"";width:7px;height:7px;background:var(--fire);border-radius:50%}
  .race-view.is-photo span::before{border-radius:0;background:none;outline:1px solid var(--sea);outline-offset:1px;border:1px solid var(--sea);width:9px}
  .race-lanes{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:6px}
  .race-lane{margin:0;min-width:0;--lane:var(--fire);position:relative;background:var(--face);border-radius:0 0 3px 3px}
  .race-lane+.race-lane{--lane:var(--sea)}
  .race-lane figcaption{padding:.55rem .75rem .45rem;display:grid;align-items:center;gap:.3rem .1rem;grid-template-columns:1fr auto;font-variant-numeric:tabular-nums;overflow-wrap:anywhere}
  .race-lane b{display:flex;min-width:0;gap:.55em;align-items:center;grid-column:1/-1}
  .race-lane b::before{content:"1";font-size:.75rem;border-radius:50%;width:1.5em;line-height:1.5;flex:none;text-align:center;color:#102331;background:var(--lane)}
  .race-lane+.race-lane b::before{content:"2"}
  .race-lane span{font-size:.75rem;color:#c6d6d4}
  .race-lane strong{font-size:1.08rem;line-height:1.1;color:var(--lane)}
  .race-lane i{height:3px;display:block;background:var(--paint);overflow:hidden}
  .race-lane i::before{content:"";display:block;height:100%;background:var(--lane);transform-origin:left;transform:scaleX(var(--seen,0))}
  .race-tape{overflow:hidden;position:relative;padding:6px 11px;border-radius:0 0 3px 3px;box-shadow:inset 0 2px 4px #33241145;background:var(--stock)}
  .race-tape::before{content:"";position:absolute;inset:0;background:radial-gradient(circle,#27303295 1.3px,transparent 1.6px) left/8px 12px repeat-y,radial-gradient(circle,#27303295 1.3px,transparent 1.6px) right/8px 12px repeat-y;pointer-events:none}
  .race-lane .race-tape pre{font:.725rem/1.3 var(--mono);white-space:pre-wrap;overflow-wrap:anywhere;overflow:hidden;background:none;color:var(--type);height:9.1em;margin:0;border:0;padding:0;box-shadow:none}
  .race-tape mark{background:#ffdb9f;color:#632700}
  .race-tape pre::after{content:attr(data-gap);visibility:hidden}
  .race-lane.is-home b::after{content:"1st";margin-left:auto;color:var(--lane)}
  .race-lane.is-home:has(pre[data-gap]) b::after{display:none}
  .race-lane.is-home:has(pre[data-gap]) .race-tape::after{position:absolute;content:"FIRST";right:10%;bottom:7%;transform:rotate(-6deg);font:900 1.06rem/1.3 var(--mono);letter-spacing:.08em;color:#005741;background:var(--stock);border:3px double;padding:0 .5em;border-radius:3px}
  .race-panel{display:flex;flex-wrap:wrap;gap:.3rem .8rem;align-items:center;justify-content:space-between;padding:.5rem .4rem .18rem;min-height:3.25rem}
  .race-strip{flex:1 1 12ch;overflow-wrap:anywhere;margin:0;font-size:.805rem}
  .race-strip:empty::before{content:"Weighing both editions…"}
  .race-panel button{align-self:center;max-width:100%;overflow-wrap:anywhere;margin:0;flex:none;min-height:2.55rem;color:#182527;background:linear-gradient(#ffcc87,#f49a50);border-radius:4px;border:1px solid #0c1718;box-shadow:inset 0 1px #ffefce,0 2px #0a1619;font:700 .82rem/1.2 var(--mono);padding:.4rem .76rem}
  .race-panel button:hover{background:#ffda94}
  .race-panel button:active{transform:translateY(1px);box-shadow:none}
  .race-panel button:focus-visible{outline:2px solid white}
  .race-panel button:disabled{background:var(--paint);color:#dfebea;box-shadow:none;cursor:wait}
  .race-tape mark em{font-style:normal;background:#802809;color:white}
  .race-tape em[data-lf]{position:relative}
  .race-tape em[data-lf]::before{position:absolute;left:0;top:0;content:"↵";background:#802809;color:white;line-height:1;padding:0 .15em}
  .race-film[hidden]{display:none}
  .race-film:not([hidden]){display:flex;align-items:center;gap:.85em;padding:.3rem .4rem .06rem;margin:.25rem 0 0;border-bottom:1px solid #ffffff33;color:var(--text);font-size:.78rem}
  .race-film input{min-width:0;flex:1;width:0;height:2rem;margin:0;cursor:ew-resize;accent-color:var(--fire)}
  .race-film span{white-space:pre;text-align:right;min-width:10ch;color:var(--fire)}
  .race-film:has(input:focus-visible) span{color:white}
  .race-again{order:1}
  .race-panel .race-pause{background:none;color:var(--text);border-color:#91b8ac;box-shadow:none}
  .race-panel .race-pause:hover{background:var(--paint)}
  .race-film input:focus-visible{outline-color:var(--fire);border-radius:3px;outline-offset:1px}
  .race-panel button[hidden]{display:none}
  .race-quiet{position:absolute!important;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;padding:0;margin:0}
  @container (width < 37rem){
    .race-lane figcaption{padding:.55rem;grid-template-columns:auto}
    .race-lane strong{grid-row:2;font-size:1.2rem}
    .race-lane b{font-size:.8rem;gap:.35em}
    .race-lane span{font-size:.69rem}
    .race-desk{padding:4px}
    .race-lanes{gap:4px}
    .race-lane .race-tape pre{font-size:.68rem;height:10.4em}
    .race-strip,.race-film:not([hidden]){font-size:.73rem}
    .race-panel{gap:.38rem;padding:.5rem .22rem .32rem}
    .race-panel button{font-size:.755rem;padding:.3rem .5rem}
  }
  @container (width < 20rem){
    .race-lane figcaption{padding:.5rem .25rem}
    .race-lane span{font-size:.65rem}
    .race-film:not([hidden]){gap:.35em;font-size:.68rem}
    .race-panel button{padding:.3rem .4rem}
  }
  @container (width < 17rem){
    .race-film:not([hidden]){flex-wrap:wrap}
    .race-film input{order:1;flex-basis:100%}
    .race-lane.is-home:has(pre[data-gap]) .race-tape::after{font-size:.8rem}
    .race-lane figcaption strong{font-size:.84rem}
    .race-lane b::before{display:none}
  }
  .y2k .race{--case:#0f3414;--face:#011804;--text:#b6ffc0;--fire:#ffe35c;--sea:#72ff6b;--paint:#194629;--stock:#ddfdbe}
  .y2k .race-panel .race-again:enabled{background:var(--sea)}
  .y2k .race-view svg{filter:grayscale(1) sepia(1) saturate(3) hue-rotate(64deg)}
  @media(forced-colors:active){.race-desk,.race-panel button,.race-tape{border:1px solid}.race-lane b::before{outline:1px solid}}
  @media print{.race{display:none}.race-quiet{position:static!important;width:auto;height:auto;clip-path:none;white-space:normal;overflow:visible}}
  `;
  const camera = river();
  const desk = document.createElement("div");
  desk.className = "race-desk";
  const row = document.createElement("div");
  row.className = "race-lanes";
  row.setAttribute("aria-hidden","true");
  for (const [i,lane] of lanes.entries()) {
    const f = document.createElement("figure");
    f.className = "race-lane";
    f.innerHTML = `<figcaption><b></b><span></span><strong></strong></figcaption><i></i><div class="race-tape"><pre></pre></div>`;
    f.querySelector("b").textContent = i ? "Optimised" : "As it is";
    lane.figure = f;
    lane.count = f.querySelector("span");
    lane.clock = f.querySelector("strong");
    lane.progress = f.querySelector("i");
    lane.pre = f.querySelector("pre");
    row.append(f);
  }
  // The list stays readable. The status speaks only on a change of state.
  const panel = document.createElement("div");
  panel.className = "race-panel";
  const strip = document.createElement("p");
  strip.className = "race-strip";
  strip.setAttribute("role","status");
  const again = document.createElement("button");
  again.type = "button";
  again.className = "race-again";
  again.textContent = "Run the race";
  again.disabled = true;
  const pause = document.createElement("button");
  pause.type = "button";
  pause.className = "race-pause";
  pause.hidden = true;
  pause.textContent = "Pause";
  const film = document.createElement("label");
  film.className = "race-film";
  film.hidden = true;
  film.innerHTML = `Wind the film<input type="range" min="0" value="0" title="Move one byte at a time. LF is a line feed. SP is a space."><span aria-hidden="true"></span>`;
  const slider = film.querySelector("input");
  panel.append(strip,again,pause);
  desk.append(camera.view,row,film,panel);
  box.append(style,desk);
  list.after(box);
  list.classList.add("race-quiet");
  const hush = on => verdict?.classList.toggle("race-quiet",on);
  hush(true);

  let first, gap, photo, tail, frame, elapsed, last;
  const [full,lean] = lanes;
  function feed(lane,n,ms) {
    lane.clock.textContent = clock(Math.min(ms,lane.ms))+" s";
    if (lane.shown === n) return;
    if (n) {
      const chunk = lane.decoder.decode(lane.bytes.subarray(lane.shown,n), {stream:n<lane.bytes.length});
      lane.paper.appendData(chunk);
    }
    lane.shown = n;
    lane.count.textContent = `${group(n)} of ${group(lane.bytes.length)} bytes`;
    lane.progress.style.setProperty("--seen",n/lane.bytes.length);
  }
  function align() {
    const bottom = lanes.map(lane => lane.pre.scrollHeight);
    lanes.forEach((lane,i) => { lane.pre.scrollTop=bottom[i]; });
  }
  const fit = new ResizeObserver(align);
  fit.observe(row);
  camera.fit();
  camera.ready(rate);
  function reset() {
    film.hidden = true;
    for (const lane of lanes) {
      lane.decoder = new TextDecoder();
      lane.shown = -1;
      lane.paper = document.createTextNode("");
      lane.pre.replaceChildren(lane.paper);
      delete lane.pre.dataset.gap;
      lane.figure.classList.remove("is-home");
      feed(lane,0,0);
    }
    camera.ready(rate);
  }
  // A strip of film for the interval between the two arrivals. Step through
  // the actual extra bytes, including both newlines. Only the photograph
  // and paper highlight change. The clocks stay at their official times.
  function wind() {
    if (film.hidden) return;
    const n = slider.valueAsNumber;
    const ms = Math.round((lean.bytes.length+n)*1000/rate);
    const ch = tail[n-1];
    const word = ch==="\n" ? "line feed" : ch===" " ? "space" : ch;
    const value = n ? `Byte ${n} of ${gap}, ${word}` : `First arrival, ${gap} bytes to go`;
    slider.setAttribute("aria-valuetext", `${value}, ${clock(ms)} seconds`);
    film.lastChild.textContent = n ? `${n} / ${gap}  ${ch==="\n" ? "LF" : ch===" " ? "SP" : ch}` : `0 / ${gap}`;
    const mark = full.pre.querySelector("mark");
    if (n) {
      const key = document.createElement("em");
      key.textContent = ch;
      if (ch==="\n") key.dataset.lf="";
      mark.replaceChildren(tail.slice(0,n-1),key,tail.slice(n));
    } else mark.textContent = tail;
    camera.takePhoto(first,ms,gap-n);
  }
  slider.addEventListener("input",wind);

  function finish() {
    cancelAnimationFrame(frame);
    for (const [i,lane] of lanes.entries()) {
      feed(lane,lane.bytes.length,lane.ms);
      lane.figure.classList.toggle("is-home",i===first);
    }
    if (tail) {
      // Leave room in the shorter roll for the imprint. Its pre still has
      // exactly the text of that edition, and the shared lines stay level.
      lean.pre.dataset.gap = tail;
      full.pre.replaceChildren(lean.text,document.createElement("mark"));
      film.hidden = false;
      slider.max = gap;
      slider.value = 0;
      wind();
    } else camera.takePhoto(first,Math.min(full.ms,lean.ms),gap);
    align();
    strip.textContent = photo;
    hush(false);
    again.textContent = "Run it again";
    again.disabled = false;
    if (document.activeElement===pause) again.focus({preventScroll:true});
    pause.hidden = true;
  }
  // Count drawn time only. Discard the first delta after a visibility
  // change or pause. Cap a long frame at the original 100 milliseconds.
  const rebase = () => { last=null; };
  function tick(now) {
    if (document.hidden) rebase();
    else {
      if (last!==null) elapsed+=Math.min(now-last,100);
      last=now;
      const sent = elapsed*rate/1000;
      let running=false, moved=false;
      for (const lane of lanes) {
        const n = Math.min(lane.bytes.length,Math.floor(sent));
        if (n!==lane.shown) moved=true;
        feed(lane,n,Math.floor(elapsed));
        if (n<lane.bytes.length) running=true;
      }
      if (!running) { finish(); return; }
      if (moved) {
        // Feed an equal length of blank paper beside the extra line.
        if (tail && full.shown>lean.shown) {
          lean.pre.dataset.gap = tail.slice(0,full.shown-lean.shown);
        }
        align();
      }
      camera.fly(sent/full.bytes.length,sent/lean.bytes.length,elapsed);
    }
    frame=requestAnimationFrame(tick);
  }
  function play() {
    rebase();
    strip.textContent = `${group(rate)} bytes/s`;
    pause.textContent = "Pause";
    frame=requestAnimationFrame(tick);
  }
  function run() {
    cancelAnimationFrame(frame);
    hush(true);
    reset();
    pause.hidden=false;
    if (document.activeElement===again) pause.focus({preventScroll:true});
    again.disabled=true;
    elapsed=0;
    play();
  }
  pause.addEventListener("click",() => {
    if (pause.hidden) return;
    if (frame===null) { play(); return; }
    cancelAnimationFrame(frame);
    frame=null;
    pause.textContent = "Resume";
    strip.textContent = "Paused";
  });
  again.addEventListener("click",() => { if (!again.disabled) run(); });

  const ask = new URL("/race.json",location.origin);
  ask.search = location.search;
  ask.searchParams.set("lanes","1");
  fetch(ask,{cache:"no-store",credentials:"omit"})
    .then(res => res.ok ? res.json() : Promise.reject(new Error(String(res.status))))
    .then(({race}) => {
      // Validate both streams before changing even the first server line.
      const encoder = new TextEncoder();
      if (race.lanes.length!==2 || race.bytes_per_second!==rate || typeof race.result!=="string") {
        throw Error("missing race");
      }
      lanes.forEach((lane,i) => {
        const sent=race.lanes[i];
        lane.text=sent.text;
        lane.bytes=encoder.encode(sent.text);
        lane.ms=sent.milliseconds;
        if (!lane.bytes.length || typeof lane.text!=="string" || lane.bytes.length!==sent.bytes ||
            lane.ms!==Math.round(sent.bytes*1000/rate)) throw Error("edition differs from weighing");
      });
      if (race.margin_milliseconds!==Math.abs(full.ms-lean.ms)) throw Error("inconsistent times");
      gap=Math.abs(full.bytes.length-lean.bytes.length);
      first=!gap ? -1 : full.bytes.length<lean.bytes.length ? 0 : 1;
      // The weight sentence is ASCII. Only offer one step per character
      // if every character really is one byte and the prefix matches.
      const extra = "\n"+race.saved_line+"\n";
      tail = race.saved_line && extra.length===gap && full.text===lean.text+extra ? extra : "";
      document.addEventListener("visibilitychange",rebase);
      still.addEventListener?.("change",() => {
        if (still.matches && !pause.hidden) finish();
      });
      photo=`Photograph: ${clock(full.ms)} s and ${clock(lean.ms)} s, ${clock(race.margin_milliseconds)} s apart.`;
      for (const lane of lanes) {
        lane.li.textContent=`${lane.label} · ${group(lane.bytes.length)} bytes · ${clock(lane.ms)} s`;
        lane.li.dataset.bytes=lane.bytes.length;
        lane.li.dataset.ms=lane.ms;
      }
      if (verdict) verdict.textContent=race.result;
      if (still.matches) {
        reset();
        finish();
        again.textContent="Run the race";
      } else run();
    })
    .catch(() => {
      fit.disconnect();
      camera.stop();
      box.remove();
      list.classList.remove("race-quiet");
      hush(false);
    });
}
// A travelling camera for the race. The still is the view from a second camera at
// the winning instant. Its horizontal scale is bytes remaining, enlarged until
// the reader can see the space occupied by the line that one edition cut.
function river() {
  const view = document.createElement("div");
  view.className = "race-view";
  view.setAttribute("aria-hidden", "true");
  // Draw the quays once. Only the camera, water, planes and finish post move.
  // All SVG markup is local. Page text and labels never enter this string.
  let seed = 137;
  const pick = n => (seed = seed * 16807 % 2147483647) % n;
  const repeat = (n, fn) => Array.from({length:n}, (_, i) => fn(i)).join("");
  const quay = (near) => {
    let ink = "", x = 0;
    while (x < 800) {
      const w = 9 + pick(near ? 27 : 15), h = 8 + pick(near ? 22 : 32);
      const roof = 150 - h;
      ink += `<path d="M${x} 151v-${h+1}h3v-2h6v2h${w-9}v${h+1}Z"/>`;
      if (near && pick(6) === 0) {
        ink += `<path d="M${x+1} ${roof}v-16l6-4 6 4v16h-2v-5H${x+3}v5Z"/>`;
      }
      if (!near && pick(5) === 0) {
        ink += `<path d="M${x+2} ${roof}v-6h3v-6h2v-11h1v11h2v6h2v6Z"/>`;
      }
      for (let j=3; j<w-2; j+=5) for (let y=roof+4; y<148; y+=5) {
        if (!pick(near ? 4 : 7)) ink += `<path d="M${x+j} ${y}h2v2h-2Z" fill="${pick(3)?"#ffa65c":"#fff3af"}"/>`;
      }
      x += w;
    }
    return `<g fill="${near?"#112836":"#6e4951"}">${ink}</g>`;
  };
  const plane = (i,top,wing,shadow) => `<g class="race-plane">
    <path d="M-850 -5H-44M-830 5H-48" stroke="${top}" opacity=".72" stroke-dasharray="20 3 5 3"/>
    <path d="M-840 0H-39" stroke="${wing}" stroke-width="2"/>
    <g stroke="#142232" stroke-width="1.5" stroke-linejoin="round">
      <path d="M0 0L-68 -19 -51 -3 -64 11 -41 9 -35 17Z" fill="${top}"/>
      <path d="M0 0L-51 -3 -64 11Z" fill="${shadow}"/>
      <path d="M0 0L-49 1 -35 17Z" fill="${wing}"/>
    </g>
    <path d="M-58 -14L-48 -5 -43 -5 -52 -12Z" fill="${wing}"/>
    <path d="M-42 4L-37 10" stroke="${top}" stroke-width="2"/>
    <circle cx="-87" r="10" fill="#112635" stroke="${top}" stroke-width="1.5"/>
    <text x="-87" y="4" text-anchor="middle" fill="${top}">${i}</text>
  </g>`;
  view.innerHTML = `<svg xmlns="http://www.w3.org/2000/svg" preserveAspectRatio="none">
    <defs>
      <linearGradient id="rf-air" x2="0" y2="1">
        <stop stop-color="#0b2034"/><stop offset=".3" stop-color="#37506b"/>
        <stop offset=".57" stop-color="#d3756b"/><stop offset=".82" stop-color="#ffc471"/>
      </linearGradient>
      <linearGradient id="rf-river" x2="0" y2="1"><stop stop-color="#417487"/><stop offset="1" stop-color="#10212e"/></linearGradient>
      <pattern id="rf-check" width="10" height="10" patternUnits="userSpaceOnUse">
        <path fill="#fff9df" d="M0 0H10V10H0Z"/><path fill="#101c28" d="M0 0H5V5H0ZM5 5H10V10H5Z"/>
      </pattern>
      <g id="rf-far">${quay(false)}</g>
      <g id="rf-near">${quay(true)}
        <path d="M114 151v-54h6v54M344 151v-54h6v54M4 138H455v4H4" fill="#102736"/>
        <path d="M4 144Q60 141 117 101Q232 164 347 101Q396 140 455 144" fill="none" stroke="#102736" stroke-width="2"/>
        <path d="M125 139v-34M340 139v-34M166 139v-16M299 139v-16" stroke="#102736"/>
        ${repeat(22,i=>`<path d="M${127+i*10} 139V${133-((i-10.5)/2)**2}" stroke="#102736"/>`)}
        <path d="M115 96h4M345 96h4" stroke="#ff9d52" stroke-width="2"/>
      </g>
    </defs>
    <path d="M0 0H800V180H0Z" fill="url(#rf-air)"/>
    <g fill="#fff1bb">
      ${repeat(39,()=>`<circle cx="${pick(750)}" cy="${pick(72)}" r="${.5+pick(8)/10}"/>`)}
      <path d="M276 19l1 4 4 1-4 1-1 4-1-4-4-1 4-1Z"/>
    </g>
    <g class="rf-sun" fill="#ffed9e"><circle cy="107" r="31"/>
      <path d="M-42 96h46m-56 8h36m5 7h63m-73 7h64" stroke="#ed926d" stroke-width="2"/>
    </g>
    <g class="rf-wind" fill="#ffcf9d" opacity=".49">
      ${repeat(11, i=>`<path d="M${i*83} ${70+pick(38)}h24l6 -3h18l8 3h34v1h-90Z" />`)}
    </g>
    <g class="rf-city"><use href="#rf-far"/><use x="800" href="#rf-far"/></g>
    <g class="rf-bank"><use href="#rf-near"/><use x="800" href="#rf-near"/></g>
    <path d="M0 151H800V180H0Z" fill="url(#rf-river)"/>
    <g class="rf-light" stroke="#ffc974">
      ${repeat(14, i=>`<path d="M${-6-pick(28)} ${152+i*2}h${10+pick(38)}" opacity="${.94-i*.05}" stroke-width="1.6"/>`)}
    </g>
    <g class="rf-ripples">
      ${repeat(110,()=>`<path d="M${pick(1030)} ${152+pick(27)}h${4+pick(25)}" stroke="${pick(4)?"#86c2bb":"#ffae62"}" opacity=".62"/>`)}
    </g>
    <g class="rf-post">
      <path d="M-4 12H13V163H-4Z" fill="#102331"/>
      <path d="M0 15H10V159H0Z" fill="url(#rf-check)"/>
      <path d="M0 14V160" stroke="#fff2ae" stroke-width="2"/>
      <path d="M10 9l27 6-27 7Z" fill="#ff804e" stroke="#352739"/>
      <circle cx="5" cy="9" r="4" fill="#ffca62"/>
      <path d="M-14 158H24l7 2-4 6h-33Z" fill="#142431"/>
    </g>
    ${plane(1,"#ffdeb1","#ff794b","#a92f19")}
    ${plane(2,"#e3fff2","#52e6c0","#147665")}
    <g class="rf-gap"><path fill="none" stroke="#fff9e1" stroke-width="1.5"/>
      <rect width="76" y="72" height="21" rx="2" fill="#102331"/>
      <text text-anchor="middle" y="87" fill="#fff4cd"></text>
    </g>
  </svg><span></span>`;
  const svg = view.firstChild, label = view.lastChild;
  const move = el => (x,y=0) => el.setAttribute("transform", `translate(${x} ${y})`);
  const [sun, wind, city, bank, light, water, post] =
    ["sun","wind","city","bank","light","ripples","post"].map(id => move(svg.querySelector(".rf-"+id)));
  const planes = [...svg.querySelectorAll(".race-plane")].map(move);
  const gap = svg.querySelector(".rf-gap");
  let w, progress=0, delta=0, winner=-1;
  let fractions=[0,0], time=0;
  // The ordinary view shows fractions of each run. In the photograph
  // the gate stays fixed as the trailing nose closes the gap byte by byte.

  function locate() {
    const gate = Math.round(w*.88), start = Math.max(106,w*.21);
    const finish = view.classList.contains("is-photo");
    const nose = i => start+(gate-start)*fractions[i];
    const spread = finish ? Math.min(w/3,w*delta/175) : 0;
    post(gate);
    sun(.23*w+35*(1-progress)); light(.23*w+35*(1-progress));
    wind(-210*progress);
    city(-300*progress);
    bank(-780*progress);
    water(-275*progress);
    const lift = 4*Math.sin(Math.PI*progress);
    planes[0](nose(0)-(winner===1?spread:0),54+lift*Math.sin(time/421));
    planes[1](nose(1)-(winner===0?spread:0),112+lift*Math.sin(time/390+1.8));
    gap.style.display = spread>=92 ? "" : "none";
    if (spread>=92) {
      const a = gate-spread, mid = (a+gate)/2;
      gap.querySelector("path").setAttribute("d",
        `M${a} ${winner===1?56:107}V82H${gate}M${a+5} 78l-5 4 5 4M${gate-6} 78l5 4 -5 4`);
      gap.querySelector("rect").setAttribute("x",mid-38);
      gap.querySelector("text").setAttribute("x",mid);
    }
  }
  function size() {
    w = Math.max(340, Math.min(780, Math.round(view.clientWidth * 180 / (view.clientHeight||1))));
    svg.setAttribute("viewBox", `0 0 ${w} 180`);
    locate();
  }
  const observer = new ResizeObserver(size);
  return {
    view,
    fit() { size(); observer.observe(view); },
    stop() { observer.disconnect(); },
    ready(rate) {
      label.textContent = group(rate*10)+" baud";
      view.classList.remove("is-photo");
      fractions=[0,0]; progress=0;
      locate();
    },
    fly(a,b,ms) {
      time=ms;
      fractions=[Math.min(a,1),Math.min(b,1)];
      progress=Math.max(...fractions);
      locate();
    },
    takePhoto(first, ms, bytes) {
      view.classList.add("is-photo");
      label.textContent = `Photo · ${clock(ms)} s`;
      gap.querySelector("text").textContent = `${group(bytes)} bytes`;
      fractions=[1,1]; delta=bytes; winner=first; progress=1;
      locate();
    }
  };
}
