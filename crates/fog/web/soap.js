// Soap domes on the dry-ice density boundary.
// Loaded lazily by fog.js only when soap is added (button, data-soap, or ?soap=1).
// Each dome rides the rolling fog surface, mirrors the buoy's lantern upside down,
// dumps a sinking puff of cold CO2 when it bursts, and leaves its inverted
// reflection hanging in the air for a brief moment after the film snaps.

const clamp = (x, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x));
const ease = x => (x = clamp(x), x * x * (3 - 2 * x));

const SOAP_LIFE_MS = 90000;
const MAX_DROPS = 3;
const AFTERIMAGE_MS = 420;
const PUFF_MS = 560;
const SNAP_MS = 190;

// Reflect a small studio in a sphere. Window coordinates are ray/plane
// intersections so the straight bars turn back on themselves near the limb.
// A second pass through the back wall picks up an inverted, softer window.
// This is a local, reusable material. No screen capture or environment fetch.
const SIDE = 192;
function windowLight(x, y, z) {
  const facing = -.06*z - .54*x + .84*y;
  if (facing <= .25) return 0;
  const u = (.84*x+.54*y)/facing, v = (-.032*x+.05*y+.998*z)/facing;
  const edge = Math.min(.68-Math.abs(u),.255-Math.abs(v));
  if (edge < -.2) return 0;
  const bars = Math.min(Math.abs(u+.18)-.023, Math.abs(u-.30)-.019, Math.abs(v-.13)-.012);
  return ease(.5+edge*2.45)*.16 + ease(.5+edge*39)*(.11+.89*ease(.5+bars*44))*(1.9+v);
}

// Precompute reflection and film path. Four drainage fields share one
// geometry. The film gets thinner at the crown as each dome grows.
function makeSurface(noise, kind) {
  const tile = document.createElement("canvas");
  tile.width = tile.height = SIDE;
  const pen = tile.getContext("2d");
  if (!pen) return null;
  const img = pen.createImageData(SIDE,SIDE);
  const slope = new Float32Array(SIDE*SIDE);
  const clear = new Float32Array(slope.length), tint = new Float32Array(slope.length);
  const path = new Float32Array(slope.length);
  let seed = 3491+kind;
  for (let j=0; j<SIDE; j++) for (let i=0; i<SIDE; i++) {
    const k=j*SIDE+i, x=(2*i+1)/SIDE-1, y=1-(2*j+1)/SIDE;
    const r2=x*x+y*y;
    if (r2>=1) continue;
    const z=Math.sqrt(1-r2);
    const u=2*x*z, v=2*y*z, w=1-2*r2;
    const rim=Math.pow(1-z,4);
    const back=windowLight(-u,-v,w);
    const shift=(kind-1.5)*.11;
    const sky=ease((v+.015)*6)*(.34+.25*halfLight(w));
    const strip=ease((u-.28)*5)*ease((v+.15)*4)*
      (ease((.09-Math.abs(w+.27*u))*32)*1.23+ease((.035-Math.abs(w+.45*u))*44)*.7);
    // Bright window, narrower strip on the right and a low table reflection.
    const key=windowLight(u,v+w*shift,w-shift*v);
    const edge=ease((.031-Math.abs(v+.09+.04*u))*27);
    const spark=ease((.043-Math.hypot(x+.71,y-.625))*28);
    const spec=key*(.72-.10*kind)+strip*(.64-.17*kind)+back*(.052+.022*kind)+edge*(.068+.31*rim)+spark*2.1;

    // The film drains in streaks which fold around cells of rising air.
    const a=noise(x*78+71*kind,y*91+34*kind);
    const b=noise(y*168+a*38,x*103+kind*52+a*19);
    const c=noise(x*190-b*30,y*320+a*65+b*52);
    const eddy=.28*a+.12*b+.05*c;
    const swirls=eddy*(1.8-.8*z);
    const thickness=229+kind*67+185*(1-y)+137*r2+swirls*443;
    // nm of round trip, Snell's law for a film with index 1.333.
    slope[k]=2*Math.sqrt(1.777-r2);
    path[k]=thickness*slope[k];
    seed=(Math.imul(seed,1664525)+1013904223)>>>0;
    const grain=seed/4294967296-.5;
    const mist=ease(.75-y*.86+eddy*1.49)*(.77+.23*kind/4);
    const fill=.46+.35*z-.33*x+.29*y+eddy*.77+grain*.024;
    const core=(.042+mist*fill)*(.23+z*.92);
    const fresnel=.18+.82*rim;
    clear[k]=core + .88*spec + .19*sky+.35*rim +.43*halfLight((z-.14)*-11);
    tint[k]=(.058+sky*.72+.62*rim+.22*spec+.041*mist)*(1+fresnel*1.34);
    const opacity=(.38+fresnel*.47+mist*.46+spec*.94+edge*.09)*ease(z*16);
    // No circular cut line through the ground mist.
    img.data[k*4+3]=255*clamp(opacity)*ease((y+.86+eddy*.18)*3.15);
  }
  let previous=-1;
  return (drain,green,night)=>{
    const phase=Math.round(drain*32);
    const id=phase*4+(night?1:0)+(green?2:0);
    if(id===previous)return tile;
    previous=id;
    for(let k=0;k<clear.length;k++){
      const at=4*k;
      if(img.data[at+3]===0)continue;
      const nm=Math.max(0,Math.min(4095,(path[k]-slope[k]*phase*3)|0))*3;
      const lum=clear[k], film=tint[k], skylight=night?0:5;
      const R=lum*221+film*colors[nm]+skylight;
      const G=lum*238+film*colors[nm+1]+skylight;
      const B=lum*255+film*colors[nm+2]+skylight;
      img.data[at]=green?R*.55:R;
      img.data[at+1]=green?G*1.18:G;
      img.data[at+2]=green?B*.63:B;
    }
    pen.putImageData(img,0,0);
    return tile;
  };
}

