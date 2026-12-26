// Cold spells on /fog. Use the site's own lines for both the printout and
// the buttons. The room rings the bell. Only the record can raise a mark.
const here=document.getElementById("spells");
const heading=here?.previousElementSibling.previousElementSibling ||
  [...document.querySelectorAll("main h2")].find(h=>h.textContent==="Cold spells");
const says=heading.nextElementSibling;
const list=here || document.createElement("ol");
const about=here?.nextElementSibling ||
  (says.nextElementSibling?.matches("p") ? says.nextElementSibling : document.createElement("p"));
const style=document.createElement("style");
style.textContent=`
.cs{margin:.5rem 0 1rem;container:spells / inline-size;font:.78rem/1.5 var(--mono);font-variant-numeric:tabular-nums}
.cs [hidden]{display:none}
.cs-glass{--lamp:#a1f6dc;--frost:#9edff5;--foil:#ffc268;--sky:#102531;--type:#daefee;
 color:var(--type);border:1px solid #0d1b1f;border-radius:.63rem;overflow:hidden;
 background:linear-gradient(125deg,#2d4947,#1c3332 55%,#172824);
 box-shadow:inset 0 1px #a6bfb967,inset 0 -2px #101c1e,0 2px 4px #152b2925}
.y2k .cs-glass{--lamp:#adff82;--frost:#76eda2;--foil:#ffe44c;--sky:#022210;--type:#ccffd7;background:#063018;border-color:#328450}
.cs-key,.cs-foot,.cs-keys,.cs-title,.cs-live,.cs-amber{display:flex;align-items:center;gap:.45rem}
.cs-key{padding:.62rem .88rem;flex-wrap:wrap;gap:.33rem 1.1rem;font-size:.75rem}
.cs-title{margin-right:auto;font-weight:650;color:#f2ffff;letter-spacing:.02em}
.cs-title svg{width:1.1rem;height:1.1rem;color:var(--frost)}
.cs-amber:before{content:"";width:1.1rem;height:.35rem;border-radius:1px;background:var(--foil);border-top:1px solid #fff4bc;box-shadow:0 0 5px #ffae414d}
.cs-live:before,.cs-mark[data-live] .cs-stem:after{content:"";width:.48rem;height:.48rem;transform:rotate(45deg);background:var(--lamp);box-shadow:0 0 7px #70ffc674}
.cs-face{position:relative;isolation:isolate;--rise:9rem;--bed:2.15rem;--edge:4.5rem;
 background:radial-gradient(ellipse at 72% 95%,#45808e44,transparent 65%),linear-gradient(transparent 60%,#45808e27),var(--sky);
 box-shadow:inset 0 2px 4px #0005,0 -1px #0c191b,0 1px #77978b77;
 margin:0 .48rem;overflow:hidden;border-radius:.22rem}
.cs-river{position:absolute;bottom:var(--bed);right:0;width:min(100%,26rem);height:auto;z-index:-2;opacity:.9}
.cs-many .cs-river{opacity:.38}
.cs-scale{position:absolute;inset:1rem 0 var(--bed);z-index:-1}
.cs-scale i{position:absolute;display:flex;align-items:center;gap:.65rem;width:100%;font:normal .72rem/1 var(--mono);color:#b9d0d6;transform:translateY(50%)}
.cs-scale b{width:calc(var(--edge) - .65rem);text-align:right;font-weight:450}
.cs-scale i:after{content:"";flex:1;height:1px;background:repeating-linear-gradient(90deg,#accdda40 0 3px,transparent 3px 6px)}
.cs-scale i:first-child:after{background:#aacbd477}
.cs-scale i:first-child b{transform:translateY(calc(var(--bed) / 2));font-size:.73rem;color:var(--type)}
.cs-scroll{position:relative;display:flex;overflow:auto hidden;margin-left:var(--edge);scrollbar-width:none;overscroll-behavior-x:contain}
.cs .cs-mark{position:relative;display:grid;grid-template-rows:1fr var(--bed);align-items:end;justify-items:center;flex:0 0 auto;min-width:2.75rem;line-height:1;
 height:calc(var(--rise) + 1rem + var(--bed));padding:0 .26rem;border:0;border-radius:0;background:transparent;
 color:var(--type);font:inherit;box-shadow:none}
.cs .cs-mark b{grid-area:2/1;line-height:var(--bed);font-weight:500;white-space:nowrap}
.cs .cs-mark[aria-pressed=true]{background:linear-gradient(#89d9ec13,#89d9ec29);color:white;box-shadow:inset 0 -3px var(--frost)}
.cs .cs-mark:hover{background-color:#bdeaff19}
.cs .cs-mark:focus-visible{outline:2px solid white;outline-offset:-3px}
.cs-stem{grid-area:1/1;position:relative;width:1.4rem;height:var(--high);display:block;
 border-radius:2px 2px 0 0;background:
 linear-gradient(115deg,#fff5,transparent 35%) top/100% .75rem no-repeat,
 linear-gradient(90deg,#fff7,transparent 16% 70%,#002d4b30 80% 91%,#eefaff6e),
 linear-gradient(#ffffff39,#3177a850),var(--frost);
 box-shadow:inset 1px 1px #eeffffb3,inset -1px 0 #26455980,0 0 7px #80dfff23}
.cs-stem i{position:absolute;inset:0;background:linear-gradient(154deg,transparent 43%,#ffffff36 44% 57%,transparent 58%) left bottom/100% var(--step)}
.cs-stem i:after{content:"";position:absolute;inset:0;background:linear-gradient(to top,transparent calc(100% - 1.5px),#183542 calc(100% - 1px)) left bottom/100% var(--step)}
.cs-mark[data-fine] .cs-stem i{display:none}
.cs-mark[data-cap] .cs-stem:before{content:"";position:absolute;inset:-.18rem -2px auto;z-index:1;
 height:.36rem;border-top:1px solid #fff5c6;background:var(--foil);border-radius:1px;box-shadow:0 1px #502704,0 0 8px #f8973480}
.cs-mark[data-live] .cs-stem:after{position:absolute;left:50%;margin-left:-.24rem;top:-.92rem}
.cs-mark[data-live] b{color:var(--lamp);font-weight:bold}
.cs .cs-mark[data-live][aria-pressed=true]{box-shadow:inset 0 -3px var(--lamp)}
.cs-flag{position:absolute;bottom:calc(var(--bed) + var(--high));left:calc(100% - .12rem);color:#f3fffe;font-weight:bold;
 transform:translateY(50%);white-space:nowrap;padding:0 .35rem;background:var(--sky);border-left:2px solid var(--frost);line-height:1.3}
.cs-mark:not([aria-pressed=true]) .cs-flag,.cs-mark:not(:last-child) .cs-flag,.cs-many .cs-flag{display:none}
.cs-foot{padding:.42rem .7rem;flex-wrap:wrap;gap:.3rem .6rem}
.cs-n{padding:0 .22rem;color:var(--lamp);font-weight:bold}
.cs .cs-keys{margin-left:auto;gap:.25rem}
.cs .cs-keys button,.cs .cs-list{padding:.38rem .55rem;background:transparent;font:inherit;color:var(--type);
 border:1px solid #74928c;border-radius:.28rem;min-height:2.1rem}
.cs .cs-keys button{min-width:2.33rem;line-height:1;font-size:1.12rem}
.cs .cs-list{border-color:transparent;text-decoration:underline;text-underline-offset:3px}
.cs .cs-keys button:hover,.cs .cs-list:hover{background:#ffffff1a}
.cs button:focus-visible{outline-color:white}
.cs .cs-keys button[aria-disabled=true]{opacity:.5;cursor:default;background:transparent}
.cs-line{text-wrap:pretty;padding:0 .93rem .9rem;font-size:.83rem;line-height:1.56;color:#effbf6}
.cs-note{color:var(--accent);margin:.5rem 0 0}
.cs-note:empty{display:none}
.cs+ol.record{padding-left:3.35em;overflow-wrap:anywhere}
.cs+ol.record:not(.cs-visible){position:absolute;width:1px;height:1px;clip-path:inset(50%);overflow:hidden;margin:0;padding:0}
@container spells (max-width:25rem){
 .cs-key{column-gap:.9rem;padding-inline:.65rem}
 .cs-key:has(.cs-live:not([hidden])) .cs-title{flex-basis:100%}
 .cs-face{--edge:3.85rem}
 .cs .cs-foot{gap:.22rem;padding-inline:.42rem}
 .cs-line{padding-inline:.7rem}
 .cs-title{letter-spacing:0}
}
@container spells (max-width:19rem){.cs-flag{display:none}}
@container spells (max-width:22rem){.cs-mark:nth-child(3) .cs-flag{display:none}}
@media(prefers-reduced-motion:no-preference){
 .cs-stem,.cs-flag{transition:height .7s ease-out,bottom .7s ease-out}
 .cs-rise .cs-stem{animation:cs-up .65s ease-out}
 @keyframes cs-up{from{transform:scaleY(.03);transform-origin:bottom}to{transform:scaleY(1);transform-origin:bottom}}
}
@media(forced-colors:active){
 .cs-stem{background:ButtonText;forced-color-adjust:none}
 .cs-mark[data-cap] .cs-stem:before{outline:2px solid Canvas;background:Highlight;forced-color-adjust:none}
 .cs .cs-mark[aria-pressed=true] b{text-decoration:underline}
 .cs-mark:focus-visible{outline:2px solid Highlight}
}
@media print{.cs{display:none}.cs+ol.record:not(.cs-visible){position:static;clip-path:none;width:auto;height:auto;overflow:visible;padding-left:3.35em}}
`;

