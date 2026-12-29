// Who else is here, and paper planes: the wire.
//
// This file keeps one connection open to the site's room, says which page this window has
// open and how far down it is, and passes on what the room says. It sends nothing else,
// and there is nothing to type. What any of it looks like is in look.js.
//
// The room says, as events on `document`:
//   "live:here"   detail { n, ys, site }             others on this page, where each is (0 top, 1 bottom),
//                                                    and how many other windows have the site open at all
//   "live:plane"  detail { y, v, waited_s, from }    a paper plane has arrived in this window
//   "live:jump"   detail { g, left_s, down }         somebody's page is g grams of dry ice short of the speed
//                                                    it asked for, and the request has left_s seconds left
//                                                    (600 at most). down is true when that page has shut
//                                                    down, false when it has only had to slow down. It is
//                                                    sent again with a smaller g when a pellet goes in, and
//                                                    with left_s 0 when it is over: answered, or the window
//                                                    that asked has closed
//   "live:back"   detail { ghz, mine }               the page that asked has come back, running at ghz.
//                                                    mine is true only in that page's own window, which
//                                                    may then flash the lights, once, within ten minutes
//   "live:flashed"                                   its visitor flashed the lights
//   "live:ice"    detail { ages }                    a pellet of dry ice has just gone in, here or anywhere:
//                                                    the age in milliseconds of every pellet now in the pot,
//                                                    the same list a page is rendered with as data-ages
//   "live:roof"   detail { ns }                      on the roofs only: something lying on these roofs has
//                                                    changed (taken, put down, thrown there, dented). Which
//                                                    roofs and nothing else; a window on one of them can
//                                                    look again
//   "live:waved"                                     on the roofs only: somebody else who is on the roofs has
//                                                    waved. Not who, and not from which roof
//   "live:disconnect"                                the line has dropped; it will be tried again
// To throw one, dispatch on `document`:
//   new CustomEvent("live:throw", { detail: { y, v } })   y: 0 top to 1 bottom of the window; v: 0.2 to 3
// To ask the other windows for dry ice, at most once a minute:
//   new CustomEvent("live:ask", { detail: { g } })        g: the grams this page needs
// To flash the lights in every other window, from the page that came back:
//   new Event("live:flash")
// To wave to whoever else is on the roofs, at most once in three seconds. On a roof,
// "live:here" says how many others are on the roofs (n), so there is somebody to wave to:
//   new Event("live:wave")
const where = () => {
  const room = document.documentElement.scrollHeight - innerHeight;
  return room > 0 ? Math.min(1, Math.max(0, scrollY / room)) : 0;
};
let socket, said = -1, saidAt = 0, soon, again, beat, wait = 5000;
// A tab that asks for a jump is handed a ticket, a random number, so that the room knows
// this page again when it comes back. It is kept for the tab and nowhere else, sent only
// to this site, and dropped when it has been used or is a quarter of an hour old. A
// browser that will not keep it loses nothing but the chance to flash the lights.
const ticket = {
  get() {
    try {
      const kept = JSON.parse(sessionStorage.getItem("jump") || "null");
      if (kept && typeof kept.k === "string" && Date.now() - kept.at < 900000) return kept.k;
      sessionStorage.removeItem("jump");
    } catch {}
    return "";
  },
  keep(k) { try { sessionStorage.setItem("jump", JSON.stringify({ k, at: Date.now() })); } catch {} },
  drop() { try { sessionStorage.removeItem("jump"); } catch {} },
};
const open = () => socket && socket.readyState === 1;
// Say how far down the page this window is: when it changes, and at most every two seconds.
function tell() {
  clearTimeout(soon);
  if (!open()) return;
  const y = Math.round(where() * 1000) / 1000;
  if (y === said) return;
  const early = saidAt + 2000 - Date.now();
  if (early > 0) { soon = setTimeout(tell, early); return; }
  said = y; saidAt = Date.now();
  socket.send(JSON.stringify({ t: "at", y }));
}
// This page's address as the site knows it: a slash on the end is the same page.
const here = location.pathname.replace(/\/+$/, "") || "/";

// The photo finish is played by a script of its own, fetched on that page and nowhere else.
if (here === "/race") {
  import(new URL("race.js" + new URL(import.meta.url).search, import.meta.url)).catch(() => {});
}

// A reader who has pulled the room's plug, on a page that honours it, is not connected to
// the room behind their back.
const unplugged = /(^|,)\s*(room|both)\s*(,|$)/.test(new URLSearchParams(location.search).get("without") || "")
  && ["/route", "/fog", "/guestbook", "/here"].includes(here);
