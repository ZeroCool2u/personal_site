// Low water. A buoy in the margin marks the depth of the cold air.
// Its lantern is wired to the bit at the top of the page.
const clamp = (x, hi = 1) => Math.max(0, Math.min(hi, x));
const ease = x => (x = clamp(x), x * x * (3 - 2 * x));
const life = 1200000;

// Two scales of moving air are sampled from one seamless, fixed noise tile.
// Building it once keeps the paint loop cheap and the clouds coherent over time.
function weather() {
  const tile = new Float32Array(256 * 256);
  let seed = 7639;
  for (let n = 4, a = .64; n <= 128; n *= 2, a *= .54) {
    const v = new Float32Array(n * n);
    for (let i = 0; i < v.length; i++) {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
      v[i] = (seed / 2147483648 - 1) * a;
    }
    for (let y = 0; y < 256; y++) {
      const b = y * n / 256, u = (b | 0) * n, d = (u + n) % v.length, ty = ease(b % 1);
      for (let x = 0; x < 256; x++) {
        const r = x * n / 256, l = r | 0, k = (l + 1) % n, tx = ease(r % 1);
        tile[y * 256 + x] += (v[u+l]*(1-tx) + v[u+k]*tx)*(1-ty) + (v[d+l]*(1-tx) + v[d+k]*tx)*ty;
      }
    }
  }
  return (x,y) => {
    const l = Math.floor(x), u = Math.floor(y);
    const fx = x-l, fy = y-u, r = (l+1)&255, b = ((u+1)&255)<<8, a = (u&255)<<8;
    return (tile[a+(l&255)]*(1-fx)+tile[a+r]*fx)*(1-fy) + (tile[b+(l&255)]*(1-fx)+tile[b+r]*fx)*fy;
  };
}

// Never wait for a wasm download to show a frame. The same cloud banks and
// light work without wasm; the grid adds the detailed spill around actual ledges.
async function engine() {
  if (typeof WebAssembly === "undefined") return null;
  const js = new URL(import.meta.url);
  const file = new URL("fog.wasm" + js.search, js);
  const res = await fetch(file);
  if (!res.ok) throw Error("fog.wasm " + res.status);
  const {instance} = await WebAssembly.instantiate(await res.arrayBuffer());
  const g = instance.exports, w = g.fog_width(), h = g.fog_height();
  const cells = new Float32Array(g.memory.buffer, g.fog_density(), w*h);
  return {
    g,w,h,
    at(x,y) {
      const a = clamp(x * w,w-1.001), b = clamp(y * h,h-1.001);
      const i = (b|0)*w+(a|0), u = a%1, v = b%1;
      return (cells[i]*(1-u)+cells[i+1]*u)*(1-v)+(cells[i+w]*(1-u)+cells[i+w+1]*u)*v;
    }
  };
}

// Receipt is also a plain link. On a normal activation, ask at once,
// before the ice goes, and let the optional paper view load in parallel.
function tickets(key,refresh) {
  if(!key || !window.HTMLDialogElement?.prototype.showModal)return;
  key.setAttribute("aria-haspopup","dialog");
  key.addEventListener("click",async e=>{
    if(e.defaultPrevented)return;
    refresh();
    if(key.hidden){e.preventDefault();return;}
    if(e.button||e.ctrlKey||e.metaKey||e.shiftKey||e.altKey)return;
    e.preventDefault();
    const slip=document.createElement("dialog");
    slip.className="cpu-print";
    slip.setAttribute("aria-labelledby","oc-title");
    slip.innerHTML=`<div class="oc-title"><b id="oc-title">Overclock receipt</b>
      <button type="button" class="oc-close" autofocus>Close</button></div>
      <p role="status">Reading the pot…</p><div class="oc-copy"></div>`;
    const status=slip.querySelector("p"), copy=slip.querySelector(".oc-copy");
    const job=new AbortController();
    let file;
    const close=()=>slip.close();
    slip.querySelector("button").onclick=close;
    slip.onclose=()=>{
      job.abort();
      window.removeEventListener("pagehide",close);
      if(file)URL.revokeObjectURL(file);
      slip.remove();
      if(key.hidden)document.querySelector(".cpu-live .cpu-reset")?.focus({preventScroll:true});
    };
    document.body.append(slip);
    slip.showModal();
    window.addEventListener("pagehide",close);
    const timer=setTimeout(()=>job.abort(),10000);
    try{
      const pending=fetch(key.href,{cache:"no-store",redirect:"error",signal:job.signal});
      const view=import(new URL("receipt.js"+new URL(import.meta.url).search,import.meta.url)).catch(()=>null);
      const response=await pending;
      if(!response.headers.get("content-type")?.startsWith("text/plain"))throw Error();
      const bytes=await response.blob(), raw=await bytes.text();
      if(!slip.open)return;
      if(response.status!==200){
        status.textContent=raw.trim().split("\n")[0]||"No receipt this time.";
        refresh();
        return;
      }
      if(!raw.startsWith("theolinnemann.com overclock receipt v1\n")||
          !raw.includes("\n-----BEGIN SSH SIGNATURE-----\n")||!raw.endsWith("-----END SSH SIGNATURE-----\n"))throw Error();
      // Save this exact response, even after a step down. No second GET.
      file=URL.createObjectURL(bytes);
      const save=document.createElement("a");
      save.href=file;save.download="overclock-receipt.txt";save.textContent="Save .txt";
      const text=document.createElement("pre");
      text.textContent=raw;
      copy.append(text,save);
      status.textContent="Signed text ready.";
      const paper=await view;
      if(slip.open)paper?.printReceipt(slip,text,save);
    }catch{
      if(!file)status.textContent="Couldn’t get a receipt. Close and try again.";
    }finally{clearTimeout(timer);}
  });
}

