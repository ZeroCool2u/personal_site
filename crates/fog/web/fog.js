// The dry-ice fog. This file only carries messages: it tells the simulation (Rust, compiled
// to WebAssembly) where the solid things on the page are, how fast the ice is turning to
// gas, and where the pointer is, and then it paints what the simulation hands back.
// It runs only while there is dry ice in the site. With none, no script is sent at all.
const layer = document.querySelector(".fog[data-ages]");
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
if (layer && !still && "WebAssembly" in window) start().catch(() => {});

async function start() {
  const here = new URL(import.meta.url);
  const { instance } = await WebAssembly.instantiateStreaming(fetch(new URL("fog.wasm" + here.search, here)));
  const sim = instance.exports;
  const [W, H] = [sim.fog_width(), sim.fog_height()];

  // A pellet shrinks at a steady rate all round, so its mass falls with the cube of what
  // is left of its radius. The rate at which it gives off gas is the slope of that.
  const LIFETIME = 20 * 60 * 1000, PELLET = 10;
  const ages = layer.dataset.ages.split(",").filter(Boolean).map(Number);
  const began = performance.now();
  const gramsPerSecond = (now) => ages.reduce((sum, age) => {
    const left = 1 - (age + now - began) / LIFETIME;
    return left > 0 ? sum + (3 * PELLET / (LIFETIME / 1000)) * left * left : sum;
  }, 0);

  const small = document.createElement("canvas");
  small.width = W; small.height = H;
  const brush = small.getContext("2d");
  const canvas = document.createElement("canvas");
  canvas.className = "fog-live";
  const paint = canvas.getContext("2d");
  layer.replaceChildren(canvas);
  layer.classList.add("live");

  const tint = () => {
    const [r, g, b, ceiling] = getComputedStyle(layer).getPropertyValue("--fog-live").split(",").map(Number);
    sim.fog_tint(r, g, b, ceiling);
  };
  tint();
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", tint);

  const fit = () => { canvas.width = Math.ceil(innerWidth / 4); canvas.height = Math.ceil(innerHeight / 4); };
  fit(); addEventListener("resize", fit);

  let pointer = null;
  addEventListener("pointermove", (e) => { pointer = [e.clientX / innerWidth * W, e.clientY / innerHeight * H]; }, { passive: true });
  addEventListener("pointerleave", () => { pointer = null; });

  const cell = (x, y) => [Math.floor(x / innerWidth * W), Math.floor(y / innerHeight * H)];
  const source = document.querySelector(".fog-line");
  let last = performance.now(), owed = 0;
  // An overclocked page runs its fog faster too.
  const speed = Number(getComputedStyle(document.body).getPropertyValue("--clock")) || 1;

  // Boxes on the page are solid: the fog lands on them and runs off their ends.
  const walls = () => {
    sim.fog_clear_solids();
    for (const box of document.querySelectorAll(".fog-line,.bit,.draft,.cell,.wrap pre")) {
      const r = box.getBoundingClientRect();
      if (r.bottom < 0 || r.top > innerHeight) continue;
      const [x0, y0] = cell(r.left, r.top), [x1, y1] = cell(r.right, r.bottom);
      sim.fog_block(x0, y0, x1 + 1, Math.max(y1, y0 + 1));
    }
  };
  // How much fog one step lets out. Twice the ice is not twice the fog you see: a little
  // already shows, and a great deal does not bury the page.
  const puff = (rate) => 59 * Math.pow(rate, 0.6) / 30;
  const release = (amount) => {
    const r = source && source.getBoundingClientRect();
    if (r && r.bottom > 0 && r.top < innerHeight) {
      // It pours out from under the line that says how much there is: most of it from
      // the two ends, as it would off a tray, and a thin curtain in between.
      const [x0] = cell(r.left, r.bottom), [x1, y1] = cell(r.right, r.bottom);
      const y = Math.min(y1 + 1, H - 1);
      sim.fog_emit(amount * 0.4, x0, x0 + 4, y);
      sim.fog_emit(amount * 0.4, x1 - 3, x1 + 1, y);
      sim.fog_emit(amount * 0.2, x0 + 4, x1 - 3, y);
    } else if (r && r.bottom <= 0) {
      // The line is above the window: the fog arrives from up there.
      const [x0] = cell(r.left, 0), [x1] = cell(r.right, 0);
      sim.fog_emit(amount, x0, x1, 0);
    } else {
      // No line on this page: it rolls in along the floor from both sides.
      sim.fog_emit(amount / 2, 0, 3, H - 1);
      sim.fog_emit(amount / 2, W - 3, W, H - 1);
    }
  };
  // Whoever arrives walks into an experiment already under way: if the ice has been here a
  // while, so has the fog. A fresh pellet gets a first puff instead.
  walls();
  const oldest = Math.max(0, ...ages), newest = Math.min(...ages);
  const head = Math.min(Math.floor(oldest / 1000 * 30), 1800);
  for (let i = 0; i < head; i++) { release(puff(gramsPerSecond(began))); sim.fog_step(); }
  if (newest < 15000) release(160);

  function frame(now) {
    // Thirty steps a second, however fast the screen is.
    owed = Math.min(owed + (now - last) / (1000 / 30) * speed, 4 * speed);
    last = now;
    if (owed >= 1) {
      walls();
      const rate = gramsPerSecond(now);
      let total = 0;
      while (owed >= 1) {
        owed -= 1;
        if (rate > 0) release(puff(rate));
        if (pointer) sim.fog_part(pointer[0], pointer[1], 7);
        total = sim.fog_step();
      }
      const pixels = new Uint8ClampedArray(sim.memory.buffer, sim.fog_pixels(), W * H * 4);
      brush.putImageData(new ImageData(pixels, W, H), 0, 0);
      paint.clearRect(0, 0, canvas.width, canvas.height);
      paint.drawImage(small, 0, 0, canvas.width, canvas.height);
      // When the ice has gone and the last of the fog with it, stop.
      if (rate === 0 && total < 0.5) { layer.remove(); return; }
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}