// A shore on the far bank. It stays behind the ruled glass as the record moves.
const chart=document.createElement("div");
chart.className="cs";
chart.innerHTML=`
 <div class="cs-glass" hidden>
  <div class="cs-key" aria-hidden="true">
   <span class="cs-title"><svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.55">
    ${[0,60,120].map(a=>`<path transform="rotate(${a} 10 10)" d="M10 0V20M7 2l3 3 3-3M7 18l3-3 3 3"/>`).join("")}</svg>Peak ice (g)</span>
   <span class="cs-amber">Speed needed ice</span><span class="cs-live">Under way</span>
  </div>
  <div class="cs-face">
   <svg class="cs-river" viewBox="0 0 416 138" fill="none" aria-hidden="true">
    <path fill="#d6ede2" d="M361 13a10 10 0 1 0 12 14 12 12 0 0 1-12-14"/>
    <path stroke="#ccf6ff" stroke-linecap="round" d="M90 43h0m31-26h0m28 18h0m48-17h0m75 16h0m26-25h0m27 20h0m69-17h0M222 39h3m-1.5-1.5v3"/>
    <path fill="#365965" d="M52 112v-8h31V92h17v9h20V84h8v-5h11v27h14V95h14V89h16v14h12V82h13v15h12V71h10v-6h8v35h27V87h11v6h21V73h19V62h8v29h23v-9h10v30Z"/>
    <g stroke="#85aeb6" stroke-width="1.25">
     <path d="M10 115Q45 106 80 60Q157 137 237 60Q283 96 347 104M0 113L339 101"/>
     <path opacity=".64" d="M46 96v15m16-31v30m34-35v34m16-22v21m16-12v12m16-10v10m16-9v8m16-10v9m16-13v12m16-20v20m16-33v32M254 72v31m16-23v22m16-16v17m16-11v10"/>
    </g>
    <path stroke="#162e3b" stroke-width="4" d="m14 116 330-12"/>
    <path fill="#102732" stroke="#4a7583" d="M74 119V58h5v6h5v-6h5v60h-5V73l-2.5-2-2.5 2v46Zm157-3V57h5v6h5v-6h5v57h-5V73l-2.5-2-2.5 2v43Z"/>
    <path fill="#132b35" d="M280 115l22-6v-10h8V88h16v15h12V93h20v-4h34V73h24v45H280Z"/>
    <path fill="#0a212a" stroke="#598796" d="M350 52l13-8 13 8v21h-26ZM349 52h28m-25 21v18l21-18v18l-21-18m-4-1h30M295 115h121"/>
    <path stroke="#b8dae2" d="M351 54v16m3-17v17m-6-18 15-9 13 8" opacity=".44"/>
    <path stroke="#e8b56e" stroke-width="2" d="M76 57h2m7 0h2m145-1h2m8 0h2M315 95h3m25 4h3m22-3h4m24-15h3m4 0h3m-24 23h3"/>
    <path fill="#163643" d="M36 119l380-5v24H36Z"/>
    <path stroke="#649299" opacity=".73" d="M51 121h52m8 2h24m50-4h75m24 4h39m-91 5h10m-163 0h10m202 5h39m64-12h22m-18 8h12m-287 4h33"/>
    <path stroke="#f3c995" opacity=".7" d="M330 118h50m-27 2h15m-21 3h21m-17 3h6m-1 3h12m-15 4h5"/>
   </svg>
   <div class="cs-scale" aria-hidden="true"></div>
   <div class="cs-scroll" role="group" aria-label="Cold spells, oldest first. Use the arrow keys to read another spell."></div>
  </div>
  <div class="cs-foot">
    <b class="cs-n"></b>
    <div class="cs-keys">
      <button type="button" aria-label="Previous spell">←</button>
      <button type="button" aria-label="Next spell">→</button>
    </div>
    <button type="button" class="cs-list" aria-controls="spells" aria-expanded="false">Show list</button>
  </div>
  <div class="cs-line" role="status" aria-atomic="true"></div>
 </div>
 <div class="cs-note" role="status"></div>`;