// A brief comparison on a fresh pellet return. Both endpoints and the
// bench stay live. Intermediate numbers travel only along the diagram,
// never on the CPU itself. Trips have no running dry temperature.
function trace(node,strip,step,die,reduce) {
  node.classList.add("iced");
  if(!strip)return;
  strip.classList.add("iced");
  const dry=parseFloat(step.dry);
  if(!Number.isFinite(dry))return;
  const cursor=document.createElement("i"),start=performance.now();
  cursor.setAttribute("aria-hidden","true");
  cursor.className="cool-scan";
  strip.querySelector(".cool-read").append(cursor);
  function tick(t){
    const x=(t-start)/1400;
    if(x>=1||!cursor.isConnected||reduce.matches||strip.hidden||document.hidden){
      cursor.remove();return;
    }
    const value=dry+(die-dry)*ease(x);
    cursor.textContent=(Math.abs(value)<.05?0:value).toFixed(1)+"°";
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}

// A dry page has the blade, instrument and unrounded clock thresholds,
// but carries no frost artwork, cooling strip or weather assets yet.
// All markup below is static. The room supplies only pellet ages.
function fittings(node) {
  const fan=node.querySelector(".cpu-fan");
  if(!node.querySelector(".cpu-rime")){
    fan.insertAdjacentHTML("afterend",`<svg class="cpu-rime" viewBox="0 0 102 82" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-linecap="round">
<defs><g id="fin" stroke-width=".78"><path d="M0 0L29-16M4-2l3-8m-1 7l7-1m-4-1l4-9m-2 8l11-1m-8-1l4-10m-1 9l8-.5m-4-2l2-6m0 4h5M4-7l-1-3m8 1v-4m-1 8l4 2m4-7l3-4m-5 7l4 2"/>
<path stroke-width=".4" d="M2-2l2-9m3 7l5-9m-2 7l4-2m2-5l1-5m1 6l2-4m-2 8l9-2m-6-1l7-2"/></g>
<g id="rim"><use href="#fin" transform="rotate(90)"/><use href="#fin" transform="rotate(47) scale(.8)"/><use href="#fin" transform="rotate(114) scale(.5)"/><use href="#fin" transform="rotate(65) scale(.45)"/></g></defs>
<use href="#rim" x="1" y="1"/><use href="#rim" transform="translate(17 0) scale(.63)"/><use href="#rim" transform="translate(32 0) scale(.4)"/>
<use href="#rim" transform="translate(1 31) scale(.46)"/><use href="#rim" transform="translate(0 57) rotate(-16) scale(.74)"/>
<use href="#rim" transform="translate(0 81) rotate(-87) scale(1.3)"/><use href="#rim" transform="translate(21 82) scale(.7 -.7)"/>
<use href="#rim" transform="translate(48 82) scale(.46 -.46)"/><use href="#rim" transform="translate(67 82) scale(.32 -.32)"/></svg>`);
    if(node.matches(".cpu-idle")){
      const speed=node.querySelector("b").nextSibling;
      if(speed?.nodeType===Node.TEXT_NODE){
        const label=document.createElement("i");
        label.textContent=speed.textContent.trim();
        speed.replaceWith(label);
      }
    }
  }
  if(!document.querySelector(".cool-strip")){
    (source||node.closest(".bench")).insertAdjacentHTML(source?"afterbegin":"beforeend",`<div class="cool-strip">
<div class="cool-read"><div>CPU<b class="cool-rate"></b></div>
<div>Dry<b class="cool-dry"></b></div>
<svg class="cool-path" aria-hidden="true" focusable="false" viewBox="0 0 200 26" preserveAspectRatio="none">
<defs><linearGradient id="cpu-drop"><stop stop-color="#ffcc89"/><stop offset=".64" stop-color="#94edff"/></linearGradient></defs>
<path d="M2 4H43C82 4 72 22 123 22H198"/></svg>
<div>On ice<b class="cool-now"> °C</b></div></div><div class="cool-miss" hidden></div></div>`);
    document.querySelector(".cool-read").prepend(fan.cloneNode(true));
  }
  if(node.matches(".cpu-live")&&pot.target>0&&!node.querySelector(".cpu-receipt")){
    node.querySelector(".cpu-up").insertAdjacentHTML("beforebegin",`<a class="cpu-receipt" hidden rel="nofollow"><svg aria-hidden="true" viewBox="0 0 16 18" width="16" height="18" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"><path d="M2 16V2h12v14l-3-2-3 2-3-2zM5 6h6M5 9h4"/></svg>Receipt</a>`);
  }
}

// Same first unsafe millisecond as clock::hold_ms. Equality trips.
// A short step's zero deadline is NOT the dry step's unlimited hold.
function gramsAt(ms){
  let mass=0;
  for(const age of ages){
    const r=Math.max(0,1-(age+ms)/life);
    mass+=10*r*r*r;
  }
  return mass;
}
function deadline(need){
  if(!need)return 0;
  let low=0,high=until;
  while(low<high){
    const mid=Math.floor((low+high)/2);
    if(gramsAt(mid)>need)low=mid+1;
    else high=mid;
  }
  return low;
}

// Advance both faces and the clock links, never the address.
function cooler(node) {
  const idle=node.matches(".cpu-idle");
  const find=selector=>node.querySelector(selector);
  const text=(selector,value,root=node)=>{
    const el=root.querySelector(selector);
    if(el.textContent!==value)el.textContent=value;
  };
  const percent=(name,x)=>node.style.setProperty(name,(100*clamp(x)).toFixed(3)+"%");
  function retune(link,c) {
    const url=new URL(link.href);
    if(url.origin!==location.origin||!url.searchParams.has("clock"))return;
    url.searchParams.set("clock",c);
    link.setAttribute("href",url.pathname+url.search+url.hash);
  }
  const strip=document.querySelector(".cool-strip");
  const receipt=find(".cpu-receipt");
  let last=null;
  return function(now,mass,count,landed) {
    const s=pot.steps.find(row=>!row.need||now<row.until);
    const metal=pot.ice+(pot.air-pot.ice)/(1+mass/pot.half);
    const raw=metal+s.rise;
    const die=Math.min(pot.limit-.1,Math.sign(raw)*Math.round(Math.abs(raw)*10)/10);
    const band=die<0?"cold":die>=80?"hot":die>=60?"warm":"normal";
    if(node.dataset.band!==band)node.dataset.band=band;
    needles(s,die,mass,now);
    text(idle?"span":".cpu-temp b",die.toFixed(1)+" °C");
    const fill=mass/(mass+pot.half);
    percent("--fill",fill);
    const strength=clamp(3*fill).toFixed(3);
    node.style.setProperty("--frost",strength);
    // As in processor::short, it must clear the unrounded boundary.
    // The next key may be several steps below the original request.
    const down=s.short;
    const gap=down?((Math.floor(Math.max(0,pot.target-mass)*10)+1)/10).toFixed(1)+" g short":"";
    if(strip){
      strip.hidden=!count;
      strip.style.setProperty("--drop",strength);
      text(".cool-now",die.toFixed(1)+" °C",strip);
      text(".cool-rate",s.held,strip);
      text(".cool-dry",s.dry,strip);
      const miss=strip.querySelector(".cool-miss");
      if(down&&(!miss.firstElementChild||s!==last)){
        miss.replaceChildren("Asked "+pot.asked+" · Holding "+s.held+" · ",document.createElement("b"));
        miss.hidden=false;
      }
      if(down)text(".cool-miss b",gap,strip);
      else if(!miss.hidden){miss.hidden=true;miss.replaceChildren();}
      if(s!==last)strip.querySelector(".cool-scan")?.remove();
    }
    if(landed||!count){
      strip?.querySelector(".cool-scan")?.remove();
      strip?.classList.remove("iced");
      node.classList.remove("iced");
      if(count&&!reduce.matches&&!scene?.paused&&!document.hidden){
        // Restart the short comparison even on two consecutive drops.
        void node.offsetWidth;
        trace(node,strip,s,die,reduce);
      }
    }
    if(!count)node.removeAttribute("data-pot");
    if(idle){last=s;return s;}
    const mode=down?"step-down":s.need>0?"overclocked":die<0?"frosted":"nominal";
    if(node.dataset.mode!==mode)node.dataset.mode=mode;
    if(last!==s) {
      last=s;
      document.body.style.setProperty("--clock",s.c.toFixed(2));
      text(".cpu-rate b",s.speed);
      text(".cpu-rate span",s.ratio);
      percent("--mark",s.need/(s.need+pot.half));
      find(".cpu-sight em").hidden=!s.need;
      retune(find(".cpu-up"),parseFloat(s.next));
      if(receipt){
        if(s.need>0){
          receipt.setAttribute("href","/receipt?clock="+Number(s.c.toFixed(2)));
          receipt.hidden=false;
          receipt.title="Signed receipt for "+s.speed;
          receipt.setAttribute("aria-label","Receipt for "+s.speed);
        }else{
          if(receipt===document.activeElement)find(".cpu-reset").focus({preventScroll:true});
          receipt.hidden=true;
          receipt.removeAttribute("href");
        }
      }
      // Lamp moves follow the running clock. Both pellet forms retry the original request.
      for(const link of document.querySelectorAll('main a.move[href*="clock="]'))retune(link,Number(s.c.toFixed(2)));
    }
    text(".cpu-hint",down?gap+" for "+pot.asked:s.hint);
    percent("--heat",die<0?die/pot.ice:die/pot.limit);
    text(".cpu-ice b",(mass>0&&mass<.05?"<0.1":mass.toFixed(1))+" g");
    const sec=Math.ceil((s.until-now)/1000);
    text(".cpu-hold",s.until?Math.floor(sec/60)+":"+String(sec%60).padStart(2,"0")+" to "+s.down:
      down?"Holding "+s.held:(s.c<2.5?"Pot at "+(Math.round(metal*10)/10).toFixed(1)+" °C":pot.limit+" °C trip limit"));
    const full=count>=pot.full,button=find(".cpu-feed button");
    if(button.disabled!==full)button.disabled=full;
    text(".cpu-feed button",full?"Pot full":"Add 10 g");
    const key=find(".cpu-up");
    const warn=(!count&&s.dryTrip)||s.alwaysTrip?"Thermal trip. ":"";
    const hint="Overclock + to "+s.next+". "+warn+s.hint+".";
    if(key.title!==hint){key.title=hint;key.setAttribute("aria-label",hint);}
    return s;
  };
}


// The meter and its clock survive a dry interval. A bank of fog lives
// only as long as the ice. New readings leave its soap and controls intact.
const source=document.querySelector(".fog-line");
const words=source?.querySelector(":scope > span");
const reduce=matchMedia("(prefers-reduced-motion: reduce)");
const cpu=document.querySelector(".bench [data-pot],.bench [data-ready]");
const pot=cpu&&JSON.parse(cpu.dataset.pot||cpu.dataset.ready);
let layer=document.querySelector(".fog[data-ages]"), scene, cool, timer;
let ages=[], began=0, until=0, oldest=0, speed=1;
let offer=source?.querySelector(".cool-offer"),trialEnd=0;

// Switchboard reads this very tick, including a landing from a different tab,
// the last fraction of a pellet and the catch-up after a background sleep.
// Rust sends the unrounded mass threshold for each clock key.
const rack=source?.querySelector(".sb-rack");
const drive=document.querySelector(".sb-drive");
function needles(s,die,mass,now) {
  if(!drive)return;
  const set=(sel,label)=>{
    const item=drive.querySelector(sel);
    if(item.textContent!==label)item.textContent=label;
  };
  const angle=(face,degrees)=>drive.querySelector(face+" .sb-needle")
    .setAttribute("transform","rotate("+degrees.toFixed(2)+")");
  angle(".sb-speed",parseFloat(s.speed)*24-120);
  angle(".sb-heat",die*120/90);
  set(".sb-speed b",s.speed.split(" ")[0]);
  set(".sb-heat b",die.toFixed(1));
  set(".sb-current",s.held);
  let highest;
  for(const key of drive.querySelectorAll("[data-need]")){
    const need=Number(key.dataset.need);
    const holds=need===0||mass>need;
    if(key.dataset.holds!==String(holds))key.dataset.holds=holds;
    if(holds)highest=key.dataset.key;
  }
  set(".sb-max",highest);
  const plot=drive.querySelector(".sb-forecast");
  plot.hidden=!mass;
  if(!mass)return;
  const grams=g=>g>0&&g<.05?"less than 0.1 g":g.toFixed(1)+" g";
  set(".sb-forecast b:first-of-type strong",grams(mass));
  set(".sb-forecast b:last-of-type strong",grams(gramsAt(now+300000)));
  const points=Array.from({length:21},(_,i)=>
    (10*i)+" "+(40*(1-gramsAt(now+i*60000)/mass)).toFixed(2));
  plot.querySelector("polyline").setAttribute("points",points.join(" "));
}
function pellets(n,ms) {
  if(!rack||!pot)return;
  const count=source.querySelector(".sb-count");
  const label=n+" / "+pot.full;
  if(count.textContent!==label){
    count.textContent=label;
    rack.style.setProperty("--slots",n);
  }
  const sec=Math.max(0,Math.ceil(ms/1000));
  const two=x=>String(x).padStart(2,"0");
  const time=two(Math.floor(sec/60))+":"+two(sec%60);
  const text=source.querySelector(".sb-text");
  if(text.textContent===time)return;
  text.textContent=time;
  const digits=time.replace(":","");
  source.querySelectorAll("[data-d]").forEach((item,i)=>{
    if(item.dataset.d!==digits[i])item.dataset.d=digits[i];
  });
}

function invitation(own){
  trialEnd=source&&pot?.steps[0].c<3?deadline(pot.trial):0;
  if(!trialEnd)return;
  if(!offer){
    source.querySelector(".cool-strip").insertAdjacentHTML("afterend",
      `<div class="cool-offer" hidden><div><strong></strong> In dry air, 3× shuts this page down. You’ve got <b></b>.</div><a rel="nofollow">Try 3×</a></div>`);
    offer=source.querySelector(".cool-offer");
  }
  const url=new URL(source.elements.back.value,location.origin);
  url.searchParams.delete("fresh");
  url.searchParams.delete("clock");
  url.searchParams.set("clock","3");
  offer.querySelector("a").href=url.pathname+url.search;
  offer.querySelector("strong").textContent=own?"Your pellet went into the shared pot.":"Somebody left dry ice in the shared pot.";
  offer.dataset.until=trialEnd;
  offer.hidden=false;
}

source?.addEventListener("click",e=>{
  if(offer?.contains(e.target)&&Date.now()-began>=trialEnd){
    e.preventDefault();report();
  }
});

function report(landing=false) {
  clearTimeout(timer);
  const now=Math.max(0,Date.now()-began), mass=gramsAt(now);
  const grams=mass<.05?"less than 0.1":mass<10?mass.toFixed(1):mass.toFixed(1).replace(/\.0$/,"");
  const n=ages.filter(a=>now+a<life).length, mins=Math.ceil((until-now)/60000);
  const description=n ? "There "+(grams==="1.0"||mass<.05?"is ":"are ")+grams+" g of dry ice in this site, in "+n+" pellet"+(n===1?"":"s")+". The fog will be gone in about "+(mins===1?"a minute":mins+" minutes")+"." : "There is no dry ice in this site right now.";
  const room=life-oldest-now, free=Math.ceil(room/60000);
  const message=n===64?"All 64 pellets are still here. There’s "+(mass<.05?grams:mass.toFixed(1).replace(/\.0$/,""))+
    "\u00a0g left between them. Room for another in about "+(free===1?"a minute":free+" minutes")+".":description;
  if(words&&words.textContent!==message)words.textContent=message;
  if(offer&&!offer.hidden){
    if(now>=trialEnd){
      if(offer.contains(document.activeElement))source.querySelector(".move").focus({preventScroll:true});
      offer.hidden=true;
      offer.querySelector("a").removeAttribute("href");
    }else{
      const m=Math.round((trialEnd-now)/60000), b=offer.querySelector("b");
      const time=m===0?"less than half a minute":m===1?"about a minute":"about "+m+" minutes";
      if(b.textContent!==time)b.textContent=time;
    }
  }
  pellets(n,until-now);
  const step=cool?.(now,mass,n,landing);
  if(step)speed=step.c;
  const button=source?.querySelector('[type="submit"]');
  if(button&&n===64){
    if(button===document.activeElement)source.querySelector(".move").focus({preventScroll:true});
    button.remove();
  }else if(source&&n<64&&!button){
    const add=document.createElement("button");
    add.type="submit";add.textContent="Drop a pellet in";words.after(add);
  }
  if(!n){
    scene?.stop();
    layer?.remove();
    scene=layer=null;
    return;
  }
  layer.style.setProperty("--fog",clamp(mass/640)**.45);
  const wait=step?.until?step.until-now:Infinity;
  timer=setTimeout(report,Math.max(1,Math.min(1000,wait,until-now,now<trialEnd?trialEnd-now:Infinity,n===64?room:Infinity)));
}

function fill(next,at,remote){
  if(!next.length||Date.now()-at>=life-Math.min(...next))return;
  // The room also sends the pot on open. Allow 1.5 s of delivery skew
  // before treating a newer landing at the same or lower count as news.
  if(remote&&ages.length){
    const active=ages.filter(a=>Math.max(0,at-began)+a<life);
    const newestBefore=active.length?began-Math.min(...active):-Infinity;
    const newestNow=at-Math.min(...next);
    if(next.length<=active.length&&newestNow-newestBefore<1500)return;
  }
  // Expiry can precede a new delivery while this tab's timers are throttled.
  if(layer&&ages.length&&at-began>=until)report();
  ages=next;
  began=at;
  oldest=Math.max(...ages);
  until=life-Math.min(...ages);
  if(!layer){
    layer=document.createElement("div");
    layer.className="fog";
    layer.setAttribute("aria-hidden","true");
    layer.innerHTML="<i></i><i></i><i></i><i></i>";
    document.body.prepend(layer);
  }
  layer.dataset.ages=ages.join(",");
  if(pot){
    if(remote)for(const step of pot.steps)step.until=deadline(step.need);
    cpu.dataset.pot=JSON.stringify(pot);
    if(!cool){
      fittings(cpu);
      cool=cooler(cpu);
      tickets(cpu.querySelector(".cpu-receipt"),report);
    }
  }
  const own=!remote&&new URLSearchParams(location.search).has("fresh")&&Math.min(...ages)<5000&&
    performance.getEntriesByType("navigation")[0]?.type==="navigate";
  invitation(own);
  report(own||remote);
  if(!layer)return;
  if(scene)scene.refresh();
  else scene=start(layer);
}

document.addEventListener("visibilitychange",()=>{if(layer)report();});
export function receiveIce(next,at){
  fill(next,at,true);
}

function start(host) {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const green = document.documentElement.classList.contains("y2k");
  const lamp = document.querySelector(".lamp-line .lamp, .latch .lamp");
  const lit = lamp && lamp.classList.contains("on");
  const nozzle = document.querySelector(".cpu-fan");
  const sea = document.createElement("canvas"), paint = sea.getContext("2d");
  // Keep the instrument sharp, independent of the resolution of the vapour.
  const mark = document.createElement("canvas"), pen = mark.getContext("2d");
  if (!paint || !pen) return;
  const noise = weather();
  let w,h,cw,ch,picture,dew,front,beam,fill,veil,surf,sim,origin,buoyX,margin,small;
  let tray=0, budget=430080, slow=0, allocated=0;
  let elapsed=0, seaAge=oldest/1000, t=0, prev=0, debt=0;
  let px=-1000,py=-1000,wake=0,gust=0,down=false,paused=false,dirty=true;
  let anchor=0,raf=0,closed=false,ready=false;
  let soap=null, soapLoading=false, lastDelta=0, lastRock=0, lastBuoyH=0;
  const hold = document.createElement("button");
  hold.type="button"; hold.className="mist-hold"; hold.textContent="Pause fog";
  const soapBtn = document.createElement("button");
  soapBtn.type="button"; soapBtn.className="mist-hold"; soapBtn.textContent="Add soap";
  // Ship the small-screen rules with the effect. A clear page loads neither.
  const windowStyle=document.createElement("style");
  windowStyle.textContent=`/* A clear patch over the left side of the bank. The form remains clickable. */
@media (min-width:315px) and (max-width:840px) {
  .fog.live ~ .wrap .fog-line{
    display:grid;
    grid-template-columns:minmax(0,1fr) max-content max-content;
    background:var(--surface);
    background:linear-gradient(to right,transparent,color-mix(in srgb,var(--surface) 94%,transparent) 50%),
               linear-gradient(var(--surface) calc(100% - 6rem),transparent);
  }
  .fog.live ~ .wrap .fog-line span{grid-column:1/-1}
  .fog.live ~ .wrap .fog-line>span{background:var(--surface);border-radius:3px}
  .fog.live ~ .wrap .fog-line button[type=submit],
  .fog.live ~ .wrap .fog-line .move + .mist-hold{grid-column:2}
  .fog.live ~ .wrap .fog-line>a{grid-column:3}
  .fog.live ~ .wrap .fog-line:not(:has([type=submit]))>a{grid-column:1;justify-self:end}
  .fog.live ~ .wrap .fog-line>a,
  .fog.live ~ .wrap .fog-line .mist-hold{
    text-align:center;color:var(--ink);background:var(--surface);
    background:color-mix(in srgb,var(--surface) 95%,transparent)
  }
}
`;
  const cleanups=[];
  function listen(o,name,f) {
    if (!o) return;
    if (o.addEventListener) {
      o.addEventListener(name,f,{passive:true});
      cleanups.push(()=>o.removeEventListener(name,f));
    } else if (o.addListener) {
      o.addListener(f); cleanups.push(()=>o.removeListener(f));
    }
  }
  function finish(remove) {
    if (closed) return;
    closed=true;
    cancelAnimationFrame(raf);
    for (const unsub of cleanups) unsub();
    if (soap) { soap.destroy(); soap=null; }
    soapBtn.remove(); hold.remove(); windowStyle.remove(); sea.remove(); mark.remove(); host.classList.remove("live");
    if (remove) host.remove();
  }
  function surfaceY(xPx) {
    if(!surf||!cw)return null;
    const center=Math.round(xPx*cw/w-.5), radius=Math.max(2,Math.round(15*cw/w));
    let y=0, weight=0;
    for(let i=-radius;i<=radius;i++) {
      const j=center+i;
      if(j<0||j>=cw)continue;
      const a=radius+1-Math.abs(i);
      y+=surf[j]*a;weight+=a;
    }
    return y>weight*1.5 ? h-y/weight*(small ? .41 : .72) : null;
  }
  function addSoap() {
    if (closed) return;
    if (soap) { soap.addDrop(); request(); return; }
    if (soapLoading) return;
    soapLoading = true;
    const js = new URL(import.meta.url);
    import(new URL("soap.js" + js.search, js)).then(mod => {
      soapLoading = false;
      if (closed || !mod || !mod.createSoap) return;
      soap = mod.createSoap(host, {
        onState(n, max) {
          soapBtn.textContent = n === 0 ? "Add soap" : n < max ? "More soap (" + n + ")" : "Soapy (" + n + ")";
        },
        emitPuff(u, v, amt) {
          if (!sim) return;
          const x = Math.round(u * sim.w), y = Math.round(v * sim.h);
          sim.g.fog_emit(amt * 1.4, x - 2, x + 2, y);
        },
      });
      soap.addDrop();
      request();
    }).catch(() => {
      soapLoading=false;
      if (soap) { soap.destroy(); soap=null; }
      soapBtn.textContent="Retry soap";
    });
  }
  function fit() {
    // The fixed host, not screen.height, tracks Safari's collapsible toolbars.
    const r=host.getBoundingClientRect();
    const x=Math.max(1,Math.round(r.width)),y=Math.max(1,Math.round(r.height));
    if (w===x && h===y && budget===allocated) return;
    allocated=budget;
    w=x; h=y;
    const k=Math.min(1,Math.sqrt(budget/(w*h)),1280/Math.max(w,h));
    cw=sea.width=Math.max(1,Math.round(w*k));
    ch=sea.height=Math.max(1,Math.round(h*k));
    picture=paint.createImageData(cw,ch);
    dew=new Float32Array(cw*ch);front=new Float32Array(cw*ch);
    beam=new Float32Array(cw);fill=new Float32Array(cw);
    surf=new Float32Array(cw);veil=new Float32Array(cw);
    // Just a small transparent patch for the beacon, never a retina-sized viewport.
    mark.width=384; mark.height=264;
    mark.style.width="192px";mark.style.height="132px";
    mark.style.left="auto";mark.style.top="auto";
    pen.setTransform(2,0,0,2,0,0);
    dirty=true; anchor=0;
  }
  const ledges=document.querySelectorAll(".fog-line,.bit,.cell,.lamp-line,.wrap pre");
  function layout() {
    fit();
    const wrap=(document.querySelector(".wrap")||document.body).getBoundingClientRect();
    margin=Math.max(0,w-wrap.right);
    small=margin<60;
    buoyX=w-(small?12:Math.min(margin*.52,Math.max(68,w*.125)));
    const r=source && source.getBoundingClientRect();
    tray=r ? r.bottom : 0;
    origin=r && r.bottom<h-4 ? [r.left/w,r.right/w,clamp(r.bottom/h)] : null;
    if (sim) {
      const {g,w:n,h:m}=sim;
      g.fog_clear_solids();
      for(const box of ledges){
        const a=box.getBoundingClientRect();
        if(a.bottom<0 || a.top>=h)continue;
        g.fog_block(Math.floor(a.left/w*n),Math.floor(a.top/h*m),Math.ceil(a.right/w*n),Math.ceil(a.bottom/h*m));
      }
    }
    dirty=false;
  }
  function step(rate) {
    const {g,w:n,h:m}=sim;
    const q=1.97*Math.pow(rate,.60);
    if (origin) {
      const y=Math.ceil(origin[2]*m);
      for(let i=0;i<2;i++){
        const x=Math.round(origin[i]*n)+Math.round(1.3*Math.sin(t*1.25+i*4));
        g.fog_emit(q*(i ? .42 : .58),x-2,x+2,y);
      }
    } else {
      g.fog_emit(q*.57,0,4,m-1);g.fog_emit(q*.43,n-4,n,m-1);
    }
    if (wake>.03) g.fog_part(px/w*n,py/h*m,5*wake);
    if (gust>.1) g.fog_part(.82*n,m-1,14*gust);
    g.fog_advance();
  }

  // Rolled enamel, glass and thin stays. The same angle and light position
  // go to the reflections on the soap film.
  function beacon(height,rock,alpha) {
    const size=small ? .62 : 1, p=pen;
    p.clearRect(0,0,192,132);
    mark.style.right=(w-buoyX-96)+"px";
    mark.style.bottom=(height-28)+"px";
    p.save();p.translate(96,104);p.scale(size,size);
    p.globalAlpha=alpha;
    function oval(x,y,rx,ry,colour) {
      p.fillStyle=colour;p.beginPath();p.ellipse(x,y,rx,ry,0,0,Math.PI*2);p.fill();
    }
    function enamel(width,colors) {
      const grad=p.createLinearGradient(-width,0,width,0);
      colors.forEach((c,i)=>grad.addColorStop(i/(colors.length-1),c));
      return grad;
    }
    function haze(x,y,rx,ry,colour) {
      p.save();p.translate(x,y);p.scale(rx,ry);
      const grad=p.createRadialGradient(0,0,0,0,0,1);
      grad.addColorStop(0,colour);grad.addColorStop(1,"rgba(107,139,147,0)");
      oval(0,0,1,1,grad);p.restore();
    }
    haze(1,-1,38,9,"rgba(7,20,31,.62)");
    p.rotate(.105*rock);
    const red=green?["#285530","#eaffbd","#5fdb7a","#0d452e","#40b49e"]:
      ["#973514","#ffb273","#f5622f","#cc3516","#882111","#481613","#762f27"];
    const steel=["#536167","#f1faff","#738187","#16232a","#394850"];
    const bands=enamel(14,red);
    p.fillStyle=bands;
    p.beginPath();p.moveTo(-15,-10);p.lineTo(-12,0);p.quadraticCurveTo(0,3,12,0);
    p.lineTo(15,-10);p.closePath();p.fill();
    oval(0,-10,15,3.7,enamel(15,steel));
    oval(0,-10,14.6,2.9,bands);
    p.lineWidth=2.1;p.strokeStyle=enamel(13,steel);
    p.beginPath();p.moveTo(-14,-7);p.quadraticCurveTo(0,-3.5,14,-7);p.stroke();
    for(const side of [-1,1]){
      p.lineWidth=.7;p.strokeStyle="#39494b";
      p.beginPath();p.moveTo(side*6,-12);p.lineTo(-side*4,-31);p.stroke();
      p.save();p.translate(3.4*side,-33);p.rotate(-.145*side);
      p.fillStyle=enamel(1.35,steel);p.fillRect(-1.3,0,2.6,23);p.restore();
    }
    for(const y of [-32,-35,-45]){
      p.fillStyle=enamel(5,steel);p.fillRect(-5,y,10,1.6);
    }
    oval(0,-45,4.8,1.8,enamel(5,red));
    p.fillStyle=enamel(4,lit?["#ff792c","#ffde77","#fff","#ffc342","#c33215"]:steel);
    p.fillRect(-3.7,-44,7.4,8.5);
    p.fillStyle="#ffffffab";
    for(let i=0;i<4;i++)p.fillRect(-3.7,-43+2*i,6.5,.55);
    if(lit){
      const halo=p.createRadialGradient(0,-41,1,0,-41,34);
      halo.addColorStop(0,"#fff9d7");halo.addColorStop(.13,"#ffd056df");
      halo.addColorStop(.35,"#ff8b2568");halo.addColorStop(1,"#ed700500");
      p.fillStyle=halo;p.fillRect(-34,-75,68,68);
      oval(0,-41,37,.6,"#ffe7aa52");
    }
    haze(0,1,28,6,green?"#448461ba":"#bdcfdbdd");
    p.restore();
  }

  // Four rolling scales of noise bend two sheets of vapour in opposite
  // directions. Optical depth is independent of the page's colour scheme.
  function draw(amount,depth,fade) {
    const rgba=picture.data,night=dark.matches||green;
    const unit=Math.min(1.25,Math.max(.57,Math.min(w,h)/700));
    const xstep=w/cw/unit,ystep=h/ch/unit;
    const top=origin?origin[2]:1;
    const left=origin?origin[0]*w/unit:0,right=origin?origin[1]*w/unit:0;
    const tilt=t*6.5, base=depth/h;
    const first=Math.max(0,Math.floor(ch*Math.min(top,1-base*2.65)));
    dew.fill(0,0,first*cw); surf.fill(0); rgba.fill(0,0,first*cw*4);
    const dh=h/ch;
    for(let j=first;j<ch;j++){
      const v=(j+.5)/ch,alt=(1-v)/base;
      const y=j*ystep, reach=(v-top)*h/unit;
      const falling=origin && reach>=0;
      const radius=11+Math.min(67,Math.max(0,reach)*.17);
      const aboveBank=alt>2.65;
      const wind=t*6-y*.105;
      for(let i=0;i<cw;i++){
        const id=j*cw+i,x=i*xstep,u=(i+.5)/cw;
        const near=falling && Math.min(Math.abs(x-left),Math.abs(x-right))<radius*2.2;
        if(aboveBank && !near && (!sim||sim.at(u,v)<.001)) {
          dew[id]=front[id]=0;
          continue;
        }

        // Rotated, advected curls. The second octave twists back across
        // the first to expose small hooks on the evaporating cloud edge.
        const a=noise(x*.205-tilt,y*.38+wind*.48);
        const b=noise(50-y*.53+a*20,x*.34+t*3);
        const c=noise(x*.54+b*33-tilt,y*.72-a*37+t*4);
        const roll=noise(y*1.01-c*33-t*4,x*.92+a*37+b*16+t*6);
        const fibre=noise(x*1.49+b*65+roll*23-tilt,y*2.3-c*46+a*18+wind);
        const fold=a*.70+b*.39+c*.24+roll*.14+fibre*.07;
        const edge=1.12-alt+fold*1.49;
        const lace=.57*c+.43*roll+.36*fibre;
        let cloud=(ease(.55+edge*1.23)*(.97+.73*lace)+.35*ease(.39+edge*.81+lace));
        const breaker=noise(x*.32+wind+b*24,y*.71+t*6+c*24);
        const curl=noise(x*.82+wind+breaker*39,y*1.11+roll*28-t*3);
        const ridge=.61-alt+breaker*.82-b*.37+.40*curl+.12*fibre;
        let low=ease(.54+ridge*1.8)*Math.max(0,.92+.85*curl+.28*roll+.29*fibre);
        if(near) {
          const track=noise(x*.80+b*15,y*.61-t*25);
          const xw=x+radius*(track*.52+c*.39);
          const d=Math.min(Math.abs(xw-left),Math.abs(xw-right))/radius;
          cloud+=ease(1.1-d+track*.83)*(.80+track*.77+lace*.56)*ease((reach+6)/20)*(.68+.32*amount);
        }
        if(sim){
          const q=sim.at(u+c*.014,v+clamp(v-top)*fold*.08);
          cloud+=ease(alt*.85)*.46*(q/(q+.055))*(.86+.37*lace+.18*a);
        }
        let spread=1;
        if(wake>.01){
          const xx=(u*w-px)/(unit*100),yy=(v*h-py)/(unit*78);
          spread-=wake*ease(1-xx*xx-yy*yy);
        }
        if(gust>.02) spread*=1-gust*ease((u-.29)*1.65);
        dew[id]=Math.max(0,cloud*spread);
        front[id]=low*spread;
        // A column integral gives the film a waterline even under a
        // waterfall. Sharp moving filaments don't throw a dome into the air.
        if(alt<1.52)surf[i]+=clamp((Math.min(cloud,1)+low*.65)*spread)*dh;
      }
    }

    // Light scatters down and to the right. Integrate two soft shadow
    // paths through the banks and a short path for the silver lining.
    beam.fill(0); fill.fill(0);
    const soft=clamp(ystep/27),soft2=clamp(ystep/14);
    const darkR=green?5:night?23:42, darkG=green?51:night?38:65, darkB=green?35:night?57:88;
    const r=green?164:247,g=green?255:249,bl=green?186:253;
    const gain=(.79+amount*.27)*fade;
    const xMargin=Math.max(19,margin);
    for(let i=0;i<cw;i++){
      const edge=ease((xMargin-Math.min(i,cw-1-i)*w/cw+24)/Math.min(72,xMargin+24));
      veil[i]=gain*(night ? .255+edge*.74 : .32+edge*.67);
    }
    for(let j=first;j<ch;j++){
      for(let i=cw-1;i>=0;i--){
        const k=j*cw+i,ix=k*4,d=dew[k],f=front[k];
        const shadow=.65*beam[i]+.35*beam[i?i-1:i];
        const back=.44*fill[i]+.56*fill[i?i-1:i];
        beam[i]=shadow+(d-shadow)*soft;
        fill[i]=back+(f-back)*soft2;
        if(d+f<.002){rgba[ix+3]=0;continue;}
        const rim=d-(dew[k-cw-(i>0?1:0)]||0);
        const lip=f-(j>first?front[k-cw]:0);
        const sky=clamp(.84+.24*d-.68*shadow+.44*rim);
        const silver=clamp(.62+.26*f-.55*back+.55*lip-.14*d);
        const A=Math.min(1,d*1.24/(.45+d))*ease(d*5);
        const B=Math.min(1,f*1.26/(.44+f))*ease(f*5);
        const opacity=A*(1-B)+B;
        const light=(sky*A*(1-B)+silver*B)/(opacity+.00001);
        const glow=light*(1-light);
        rgba[ix]=darkR+(r-darkR)*light-32*glow;
        rgba[ix+1]=darkG+(g-darkG)*light+9*glow;
        rgba[ix+2]=darkB+(bl-darkB)*light+34*glow;
        rgba[ix+3]=255*opacity*veil[i];
      }
    }
    paint.putImageData(picture,0,0);
    const bob=noise(buoyX/unit*.24-tilt,(h-depth)/unit*.55+2*t);
    const next=Math.max(11,h-(surfaceY(buoyX)??h));
    anchor=anchor ? .88*anchor+.12*next : next;
    lastBuoyH=anchor+Math.sin(t*1.43)*2;
    lastRock=Math.sin(t*1.5)+bob+gust*2;
    beacon(lastBuoyH,lastRock,fade);
    if (soap) {
      const size=small ? .62 : 1, theta=lastRock*.105;
      try {
        soap.updateAndDraw({
          w,h,t,margin,noise,tray,delta:lastDelta,amount,depth,fade,small,green,dark:dark.matches,
          still:reduce.matches||paused,px,py,wake,down,gust,surfaceY,
          buoy:{
            x:buoyX+Math.sin(theta)*41*size,
            y:(h-lastBuoyH)-Math.cos(theta)*41*size,
            lit:!!lit,rock:lastRock,
          },
        });
      } catch(e) {
        soap.destroy();soap=null;
        soapBtn.textContent="Retry soap";
        console.warn("Soap unavailable",e);
      }
    }
  }
  function frame(now) {
    raf=0;
    if (closed) return;
    elapsed=Math.max(0,Date.now()-began);
    if (elapsed>=until) {report();return;}
    const still=reduce.matches||paused;
    if (document.hidden || paint.isContextLost?.() || pen.isContextLost?.()) return;
    try {
      if (dirty) layout();
      const dt=prev?clamp((now-prev)/1000,.10):0;
      // A reset timer needs one paint to seed prev, including on Resume.
      if (!still && ready && prev && dt<.031){raf=requestAnimationFrame(frame);return;}
      prev=now;
      const delta=still?0:dt*speed;
      lastDelta=delta;
      t+=delta; seaAge+=delta;
      let rate=0,mass=0;
      for(const a of ages) {
        const r=clamp(1-(a+elapsed)/life);
        rate+=.025*r*r; mass+=10*r*r*r;
      }
      const amount=clamp(Math.pow(mass/640,.31));
      const fade=ease((until-elapsed)/45000);
      const depth=(.081+amount*.205)*Math.min(h,1100)*(reduce.matches ? 1 : .41+.59*ease(seaAge/4));
      if (!down) wake*=Math.exp(-delta*1.4);
      gust*=Math.exp(-delta*.8);
      if(sim) {
        debt=Math.min(4,debt+delta*30);
        while(debt>=1){step(rate);debt--;}
      }
      const startPaint=performance.now();
      draw(amount,Math.max(1,depth),fade);
      // Slow devices may spend much of a frame shading the bank. Keep
      // buoy and film sharp and shed fog samples after sustained overload.
      if(!still && budget>165000) {
        slow=performance.now()-startPaint>23 ? slow+1 : Math.max(0,slow-1);
        if(slow>=7) {
          budget=Math.max(165000,Math.round(budget*.60));slow=0;dirty=true;
        }
      }
      if(!ready){
        host.appendChild(windowStyle);host.appendChild(sea);host.appendChild(mark);host.classList.add("live");
        ready=true;
        const controls=source||document.querySelector(".bench");
        if(controls){controls.appendChild(soapBtn);controls.appendChild(hold);}
        if(host.dataset.soap || new URLSearchParams(location.search).has("soap")) addSoap();
      }
      hold.hidden=reduce.matches;
      if(!still) raf=requestAnimationFrame(frame);
    } catch(e) {
      // Keep the CSS weather visible even if a canvas is lost after initialisation.
      if(sim){sim=null;host.dataset.engine="canvas";request();return;}
      finish(false);
      console.warn("Fog returned to still rendering",e);
    }
  }
  function request(){if(!raf&&!closed)raf=requestAnimationFrame(frame);}
  function resize(){dirty=true;request();}
  function move(e){
    if (reduce.matches||paused) return;
    px=e.clientX;py=e.clientY;wake=1;
  }
  function up(){down=false;}
  function fan(){gust=1;}
  // A backgrounded tab can lose its backing store on a memory-limited
  // device. Leave the still CSS bank up while the 2D context is gone.
  for(const canvas of [sea,mark]){
    listen(canvas,"contextlost",()=>{
      host.classList.remove("live");
      host.dataset.engine="still";
    });
    listen(canvas,"contextrestored",()=>{
      if(paint.isContextLost?.()||pen.isContextLost?.())return;
      allocated=0; resize();host.classList.add("live");
      host.dataset.engine=sim?"wasm":"canvas";
    });
  }
  listen(window,"pointermove",move);
  listen(window,"pointerdown",e=>{down=true;move(e);});
  for(const e of ["pointerup","pointercancel","blur"])listen(window,e,up);
  if (typeof ResizeObserver!=="undefined" && source) {
    const observer=new ResizeObserver(resize);
    observer.observe(source);
    cleanups.push(()=>observer.disconnect());
  }
  listen(window,"resize",resize);
  listen(window,"scroll",()=>{
    dirty=true;
    // Keep bright glints away from text even on a frozen bank.
    if(soap && source && w<=840 && (reduce.matches||paused)) {
      soap.shield(source.getBoundingClientRect().bottom);
    }
  });
  listen(window.visualViewport,"resize",resize);
  listen(window,"pageshow",resize);
  listen(document,"visibilitychange",()=>{prev=0;request();});
  listen(soapBtn,"click",addSoap);
  listen(hold,"click",()=>{paused=!paused;if(paused)document.querySelector(".cool-scan")?.remove();hold.textContent=paused?"Resume fog":"Pause fog";prev=0;request();});
  listen(nozzle,"pointerenter",fan);listen(nozzle,"pointerdown",fan);
  listen(dark,"change",request);listen(reduce,"change",()=>{prev=0;request();});
  host.dataset.engine="canvas";
  frame(performance.now());
  if(!closed && !reduce.matches) engine().then(s=>{
    if (!s || closed) return;
    sim=s;layout();
    s.g.fog_prime(Math.min(10,Math.pow(ages.length,.45)*2.1)*ease(seaAge/8));
    if (host.dataset.engine!=="still") host.dataset.engine="wasm";
    request();
  }).catch(()=>{sim=null;host.dataset.engine="canvas";});
  return {
    get paused(){return paused;},
    refresh(){dirty=true;prev=0;request();},
    stop(){finish(true);}
  };
}

if(layer){
  const initial=layer.dataset.ages.split(",").filter(Boolean).map(Number).filter(a=>a>=0&&a<life);
  try{fill(initial,Date.now(),false);}catch(e){console.warn("Still weather",e);}
}
