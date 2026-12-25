// Who else is here, and paper planes: the look. A plain stand-in.
//
// live.js holds the connection and says what happens; this file only decides what a reader
// sees. Replace it freely. See live.js for the three events.
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const make = (tag, cls) => { const e = document.createElement(tag); e.className = cls; return e; };

// How many others are on this page, in the strip at the top, and a mark down the right-hand
// edge for where each of them is.
const count = make("span", "here");
const rail = make("div", "readers");
rail.setAttribute("aria-hidden", "true");
document.querySelector(".bench span")?.append(count);
document.body.append(rail);
document.addEventListener("live:here", (e) => {
  const { n, ys } = e.detail;
  count.textContent = n === 0 ? "" : n === 1 ? " \u00b7 1 other here" : ` \u00b7 ${n} others here`;
  rail.replaceChildren(...ys.map((y) => { const i = make("i", ""); i.style.top = 4 + y * 92 + "%"; return i; }));
});

// Told to screen readers when a plane lands.
const told = make("p", "told");
told.setAttribute("role", "status");
document.body.append(told);

const DART = '<svg viewBox="0 0 36 34" aria-hidden="true"><path class="wing" d="M2 5 34 17 2 29 9 17Z"/><path class="fold" d="M9 17H34"/></svg>';
const at = (x, y, turn) => `translate(${Math.round(x)}px,${Math.round(y)}px) rotate(${turn}deg)`;
const floor = () => innerHeight - (innerWidth <= 600 ? 34 : 46);
const landed = [];

// A plane resting in this window. Pressing it throws it to somebody else.
function rest(x, title) {
  const p = make("button", "plane");
  p.type = "button";
  p.title = title;
  p.setAttribute("aria-label", title);
  p.innerHTML = DART;
  p.style.transform = at(x, floor(), 0);
  p.dataset.x = x;
  p.addEventListener("click", () => toss(p));
  document.body.append(p);
  return p;
}

function toss(p) {
  const x = Number(p.dataset.x), y = floor();
  document.dispatchEvent(new CustomEvent("live:throw", { detail: { y: Math.min(1, y / innerHeight), v: 1 } }));
  const i = landed.indexOf(p);
  if (i >= 0) landed.splice(i, 1);
  p.disabled = true;
  const gone = () => { p.remove(); if (p === mine) mine = null; setTimeout(fold, 1600); };
  if (still) return gone();
  p.animate(
    [{ transform: at(x, y, 0) }, { transform: at(x + innerWidth * 0.3, y - innerHeight * 0.35, -24) }, { transform: at(innerWidth + 60, y - innerHeight * 0.45, -6) }],
    { duration: 1100, easing: "cubic-bezier(.3,.6,.4,1)" },
  ).finished.then(gone, gone);
}

// Everybody has one plane of their own to throw, bottom right. A new one is folded after each.
let mine = null;
function fold() {
  if (mine) return;
  mine = rest(innerWidth - (innerWidth <= 600 ? 34 : 52), "Throw a paper plane to somebody else who has this site open");
}
fold();

document.addEventListener("live:plane", (e) => {
  const { y, waited_s } = e.detail;
  const x = 16 + Math.random() * Math.max(40, innerWidth * 0.45);
  const waited = waited_s >= 60 ? ` It had been in the air for ${waited_s >= 172800 ? Math.floor(waited_s / 86400) + " days" : waited_s >= 7200 ? Math.floor(waited_s / 3600) + " hours" : Math.floor(waited_s / 60) + " minutes"}.` : "";
  const p = rest(x, "A paper plane somebody threw. Press it to throw it on." + waited);
  told.textContent = "A paper plane landed." + waited;
  landed.push(p);
  if (landed.length > 5) landed.shift().remove();
  if (still) return;
  const from = { x: -60, y: Math.min(floor() - 40, Math.max(20, y * innerHeight)) };
  p.animate(
    [{ transform: at(from.x, from.y, 8) }, { transform: at(x * 0.6, (from.y + floor()) / 2 - 30, 4) }, { transform: at(x, floor(), 0) }],
    { duration: 1500, easing: "cubic-bezier(.2,.5,.3,1)" },
  );
});

// Planes rest on the bottom edge of the window, wherever that is now.
addEventListener("resize", () => {
  for (const p of [mine, ...landed]) if (p) { if (p === mine) p.dataset.x = innerWidth - (innerWidth <= 600 ? 34 : 52); p.style.transform = at(Number(p.dataset.x), floor(), 0); }
});