const find=name=>chart.querySelector(".cs-"+name);
const glass=find("glass"), row=find("scroll"), toggle=find("list"), line=find("line"), note=find("note");
const [prev,next]=find("keys").children;
const write=(node,text)=>{if(node.textContent!==text)node.textContent=text};
const marks=new Map();
let selection,following=true,latest,at=0,deadline=0;
function show(n,scroll=false){
  const m=marks.get(n);
  for(const [id,{key}] of marks){
    key.setAttribute("aria-pressed",String(id===n));
    key.tabIndex=id===n?0:-1;
  }
  write(find("n"),"Spell "+n.toLocaleString("en-US"));
  // Keep a measurement and its unit together on narrow screens.
  write(line,m.text.replace(/(\d) (g|GHz|pellets?|minutes?|hours?|days?)\b/g,"$1\u00a0$2").replaceAll(" ·","\u00a0·"));
  prev.setAttribute("aria-disabled",String(!m.key.previousElementSibling));
  next.setAttribute("aria-disabled",String(!m.key.nextElementSibling));
  if(scroll){
    const x=m.key.offsetLeft;
    if(x<row.scrollLeft)row.scrollLeft=x;
    if(x+m.key.offsetWidth>row.scrollLeft+row.clientWidth)row.scrollLeft=x+m.key.offsetWidth-row.clientWidth;
  }
}
function pick(n,focus=false){
  if(!marks.has(n))return;
  selection=n;
  following=n===latest.n;
  show(n,true);
  if(focus)marks.get(n).key.focus({preventScroll:true});
}
function keyFor(n){
  const key=document.createElement("button");
  key.type="button";
  key.className="cs-mark";
  key.innerHTML='<span class="cs-stem"><i></i></span><span class="cs-flag"></span><b></b>';
  key.onclick=()=>pick(n);
  key.onkeydown=e=>{
    const to={ArrowLeft:n-1,ArrowRight:n+1,Home:marks.keys().next().value,End:latest.n}[e.key];
    if(to!==undefined){e.preventDefault();pick(to,true)}
  };
  return key;
}
prev.onclick=()=>pick(selection-1);
next.onclick=()=>pick(selection+1);
toggle.onclick=()=>{
  const expanded=list.classList.toggle("cs-visible");
  toggle.setAttribute("aria-expanded",String(expanded));
  write(toggle,expanded?"Hide list":"Show list");
};

