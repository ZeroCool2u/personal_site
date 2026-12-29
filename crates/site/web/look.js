// The crossing. live.js owns the socket. Nothing here stores an identity,
// sends text, or uses a URL or name from someone else's window.
const clamp = (x, lo=0, hi=1) => Math.max(lo,Math.min(hi,Number.isFinite(x)?x:lo));
const mix = (a,b,t) => a+(b-a)*t;
const ease = x => (x=clamp(x),x*x*(3-2*x));
const round = x => Math.round(x*10)/10;
const svg = (tag, attrs={}, parent) => {
  const el=document.createElementNS("http://www.w3.org/2000/svg",tag);
  for (const [key,val] of Object.entries(attrs)) el.setAttribute(key,val);
  if(parent)parent.appendChild(el);
  return el;
};
const tr = (el, x,y, extra="") =>
  el.setAttribute("transform",`translate(${round(x)} ${round(y)}) ${extra}`);
const path = (el,d) => el.setAttribute("d",d);
const reduce = matchMedia("(prefers-reduced-motion: reduce)");
const speed = () => clamp(parseFloat(getComputedStyle(document.body).getPropertyValue("--clock"))||1,.5,4.5);
const icon = `<svg aria-hidden="true" viewBox="0 0 24 20" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-width="1.3"><path d="M1 9 23 1 15 19 9 12Z M9 12 23 1 7 10" /><path fill="currentColor" d="M9 12 8 17 12 15Z"/></svg>`;
const strip=document.createElement("section");
strip.className="flyway";
strip.setAttribute("aria-label","Other windows and paper planes");
strip.innerHTML=`
  <svg class="fw-sky" aria-hidden="true" focusable="false" preserveAspectRatio="none" height="108">
    <g class="fw-city"></g>
    <path class="fw-line" fill="none" stroke="var(--cord)" stroke-width="1.2"/>
    <path class="fw-ticks" fill="none" stroke="var(--cord)" stroke-width="1.4"/>
    <g class="fw-birds"></g>
    <path class="fw-trail" fill="none" stroke="var(--outline)" stroke-width="1.55" stroke-linecap="round" stroke-dasharray="2 6"/>
    <g class="fw-paper"></g>
  </svg>
  <span class="fw-alert fw-sr" role="status"></span>
  <div class="fw-controls">
    <button class="fw-cast" type="button" aria-disabled="true" title="Click to throw. Hold for a harder throw.">${icon}<span>Throw a plane</span></button>
    <span class="fw-receipt" aria-hidden="true"></span>
    <a class="fw-count" href="/here">Who is here?</a>
  </div>
  <span class="fw-sr fw-flight" role="status" aria-atomic="true"></span>
  <span class="fw-sr fw-positions"></span>`;
const q = sel=>strip.querySelector(sel);
const sky=q(".fw-sky"), city=q(".fw-city"), line=q(".fw-line"), ticks=q(".fw-ticks");
const flock=q(".fw-birds"), sheet=q(".fw-paper"), trail=q(".fw-trail");
const cast=q(".fw-cast"), caption=q(".fw-cast span"), receipt=q(".fw-receipt");
const who=q(".fw-count"), announce=q(".fw-flight"), positions=q(".fw-positions");
const foot=document.createElement("div");
foot.className="fw-end";
foot.hidden=true;
foot.innerHTML=`<button type="button" class="fw-pass">${icon}<span></span></button>`;
const pass=foot.querySelector("button");
const form=document.querySelector('form.act[action="/plane"]');
const main=document.querySelector(".wrap main");
const slot=document.querySelector(".flyway[data-crossing]");
if(slot) slot.replaceWith(strip);
else main?.after(strip);
document.querySelector(".site-foot")?.prepend(foot);

