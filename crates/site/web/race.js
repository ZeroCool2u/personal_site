// The photo finish. See site_core::race.
//
// The page has already said who wins and by how much. This plays the race so that it can be
// watched. The two plain-text editions are fetched as they are, at full speed, and fed into
// two lanes at the speed a modem carried. Nothing is paced by the server and nothing is kept.
//
// The layout here is plain on purpose. How the race looks is its designer's to decide.

const list = document.getElementById("race");
if (list) start(list);

function start(list) {
  const rate = Number(list.dataset.rate) || 240;
  const lanes = [...list.querySelectorAll("li[data-src]")].map((li) => ({
    src: li.dataset.src,
    label: (li.textContent.split(" · ")[0] || "").trim(),
  }));
  if (lanes.length !== 2) return;
  const verdict = list.nextElementSibling && list.nextElementSibling.tagName === "P" ? list.nextElementSibling : null;
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  const box = document.createElement("div");
  box.className = "race";
  const style = document.createElement("style");
  style.textContent = `
    .race{margin:1rem 0}
    .race-lanes{display:grid;grid-template-columns:1fr 1fr;gap:.75rem}
    .race-lane{margin:0;min-width:0;border:1px solid color-mix(in srgb,currentColor 28%,transparent);border-radius:6px;padding:.5rem .6rem}
    .race-lane figcaption{font:600 .8rem/1.3 ui-monospace,SFMono-Regular,Menlo,monospace;display:grid;grid-template-columns:1fr auto;gap:.15rem .6rem}
    .race-lane figcaption b{grid-column:1/-1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
    .race-lane figcaption span{font-weight:400;font-variant-numeric:tabular-nums;white-space:nowrap}
    .race-lane pre{margin:.45rem 0 0;height:15em;overflow:hidden;white-space:pre-wrap;overflow-wrap:anywhere;font:.62rem/1.35 ui-monospace,SFMono-Regular,Menlo,monospace;background:none;border:0;padding:0}
    .race-lane.is-home{border-color:currentColor}
    .race-strip{font:.8rem/1.4 ui-monospace,SFMono-Regular,Menlo,monospace;margin:.6rem 0 0;font-variant-numeric:tabular-nums}
    .race button{font:inherit;margin:.6rem 0 0}
    .race-quiet{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
  `;
  const row = document.createElement("div");
  row.className = "race-lanes";
  row.setAttribute("aria-hidden", "true");
  for (const lane of lanes) {
    lane.figure = document.createElement("figure");
    lane.figure.className = "race-lane";
    const caption = document.createElement("figcaption");
    const name = document.createElement("b");
    name.textContent = lane.label;
    lane.count = document.createElement("span");
    lane.clock = document.createElement("span");
    caption.append(name, lane.count, lane.clock);
    lane.pre = document.createElement("pre");
    lane.figure.append(caption, lane.pre);
    row.append(lane.figure);
  }
  const strip = document.createElement("p");
  strip.className = "race-strip";
  strip.setAttribute("aria-hidden", "true");
  const again = document.createElement("button");
  again.type = "button";
  again.hidden = true;
  box.append(style, row, strip, again);
  list.after(box);
  // The list and the verdict stay on the page for a reader who is listening and not looking.
  list.classList.add("race-quiet");
  const hush = (on) => verdict && verdict.classList.toggle("race-quiet", on);

  const seconds = (bytes) => (Math.round((bytes * 1000) / rate) / 1000).toFixed(3);
  const group = (n) => n.toLocaleString("en-US");
  const paint = (lane, n, elapsed) => {
    lane.count.textContent = `${group(n)} of ${group(lane.bytes.length)} bytes`;
    lane.clock.textContent = `${Math.min(elapsed, lane.bytes.length / rate).toFixed(3)} s`;
  };
  const feed = (lane, n) => {
    if (n <= lane.shown) return;
    lane.pre.append(lane.decoder.decode(lane.bytes.subarray(lane.shown, n), { stream: n < lane.bytes.length }));
    lane.shown = n;
    lane.pre.scrollTop = lane.pre.scrollHeight;
  };
  const reset = () => {
    for (const lane of lanes) {
      lane.shown = 0;
      lane.decoder = new TextDecoder();
      lane.pre.textContent = "";
      lane.figure.classList.remove("is-home");
      paint(lane, 0, 0);
    }
    strip.textContent = "";
    again.hidden = true;
  };
  const finish = () => {
    const [full, lean] = lanes;
    for (const lane of lanes) {
      feed(lane, lane.bytes.length);
      paint(lane, lane.bytes.length, lane.bytes.length / rate);
    }
    // The lane with fewer bytes is home first, however few frames the browser drew.
    for (const lane of lanes) lane.figure.classList.toggle("is-home", lane === winner());
    const gap = Math.abs(Math.round((full.bytes.length * 1000) / rate) - Math.round((lean.bytes.length * 1000) / rate)) / 1000;
    strip.textContent = `Photograph: ${seconds(full.bytes.length)} s and ${seconds(lean.bytes.length)} s, ${gap.toFixed(3)} s apart.`;
    hush(false);
    again.textContent = "Run it again";
    again.hidden = false;
  };
  // Whichever edition is smaller, or neither when they are the same size.
  const winner = () => {
    const [full, lean] = lanes;
    if (full.bytes.length === lean.bytes.length) return null;
    return full.bytes.length < lean.bytes.length ? full : lean;
  };
  let frame = 0;
  // The race's own clock. It runs only while frames are being drawn, so a window that was
  // not being looked at finds the race where it left it, and not already over.
  let elapsed = 0;
  let last = null;
  document.addEventListener("visibilitychange", () => {
    last = null;
  });
  const run = () => {
    cancelAnimationFrame(frame);
    reset();
    hush(true);
    elapsed = 0;
    last = null;
    const tick = (now) => {
      // A gap longer than a few frames is time nobody saw, and is not counted.
      if (last !== null) elapsed += Math.min(now - last, 100) / 1000;
      last = now;
      let running = false;
      for (const lane of lanes) {
        const n = Math.min(lane.bytes.length, Math.floor(elapsed * rate));
        feed(lane, n);
        paint(lane, n, elapsed);
        if (n < lane.bytes.length) running = true;
        else lane.figure.classList.toggle("is-home", lane === winner());
      }
      if (running) frame = requestAnimationFrame(tick);
      else finish();
    };
    frame = requestAnimationFrame(tick);
  };
  again.addEventListener("click", run);

  Promise.all(
    lanes.map((lane) =>
      fetch(lane.src, { cache: "no-store", credentials: "omit" }).then((res) => {
        if (!res.ok) throw new Error(String(res.status));
        return res.arrayBuffer();
      }),
    ),
  )
    .then((bodies) => {
      bodies.forEach((body, i) => (lanes[i].bytes = new Uint8Array(body)));
      if (still) {
        // Nothing moves unless it is asked to. The photograph is shown as taken.
        reset();
        finish();
        again.textContent = "Run the race";
      } else {
        run();
      }
    })
    .catch(() => {
      // Without the two editions there is no race to watch, and the page has said the result.
      box.remove();
      list.classList.remove("race-quiet");
      hush(false);
    });
}