function halfLight(x) {return ease(.5+.5*x);}
// Finite-band RGB approximation of interference with one phase reversal.
const colors=new Float32Array(4096*3);
for(let nm=0;nm<4096;nm++) {
  for (let band=0;band<3;band++) {
    const lambda=band===0?640:band===1?534:452;
    const phi=Math.PI*2*nm/lambda;
    colors[3*nm+band]=101-71*Math.cos(phi)-10*Math.cos(phi*.92)-10*Math.cos(phi*1.08);
  }
}

export function createSoap(host, opts = {}) {
  const onState = typeof opts.onState === "function" ? opts.onState : () => {};
  const emitPuff = typeof opts.emitPuff === "function" ? opts.emitPuff : () => {};
  const canvas = opts.canvas || (typeof document !== "undefined" ? document.createElement("canvas") : null);
  const ctx = canvas && canvas.getContext ? canvas.getContext("2d") : null;

  let drops = [];
  let domes = [];
  let pops = [];
  let seed = 41827;
  let w = 0, h = 0, bandH = 0, dpr = 1;
  let spawnAcc = 0;
  let mounted = false;
  let destroyed = false;
  let seeded = false;
  let stillFrame = null;
  let lastCount = -1;
  let expiry = 0;

  // A still page has no next frame to retire a dose. One deadline, no polling.
  function scheduleExpiry(now) {
    if (typeof window === "undefined") return;
    clearTimeout(expiry);
    if (!drops.length || destroyed) return;
    expiry = setTimeout(() => {
      if (destroyed) return;
      const at = Date.now();
      if (pruneDrops(at)) scheduleExpiry(at);
      else clearFilm();
    }, Math.max(1, drops[0] + SOAP_LIFE_MS - now));
  }

  function clearFilm() {
    domes = [];
    pops = [];
    spawnAcc = 0;
    seeded = false;
    stillFrame = null;
    if (ctx) ctx.clearRect(0, 0, w, bandH);
  }

  function rand() {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  }

  function pruneDrops(now) {
    drops = drops.filter(t0 => now - t0 < SOAP_LIFE_MS);
    if (drops.length !== lastCount) {
      lastCount = drops.length;
      onState(drops.length, MAX_DROPS);
    }
    return drops.length;
  }

  function strength(now) {
    pruneDrops(now);
    let s = 0;
    for (const t0 of drops) {
      const u = clamp(1 - (now - t0) / SOAP_LIFE_MS);
      s += Math.pow(u, 0.7);
    }
    return clamp(s / 1.65);
  }

  function fit(vw, vh) {
    if (!canvas || !ctx) { w = vw; h = vh; bandH = Math.min(vh, Math.max(240, Math.round(vh * 0.48))); return; }
    const nextBand = Math.min(vh, Math.max(240, Math.round(vh * 0.48)));
    const nextDpr = Math.min(typeof devicePixelRatio === "number" ? devicePixelRatio : 1, 2, 2048/vw, 2048/nextBand);
    if (w === vw && h === vh && bandH === nextBand && dpr === nextDpr) return;
    w = vw;
    h = vh;
    bandH = nextBand;
    dpr = nextDpr;
    canvas.width = Math.max(1, Math.round(w * dpr));
    canvas.height = Math.max(1, Math.round(bandH * dpr));
    canvas.style.top = "auto";
    canvas.style.bottom = "0";
    canvas.style.left = "0";
    canvas.style.width = "100%";
    canvas.style.height = bandH + "px";
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  function ensureMounted() {
    if (mounted || destroyed || !host || !canvas) return;
    host.appendChild(canvas);
    mounted = true;
  }

  const surfaces = [];
  let serial=0;
  function spawnDome(st, mature=false) {
    const side = st.margin ?? 180;
    const narrow = side<96;
    const limit = Math.min(st.h*.102, narrow ? Math.min(41,st.w*.106) : Math.min(79,side*.31));
    const big = (!domes.some(d=>d.rMax>limit*.72 && d.x<Math.max(side,st.w*.16)) || serial%5===0);
    const goal = limit*(big ? .90+.1*rand() : .22+.53*rand());
    const pad = Math.max(goal,11)+2;
    if(2*pad>=st.w || limit<9) return false;
    for(let tries=0; tries<20; tries++) {
      // Leave the brightest groups in the clear gutters. On narrow screens
      // the edge may cut a large dome, as in a close-up photograph.
      let x = pad+rand()*(st.w-2*pad);
      if (tries<12) {
        const reach = narrow ? Math.max(38,st.w*.23) : side-9;
        x = pad + rand()*Math.max(1,reach-2*pad);
        if(narrow) x*=.89;
        if ((!big || tries>2) && (serial+Math.floor(tries/3))%2) x=st.w-x;
      }
      if (Math.abs(x-st.buoy.x)<goal+(narrow?13:21)) continue;
      const sy=st.surfaceY(x);
      if (sy==null) continue;
      const rMax=Math.min(goal,(sy-st.h+bandH-2)/1.58);
      if(rMax<9 || domes.some(d=>Math.abs(d.x-x)<(d.rMax+rMax)*.93)) continue;
      const r=mature ? rMax*(.64+rand()*.17) : 5+rand()*2;
      domes.push({
        x,y:sy,r,rMax,vx:0,kind:serial++%4, side:rand()>.5?1:-1,
        growRate: .067+.061*rand()+.116*(1-rMax/limit),
        flat:.87+.11*rand(), wobble:rand()*Math.PI*2,
        tilt:0,dryTime:0
      });
      return true;
    }
    return false;
  }

  function burst(dome, st, now, cause) {
    const bx = dome.x;
    const by = dome.y;
    const r = dome.r;
    const flat = dome.flat;
    const refl = reflectionGeom(bx, by, r, flat, st);
    const droplets = [];
    const n = 11 + Math.floor(rand() * 14);
    for (let i = 0; i < n; i++) {
      const a = Math.PI * (.88+rand()*1.19);
      droplets.push({
        a,
        speed: 8 + rand() * 57,
        radial: .47 + rand()*.53,
        len: 0.09 + rand() * .23,
      });
    }
    pops.push({
      x: bx,
      y: by,
      r,
      flat,
      at: now,
      lit: st.buoy.lit,
      refl,
      droplets,
      cause,
      driftX: (rand() - 0.5) * 14,
    });
    // Dump the dome's trapped cold CO2 back onto the surface.
    emitPuff(bx / Math.max(1, st.w), by / Math.max(1, st.h), clamp(r / 34, 0.15, 0.9));
    if (typeof document !== "undefined") document.dispatchEvent(new CustomEvent("soap:pop", {detail:{r,cause}}));
  }

  function reflectionGeom(cx, cy, r, flat, st) {
    const dxNorm = clamp((st.buoy.x - cx) / Math.max(120, st.w * 0.58), -0.48, 0.48);
    const dist = Math.hypot(st.buoy.x - cx, st.buoy.y - cy);
    const vis = clamp(1 / (1 + Math.pow(dist / Math.max(180, st.w * 0.46), 1.45)), 0.16, 1);
    const rx = cx + dxNorm * r * 0.44;
    const ry = cy - r * flat * (0.50 + 0.08 * (1 - Math.abs(dxNorm)));
    const scale = clamp(r / 48, 0.20, 1.18) * (st.small ? 0.78 : 1);
    return { x: rx, y: ry, scale, vis, rock: st.buoy.rock };
  }

  function drawInvertedLantern(c, geom, lit, alpha, green, dark) {
    if (alpha <= 0.01) return;
    const s = geom.scale;
    const ly = geom.y - (h - bandH);
    c.save();
    c.translate(geom.x, ly);
    // Upside down inside the curved soap wall, gently following the buoy's rock.
    c.rotate(-geom.rock * 0.105);
    c.scale(s, -s);
    c.globalAlpha = alpha * geom.vis;

    if (lit) {
      const halo = c.createRadialGradient(0, -4, 0.6, 0, -4, 15);
      if (green) {
        halo.addColorStop(0, "rgba(232,255,150,0.95)");
        halo.addColorStop(0.32, "rgba(130,255,150,0.52)");
        halo.addColorStop(1, "rgba(90,220,120,0)");
      } else {
        halo.addColorStop(0, "rgba(255,244,178,0.98)");
        halo.addColorStop(0.32, "rgba(255,168,62,0.56)");
        halo.addColorStop(1, "rgba(255,150,60,0)");
      }
      c.fillStyle = halo;
      c.beginPath();
      c.arc(0, -4, 15, 0, Math.PI * 2);
      c.fill();
    }

    // Tiny inverted silhouette of the buoy tower cage and lantern cap.
    const ink = green ? "rgba(165,255,180,0.68)" : dark ? "rgba(218,238,232,0.55)" : "rgba(49,80,83,0.48)";
    const cap = lit
      ? (green ? "#e6ff7a" : "#ffe998")
      : (green ? "#7de88a" : dark ? "#ff915e" : "#c44319");

    c.strokeStyle = ink;
    c.lineWidth = 0.85;
    c.beginPath();
    c.moveTo(-3.2, 6);
    c.lineTo(-1.5, -1.5);
    c.lineTo(1.5, -1.5);
    c.lineTo(3.2, 6);
    c.moveTo(-2.4, 3);
    c.lineTo(2.4, 3);
    c.stroke();

    c.fillStyle = cap;
    c.beginPath();
    c.moveTo(-2.2, -1.5);
    c.lineTo(-2.2, -4.4);
    c.quadraticCurveTo(0, -7.2, 2.2, -4.4);
    c.lineTo(2.2, -1.5);
    c.closePath();
    c.fill();

    if (lit) {
      c.fillStyle = "#fffbe4";
      c.beginPath();
      c.arc(0, -4.1, 1.35, 0, Math.PI * 2);
      c.fill();
    }
    c.restore();
  }

  function drawDome(c,d,st,fade) {
    const r=d.r, x=d.x, y=d.y-(h-bandH);
    const phase=d.wobble+st.t*1.62, amount=r/d.rMax;
    const motion=Math.sin(phase)*.016;
    const ry=r*(d.flat+motion), rx=r*(1-motion);
    const base=y+.14*ry;
    const center=base-ry*.65;
    const gutter=ease(((st.margin??30)+8-Math.min(x,w-x))/Math.max(10,rx*.91));
    // The narrow form has a clear space to the left of its buttons.
    // Attenuate highlights behind the type as the page scrolls.
    const near=(st.tray||0)-d.y;
    const open=w<=840 ? ease((w*.34-x)/55)*ease((near+68)/65)*ease((145-near)/74) : 0;
    const alpha=fade*ease(r/11)*(.16+.84*Math.max(gutter,open));
    if(alpha<=.001)return;
    if (surfaces[d.kind]===undefined) {
      try {
        surfaces[d.kind]=typeof document==="undefined" || !st.noise ? null : makeSurface(st.noise,d.kind);
      } catch { surfaces[d.kind]=null; }
    }
    const texture=surfaces[d.kind]?.(amount,st.green,st.dark);
    c.save();
    c.globalAlpha=alpha;
    const ground=c.createRadialGradient(x,base,0,x,base,rx*1.45);
    ground.addColorStop(0,st.green?"#031506ba":"#031323ab");
    ground.addColorStop(.72,"#162c4129");ground.addColorStop(1,"#162c4100");
    c.save();c.translate(x,base);c.scale(1,.30);c.translate(-x,-base);
    c.fillStyle=ground;
    c.beginPath();c.ellipse(x,base,rx*1.45,rx*1.45,0,0,Math.PI*2);c.fill();c.restore();
    c.save();c.translate(x,center);
    c.rotate(d.tilt*.077+(x/w-.5)*.32+Math.sin(phase*.57)*.024);
    if(texture){
      c.drawImage(texture,-rx,-ry,rx*2,ry*2);
    }else{
      const gloss=c.createRadialGradient(-rx*.4,-ry*.56,0,0,0,r);
      gloss.addColorStop(0,"#fffffff0");gloss.addColorStop(.23,"#c7e4ed70");
      gloss.addColorStop(.9,"#698aa988");gloss.addColorStop(1,"#d4f5faee");
      c.fillStyle=gloss;c.beginPath();c.ellipse(0,0,rx,ry,0,0,Math.PI*2);c.fill();
    }
    c.restore();
    // Small satellite films wedge against the contact line in the foam.
    if(texture && r>15 && d.kind!==1) {
      const side=d.side;
      const a=rx*(.17+.087*Math.sin(d.wobble));
      c.drawImage(texture,x+side*rx*.87-a,base-a*1.65,2*a,1.88*a);
      c.drawImage(texture,x+side*(rx*.87+a*1.43)-a*.51,base-a*.78,a*1.02,a*.94);
      if (d.kind!==0)c.drawImage(texture,x-side*rx*.80-a*.46,base-a*.51,.92*a,.86*a);
    }
    c.restore();
    drawInvertedLantern(c,reflectionGeom(x,d.y,r,d.flat,st),st.buoy.lit,
      alpha*(st.buoy.lit?.96:.51),st.green,st.dark);
  }

  function drawPop(c, p, st, now) {
    const age = now - p.at;
    const ly = p.y - (h - bandH);
    const ry = p.r * p.flat;

    // A retracting film becomes droplets. Their momentum carries them
    // past the old surface before gravity pulls them back through the cloud.
    if (age<SNAP_MS) {
      const u=age/SNAP_MS;
      c.save(); c.globalAlpha=(1-u*u)*st.fade;
      for(const d of p.droplets) {
        const x=p.x+Math.cos(d.a)*(d.radial*p.r+u*d.speed);
        const y=ly-.52*ry+Math.sin(d.a)*(d.radial*ry+u*d.speed)+u*u*31;
        c.fillStyle=st.green?"#bdffba":"#eefbff";
        c.beginPath();c.ellipse(x,y,d.len*2.6,d.len*(3.1+u*3),d.a,0,Math.PI*2);c.fill();
      }
      c.restore();
    }
    // Cold mist hangs where the crown was, then spills sideways and sinks.
    if (age<PUFF_MS) {
      const u=age/PUFF_MS, rx=Math.max(3,p.r*(.62+u*.52));
      c.save();c.globalAlpha=(1-u)*st.fade*.53;
      for(let i=0;i<7;i++) {
        const a=i*2.4;
        const x=p.x+Math.cos(a)*rx*(.37+u*.6)+p.driftX*u;
        const y=ly-ry*.61+Math.sin(a)*ry*.48+u*u*(ry*.82+15);
        const g=c.createRadialGradient(x,y,0,x,y,rx);
        g.addColorStop(0,st.green?"#aeffb9c2":st.dark?"#dceaf9ba":"#b3c8dec2");
        g.addColorStop(1,"#a5bec900");
        c.fillStyle=g;
        c.beginPath();c.arc(x,y,rx,0,Math.PI*2);c.fill();
      }
      c.restore();
    }

    // 3. The inverted lantern reflection hanging in mid-air after the bubble is gone.
    const hangMs = p.lit ? AFTERIMAGE_MS : 280;
    if (age < hangMs) {
      const u = age / hangMs;
      // Holds almost solid for the first 120ms so the eye catches it, then dissolves cleanly.
      const hangAlpha = (u < 0.28 ? 1 : ease(1 - (u - 0.28) / 0.72)) * st.fade;
      const ghost = {
        x: p.refl.x,
        y: p.refl.y - u * 2.5,
        scale: p.refl.scale * (1 + u * 0.08),
        vis: p.refl.vis,
        rock: p.refl.rock,
      };
      drawInvertedLantern(c, ghost, p.lit, hangAlpha * (p.lit ? 0.88 : 0.52), st.green, st.dark);
    }
  }

  return {
    addDrop(now = Date.now()) {
      if (destroyed) return 0;
      if(!ctx)throw Error("Soap canvas unavailable");
      pruneDrops(now);
      if (drops.length < MAX_DROPS) {
        drops.push(now);
      } else {
        // Refresh the oldest drop so extra clicks prolong the foam instead of overflowing.
        drops.shift();
        drops.push(now);
      }
      lastCount = -1;
      seeded = false;
      ensureMounted();
      scheduleExpiry(now);
      return pruneDrops(now);
    },

    active(now = Date.now()) {
      return pruneDrops(now) > 0 || domes.length > 0 || pops.length > 0;
    },

    dropsCount(now = Date.now()) {
      return pruneDrops(now);
    },

    // Exposed for deterministic testing and inspection.
    snapshot() {
      return {
        drops: drops.length,
        domes: domes.length,
        pops: pops.length,
      };
    },

    updateAndDraw(st, now = Date.now()) {
      if (destroyed || (!drops.length && !domes.length && !pops.length)) return;
      if (st.w!==w || (st.still && st.h!==h)) clearFilm();
      else if (st.h!==h) {
        for(const d of domes)d.y+=st.h-h;
        pops=[];
      }
      fit(st.w, st.h);
      const s = strength(now);

      if (s <= 0) {
        if (domes.length || pops.length || spawnAcc) clearFilm();
        return;
      }
      ensureMounted();

      if (st.still) {
        // Under reduced motion or pause, hold a quiet cluster of still domes with reflections.
        if (!seeded) {
          const target = Math.min(8, Math.max(3, Math.round(3 + s * 5)));
          while (domes.length < target && spawnDome(st,true)) {}
          seeded = true;
        }
      } else {
        const dt = clamp(st.delta, 0, 0.25);
        const cap = Math.round((st.small ? 6 : 13) * (0.4 + 0.6 * s) * (0.55 + 0.45 * st.amount));
        if (!seeded) {
          if (!domes.length) {
            spawnDome(st,true);
            spawnDome(st,true);
          }
          seeded = true;
        }
        if (domes.length < cap) {
          spawnAcc += dt * (1.2 + 2.8 * s) * (0.65 + 0.7 * st.amount);
          while (spawnAcc >= 1 && domes.length < cap) {
            spawnAcc -= 1;
            if (!spawnDome(st)) break;
          }
        }

        const nextDomes = [];
        for (const d of domes) {
          // Pressurizing growth: fast blister when small, slower taut stretch near rMax.
          const rate = d.growRate * d.rMax * (.47 + .53*s) * (2.2 - 1.58*d.r/d.rMax);
          d.r += rate * dt;

          // Drift gently down local fog slope and blow leftward on CPU fan gusts.
          const sy = st.surfaceY(d.x);
          if (sy == null) {
            d.dryTime += dt;
            d.r -= 9 * dt;
          } else {
            d.dryTime = 0;
            const target = Math.max(st.h-bandH+1.58*d.r+1,sy);
            d.y += (target-d.y)*(1-Math.exp(-dt*6));
            const syL = st.surfaceY(Math.max(0, d.x - 10));
            const syR = st.surfaceY(Math.min(st.w - 1, d.x + 10));
            if (syL != null && syR != null) {
              const slope = clamp((syR - syL) / 20, -1, 1);
              d.vx += slope * 14 * dt;
              d.tilt = d.tilt * 0.85 + slope * 0.15;
            }
          }

          if (st.gust > 0.05) {
            d.vx -= st.gust * 95 * dt;
            d.tilt = clamp(d.tilt - st.gust * 0.9, -1.2, 1.2);
          }

          d.vx *= Math.exp(-dt * 2.2);
          d.x = clamp(d.x + d.vx * dt, d.r*.58, Math.max(d.r*.58, st.w-d.r*.58));

          // Avoid colliding straight into the buoy hull.
          const distBuoy = d.x - st.buoy.x;
          const keepout = (st.small ? 16 : 22) + d.r;
          if (Math.abs(distBuoy) < keepout) {
            d.vx += (distBuoy < 0 ? -1 : 1) * 45 * dt;
          }

          // Pointer touch pops domes cleanly without eating clicks.
          const pDist = Math.hypot(st.px - d.x, st.py - (d.y - d.r * d.flat * 0.45));
          const touched = st.wake > 0.08 && d.r >= 8 && pDist < d.r * (st.down ? 1.35 : 0.98);
          const blown = st.gust > 0.45 && d.r > d.rMax * 0.72;
          const overfull = d.r >= d.rMax;

          if (touched || blown || overfull) {
            burst(d, st, now, touched ? "pointer" : blown ? "gust" : "tension");
          } else if (d.r > 2.5 && d.dryTime < 0.7) {
            nextDomes.push(d);
          }
        }
        domes = nextDomes;
        pops = pops.filter(p => now - p.at < Math.max(PUFF_MS, AFTERIMAGE_MS));
      }

      stillFrame=st.still ? {st,now} : null;
      if (!ctx) return;
      ctx.clearRect(0, 0, w, bandH);
      for (const d of domes) drawDome(ctx, d, st, st.fade);
      for (const p of pops) drawPop(ctx, p, st, now);
    },

    // In a still view, scrolling changes the contrast needed behind the
    // form. Only repaint the small film canvas, without advancing time.
    shield(bottom) {
      if(!stillFrame || !ctx || destroyed)return;
      const {st,now}=stillFrame;
      st.tray=bottom;
      ctx.clearRect(0,0,w,bandH);
      for(const d of domes)drawDome(ctx,d,st,st.fade);
      for(const p of pops)drawPop(ctx,p,st,now);
    },

    destroy() {
      if (destroyed) return;
      destroyed = true;
      clearTimeout(expiry);
      drops = [];
      domes = [];
      pops = [];
      surfaces.length = 0;
      stillFrame = null;
      if (canvas && canvas.remove) canvas.remove();
    },
  };
}