// An ink skyline on two banks. Only real windows elsewhere light the little panes.
// Build paths at the available width so the round sun stays round on phones.
let width=0, other=0, lights=[], lit, reflected, nOnPage=0, ys=[];
const peg=48, knot=47, dockX=27, dockY=50;
const lamp=main?.querySelector(".lamp-line");
const hasGlass=lamp && main.contains(strip);
let plan, hang;
function skyline() {
  let seed=1523;
  const dice=n=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return Math.floor(n*seed/4294967296);};
  const w=width,sun=Math.round(w*.686),edge=w-29;
  let stars="",cloud="",shore="",buildings="",sills="",windows="",river="";
  lights=[];
  if(hasGlass)plan={w,far:[],near:[]};
  for(let i=0;i<w/26;i++)stars+=`M${dice(w)} ${5+dice(35)}h${1+dice(2)}`;
  for(let i=0;i<6;i++){
    const x=dice(w), y=6+dice(35);
    cloud+=`M${x-36} ${y}h17q8 -5 16 -1q9 -12 22 -2l24 3z`;
  }
  for(let x=0;x<w;){
    const b=4+dice(12),h=dice(15)+6;
    plan?.far.push([x,b,h]);
    shore+=`M${x} 96v-${h}h${b}v${h}z`;x+=b+1;
  }
  for(let x=0;x<w;){
    const b=10+dice(15),h=10+dice(18),y=99-h;
    if(Math.abs(x+b/2-sun)>w*.105){
      plan?.near.push([x,b,h]);
      buildings+=`M${x} 100V${y}h${b}V100zM${x+3} ${y}v-4h4v4z`;
      sills+=`M${x-1} ${y}h${b+2}M${x+2} ${y+1}v${h}`;
      for(let i=x+5;i<x+b-1;i+=5)for(let j=y+4;j<=96;j+=6){
        const d=`M${i} ${j}h2.45v3.3h-2.45z`;
        windows+=d;
        if(i>58 && i<w-52) lights.push({d,x:i});
      }
    }
    x+=b+1;
  }
  // Stable order as counts change. No association between a pane and a person.
  for(let i=lights.length-1;i>0;i--){const j=dice(i+1);[lights[i],lights[j]]=[lights[j],lights[i]];}
  for(let i=0;i<w/9;i++)river+=`M${dice(w)} ${100+dice(8)}h${3+dice(17)}`;
  city.innerHTML=`
    <defs>
      <linearGradient id="fw-air" x2="0" y2="1">
        <stop stop-color="var(--air)"/><stop offset=".72" stop-color="var(--sky)"/>
        <stop offset="1" stop-color="var(--haze)"/>
      </linearGradient>
      <radialGradient id="fw-ring"><stop stop-color="var(--beam)" stop-opacity=".72"/><stop offset="1" stop-color="var(--beam)" stop-opacity="0"/></radialGradient>
    </defs>
    <rect width="100%" height="108" fill="url(#fw-air)"/>
    <g class="fw-day" transform="translate(${sun} 30)">
      <circle r="42" fill="url(#fw-ring)"/><circle r="14" fill="var(--sun)"/>
    </g>
    <g class="fw-night" fill="var(--sun)">
      <path d="${stars}" stroke="var(--sun)" stroke-width="1.4"/>
      <path transform="translate(${sun} 25)" d="M5-13a14 14 0 1 0 8 20A13 13 0 0 1 5-13"/>
      <path d="M${sun+22} 14l1 3 3 1-3 1-1 3-1-3-3-1 3-1z"/>
    </g>
    <path d="${cloud}" fill="var(--sky)" opacity=".48"/>
    <path d="${shore}" fill="var(--ridge)" opacity=".76"/>
    <path d="${buildings}" fill="var(--brick)"/>
    <path d="${sills}" fill="none" stroke="var(--roof)" opacity=".7" stroke-width="1.3"/>
    <path d="${windows}" fill="var(--roof)" opacity=".86"/>
    <path class="fw-lights" fill="var(--light)"/>
    <path d="M0 98H${w}v10H0z" fill="var(--water)"/>
    <path d="${river}" stroke="var(--glint)" opacity=".42"/>
    <path d="M${sun-10} 100h23m-32 3h27m-18 3h17" stroke="var(--beam)" fill="none" stroke-width="1.4"/>
    <path class="fw-reflect" stroke-width="1.2" stroke="var(--light)" opacity=".81"/>
    <g fill="var(--roof)" stroke="var(--roof)" stroke-linejoin="round">
      <path d="M0 108V65H56V108ZM0 65H58M2 70H56" stroke-width="2"/>
      <path d="M6 64V61H41V64ZM11 61L20 55L27 61Z"/>
      <path d="M48 66V47M44 54H52M${edge} 80V40" stroke-width="3"/>
      <path d="M${w-49} 108V80H${w}V108Z"/>
      <g transform="translate(${w-17} 53)">
        <path d="M-10 27V6H10V27M-10 10L10 26M10 10L-10 26" stroke-width="2" fill="none"/>
        <path d="M-12-10H12V10H-12ZM-15-10L0-19L15-10Z"/>
        <path d="M6-9V8M10-9V9M-12-4H12M-12 4H12M1-16L9-11" stroke="var(--rivets)" stroke-width=".85" opacity=".7"/>
      </g>
    </g>
    <path d="M9 77H45M9 89H45M9 101H45M${w-41} 89h33M${w-41} 101h33" stroke="var(--rivets)" stroke-dasharray="4 7" opacity=".48" stroke-width="6"/>
    <g fill="var(--rivets)" stroke="var(--roof)" stroke-width="1.25">
      <circle cx="48" cy="47" r="3.4"/><circle cx="${edge}" cy="40" r="3.4"/>
    </g>`;
  city.insertAdjacentHTML("beforeend",`<g class="jw-bank" transform="translate(${w-34} 84)">
    <path fill="var(--roof)" stroke="var(--rivets)" d="M-1-1H19V16H-1z"/>
    <g class="jw-glow" fill="#ffe798">
      <path d="M0 0H18V15H0zM-7 15h-7v1h7zm-4 3h-14v1h14zm-8 3h-10v1h10z"/>
    </g>
    <path stroke="#30291d" stroke-width="2" d="M9 0v15M0 7h18"/>
  </g>`);
  lit=q(".fw-lights");reflected=q(".fw-reflect");
  illuminate();
}

function illuminate(){
  if(!lit)return;
  const on=lights.slice(0,other);
  path(lit,on.map(p=>p.d).join(""));
  path(reflected,on.slice(0,20).map(({x},i)=>`M${x-1} ${100+i%7}h3`).join(""));
}

// The crimson plane rests on a launch rail. Only readers perch on the wire.
// Each facet tips into the side view as the dart crosses the river.
const paperShape=[
  //      roof                              flight
  ["back", [-22,-6, -7,-1, 20,-20],       [-14,0, -24,-14, 28,0]],
  ["top",  [-22,-6, -8,0, 20,-20],        [-21,-8, -4,-4, 28,0]],
  ["fold", [-8,0, -7,10, 20,-20],         [-21,-8, -15,0, 28,0]],
  ["front",[-7,10, 20,-20, 19,-18, 0,3], [-13,0, 28,0, 24,1, -9,8]],
  ["top",  [18,-18, 20,-20, 19,-18],     [21,-1, 28,0, 21,1]],
  ["back", [-7,10, -4,0, 20,-20],        [-10,8, -14,0, 28,0]],
  ["front",[-4,0, 8,9, 20,-20],           [-13,0, -21,14, 28,0]],
  ["top",  [8,9, 8,9, 20,-20],            [-21,14, -6,5, 28,0]]
];
function paper(parent) {
  const g=svg("g",{"stroke-linejoin":"round",stroke:"var(--edge)","stroke-width":.88},parent);
  const faces=paperShape.map(([name])=>svg("polygon",{fill:"var(--"+name+")"},g));
  const seeds=svg("g",{stroke:"none"},g);
  let age=-1;
  function wear(seconds){
    if(seconds===age)return;
    age=seconds;
    g.setAttribute("class",seconds>=86400?"fw-old":seconds>=60?"fw-post":"fw-red");
    seeds.replaceChildren();
    const count=Math.floor(seconds/86400);
    for(let i=0;i<count;i++){
      const x=-19+i*5.3,y=-32-(i*7%3)*3;
      svg("path",{d:`M-4-8 Q${x-2} -16 ${x} ${y}`,stroke:"#486249",fill:"none","stroke-width":1.35},seeds);
      const flower=svg("g",{transform:`translate(${x} ${y}) scale(1.18)`},seeds);
      svg("path",{d:"M0-1C-4-5 4-5 0-1C5-4 6 2 1 0C5 4 0 5 0 1C-2 6-6 2-1 0C-6 1-4-4 0-1Z",fill:"#fffbea",stroke:"#634524","stroke-width":.45},flower);
      svg("circle",{r:1.15,fill:"#faac22"},flower);
    }
  }
  function pose(x,y,fold,angle,roll,size=1,facing=1){
    tr(g,x,y,`rotate(${round(angle)}) scale(${size*facing} ${size})`);
    for(let i=0;i<faces.length;i++){
      const [,a,b]=paperShape[i];
      const values=a.map((v,j)=>round(mix(v,j%2?b[j]*roll:b[j],fold)));
      faces[i].setAttribute("points",values.join(" "));
    }
    seeds.setAttribute("transform",`translate(0 ${fold*7}) scale(1 ${1-.52*fold})`);
  }
  return {g,wear,pose};
}

