// Low water. A buoy in the margin marks the depth of the cold air.
// Its lantern is wired to the bit at the top of the page.
const layer = document.querySelector(".fog[data-ages]");
const clamp = (x, hi = 1) => Math.max(0, Math.min(hi, x));
const ease = x => (x = clamp(x), x * x * (3 - 2 * x));
const life = 1200000;
const began = Date.now();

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

function start(host) {
  const ages = host.dataset.ages.split(",").filter(Boolean).map(Number).filter(a => a>=0 && a<life);
  if (!ages.length) { host.remove(); return; }
  const until = life - Math.min(...ages), oldest = Math.max(...ages);
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const green = document.documentElement.classList.contains("y2k");
  const speed = clamp(parseFloat(getComputedStyle(document.body).getPropertyValue("--clock")) || 1,3);
  const source = document.querySelector(".fog-line");
  const lamp = document.querySelector(".lamp-line .lamp, .latch .lamp");
  const lit = lamp && lamp.classList.contains("on");
  const nozzle = document.querySelector(".cpu-fan");
  const sea = document.createElement("canvas"), paint = sea.getContext("2d");
  // Keep the instrument sharp, independent of the resolution of the vapour.
  const mark = document.createElement("canvas"), pen = mark.getContext("2d");
  const words=source && source.querySelector("span");
  // Advance only the pellet ages in this response. No polling or visitor tracking.
  function report() {
    const now=Math.max(0,Date.now()-began), active=ages.filter(a=>now+a<life);
    const mass=active.reduce((m,a)=>m+10*Math.pow(1-(now+a)/life,3),0);
    const grams=mass<.05?"less than 0.1":mass.toFixed(mass<10?1:0);
    const n=active.length, mins=Math.ceil((until-now)/60000);
    if(words) words.textContent=n ? "There "+(grams==="1.0"||mass<.05?"is ":"are ")+grams+" g of dry ice in this site, in "+n+" pellet"+(n===1?"":"s")+". The fog will be gone in about "+(mins===1?"a minute":mins+" minutes")+"." : "There is no dry ice in this site right now.";
    if (source && n<64 && !source.querySelector('[type="submit"]')) {
      const add=document.createElement("button");
      add.type="submit";add.textContent="Drop a pellet in";source.insertBefore(add,words.nextSibling);
    }
    if(n && source) setTimeout(report,Math.max(1,Math.min(15000,until-now)));
  }
  report();
  if (!paint || !pen) { setTimeout(()=>host.remove(),until);return; }
  const noise = weather();
  let w,h,cw,ch,picture,dew,sim,origin,buoyX,margin,small;
  let elapsed=0, seaAge=oldest/1000, t=0, prev=0, debt=0;
  let px=-1000,py=-1000,wake=0,gust=0,down=false,paused=false,dirty=true;
  let anchor=0,raf=0,alarm=0,closed=false,ready=false;
  let soap=null, soapLoading=false, lastDelta=0, lastRock=0, lastBuoyH=0;
  const hold = document.createElement("button");
  hold.type="button"; hold.className="mist-hold"; hold.textContent="Pause fog";
  const soapBtn = document.createElement("button");
  soapBtn.type="button"; soapBtn.className="mist-hold"; soapBtn.textContent="Add soap";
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
    clearTimeout(alarm); cancelAnimationFrame(raf);
    for (const unsub of cleanups) unsub();
    if (soap) { soap.destroy(); soap=null; }
    soapBtn.remove(); hold.remove(); sea.remove(); mark.remove(); host.classList.remove("live");
    if (remove) host.remove();
  }
  function surfaceY(xPx) {
    if (!dew || !cw || !ch) return null;
    const c0 = Math.max(0, Math.min(cw - 1, Math.floor(xPx / w * cw)));
    let sum = 0, hits = 0;
    for (let dc = -1; dc <= 1; dc++) {
      const col = Math.max(0, Math.min(cw - 1, c0 + dc));
      if (dew[(ch - 1) * cw + col] < 0.22) continue;
      let top = ch - 1, skips = 0;
      for (let j = ch - 2; j >= 0; j--) {
        if (dew[j * cw + col] >= 0.24) { top = j; skips = 0; }
        else if (++skips > 1) break;
      }
      const dTop = dew[top * cw + col];
      const dAbove = top > 0 ? dew[(top - 1) * cw + col] : 0;
      const frac = dTop > dAbove ? clamp((dTop - 0.24) / (dTop - dAbove)) : 0;
      sum += ((top - frac + 0.5) / ch) * h;
      hits++;
    }
    return hits ? sum / hits : null;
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
    }).catch(() => { soapLoading = false; });
  }
  function fit() {
    // The fixed host, not screen.height, tracks Safari's collapsible toolbars.
    const r=host.getBoundingClientRect();
    const x=Math.max(1,Math.round(r.width)),y=Math.max(1,Math.round(r.height));
    if (w===x && h===y) return;
    w=x; h=y;
    const k=Math.min(.56,Math.sqrt(131072/(w*h)),1024/Math.max(w,h));
    cw=sea.width=Math.max(1,Math.round(w*k));
    ch=sea.height=Math.max(1,Math.round(h*k));
    picture=paint.createImageData(cw,ch);
    dew=new Float32Array(cw*ch);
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
    buoyX=w-(small?9:Math.min(margin*.52,Math.max(68,w*.125)));
    const r=source && source.getBoundingClientRect();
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

  // An enamel channel marker, painted between falling wisps and the foreground.
  function beacon(height,rock,alpha) {
    const size=small ? .48 : 1;
    pen.clearRect(0,0,192,132);
    const dx=w-buoyX;
    mark.style.right=(dx-96)+"px";
    mark.style.bottom=(height-28)+"px";
    pen.save(); pen.translate(96,104);pen.scale(size,size);
    pen.globalAlpha=alpha;
    const ink=green?"#8cf3a0":dark.matches?"#d0e8df":"#315053";
    const red=green?"#beff41":dark.matches?"#ff915e":"#c44319";
    pen.strokeStyle=ink;pen.lineWidth=1.2;
    for(let i=0;i<3;i++){
      pen.globalAlpha=alpha*(.52-.13*i);
      pen.beginPath();pen.ellipse(0,2+i*3,15+i*7+2*rock,1.4+i*.42,0,0,2*Math.PI);pen.stroke();
    }
    pen.globalAlpha=alpha;
    pen.rotate(rock*.105);
    const path=(d,fill)=>{ const p=new Path2D(d); if(fill){pen.fillStyle=fill;pen.fill(p);} pen.stroke(p); };
    path("M-7 -12 L-3 -37 H3 L7 -12 M-6 -16 L4 -27 H-4 L6 -16 M-6 -33 H6 M-7 -12 H7");
    path("M-15 -9 L-9 -13 H9 L15 -9 L10 0 H-10Z",red);
    pen.fillStyle="#fff6d8";pen.fillRect(-12,-7,24,2.4);
    path("M-4 -37 V-42 Q0 -47 4 -42 V-37Z",lit?"#ffe998":red);
    if (lit) {
      const halo=pen.createRadialGradient(0,-41,1,0,-41,32);
      halo.addColorStop(0,"rgba(255,235,147,1)");halo.addColorStop(.24,"rgba(255,166,58,.62)");halo.addColorStop(1,"rgba(255,156,68,0)");
      pen.fillStyle=halo;pen.fillRect(-34,-75,68,68);
    }
    pen.restore();
  }

  function draw(amount,depth,fade) {
    const rgba=picture.data,night=dark.matches||green;
    const unit=Math.min(1.25,Math.max(.55,Math.min(w,h)/700));
    const xstep=w/cw/unit,ystep=h/ch/unit;
    const top=origin?origin[2]:1;
    const tilt=t*9;
    const base=depth/h;
    let first=Math.floor(ch*Math.min(top,Math.max(0,1-base*2.55)));
    if(first>0) { dew.fill(0,0,first*cw); rgba.fill(0,0,first*cw*4); }
    // Warp the altitude as well as the density. Two wind directions and three
    // different scales give a cut bank, rolling hollows and fine, torn edges.
    for(let j=first;j<ch;j++){
      const v=j/ch,alt=(1-v)*h/depth;
      const y=j*ystep, reach=(v-top)*h/unit;
      const falling=origin && reach>=0;
      const left=falling?origin[0]*w/unit:0,right=falling?origin[1]*w/unit:0;
      const radius=10+Math.min(66,Math.max(0,reach)*.18);
      for(let i=0;i<cw;i++){
        const id=j*cw+i,x=i*xstep,u=i/cw;
        if(alt>2.55 && (!falling || Math.min(Math.abs(x-left),Math.abs(x-right))>radius*2.7) && !sim){
          dew[id]=0;continue;
        }
        const bank=noise(x*.24-tilt,y*.55+t*2);
        const eddy=noise(x*.51+bank*23+t*6,y*.78-t*3);
        const silk=noise(x*1.21+eddy*24-tilt,y*1.64+bank*33+t*4);
        const lift=bank*.65+eddy*.35+silk*.16;
        let f=ease((1.32-alt+lift*1.48)*1.05)*(.78+eddy*.3+silk*.27);
        if (falling) {
          const track=noise(x*.62+bank*16,y*.66-t*20);
          const xw=x+radius*(track*.56+eddy*.6);
          const d=Math.min(Math.abs(xw-left),Math.abs(xw-right))/radius;
          if (d<1.9) f+=ease(1.4-d+track*.6)*(.63+track*.55+silk*.34)*ease((reach+8)/18)*(.76+.24*amount);
        }
        // In the middle of the page, density on shelves comes from Rust.
        // A soft knee maps a thin stream and a nearly full cell into the same range.
        if(sim){
          const a=sim.at(u+eddy*.014,v+clamp(v-top)*lift*.10);
          f+=ease(alt*.94)*.48*(a/(a+.055))*(.79+.32*silk+.22*bank);
        }
        if(wake>.01){
          const xx=(u*w-px)/(unit*92),yy=(v*h-py)/(unit*73);
          f*=1-wake*ease(1-xx*xx-yy*yy);
        }
        if(gust>.02) f*=1-gust*ease((u-.3)*1.6);
        dew[id]=Math.max(0,f);
      }
    }
    const shade=green?[12,88,45]:night?[36,63,81]:[50,95,123];
    const light=green?[121,254,162]:night?[173,207,212]:[219,236,232];
    const xMargin=Math.max(30,margin);
    const gain=(.68+amount*.28)*fade;
    for(let j=first;j<ch;j++)for(let i=0;i<cw;i++){
      const k=j*cw+i,ix=k*4,d=dew[k];
      if(d<.002){rgba[ix+3]=0;continue;}
      const above=dew[k-3*cw]||0;
      const shine=clamp(.70-.51*d+1.38*(d-above)+.16*(d-(dew[k-1]||0)));
      const edge=ease((xMargin-Math.min(i,cw-1-i)*w/cw+28)/62);
      const alpha=clamp(d*gain)*(night ? .34+edge*.55 : .39+edge*.51);
      for(let m=0;m<3;m++)rgba[ix+m]=shade[m]+(light[m]-shade[m])*shine;
      rgba[ix+3]=255*alpha;
    }
    paint.putImageData(picture,0,0);
    const bob=noise(buoyX/unit*.24-tilt,(h-depth)/unit*.55+2*t);
    // Average a small patch under the keel so the buoy rides the actual bank.
    const col=Math.min(cw-1,Math.floor(buoyX/w*cw));
    let column=0;
    for(let j=ch-1;j>=Math.max(0,ch-1.5*depth/ystep/unit);j--){
      column+=clamp(dew[j*cw+col]*1.38)*h/ch;
    }
    const next=Math.max(11,.7*column+.09*depth);
    anchor=anchor ? .88*anchor+.12*next : next;
    lastBuoyH=anchor+Math.sin(t*1.43)*2;
    lastRock=Math.sin(t*1.5)+bob+gust*2;
    beacon(lastBuoyH,lastRock,fade);
    if (soap) {
      const size=small ? .48 : 1, theta=lastRock*.105;
      soap.updateAndDraw({
        w,h,t,delta:lastDelta,amount,depth,fade,small,green,dark:dark.matches,
        still:reduce.matches||paused,px,py,wake,down,gust,surfaceY,
        buoy:{
          x:buoyX+Math.sin(theta)*41*size,
          y:(h-lastBuoyH)-Math.cos(theta)*41*size,
          lit:!!lit,rock:lastRock,
        },
      });
    }
  }
  function frame(now) {
    raf=0;
    if (closed) return;
    elapsed=Math.max(0,Date.now()-began);
    if (elapsed>=until) {finish(true);return;}
    const still=reduce.matches||paused;
    if (document.hidden) return;
    try {
      if (dirty) layout();
      const dt=prev?clamp((now-prev)/1000,.10):0;
      if (!still && ready && dt<.039){raf=requestAnimationFrame(frame);return;}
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
      const depth=(.066+amount*.205)*Math.min(h,1100)*(.41+.59*ease(seaAge/4));
      if (!down) wake*=Math.exp(-delta*1.4);
      gust*=Math.exp(-delta*.8);
      if(sim) {
        debt=Math.min(4,debt+delta*30);
        while(debt>=1){step(rate);debt--;}
      }
      draw(amount,Math.max(1,depth),fade);
      if(!ready){
        host.appendChild(sea);host.appendChild(mark);host.classList.add("live");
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
      setTimeout(()=>host.remove(),Math.max(0,until-elapsed));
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
  listen(window,"pointermove",move);
  listen(window,"pointerdown",e=>{down=true;move(e);});
  for(const e of ["pointerup","pointercancel","blur"])listen(window,e,up);
  if (typeof ResizeObserver!=="undefined" && source) {
    const observer=new ResizeObserver(resize);
    observer.observe(source);
    cleanups.push(()=>observer.disconnect());
  }
  listen(window,"resize",resize);
  listen(window,"scroll",()=>{dirty=true;});
  listen(window.visualViewport,"resize",resize);
  listen(window,"pageshow",resize);
  listen(document,"visibilitychange",()=>{prev=0;request();});
  listen(soapBtn,"click",addSoap);
  listen(hold,"click",()=>{paused=!paused;hold.textContent=paused?"Resume fog":"Pause fog";prev=0;request();});
  listen(nozzle,"pointerenter",fan);listen(nozzle,"pointerdown",fan);
  listen(dark,"change",request);listen(reduce,"change",()=>{prev=0;request();});
  alarm=setTimeout(()=>finish(true),Math.max(0,until-(Date.now()-began)));
  host.dataset.engine="canvas";
  frame(performance.now());
  if(!closed && !reduce.matches) engine().then(s=>{
    if (!s || closed) return;
    sim=s;layout();
    s.g.fog_prime(Math.min(10,Math.pow(ages.length,.45)*2.1)*ease(seaAge/8));
    host.dataset.engine="wasm";
    request();
  }).catch(()=>{sim=null;host.dataset.engine="canvas";});
}

if (layer) {
  try { start(layer); } catch(e) { console.warn("Still weather",e); }
}