// One step for a pellet, then one per doubling up to the rack’s capacity.
// The count under a mark stays exact when the cuts get too close to draw.
function paint(now){
  const items=[...list.children];
  if(!items.length){at=now||1;return}
  const pellet=+list.dataset.pelletG, count=Math.log2(+list.dataset.full)+1;
  const scale=find("scale");
  if(!scale.childElementCount){
    for(let j=0;j<=count;j++){
      const rule=document.createElement("i");
      rule.style.bottom=100*j/count+"%";
      rule.appendChild(document.createElement("b")).textContent=j?String(pellet*2**(j-1)):"Pellets";
      scale.append(rule);
    }
  }
  const focused=row.contains(document.activeElement);
  const keep=new Set(items.map(li=>+li.dataset.n));
  for(const [n,m] of marks)if(!keep.has(n)){m.key.remove();marks.delete(n)}
  const prior=latest;
  glass.hidden=false;
  for(const item of items){
    const d=item.dataset,n=+d.n,grams=+d.mostG,pellets=+d.pellets;
    const high=9*(1+Math.log2(Math.max(1,grams/pellet)))/count;
    const fresh=!marks.has(n),key=marks.get(n)?.key || keyFor(n);
    const open=d.open==="1";
    key.style.setProperty("--high",high+"rem");
    key.style.setProperty("--step",100/pellets+"%");
    key.toggleAttribute("data-fine",high/pellets<.125);
    key.toggleAttribute("data-live",open);
    key.toggleAttribute("data-cap",d.ice==="1");
    key.setAttribute("aria-label","Spell "+n+". "+item.textContent);
    write(key.querySelector("b"),pellets.toLocaleString("en-US"));
    write(key.querySelector(".cs-flag"),d.mostG+" g");
    if(fresh){
      if(open && at)key.classList.add("cs-rise");
      row.append(key);
    }
    latest={n,key,open,ends:+d.ends,pellets,text:item.textContent};
    marks.set(n,latest);
  }
  chart.classList.toggle("cs-many",marks.size>3);
  find("live").hidden=!latest.open;
  prev.hidden=next.hidden=marks.size===1;
  // Follow new spells until the reader chooses an older one. If the entry
  // they were reading ages out, stay at that end of the strip.
  const lost=!marks.has(selection);
  if(lost)selection=prior?marks.keys().next().value:latest.n;
  if(following&&!focused)selection=latest.n;
  show(selection,lost||prior.n!==latest.n);
  if(focused&&!row.contains(document.activeElement))marks.get(selection).key.focus({preventScroll:true});
  at=now;
  deadline=latest.open?Date.now()+Math.max(0,latest.ends-now):0;
}