const stack=svg("g",{stroke:"var(--shadow)","stroke-width":.85},sheet);
const resident=paper(sheet);
const visitor=paper(sheet);
visitor.g.style.display="none";
resident.wear(0);

// All birds are the same drawing. Reassign by *rank* on this update, not
// by tracking who moved. Under crowding, toe marks retain exact positions.
function swallow(){
  const g=svg("g",{},flock);
  g.innerHTML=`
    <path d="M-3-6l-1 6 3-.5M1-6l.3 6 3-.5" fill="none" stroke="var(--cord)" stroke-width="1.25"/>
    <g stroke="var(--outline)" stroke-width=".85" stroke-linejoin="round">
      <path fill="var(--feather)" d="M-4-10Q-1-13 0-16Q2-20 6-18Q9-17 8-13L12-11H8C8-2 1-1-5-5L-14 1L-11-4L-16-3Z"/>
      <path fill="var(--bib)" stroke="none" d="M7-11Q4-11 2-9L-3-5Q6 0 7-11"/>
      <path fill="#e07842" stroke="none" d="M3-12L8-13L6-9Z"/>
      <circle cx="5.6" cy="-15.2" r="1" fill="#fffbda" stroke="none"/>
    </g>
    <path class="fw-tip" fill="var(--wing)" stroke="var(--feather)" stroke-width=".8" d="M1-10Q-3-13-11-4Q-3-3 1-10Z"/>`;
  return {g,wing:g.lastElementChild};
}
let birds=[], sag=15;
const reach = y => mix(88,width-52,y);
const level = x => {
  const t=clamp((x-peg)/(width-29-peg));
  return mix(knot,40,t)+4*sag*t*(1-t);
};
function perch(animate) {
  if(!width)return;
  const capacity=Math.max(2,Math.floor((width-140)/26)+1);
  // Do not make a crowd arriving at the top look like a full-page read.
  // Centre neighbours over their marks. A tight crowd shares a perch
  // rather than pushing the next swallow more than one body length away.
  const spots=[];
  if(ys.length>capacity){
    const bins=new Set(ys.map(y=>Math.round(y*(capacity-1))));
    for(const bin of bins)spots.push(reach(bin/(capacity-1)));
  } else {
    let earliest=-Infinity;
    for (const y of ys) {
      const x=reach(y), next=Math.max(88,x-26,earliest+26);
      if(next>Math.min(x+26,width-52))continue;
      spots.push(x);
      earliest=next;
    }
    // Work from the right to find each bird's latest feasible perch.
    const latest=spots.slice();
    for(let i=spots.length-1;i>=0;i--){
      latest[i]=Math.min(spots[i]+26,i===spots.length-1?width-52:latest[i+1]-26);
    }
    for(let i=0;i<spots.length;i++){
      spots[i]=clamp(spots[i],i===0?88:spots[i-1]+26,latest[i]);
    }
  }
  while(birds.length>spots.length)birds.pop().g.remove();
  sag=13+Math.min(11,Math.sqrt(nOnPage)*2.4);
  path(line,`M48 47Q${(width+19)/2} ${43.5+2*sag} ${width-29} 40`);
  hang?.();
  path(ticks,ys.map(y=>{
    const x=reach(y);
    return `M${round(x)} ${round(level(x))}v4`;
  }).join(""));
  const now=performance.now(), clock=animate?speed():1;
  for(let i=0;i<spots.length;i++){
    const x=spots[i];
    const b=birds[i] || (birds[i]=swallow());
    if(b.to!==x || !animate){
      b.start=now;
      b.from=animate ? b.x??x : x;
      b.enter=animate && b.x===undefined;
      b.to=x;
      b.dir=x===b.from ? (i%3===0 ? 1 : -1) : Math.sign(x-b.from);
      b.ms=animate?Math.min(550,220+Math.abs(x-b.from)*.55)/clock:0;
    }
  }
  render();
}

const topPlane = () => inbox[0] || null;
const inbox=[];
let online=false, coolUntil=0, timer=0, holding=null, released=0;
let flight=null, raf=0;
const airborne = s => {
  const units=[[86400,"day"],[3600,"hour"],[60,"minute"],[1,"second"]];
  if(s<1)return "Just arrived";
  const [d,unit]=units.find(([d])=>s>=d);
  const count=Math.floor(s/d);
  return `${count} ${unit}${count===1?"":"s"} aloft`;
};
function updateControls(){
  const queued=inbox.length;
  const cooling=performance.now()<coolUntil;
  const busy=!online || cooling;
  cast.setAttribute("aria-disabled",String(busy));
  pass.setAttribute("aria-disabled",String(busy));
  caption.textContent=queued?"Fly it on":cooling?"Launched":"Throw a plane";
  const title=!online?"Waiting for a connection":
    "Throw a paper plane to another window. Hold for a harder throw.";

  const note=queued?airborne(topPlane().wait)+(queued>1?` · ${queued-1} more waiting`:""):"";
  cast.title=note ? note+". "+title : title;
  cast.setAttribute("aria-label",caption.textContent+". "+cast.title);
  pass.title=title;
  receipt.textContent=note;
  const secs=topPlane()?.wait||0;
  const short=secs>=86400?Math.floor(secs/86400)+"d":
    secs>=3600?Math.floor(secs/3600)+"h":secs>=60?Math.floor(secs/60)+"m":"";
  receipt.dataset.brief=queued?short:"";
  foot.hidden=!queued && document.activeElement!==pass;
  pass.querySelector("span").textContent=queued?"Fly it on · "+note:caption.textContent;
  // Keep the server form usable if the connection never comes up.
  if(form)form.hidden=online;
  stack.replaceChildren();
  for(let i=Math.min(3,queued-1);i>0;i--) {
    svg("path",{d:`M${dockX-21} ${44-3*i}l37 -13 -23 19z`,fill:i%2?"#ffe8e5":"#ef6a87"},stack);
  }
  // A flower on the incoming plane should only reach the roof on landing.
  if(!flight || flight.out)resident.wear(topPlane()?.wait||0);
}
pass.addEventListener("blur",()=>{if(!inbox.length)foot.hidden=true;});
function status(){
  const total=nOnPage+other;
  if(!online || !total) {
    who.textContent="Who is here?";
    who.removeAttribute("aria-label");
    who.removeAttribute("title");
    positions.textContent="";
    return;
  }
  const counts=[];
  if(nOnPage)counts.push(nOnPage+" other"+(nOnPage===1?"":"s")+" here");
  if(other)counts.push(other+" elsewhere");
  who.textContent=counts.join(" · ");
  who.setAttribute("aria-label",`${who.textContent}. Who is here? ${total} other ${total===1?"window":"windows"} on this site.`);
  who.title="Swallows read this page from left to right. Windows elsewhere light the skyline.";
  const progress=ys.map(y=>Math.round(y*100));
  positions.textContent=progress.length?
    "Other windows on this page, in percent from the top. "+progress.join(", ")+".":"";
}
function here({n,ys:values,site}){
  if(!Array.isArray(values))return;
  const first=!online;
  online=true;
  nOnPage=Math.floor(clamp(n,0,300));
  ys=values.slice(0,nOnPage).map(y=>clamp(y)).sort((a,b)=>a-b);
  const prev=other;
  other=Math.max(0,Math.floor(clamp(site,0,300))-nOnPage);
  if(prev!==other)illuminate();
  status();perch(!first&&!reduce.matches&&!document.hidden);
  if(first)updateControls();
}

