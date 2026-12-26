// The photo finish. See site_core::race.
//
// The page has already said who wins and by how much. This plays the race so that it can be
// watched. It asks once for the numbers together with the two plain-text editions they are
// of, so what is played is exactly what was weighed, and feeds each edition into its lane at
// the speed a modem carried. Nothing is paced by the server and nothing is kept.
//
// The layout here is plain on purpose. How the race looks is its designer's to decide.

const list = document.getElementById("race");
if (list) start(list);

function start(list) {
  const rate = Number(list.dataset.rate) || 240;
  const items = [...list.querySelectorAll("li[data-lane]")];
  if (items.length !== 2) return;
  const lanes = items.map((li) => ({ li, label: (li.textContent.split(" · ")[0] || "").trim() }));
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
    .race-strip{font:.8rem/1.4 ui-monospace,SFMono-Regular,Menlo,monospace;margin:.6rem 0 0;min-height:1.4em;font-variant-numeric:tabular-nums}
    .race button{font:inherit;margin:.6rem 0 0}
    .race-quiet{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
  `;
  const row = document.createElement("div");
  row.className = "race-lanes";
  // The lanes are a picture of the list above them, which a reader who is listening has.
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
  // The strip is said aloud when it changes: it is how a listener hears the race end.
  const strip = document.createElement("p");
  strip.className = "race-strip";
  strip.setAttribute("role", "status");
  const again = document.createElement("button");
  again.type = "button";
  again.textContent = "Run the race";
  again.disabled = true;
  box.append(style, row, strip, again);
  list.after(box);
  // The list and the verdict stay on the page for a reader who is listening and not looking.
  // The verdict is kept out of sight from the first moment, so the race is not given away.
  list.classList.add("race-quiet");
  const hush = (on) => verdict && verdict.classList.toggle("race-quiet", on);
  hush(true);

  // Thousandths of a second as the page prints them: whole numbers all the way, so that a
  // stopwatch and the photograph can never differ in the last place.
  const clock = (ms) => `${Math.floor(ms / 1000)}.${String(ms % 1000).padStart(3, "0")}`;
  const group = (n) => n.toLocaleString("en-US");
  let photograph = "";
  const paint = (lane, n, ms) => {
    lane.count.textContent = `${group(n)} of ${group(lane.bytes.length)} bytes`;
    lane.clock.textContent = `${clock(Math.min(ms, lane.ms))} s`;
  };
  const feed = (lane, n) => {
    if (n <= lane.shown) return;
    lane.pre.append(lane.decoder.decode(lane.bytes.subarray(lane.shown, n), { stream: n < lane.bytes.length }));
    lane.shown = n;
    lane.pre.scrollTop = lane.pre.scrollHeight;
  };
  // Whichever edition is smaller, or neither when they are the same size.
  const winner = () => {
    const [full, lean] = lanes;
    if (full.bytes.length === lean.bytes.length) return null;
    return full.bytes.length < lean.bytes.length ? full : lean;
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
  };
  const finish = () => {
    for (const lane of lanes) {
      feed(lane, lane.bytes.length);
      paint(lane, lane.bytes.length, lane.ms);
      // The lane with fewer bytes is home first, however few frames the browser drew.
      lane.figure.classList.toggle("is-home", lane === winner());
    }
    strip.textContent = photograph;
    hush(false);
    again.textContent = "Run it again";
    again.disabled = false;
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
    again.disabled = true;
    elapsed = 0;
    last = null;
    const tick = (now) => {
      // A gap longer than a few frames is time nobody saw, and is not counted.
      if (last !== null) elapsed += Math.min(now - last, 100);
      last = now;
      let running = false;
      for (const lane of lanes) {
        const n = Math.min(lane.bytes.length, Math.floor((elapsed / 1000) * rate));
        feed(lane, n);
        paint(lane, n, Math.floor(elapsed));
        if (n < lane.bytes.length) running = true;
        else lane.figure.classList.toggle("is-home", lane === winner());
      }
      if (running) frame = requestAnimationFrame(tick);
      else finish();
    };
    frame = requestAnimationFrame(tick);
  };
  again.addEventListener("click", run);

  // Without the two editions there is no race to watch, and the page has said the result.
  const giveUp = () => {
    box.remove();
    list.classList.remove("race-quiet");
    hush(false);
  };
  const ask = new URL("/race.json", location.origin);
  ask.search = location.search;
  ask.searchParams.set("lanes", "1");
  fetch(ask, { cache: "no-store", credentials: "omit" })
    .then((res) => (res.ok ? res.json() : Promise.reject(new Error(String(res.status)))))
    .then(({ race }) => {
      const encoder = new TextEncoder();
      race.lanes.forEach((sent, i) => {
        const lane = lanes[i];
        lane.bytes = encoder.encode(sent.text);
        lane.ms = sent.milliseconds;
        // The answer and its own figures have to agree, or nothing is played.
        if (lane.bytes.length !== sent.bytes) throw new Error("the edition is not the size it was weighed at");
        // The list is brought up to the same moment as the lanes.
        lane.li.textContent = `${lane.label} · ${group(sent.bytes)} bytes · ${clock(sent.milliseconds)} s`;
      });
      photograph = `Photograph: ${clock(lanes[0].ms)} s and ${clock(lanes[1].ms)} s, ${clock(race.margin_milliseconds)} s apart.`;
      if (verdict) verdict.textContent = race.result;
      if (still) {
        // Nothing moves unless it is asked to. The photograph is shown as taken.
        reset();
        finish();
        again.textContent = "Run the race";
      } else {
        run();
      }
    })
    .catch(giveUp);
}