// Keep the existing /fog reading in step with the chart. Only swap the
// drop form for the page's own full-pot sentence when the rack changes.
function refreshPot(pot,blocks){
  const first=heading.parentElement.querySelector(":scope > p:first-child");
  if(!first || first===says || typeof pot.says!=="string" || blocks[0]?.text!==pot.says)return;
  write(first,pot.says);
  const slot=first.nextElementSibling?.nextElementSibling, action=blocks[2];
  if(!slot||!action)return;
  if(pot.full && typeof action.text==="string" && slot.matches('form.act[action="/fog"]')){
    const p=document.createElement("p");
    p.textContent=action.text;
    const focused=slot.contains(document.activeElement);
    slot.replaceWith(p);
    if(focused){p.tabIndex=-1;p.focus({preventScroll:true})}
  }else if(!pot.full && action.method==="POST" && action.action && slot.matches("p")){
    const form=document.createElement("form");
    form.className="act";
    form.action="/fog";
    form.method="post";
    form.innerHTML='<input type="hidden" name="back" value="/fog"><button type="submit"></button>';
    form.lastChild.textContent=action.action;
    slot.replaceWith(form);
  }
}

// Read lines and numbers together, preserving the server's words and IDs.
// Reject partial snapshots before changing anything the reader can see.
function apply({cold_spells:r,blocks,dry_ice:pot}){
  if(!r?.readable || !Array.isArray(blocks) || !Number.isSafeInteger(r.finished_in_all) || !Number.isSafeInteger(r.now_ms) || r.now_ms<at ||
    !Array.isArray(r.finished) || r.finished.length>48 || typeof r.says!=="string")return false;
  const i=blocks.findIndex(b=>b.record==="spells"), record=blocks[i];
  const items=r.under_way?[...r.finished,r.under_way]:r.finished;
  if(i<0||!Array.isArray(record.lines)||record.lines.length!==items.length||!items.length||
    typeof blocks[i+1]?.text!=="string"||!(pot.pellet.grams_when_dropped>0)||pot.holds_at_most!==64)return false;
  const entries=[];
  for(const [index,s] of items.entries()){
    const fast=s.fastest_page,open=s===r.under_way;
    if(!Number.isSafeInteger(s.number)||s.number!==record.numbered_from+index||
      !Number.isSafeInteger(s.pellets)||s.pellets<1||!Number.isFinite(s.most_grams)||s.most_grams<=0||
      !Number.isSafeInteger(s.began_ms)||!Number.isSafeInteger(s.last_pellet_ms)||
      fast && (!Number.isFinite(fast.ghz)||!Number.isFinite(fast.clock)||typeof fast.needed_the_ice!=="boolean")||
      !Number.isSafeInteger(s.ends_ms)||open!==(s.ends_ms>r.now_ms)||typeof record.lines[index]!=="string")return false;
    const li=document.createElement("li");
    li.textContent=record.lines[index];
    Object.assign(li.dataset,{n:s.number,began:s.began_ms,last:s.last_pellet_ms,ends:s.ends_ms,
      pellets:s.pellets,mostG:s.most_grams.toFixed(1)});
    if(open)li.dataset.open="1";
    if(fast)Object.assign(li.dataset,{ghz:fast.ghz.toFixed(2),clock:fast.clock.toFixed(2),ice:fast.needed_the_ice?"1":"0"});
    entries.push(li);
  }
  const last=items.at(-1);
  if(last.number!==r.finished_in_all+Number(Boolean(r.under_way)))return false;
  if(latest && (last.number<latest.n || last.number===latest.n && last.pellets<latest.pellets))return false;
  Object.assign(list.dataset,{since:r.recorded_since_ms??"",now:r.now_ms,life:r.a_pellet_lasts_ms,
    pelletG:pot.pellet.grams_when_dropped,full:pot.holds_at_most,inAll:r.finished_in_all});
  list.start=record.numbered_from;
  // Reuse unchanged lines so a screen reader can stay on an older entry.
  const old=new Map([...list.children].map(li=>[li.dataset.n,li]));
  for(const li of entries){
    const entry=old.get(li.dataset.n);
    if(entry){
      if(!entry.isEqualNode(li))entry.replaceWith(li);
      old.delete(li.dataset.n);
    }else list.append(li);
  }
  for(const entry of old.values())entry.remove();
  list.hidden=false;
  write(says,r.says);
  write(about,blocks[i+1].text);
  refreshPot(pot,blocks);
  paint(r.now_ms);
  return true;
}