// Only the banner is a flight surface. Farther down the page an incoming
// wing can skim the empty left margin and the handoff waits in the footer.
let edge=null;
function skim(out,ms) {
  if(reduce.matches || document.hidden || !Element.prototype.animate)return;
  const rect=sky.getBoundingClientRect();
  if(rect.bottom>0 && rect.top<innerHeight)return;
  edge?.remove();
  const lane=document.createElement("div");
  lane.className="fw-edge";lane.setAttribute("aria-hidden","true");
  lane.innerHTML='<svg viewBox="0 0 12 36"><path d="M6 1L11 35L6 28L1 35Z" fill="currentColor"/><path d="M6 4V28L1 35Z" fill="var(--bg)" stroke="currentColor"/></svg>';
  document.body.appendChild(lane);edge=lane;
  const wing=lane.firstElementChild;
  const keys=[{transform:"translateY(102vh)"},{transform:"translateY(-42px)"}];
  if(!out) {
    keys.reverse();
    for(const frame of keys)frame.transform+=" rotate(180deg)";
  }
  const a=wing.animate(keys,{duration:ms,easing:"ease-in-out"});
  a.onfinish=a.oncancel=()=>{lane.remove();if(edge===lane)edge=null;};
}
function landed(entry){
  if(!document.hidden)document.dispatchEvent(new CustomEvent("live:land",{detail:{waited_s:entry.wait}}));
}
function begin(out,entry){
  if(document.hidden || reduce.matches){
    flight=null;paint(performance.now());
    if(!out)landed(entry);
    return;
  }
  const ms=clamp(1420/Math.sqrt(entry.force),900,1900)/speed();
  flight={out,entry,ms,start:performance.now()};
  visitor.wear(entry.wait);
  skim(out,ms);
  render();
}
function arrive({y,v,waited_s}){
  const entry={height:clamp(y),force:clamp(v,.2,3),wait:Math.floor(clamp(waited_s,0,604800))};
  const now=performance.now();
  inbox.push(entry);
  if(inbox.length>12)inbox.shift();
  // One flight at a time, even when several queued planes arrive together.
  if(!flight || now>=flight.start+flight.ms)begin(false,entry);
  updateControls();
  announce.textContent="A paper plane landed. "+airborne(entry.wait)+". "+(inbox.length>1?inbox.length+" here. ":"")+"Fly it on when ready.";
}
function throwPlane(button){
  if(!online || performance.now()<coolUntil)return;
  const now=performance.now();
  const held=holding!==null?now-holding:released;
  const force=round(1+2*ease((held-125)/850));
  const rect=(button===cast?sky:button).getBoundingClientRect();
  const height=clamp((rect.top+(button===cast?dockY:rect.height/2))/Math.max(1,innerHeight));
  const start=inbox.shift();
  holding=null;released=0;coolUntil=now+1550;
  updateControls();
  // No delivery receipt is available. A plane can be waiting for a future window.
  announce.textContent="Paper plane launched.";
  begin(true,{force,height,wait:start?.wait||0,pull:5*ease(held/975)});
  clearTimeout(timer);
  timer=setTimeout(updateControls,1560);
  document.dispatchEvent(new CustomEvent("live:throw",{detail:{y:height,v:force}}));
}
function resetPress(){
  holding=null;released=0;
  render();
}
for(const button of [cast,pass]){
  button.addEventListener("pointerdown",e=>{
    if(e.button!==0 || !e.isPrimary || !online || performance.now()<coolUntil)return;
    holding=performance.now();released=0;render();
  });
  button.addEventListener("click",e=>{
    // A keyboard or AT activation is always a regular toss.
    if(!e.detail)resetPress();
    throwPlane(button);
  });
}
window.addEventListener("pointerup",()=>{
  if(holding===null)return;
  released=performance.now()-holding;holding=null;
  setTimeout(()=>{released=0;},350);render();
});
window.addEventListener("pointercancel",resetPress);
window.addEventListener("blur",resetPress);

