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
  let seededStatic = false;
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
    seededStatic = false;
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
    const nextDpr = Math.min(typeof devicePixelRatio === "number" ? devicePixelRatio : 1, 1.5);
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

  function spawnDome(st, now, preMature = false) {
    const pad = st.small ? 18 : 28;
    const span = Math.max(20, st.w - pad * 2);
    for (let tries = 0; tries < 8; tries++) {
      // The source form can fill the whole bank on a phone. Leave one
      // immediately visible glint in the clear gutter opposite the buoy.
      const edge = tries === 0 && domes.length === 0 && st.small;
      const x = edge ? 11 : pad + rand() * span;
      if (Math.abs(x - st.buoy.x) < (st.small ? 20 : 34)) continue;
      const sy = st.surfaceY(x);
      if (sy == null || sy < st.h - bandH + 28) continue;
      let crowded = false;
      for (const d of domes) {
        if (Math.abs(d.x - x) < (d.rMax + 14) * 0.62) { crowded = true; break; }
      }
      if (crowded) continue;
      const maxScale = st.small ? 0.68 : 1;
      const rMax = edge ? 14 : (14 + rand() * (18 + 14 * st.amount)) * maxScale;
      const r = edge ? 10 : preMature ? rMax * (0.48 + rand() * 0.42) : 3.5 + rand() * 2.5;
      domes.push({
        x,
        y: sy,
        vx: (rand() - 0.5) * 6,
        r,
        rMax,
        growRate: 5.5 + rand() * 5.2,
        flat: 0.72 + rand() * 0.10,
        hue: rand() * Math.PI * 2,
        wobble: rand() * Math.PI * 2,
        tilt: 0,
        born: now,
        dryTime: 0,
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
    const n = 5 + Math.floor(rand() * 4);
    for (let i = 0; i < n; i++) {
      const a = Math.PI + (i + 0.35 + rand() * 0.3) * (Math.PI / n);
      droplets.push({
        a,
        speed: 18 + rand() * 28,
        len: 0.18 + rand() * 0.16,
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
    const ry = cy - r * flat * (0.46 + 0.08 * (1 - Math.abs(dxNorm)));
    const scale = clamp(r / 28, 0.42, 1.35) * (st.small ? 0.78 : 1);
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

  function drawDome(c, d, st, fade) {
    const ly = d.y - (h - bandH);
    const ry = d.r * d.flat;
    const tension = clamp((d.r / d.rMax - 0.65) / 0.35);
    const jitter = tension > 0 ? Math.sin(st.t * 36 + d.wobble) * tension * 0.9 : 0;
    const cx = d.x + jitter;
    const cy = ly + 1.5;
    const alpha = fade * clamp((d.r - 2.5) / 7);
    if (alpha <= 0.01) return;

    c.save();
    c.translate(cx, cy);
    c.rotate(d.tilt * 0.14);

    // Clip to the hemispherical dome profile sitting flush on the fog surface.
    c.beginPath();
    c.ellipse(0, 0, d.r, ry, 0, Math.PI, Math.PI * 2);
    c.quadraticCurveTo(0, ry * 0.14, -d.r, 0);
    c.closePath();

    // Milky cold-CO2 interior, slightly thicker near the base.
    const fill = c.createRadialGradient(-d.r * 0.22, -ry * 0.52, d.r * 0.08, 0, 0, d.r * 1.08);
    if (st.green) {
      fill.addColorStop(0, `rgba(170,255,195,${(0.10 * alpha).toFixed(3)})`);
      fill.addColorStop(0.65, `rgba(75,205,120,${(0.24 * alpha).toFixed(3)})`);
      fill.addColorStop(1, `rgba(38,140,76,${(0.42 * alpha).toFixed(3)})`);
    } else if (st.dark) {
      fill.addColorStop(0, `rgba(222,244,248,${(0.12 * alpha).toFixed(3)})`);
      fill.addColorStop(0.68, `rgba(155,196,208,${(0.24 * alpha).toFixed(3)})`);
      fill.addColorStop(1, `rgba(116,158,174,${(0.40 * alpha).toFixed(3)})`);
    } else {
      fill.addColorStop(0, `rgba(255,255,252,${(0.24 * alpha).toFixed(3)})`);
      fill.addColorStop(0.68, `rgba(214,234,234,${(0.32 * alpha).toFixed(3)})`);
      fill.addColorStop(1, `rgba(165,198,206,${(0.46 * alpha).toFixed(3)})`);
    }
    c.fillStyle = fill;
    c.fill();

    // Clip interior optical reflections to the dome wall.
    c.save();
    c.clip();
    c.rotate(-d.tilt * 0.14);
    c.translate(-cx, -cy);
    const refl = reflectionGeom(cx, d.y, d.r, d.flat, st);
    drawInvertedLantern(c, refl, st.buoy.lit, alpha * (st.buoy.lit ? 0.92 : 0.62), st.green, st.dark);
    c.restore();

    // Thin-film soap iridescence band along the upper shoulder.
    const phase = d.hue + st.t * 0.9 + tension * 2.4;
    const irid = c.createLinearGradient(-d.r, -ry, d.r, 0);
    if (st.green) {
      irid.addColorStop(0, `rgba(120,255,175,${(0.55 * alpha).toFixed(3)})`);
      irid.addColorStop(0.5, `rgba(226,255,110,${(0.65 * alpha).toFixed(3)})`);
      irid.addColorStop(1, `rgba(90,235,145,${(0.48 * alpha).toFixed(3)})`);
    } else {
      const c1 = Math.sin(phase) * 0.5 + 0.5;
      const c2 = Math.cos(phase + 1.1) * 0.5 + 0.5;
      irid.addColorStop(0.05, `rgba(${Math.round(135 + 95 * c1)},${Math.round(210 + 30 * c2)},238,${(0.62 * alpha).toFixed(3)})`);
      irid.addColorStop(0.5, `rgba(${Math.round(238 - 35 * c2)},${Math.round(182 + 45 * c1)},${Math.round(165 + 65 * c2)},${(0.52 * alpha).toFixed(3)})`);
      irid.addColorStop(0.95, `rgba(${Math.round(160 + 60 * c2)},${Math.round(220 - 30 * c1)},225,${(0.58 * alpha).toFixed(3)})`);
    }
    c.strokeStyle = irid;
    c.lineWidth = 1.65 + tension * 0.55;
    c.stroke();

    // Crisp dark hairline rim in light mode so soap domes stay legible on cream paper.
    if (!st.dark && !st.green) {
      c.strokeStyle = `rgba(49,80,83,${(0.24 * alpha).toFixed(3)})`;
      c.lineWidth = 0.85;
      c.stroke();
    }

    // Wet specular catchlight arc on the upper-left curve.
    c.beginPath();
    c.ellipse(-d.r * 0.34, -ry * 0.56, d.r * 0.22, ry * 0.11, -0.45, 0, Math.PI * 2);
    c.fillStyle = st.green
      ? `rgba(225,255,190,${(0.45 * alpha).toFixed(3)})`
      : `rgba(255,255,255,${((st.dark ? 0.44 : 0.68) * alpha).toFixed(3)})`;
    c.fill();

    c.restore();
  }

  function drawPop(c, p, st, now) {
    const age = now - p.at;
    const ly = p.y - (h - bandH);
    const ry = p.r * p.flat;

    // 1. Snapping film droplets expanding outward briefly.
    if (age < SNAP_MS) {
      const u = age / SNAP_MS;
      const a = (1 - u) * 0.72 * st.fade;
      c.save();
      c.strokeStyle = st.green
        ? `rgba(170,255,180,${a.toFixed(3)})`
        : st.dark
          ? `rgba(210,238,242,${a.toFixed(3)})`
          : `rgba(85,126,136,${a.toFixed(3)})`;
      c.lineWidth = 1.25 * (1 - u * 0.5);
      for (const d of p.droplets) {
        const rr = p.r + u * d.speed;
        const rry = ry + u * d.speed * 0.75;
        c.beginPath();
        c.ellipse(p.x, ly, rr, rry, 0, d.a - d.len * (1 - u), d.a + d.len * (1 - u));
        c.stroke();
      }
      c.restore();
    }

    // 2. Cold trapped CO2 spilling downward back into the fog bank.
    if (age < PUFF_MS) {
      const u = age / PUFF_MS;
      const sinkY = ly + u * u * 22;
      const spreadX = p.r * (0.85 + u * 0.7);
      const puffA = Math.sin(u * Math.PI) * 0.34 * st.fade;
      const g = c.createRadialGradient(p.x + p.driftX * u, sinkY, 1, p.x + p.driftX * u, sinkY, spreadX);
      const rgb = st.green ? "121,254,162" : st.dark ? "178,212,218" : "220,236,232";
      g.addColorStop(0, `rgba(${rgb},${puffA.toFixed(3)})`);
      g.addColorStop(1, `rgba(${rgb},0)`);
      c.fillStyle = g;
      c.beginPath();
      c.ellipse(p.x + p.driftX * u, sinkY, spreadX, Math.max(4, ry * (0.55 - 0.25 * u)), 0, 0, Math.PI * 2);
      c.fill();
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
      pruneDrops(now);
      if (drops.length < MAX_DROPS) {
        drops.push(now);
      } else {
        // Refresh the oldest drop so extra clicks prolong the foam instead of overflowing.
        drops.shift();
        drops.push(now);
      }
      lastCount = -1;
      seededStatic = false;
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
      if (destroyed) return;
      if (st.still && (st.w !== w || st.h !== h)) clearFilm();
      fit(st.w, st.h);
      const s = strength(now);

      if (s <= 0) {
        if (domes.length || pops.length || spawnAcc) clearFilm();
        return;
      }
      ensureMounted();

      if (st.still) {
        // Under reduced motion or pause, hold a quiet cluster of still domes with reflections.
        if (s > 0 && !seededStatic) {
          const target = Math.min(8, Math.max(3, Math.round(3 + s * 5)));
          while (domes.length < target && spawnDome(st, now, true)) {}
          seededStatic = true;
        }
      } else {
        const dt = clamp(st.delta, 0, 0.25);
        const cap = Math.round((st.small ? 6 : 13) * (0.4 + 0.6 * s) * (0.55 + 0.45 * st.amount));
        if (s > 0 && domes.length < cap) {
          spawnAcc += dt * (1.2 + 2.8 * s) * (0.65 + 0.7 * st.amount);
          while (spawnAcc >= 1 && domes.length < cap) {
            spawnAcc -= 1;
            if (!spawnDome(st, now, false)) break;
          }
        }

        const nextDomes = [];
        for (const d of domes) {
          // Pressurizing growth: fast blister when small, slower taut stretch near rMax.
          const rate = d.growRate * (0.35 + 0.65 * s) * (12 / (d.r + 7));
          d.r += rate * dt;

          // Drift gently down local fog slope and blow leftward on CPU fan gusts.
          const sy = st.surfaceY(d.x);
          if (sy == null) {
            d.dryTime += dt;
            d.r -= 9 * dt;
          } else {
            d.dryTime = 0;
            d.y = d.y ? d.y * 0.76 + sy * 0.24 : sy;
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
          d.x = clamp(d.x + d.vx * dt, d.r + 4, Math.max(d.r + 4, st.w - d.r - 4));

          // Avoid colliding straight into the buoy hull.
          const distBuoy = d.x - st.buoy.x;
          const keepout = (st.small ? 18 : 30) + d.r * 0.5;
          if (Math.abs(distBuoy) < keepout) {
            d.vx += (distBuoy < 0 ? -1 : 1) * 45 * dt;
          }

          // Pointer touch pops domes cleanly without eating clicks.
          const pDist = Math.hypot(st.px - d.x, st.py - (d.y - d.r * d.flat * 0.45));
          const touched = st.wake > 0.08 && d.r >= 8 && pDist < d.r * (st.down ? 1.35 : 0.98);
          const blown = st.gust > 0.45 && d.r > d.rMax * 0.72;
          const overfull = d.r >= d.rMax || (s <= 0 && d.r >= d.rMax * 0.6);

          if (touched || blown || overfull) {
            burst(d, st, now, touched ? "pointer" : blown ? "gust" : "tension");
          } else if (d.r > 2.5 && d.dryTime < 0.7) {
            nextDomes.push(d);
          }
        }
        domes = nextDomes;
        pops = pops.filter(p => now - p.at < Math.max(PUFF_MS, AFTERIMAGE_MS));
      }

      if (!ctx) return;
      ctx.clearRect(0, 0, w, bandH);
      for (const d of domes) drawDome(ctx, d, st, st.fade);
      for (const p of pops) drawPop(ctx, p, st, now);
    },

    destroy() {
      if (destroyed) return;
      destroyed = true;
      clearTimeout(expiry);
      drops = [];
      domes = [];
      pops = [];
      if (canvas && canvas.remove) canvas.remove();
    },
  };
}
