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
// To throw one, dispatch on `document`:
//   new CustomEvent("live:throw", { detail: { y, v } })   y: 0 top to 1 bottom of the window; v: 0.2 to 3
const where = () => {
  const room = document.documentElement.scrollHeight - innerHeight;
  return room > 0 ? Math.min(1, Math.max(0, scrollY / room)) : 0;
};
let socket, said = -1, soon, again;
const open = () => socket && socket.readyState === 1;
const tell = () => {
  const y = Math.round(where() * 1000) / 1000;
  if (open() && y !== said) { said = y; socket.send(JSON.stringify({ t: "at", y })); }
};
function connect() {
  clearTimeout(again);
  if (socket && socket.readyState < 2) return;
  const scheme = location.protocol === "https:" ? "wss:" : "ws:";
  socket = new WebSocket(`${scheme}//${location.host}/live?p=${encodeURIComponent(location.pathname)}`);
  socket.onopen = () => { said = -1; tell(); };
  socket.onmessage = (e) => {
    let m; try { m = JSON.parse(e.data); } catch { return; }
    if (m && (m.t === "here" || m.t === "plane")) document.dispatchEvent(new CustomEvent("live:" + m.t, { detail: m }));
  };
  // If the line drops, try again after a while: not at once, and not everybody together.
  socket.onclose = () => { again = setTimeout(connect, 5000 + Math.random() * 10000); };
}
addEventListener("scroll", () => { clearTimeout(soon); soon = setTimeout(tell, 400); }, { passive: true });
// A page brought back from the browser's back-forward cache has lost its line.
addEventListener("pageshow", (e) => { if (e.persisted) connect(); });
addEventListener("pagehide", () => { clearTimeout(again); if (socket) { socket.onclose = null; socket.close(); } });
document.addEventListener("live:throw", (e) => {
  const { y = 0.5, v = 1 } = e.detail || {};
  if (open()) socket.send(JSON.stringify({ t: "plane", y, v }));
});
// The page that says who is here was written before this window was counted, so it reads
// itself again once it has been, and again whenever somebody comes or goes.
if (location.pathname === "/here") {
  let seen = -1;
  document.addEventListener("live:here", async (e) => {
    if (e.detail.site === seen) return;
    seen = e.detail.site;
    try {
      const reply = await fetch("/here", { headers: { accept: "text/html" } });
      const fresh = new DOMParser().parseFromString(await reply.text(), "text/html");
      const says = (doc) => [...doc.querySelectorAll("main p")].find((p) => p.textContent.startsWith("This site is "));
      const now = says(fresh), old = says(document);
      if (now && old) old.textContent = now.textContent;
    } catch {}
  });
}
// The look is loaded first, so that it is listening before the room says anything.
const look = new URL("look.js" + new URL(import.meta.url).search, import.meta.url);
import(look).catch(() => {}).finally(connect);