// Shared drawing clock. The wing leaves the wire on a steep climb and levels
// out as it loses speed. The returning flight banks into a short landing flare.
function fly(f,t) {
  const {out,entry}=f;
  const x0=dockX, lift=clamp((entry.force-.2)/2.8);
  const u=out?ease((t-.11)/.82):1-ease(t/.81);
  const delta=width+35-x0;
  const x=x0+u*delta;
  const end=out?38-23*lift:19+entry.height*60;
  const arc=(out?18:12)+9*lift;
  const rise=value=>mix(dockY,end,value)-arc*4*value*(1-value);
  const slope=(end-dockY-4*arc*(1-2*u))/delta;
  const fold=out?ease(t/.23):1-ease((t-.66)/.27);
  const angle=(Math.atan(slope)*180/Math.PI+(out?-8:12)*Math.sin(Math.PI*u))*fold;
  const bank=1-(out ? .48 : 1.4)*Math.pow(Math.sin(Math.PI*u),4);
  const landing=out?0:Math.sin(clamp((t-.81)/.19)*Math.PI)*2.8;
  const y=rise(u)+landing+(out?entry.pull*(1-ease(t/.2)):0);
  const facing=out?1:mix(-1,1,ease((t-.71)/.13));
  visitor.pose(x,y,fold,angle,bank,1,facing);
  let d="";
  for(let i=0;i<10;i++){
    const j=u+(out?-1:1)*(19+i*12)/delta;
    if(j>=0 && j<=1)d+=`${d?"L":"M"}${round(x0+j*delta)} ${round(rise(j))}`;
  }
  path(trail,d);
  trail.style.opacity=String(Math.min(fold,ease((1-t)/.25)));
  return u;
}
function render(){
  if(!raf && !document.hidden)raf=requestAnimationFrame(paint);
}
function paint(now){
  if(raf)cancelAnimationFrame(raf);
  raf=0;
  if(!width || document.hidden)return;
  const still=reduce.matches;
  let moving=false;
  const held=holding===null ? 0 : clamp((now-holding)/975);
  const press=still?0:ease(held);
  if(!still && holding!==null && held<1)moving=true;
  let p=flight?(now-flight.start)/flight.ms:1;
  if(still || p>=1){
    const touched=flight&&!flight.out?flight.entry:null;
    flight=null;p=1;resident.wear(topPlane()?.wait||0);
    if(touched)landed(touched);
  }
  p=clamp(p);
  visitor.g.style.display=flight?"":"none";
  let plane=-1;
  let size=1;
  if(flight){
    moving=true;
    plane=fly(flight,p);
    if(flight.out)size=ease((p-.65)/.34);
    else size=1-ease((p-.5)/.2);
  } else if(press>.04) {
    path(trail,`M${dockX+22} ${dockY-20} Q${peg+72} 9 ${peg+75+press*95} ${36-press*23}`);
    trail.style.opacity=String(press);
  } else path(trail,"");
  resident.pose(dockX,dockY+press*5+(1-size)*14,.26*press,-14*press,1,size);
  const bounce=flight ? Math.sin(p*16)*Math.sin(Math.PI*p)*2.6 : 0;
  const pull=press*7;
  path(line,`M48 ${47+pull*.55}Q${(width+19)/2} ${round(43.5+2*(sag+bounce)+pull)} ${width-29} 40`);
  for(const b of birds){
    const t=still||!b.ms?1:clamp((now-b.start)/b.ms);
    if(t<1)moving=true;
    b.x=mix(b.from,b.to,ease(t));
    const x=(b.x-peg)/(width-29-peg);
    const beat=Math.sin(t*Math.PI);
    const hop=b.enter?14*(1-t):beat*clamp(Math.abs(b.from-b.to)*.22,0,22);
    const near=plane<0?0:ease(1-Math.abs(plane-x)/.27)*Math.sin(p*Math.PI);
    const y=level(b.x)+(bounce*4*x+pull*1.5)*(1-x)-hop-near*13;
    tr(b.g,b.x,y,`scale(${b.dir},1)`);
    const flutter=clamp(hop/10+near);
    b.wing.setAttribute("transform",`rotate(${round(flutter*(63+Math.sin(p*17+t*14)*42))} 1 -10) scale(1 ${1+flutter*.22})`);
  }
  if(moving&&!still)render();
}
function fit(){
  const next=Math.max(200,Math.round(sky.getBoundingClientRect().width));
  if(width===next)return;
  width=next;
  sky.setAttribute("viewBox",`0 0 ${width} 108`);
  skyline();
  perch(false);
}
function disconnect(){
  if(!online)return;
  online=false;ys=[];other=nOnPage=0;flight=null;
  status();updateControls();resetPress();
  illuminate();perch(false);
}
document.addEventListener("live:here",e=>here(e.detail||{}));
document.addEventListener("live:plane",e=>arrive(e.detail||{}));
document.addEventListener("live:disconnect",disconnect);
window.addEventListener("offline",disconnect);
window.addEventListener("pagehide",disconnect);
document.addEventListener("visibilitychange",()=>{
  if(document.hidden) {
    flight=null;holding=null;released=0;
    cancelAnimationFrame(raf);raf=0;
  }else {fit();render();}
});
function motion(){
  if(reduce.matches){edge?.remove();edge=null;flight=null;}
  render();
}
if(reduce.addEventListener)reduce.addEventListener("change",motion);
else reduce.addListener(motion);
if(typeof ResizeObserver!=="undefined")new ResizeObserver(fit).observe(strip);
else window.addEventListener("resize",fit);
fit();updateControls();

// Only the home crossing has a lamp. A tap, Space or Enter pulls the ring.
// A mouse can also lift it by hand. Never capture a touch or consume a wheel event.
if(hasGlass){
  const foot=document.querySelector("p.ladder");
  const ladder=foot?.querySelector("a[href]");
  if(ladder){
    ladder.id="roof-ladder";
    ladder.textContent="Climb";
    ladder.setAttribute("aria-label","Climb the ladder");
    const h=new URL(location.href).searchParams.get("h");
    if(h&&/^[SsRrB]{1,64}$/.test(h)){
      const up=new URL(ladder.href);
      up.searchParams.set("h",h);ladder.href=up;
    }
    strip.append(ladder);foot.remove();
  }
  const ring=document.createElement("button");
  ring.className="fw-pull";
  ring.type="button";
  ring.title="Pull the skyline up";
  ring.dataset.tag="Pull";
  ring.setAttribute("aria-label","Pull the brass ring to fold the skyline into the lamp");
  ring.innerHTML=`<svg aria-hidden="true" viewBox="0 0 48 50">
   <defs><linearGradient id="fw-brass" x2=".28" y2="1">
    <stop stop-color="#ffea99"/><stop offset=".35" stop-color="#cf792c"/>
    <stop offset=".64" stop-color="#fff4ac"/><stop offset="1" stop-color="#b56a20"/>
   </linearGradient></defs>
   <g stroke="#482918" stroke-width="1.5" fill="url(#fw-brass)">
    <rect x="21" y="2" width="6" height="13" rx="3"/>
    <path d="M18 13h12l-2 6h-8Z"/>
    <circle cx="24" cy="29" r="14.4"/><circle cx="24" cy="29" r="9" fill="#362a23"/>
   </g>
   <path d="M13 28a11 11 0 0 1 9-10" fill="none" stroke="#fff9da" stroke-width="2"/>
   <path d="M24 34V24m-4 4 4-4 4 4" fill="none" stroke="#ffe293" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"/>
  </svg>`;
  strip.append(ring);
  hang=()=>ring.style.top=round(level(width-78)-5)+"px";
  hang();
  let load,world,grip,aborted=false;
  function halt(){
    aborted=true;
    if(grip?.drag)grip.cancel=true;
  }
  function pull(resume=false){
    if(load)return;
    aborted=false;
    // Yield even during a slow import if the reader has moved on.
    const waiting=["wheel","touchstart","pointerdown","pointercancel","pagehide","blur","keydown"];
    for(const name of waiting)window.addEventListener(name,halt,{passive:true});
    ring.setAttribute("aria-busy","true");
    load=import(new URL("planet.js"+new URL(import.meta.url).search,import.meta.url))
      .then(m=>{
        world=m.glass({lamp,strip,ring,sky,reduce,plan:()=>plan,cancel:()=>{if(grip?.drag)halt();}});
        if(aborted||document.hidden)return;
        if(resume)world.seat();
        else if(grip?.drag)world.lift(grip.dy);
        else world.pull();
      })
      .catch(()=>{
        announce.textContent="The ring is stuck. The lamp still works.";
        ring.title="Stuck. The lamp still works.";
        ring.dataset.tag="Stuck";
        ring.setAttribute("aria-label",ring.title);
      }).finally(()=>{
        for(const name of waiting)window.removeEventListener(name,halt);
        load=null;ring.removeAttribute("aria-busy");
      });
  }
  ring.addEventListener("click",e=>{
    if(e.detail&&aborted&&!load){aborted=false;return;}
    if(world)world.pull();else pull();
  });
  ring.addEventListener("pointerdown",e=>{
    if(!load)aborted=false;
    if(e.pointerType!=="mouse"||e.button||reduce.matches||load)return;
    ring.setPointerCapture(e.pointerId);
    grip={id:e.pointerId,y:e.clientY};
  });
  ring.addEventListener("pointermove",e=>{
    if(grip?.id!==e.pointerId||grip.cancel)return;
    grip.dy=grip.y-e.clientY;
    if(!grip.drag && grip.dy<6)return;
    grip.drag=true;
    if(world)world.lift(grip.dy);
    else pull();
  });
  // A captured mouse release produces the same click as a tap.
  ring.addEventListener("pointercancel",halt);
  ring.addEventListener("lostpointercapture",()=>{grip=null;});
  if(location.hash==="#under-glass")pull(true);
}