let timer,busy=false,pending=false,drops=0,failures=0;
function schedule(delay){
  clearTimeout(timer);
  if(delay===undefined && deadline)delay=Math.min(60000,Math.max(250,deadline-Date.now()+150));
  if(delay!==undefined)timer=setTimeout(read,delay);
}
async function read(){
  if(document.hidden||busy){pending=true;return}
  pending=false;
  busy=true;
  const ice=drops, before=latest;
  drops=0;
  const controller=new AbortController(),stop=setTimeout(()=>controller.abort(),8000);
  let retry;
  try{
    // The pot alone can be up to ten seconds behind on a different
    // server. Ask for it fresh straight after a drop, as the drop form does.
    const res=await fetch(ice?"/fog.json?fresh=1":"/fog.json",{cache:"no-store",signal:controller.signal});
    if(!res.ok)throw Error();
    const snapshot=await res.json();
    if(!apply(snapshot))throw Error();
    // An old line can arrive before a newly opened spell is written.
    // If even the next read sees live ice with no open record, keep trying.
    if(!ice && !latest.open && snapshot.dry_ice.pellets>0)throw Error();
    failures=0;
    write(note,"");
    // The broadcast precedes the spell write. Give an unchanged line a
    // second chance, even if the response still calls the pot dry.
    if(ice && (!latest.open || (before?.n===latest.n && latest.pellets<before.pellets+ice)))
      retry=deadline?Math.min(1400,Math.max(250,deadline-Date.now()+150)):1400;
  }catch{
    write(note,"Couldn’t update the record. Showing the last reading.");
    retry=failures++<2?2500:60000;
  }finally{
    clearTimeout(stop);
    busy=false;
    schedule((pending||drops)?200:retry);
  }
}
export function onIce(){
  drops++;
  // Coalesce a burst without postponing the first read indefinitely.
  if(busy)pending=true;
  else if(drops===1)schedule(240);
}
document.addEventListener("visibilitychange",()=>{
  if(!document.hidden && (pending||deadline||drops||failures))schedule(100);
});
window.addEventListener("pageshow",e=>{if(e.persisted)schedule(100)});

if(!here){
  list.id="spells";
  list.className="record";
  list.hidden=true;
  says.after(list);
  if(!about.isConnected)list.after(about);
}
list.before(chart);
document.head.append(style);
paint(+list.dataset.now);
if(window.ResizeObserver)new ResizeObserver(()=>{
  if(selection!==undefined)show(selection,true);
}).observe(row);
schedule();