function connect() {
  clearTimeout(again);
  if (unplugged) return;
  if (socket && socket.readyState < 2) return;
  const scheme = location.protocol === "https:" ? "wss:" : "ws:";
  // The room is told which page this is, the speed its address asks for, and the ticket.
  const clock = new URLSearchParams(location.search).get("clock");
  // The ticket is only shown by a page that is running at a speed it asked for: a page
  // still shut down, or gone back to stock, is not the page that came back.
  const running = clock && !document.body.classList.contains("oc-trip");
  const k = running ? ticket.get() : "";
  const more = (clock ? `&c=${encodeURIComponent(clock)}` : "") + (k ? `&k=${encodeURIComponent(k)}` : "");
  socket = new WebSocket(`${scheme}//${location.host}/live?p=${encodeURIComponent(here)}${more}`);
  socket.onopen = () => {
    wait = 5000; said = -1; saidAt = 0; tell();
    // A quiet line is dropped after a while, so say something small now and then.
    clearInterval(beat);
    beat = setInterval(() => { if (open()) socket.send("ping"); }, 30000);
  };
  socket.onmessage = (e) => {
    let m; try { m = JSON.parse(e.data); } catch { return; }
    if (!m) return;
    // The ticket is this file's business and no look's: kept when given, dropped when used.
    if (m.t === "asked" && typeof m.k === "string") { ticket.keep(m.k); return; }
    if (m.t === "back" && m.mine) ticket.drop();
    if (["here", "plane", "jump", "ice", "back", "flashed", "roof", "waved"].includes(m.t)) document.dispatchEvent(new CustomEvent("live:" + m.t, { detail: m }));
  };
  // If the line drops, try again after a while: not at once, not everybody together, and
  // less and less often if it keeps dropping. A window nobody is looking at does not try.
  socket.onclose = () => {
    clearInterval(beat);
    // The look is told, so that it does not go on showing a count nobody is keeping.
    document.dispatchEvent(new Event("live:disconnect"));
    if (document.visibilityState === "visible") again = setTimeout(connect, wait * (0.75 + Math.random() / 2));
    wait = Math.min(wait * 2, 300000);
  };
}
addEventListener("scroll", () => { clearTimeout(soon); soon = setTimeout(tell, 300); }, { passive: true });
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "visible") connect(); });
// A page brought back from the browser's back-forward cache has lost its line.
addEventListener("pageshow", (e) => { if (e.persisted) connect(); });
addEventListener("pagehide", () => { clearTimeout(again); clearInterval(beat); if (socket) { socket.onclose = null; socket.close(); } });
document.addEventListener("live:throw", (e) => {
  const { y = 0.5, v = 1 } = e.detail || {};
  if (open()) socket.send(JSON.stringify({ t: "plane", y, v }));
});
document.addEventListener("live:ask", (e) => {
  const g = Number((e.detail || {}).g);
  if (open() && g > 0) socket.send(JSON.stringify({ t: "ask", g }));
});
document.addEventListener("live:flash", () => {
  if (open()) socket.send(JSON.stringify({ t: "flash" }));
});
document.addEventListener("live:wave", () => {
  if (open()) socket.send(JSON.stringify({ t: "wave" }));
});
// The page that says who is here was written before this window was counted, so it reads
// itself again once it has been, and again whenever somebody comes or goes.
if (!unplugged && here === "/here" && document.querySelector(".sb-watch")) {
  let seen = -1, revision = 0;
  document.addEventListener("live:here", async (e) => {
    if (e.detail.site === seen) return;
    seen = e.detail.site;
    const request = ++revision;
    try {
      const reply = await fetch("/here", { headers: { accept: "text/html" } });
      const fresh = new DOMParser().parseFromString(await reply.text(), "text/html");
      const says = (doc) => [...doc.querySelectorAll("main p")].find((p) => p.textContent.startsWith("This site is "));
      const now = says(fresh), old = says(document);
      // A slower earlier roll call cannot overwrite the latest one. Take
      // the plate and sentence from a single reply. Leave controls in place.
      const plate = fresh.querySelector("main .sb-watch");
      if (reply.ok && request === revision && now && old && plate) {
        old.textContent = now.textContent;
        document.querySelector("main .sb-watch").replaceWith(plate);
      }
    } catch {}
  });
}
// The look is loaded first, so that it is listening before the room says anything.
const look = new URL("look.js" + new URL(import.meta.url).search, import.meta.url);
// Let the crossing hear the first roll call, even on a cold cache.
const views = [import(look)];
if (/^\/roof(?:\/\d+)?$/.test(here) && document.getElementById("roof")) {
  views.push(import(new URL("roof.js" + new URL(import.meta.url).search, import.meta.url))
    .catch(() => document.getElementById("roof")?.remove()));
}
Promise.allSettled(views).then(connect);