// One light on the far bank, one small copy under the chip. The same
// controls travel to the edge of the screen. Neither a pellet nor the
// end of a call proves the other page came back.
{
const pane=document.createElement("span");
pane.className="jw-slot";
pane.hidden=true;
pane.innerHTML=`<span class="jw-slip">
  <span class="jw-card jw-call" hidden>
    <span class="jw-copy"><b class="jw-need"></b>
      <span class="jw-line"><span class="jw-note"></span><span aria-hidden="true" class="jw-left"></span></span></span>
    <button type="button" class="jw-add">Add 10 g</button>
  </span>
  <span class="jw-card jw-back" hidden>
    <span class="jw-copy"><b class="jw-speed"></b><span class="jw-reply"></span></span>
    <button type="button" class="jw-flash">Flash the lights</button>
  </span>
  <button type="button" class="jw-fold" aria-expanded="true" aria-label="Fold jump notice"></button>
</span>`;
const find=s=>pane.querySelector(".jw-"+s);
const slip=find("slip"),fold=find("fold"),call=find("call"),back=find("back");
const add=find("add"),note=find("note"),need=find("need"),left=find("left");
const flash=find("flash"),reply=find("reply"),arrival=find("speed"),alert=q(".fw-alert");
const bench=document.querySelector(".bench .cpu-idle")?.closest(".bench-brand")||document.querySelector(".bench");
bench?.append(pane);

// A dark window, a copper roof, and four short ripples below the sill.
// The glass is dark until a return is confirmed, even during a drop.
const scene=`<svg viewBox="0 0 66 46" aria-hidden="true" focusable="false">
  <path fill="#466169" d="M0 16h7v-5h7v9h6v-4h6v17H0zm42-4h8V8h6v14h4v-7h6v18H42z"/>
  <path fill="#112026" d="M0 20h12v7h6V14h28v9h9v-5h8v6h3v9H0z"/>
  <path fill="#172931" stroke="#b58e66" stroke-linejoin="round" d="M18 32V12L32 5l14 7v20M15 13h34M36 7V4h4v5"/>
  <path stroke="#9abcbc" d="M0 33h66M4 36h12m29 2h15M8 41h13m12 2h4M15 4h2m38 0h1"/>
  <path stroke="#91b1ba" fill="#0c1c23" d="M23 16h18v15H23z"/>
  <path class="jw-glow" fill="#ffdf8a" d="M24 17h16v13H24zM23 35h17v1H23zm6 3h15v1H29zm-4 3h10v1H25z"/>
  <path stroke="#14252b" stroke-width="1.7" d="M32 16v15m-9-9h18"/>
</svg>`;
for(const row of [call,back])row.insertAdjacentHTML("afterbegin",scene);
let expires=0, litUntil=0, timer, posting=false, visit=0, mine=false, blinkTimer, waved=false;
const nowLeft=ms=>Math.ceil(Math.max(0,ms-Date.now())/1000);
function dock(){
  if(pane.hidden)return;
  const edge=pane.getBoundingClientRect().top<0;
  if(edge===slip.classList.contains("jw-edge"))return;
  pane.style.height=edge?slip.offsetHeight+"px":"";
  slip.classList.toggle("jw-edge",edge);
}
window.addEventListener("scroll",dock,{passive:true});
window.addEventListener("resize",dock);
function foldUp(small){
  slip.classList.toggle("jw-small",small);
  fold.setAttribute("aria-expanded",String(!small));
  fold.setAttribute("aria-label",small?"Show jump notice. "+[expires&&need.textContent,litUntil&&arrival.textContent].filter(Boolean).join(" "):"Fold jump notice");
}
fold.addEventListener("click",()=>foldUp(!slip.classList.contains("jw-small")));
slip.addEventListener("keydown",e=>{
  if(e.key==="Escape"){e.preventDefault();foldUp(true);fold.focus({preventScroll:true});}
});
function display(open=false){
  const active=document.activeElement, inside=slip.contains(active);
  pane.hidden=!expires&&!litUntil;
  call.hidden=!expires;back.hidden=!litUntil;flash.hidden=!mine;
  strip.toggleAttribute("data-called",!!expires);
  strip.toggleAttribute("data-back",!!litUntil);
  foldUp(!open&&slip.classList.contains("jw-small"));
  if(pane.hidden){
    slip.classList.remove("jw-edge");pane.style.height="";
    alert.textContent="";
  }else dock();
  if(inside&&!active.getClientRects().length){
    const target=pane.hidden?(bench?.querySelector(".cpu-up,.cpu-reset")||who):fold;
    target.focus({preventScroll:true});
  }
}
function tick(){
  clearTimeout(timer);
  const seconds=nowLeft(expires);
  if(expires&&!seconds){expires=0;visit++;display();}
  if(litUntil&&!nowLeft(litUntil)){litUntil=0;mine=false;display();}
  if(expires)left.textContent=" · "+Math.floor(seconds/60)+":"+String(seconds%60).padStart(2,"0");
  const wait=Math.min(expires?Math.min(1000,expires-Date.now()):Infinity,litUntil?litUntil-Date.now():Infinity);
  if(Number.isFinite(wait))timer=setTimeout(tick,Math.max(1,wait));
}
document.addEventListener("live:jump",({detail})=>{
  const {g,left_s:s}=detail||{};
  if(!Number.isInteger(s)||s<0||s>600)return;
  if(s===0){
    if(expires){expires=0;visit++;display();tick();}
    return;
  }
  if(!Number.isFinite(g)||g<0||g>640)return;
  const fresh=!expires||s>nowLeft(expires)+1;
  const status=detail.down===true?"CPU shut down":detail.down===false?"CPU slowed down":"Jump call";
  if(fresh)visit++;
  if(fresh)note.textContent=status;
  expires=Date.now()+1000*s;
  need.textContent="Another page needs "+(g?g.toFixed(1):"<0.1")+"\u00a0g of dry ice";
  alert.textContent=need.textContent+". "+status+". Add a pellet below the CPU.";
  add.setAttribute("aria-disabled",String(posting));
  display(fresh);tick();
});
add.addEventListener("click",async()=>{
  if(posting||!nowLeft(expires)||add.getAttribute("aria-disabled")==="true")return;
  const id=visit;
  posting=true;add.setAttribute("aria-disabled","true");
  note.textContent="Dropping a pellet…";
  // One explicit press, one ordinary pellet. Keep the helper in place.
  // A reply racing the next call cannot change its message.
  const abort=new AbortController(), timeout=setTimeout(()=>abort.abort(),8000);
  let message="Couldn’t confirm drop.",done=false;
  try{
    const res=await fetch("/fog",{method:"POST",headers:{Accept:"application/json"},
      body:new URLSearchParams(),signal:abort.signal,redirect:"error"});
    if(res.status===429){message="Ice limit reached.";done=true;}
    else if(res.status===409){message="The pot is full.";done=true;}
    else if(res.ok){
      const {dropped,dry_ice:ice}=await res.json();
      if(dropped&&Number.isFinite(ice?.grams)){
        done=!!ice.full;
        message="Pellet in · "+ice.grams.toFixed(1)+"\u00a0g in pot"+(done?" · Full":"");
      }
    }
  }catch{}finally{
    posting=false;clearTimeout(timeout);
    if(id===visit){note.textContent=message;alert.textContent=message+" "+need.textContent;}
    add.setAttribute("aria-disabled",String(id===visit&&done));
  }
});

let pending=false;
function steady(){
  pending=false;
  clearTimeout(blinkTimer);
  back.classList.remove("jw-blink");strip.classList.remove("jw-blink");
}
function blink(){
  pending=document.hidden;
  if(pending||reduce.matches)return;
  back.classList.add("jw-blink");strip.classList.add("jw-blink");
  blinkTimer=setTimeout(steady,3600);
}
function wave(own){
  mine=false;waved=true;
  reply.textContent=own?"You flashed the lights.":"They flashed the lights.";
  alert.textContent=reply.textContent;
  display(true);
  blink();
}
document.addEventListener("live:back",({detail})=>{
  const {ghz,mine:own}=detail||{};
  if(!Number.isFinite(ghz)||ghz<=0||ghz>=100||typeof own!=="boolean")return;
  steady();mine=own;waved=false;litUntil=Date.now()+600000;
  arrival.textContent="Back at "+ghz.toFixed(2)+" GHz";
  reply.textContent=mine?"Your page is running again.":"A window across the river.";
  alert.textContent=arrival.textContent+". "+reply.textContent+(mine?" Flash the lights to say thanks.":"");
  display(true);tick();
});
// The room echoes a flash only to the other windows. A local press
// spends the key here too. Never imply that somebody saw it.
flash.addEventListener("click",()=>{
  if(!mine||!online||!nowLeft(litUntil))return;
  wave(true);
  document.dispatchEvent(new Event("live:flash"));
});
document.addEventListener("live:flashed",()=>{
  if(!mine&&!waved&&nowLeft(litUntil))wave(false);
});
function hangUp(){
  visit++;expires=litUntil=0;mine=false;
  steady();display();tick();
}
document.addEventListener("live:disconnect",hangUp);
window.addEventListener("offline",hangUp);
window.addEventListener("pagehide",hangUp);
document.addEventListener("visibilitychange",()=>{
  tick();
  if(pending&&litUntil)blink();
});
}

// The page may step down even with a 200. Keep waiting for the requested speed.
function jumper(cpu){
  const key=cpu.querySelector(".cpu-ask"), label=key.querySelector("b");
  const report=cpu.querySelector("#cpu-report"), tick=cpu.querySelector(".cpu-tick");
  const spec=cpu.querySelector(".cpu-spec"), off=spec.cloneNode(true);
  const amount=key.querySelector("span span"), required=amount.textContent;
  const g=Number(cpu.dataset.need), clock=Number(cpu.dataset.target), period=1000*Number(cpu.dataset.retry);
  let deadline=0, next=0, timer, probe, result="";
  function ready(){
    if(deadline)return;
    key.disabled=!online;
    label.textContent=result?"Ask again":"Ask for a jump";
    report.textContent=online?(result||"Ask the other windows for up to 10 minutes."):"Wire offline. Add ice below.";
  }
  function stop(){
    clearTimeout(timer);
    probe?.abort();probe=null;
    deadline=0;
    if(cpu.dataset.jump==="turn"){
      spec.replaceChildren(...off.cloneNode(true).childNodes);
      amount.textContent=required;
    }
    delete cpu.dataset.jump;
    key.removeAttribute("aria-disabled");
    tick.textContent="";
    ready();
  }
  function turn(grams){
    cpu.dataset.jump="turn";
    label.textContent="Starting up";
    const target=clock.toFixed(2).replace(/0$/,"")+"×";
    amount.textContent=Number.isFinite(grams)?grams.toFixed(1)+" g in pot":"Ice in pot";
    spec.querySelector("b").textContent="CPU ON · "+target;
    spec.querySelector("span").textContent="Below cutoff";
    report.textContent="Enough ice. Restarting at "+target+".";
    tick.textContent="";
    timer=setTimeout(()=>location.reload(),reduce.matches?250:1100);
  }
  async function check(){
    tick.textContent="Checking…";
    const controller=new AbortController();
    probe=controller;
    const timeout=setTimeout(()=>controller.abort(),7000);
    let message="Couldn’t check the pot.";
    try{
      const res=await fetch(location.href,{method:"HEAD",cache:"no-store",redirect:"error",
        headers:{Accept:"text/html"},signal:controller.signal});
      if(probe!==controller)return;
      const value=name=>res.headers.get("x-"+name);
      const grams=Number(value("ice-grams")||NaN);
      if(res.status===200&&Number(value("clock-effective"))===clock){
        turn(grams);return;
      }
      if(res.status===503||value("clock-state")==="step-down"){
        if(Number.isFinite(grams))message=grams.toFixed(1)+" g in pot. Still short.";
      }
    }catch{
      if(probe!==controller)return;
    }finally{
      clearTimeout(timeout);
      if(probe===controller)probe=null;
    }
    if(!deadline)return;
    if(next>=deadline||Date.now()>=deadline){
      result="Ten minutes up. "+message;
      stop();return;
    }
    report.textContent=message;
    next=Math.min(next+period,deadline);
    schedule();
  }
  function schedule(){
    const now=Date.now();
    if(now>=next){
      // Tabs can sleep through two checks. Do not replay missed polls.
      next=Math.min(deadline,next+Math.floor((now-next)/period)*period);
      check();return;
    }
    tick.textContent="Check in "+Math.ceil((next-now)/1000)+" s";
    timer=setTimeout(schedule,Math.min(1000,next-now));
  }
  key.addEventListener("click",()=>{
    if(!online||deadline)return;
    const now=Date.now();
    deadline=now+600000;next=now+period;
    cpu.dataset.jump="waiting";
    key.setAttribute("aria-disabled","true");
    label.textContent="Jump requested";
    report.textContent="Watching the pot.";
    document.dispatchEvent(new CustomEvent("live:ask",{detail:{g}}));
    schedule();
  });
  document.addEventListener("live:here",()=>{if(key.disabled)ready();});
  document.addEventListener("live:disconnect",ready);
  window.addEventListener("offline",ready);
  window.addEventListener("pagehide",stop);
}
const stalled=document.querySelector(".cpu-jump");
if(stalled)jumper(stalled);

// The room can announce the first pellet back to the submitting tab while
// its POST is in flight. WebKit cancels a new import on the redirect. Let
// the destination draw its own snapshot. If we stay, use the latest event
// with its original time, including after a return from the page cache.
let dropTimer=0, pendingIce, iceWarning=0;
function finishDrop(){
  clearTimeout(dropTimer);
  dropTimer=0;
  const update=pendingIce;
  pendingIce=null;
  update?.();
}
window.addEventListener("submit",event=>{
  const form=event.target;
  if(event.defaultPrevented || !form.matches('form[method="post" i][action="/fog"]') ||
     (form.target && form.target!=="_self") || document.querySelector('script[src^="/static/fog/fog.js?"]'))return;
  clearTimeout(dropTimer);
  dropTimer=setTimeout(finishDrop,1500);
});
window.addEventListener("pageshow",event=>{if(event.persisted)finishDrop()});
// A slow POST can outlast the wait above. WebKit can reject its import
// shortly before pagehide, while the outgoing page is still visible.
window.addEventListener("pagehide",()=>{
  clearTimeout(dropTimer);
  clearTimeout(iceWarning);
});

// An ice message replaces the entire pot. Keep the time it arrived, including
// on the first, dry load while the browser fetches the versioned fog module.
let snowfall=0;
document.addEventListener("live:ice",({detail})=>{
  const list=detail?.ages;
  if(!Array.isArray(list)||!list.length||list.length>64)return;
  const ages=Array.from(list);
  if(!ages.every(a=>Number.isSafeInteger(a)&&a>=0&&a<1200000))return;
  const at=Date.now(), id=++snowfall;
  const v=document.querySelector("script[data-mist]")?.dataset.mist;
  const src=document.querySelector('script[src^="/static/fog/fog.js?"]')?.src
    || "/static/fog/fog.js?v="+encodeURIComponent(v||"dev");
  const update=async()=>{
    let module;
    try{module=await import(src);}
    catch(e){
      if(id!==snowfall)return;
      iceWarning=setTimeout(()=>{
        if(id===snowfall)console.warn("Couldn’t update the ice",e);
      },750);
      return;
    }
    if(id!==snowfall)return;
    try{module.receiveIce(ages,at);}
    catch(e){console.warn("Couldn’t update the ice",e);}
  };
  if(dropTimer)pendingIce=update;
  else update();
});

// The history belongs to /fog even when the pot is dry. A first pellet can
// arrive before the chart has loaded, or before the list even exists.
if(document.getElementById("spells") || (location.pathname==="/fog" &&
    [...document.querySelectorAll("main h2")].some(h=>h.textContent==="Cold spells"))){
  const chart=import(new URL("spells.js"+new URL(import.meta.url).search,import.meta.url))
    .catch(()=>null); // Leave the numbered list alone if the drawing is unavailable.
  document.addEventListener("live:ice",()=>chart.then(m=>m?.onIce()));
}

// Copy only the command, without the expectation, prompt or visual wraps.
for(const code of document.querySelectorAll(".checks .slip pre>code")){
  const button=document.createElement("button");
  button.type="button";
  button.className="copy-command";
  button.setAttribute("aria-live","polite");
  const reset=()=>{button.textContent="Copy command";};
  reset();
  let timer;
  button.addEventListener("click",async()=>{
    try{
      await navigator.clipboard.writeText(code.textContent);
      button.textContent="Copied";
    }catch{
      // A reader can still use the browser's Copy action without permission.
      const selection=window.getSelection();
      if(!selection)return;
      selection.selectAllChildren(code);
      button.textContent="Selected";
    }
    clearTimeout(timer);
    timer=setTimeout(reset,2200);
  });
  code.parentElement.after(button);
}

// Keep a visit in progress when opening the photo. The plain link works on its own.
const portrait = document.querySelector(".greeting .portrait");
if (portrait && typeof HTMLDialogElement !== "undefined" && HTMLDialogElement.prototype.showModal) {
  portrait.setAttribute("aria-haspopup","dialog");
  portrait.addEventListener("click",event=>{
    if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const view=document.createElement("dialog"), close=document.createElement("button"), photo=new Image(960,1280);
    view.id="portrait-view";
    view.setAttribute("aria-label","Larger photo");
    close.type="button";
    close.setAttribute("aria-label","Close photo");
    close.textContent="×";
    photo.alt="Two people smiling together at dusk, with glowing lanterns and a pagoda behind them.";
    photo.src=portrait.href;
    view.append(close,photo);
    document.body.append(view);
    view.addEventListener("click",e=>{if(e.target!==photo)view.close()});
    view.addEventListener("close",()=>view.remove(),{once:true});
    view.showModal();
    event.preventDefault();
  });
}
