// Optional typesetting for the ten printed lines in a v1 receipt.
// All numbers, including the remaining time, belong to the instant of issue.
const paper=`
.cpu-print.oc-paper {
 --ink:#242b25;--green:#146452;--rule:#918d7a;
 color:var(--ink);padding:1.55rem 1.65rem 1.7rem;
 background:repeating-linear-gradient(0deg,#58410905 0 1px,transparent 1px 3px),
 linear-gradient(98deg,#ede7d4,#fffdf0 25%,#f9f4e3 88%,#ede7d7);
 mask:linear-gradient(black,black) center/calc(100% + 1px) calc(100% - 10px) no-repeat,
 conic-gradient(from 135deg at 50% 0,black 90deg,transparent 0) top/10px 5px repeat-x,
 conic-gradient(from -45deg at 50% 100%,black 90deg,transparent 0) bottom/10px 5px repeat-x;
 font-variant-numeric:tabular-nums}
.oc-paper .oc-ready{position:absolute;width:1px;height:1px;clip-path:inset(50%);overflow:hidden}
.oc-paper #oc-title{font-size:.82rem;letter-spacing:.09em;text-transform:uppercase}
.oc-paper .oc-title{border-bottom:3px double var(--ink);padding-bottom:.55rem}
.oc-paper .oc-close{padding:.32rem .55rem;min-height:32px;font-size:.77rem}
.oc-paper .oc-close:hover{color:#fff;background:var(--ink)}
.oc-paper .oc-head{position:relative;padding-top:.85rem;line-height:1.35}
.oc-paper .oc-head small{display:block;font-size:.75rem}
.oc-paper .oc-head strong{display:block;font-size:2.32rem;letter-spacing:-.07em;margin:.12rem 0}
.oc-paper .oc-seal{position:absolute;width:5rem;right:.15rem;bottom:0;transform:rotate(-11deg);color:var(--green)}
.oc-paper dl{margin:1rem 0 0;padding:.75rem 0;border-block:1px dashed var(--rule);
 display:grid;grid-template-columns:auto 1fr;gap:.45rem .45rem;font-size:.83rem}
.oc-paper dd{margin:0;text-align:right;font-weight:650}
.oc-paper .oc-issued{display:flex;flex-wrap:wrap;gap:.25rem;justify-content:space-between;padding:.78rem 0;
 font-size:.76rem;border-bottom:3px double var(--ink)}
.oc-paper .oc-actions{margin-top:1rem;position:relative;min-height:2.65rem}
.oc-paper summary{width:max-content;max-width:calc(100% - 7.4rem);padding:.69rem 0;cursor:pointer;text-decoration:underline;text-underline-offset:.2em}
.oc-paper a[download="overclock-receipt.txt"]{position:absolute;top:0;right:0;text-decoration:none;
 display:inline-flex;gap:.42rem;align-items:center;padding:.7rem .85rem;
 border-radius:.2rem;background:var(--ink);color:#fff9e5;font-weight:bold}
.oc-paper a[download="overclock-receipt.txt"]:hover{background:var(--green)}
.oc-paper pre{padding:.72rem 0;border:0;border-block:1px dashed var(--rule);margin:.7rem 0 .85rem;
 font-size:.72rem;line-height:1.4;overflow:visible}
.oc-paper :focus-visible{outline:2px solid var(--green);outline-offset:2px}
@media(max-width:25rem){
 .cpu-print.oc-paper{padding:1.2rem 1rem 1.45rem;font-size:.79rem}
 .oc-paper dl{font-size:.76rem}
 .oc-paper #oc-title{letter-spacing:.04em;font-size:.77rem}
 .oc-paper .oc-head strong{font-size:2rem}
 .oc-paper .oc-seal{width:4.2rem}
 .oc-paper .oc-issued{font-size:.71rem}
}
@media(forced-colors:active){.cpu-print.oc-paper{mask:none;border:2px solid CanvasText}.oc-paper a[download]{text-decoration:underline}}
`;

export function printReceipt(slip,text,save) {
  const lines=text.textContent.split("\n");
  const [site,issued,clock,speed,temp,ice,needed,hold]=
    ["site","issued","clock","speed","temp","ice","needed","hold"].map((key,i)=>{
      const prefix=key+": ";
      if(!lines[i+1].startsWith(prefix))throw Error("Unexpected receipt");
      return lines[i+1].slice(prefix.length);
    });
  const host=new URL(site).host;
  const sec=parseInt(hold,10);
  const view=document.createElement("div");
  view.innerHTML=`
    <style>${paper}</style>
    <div class="oc-head">
      <small></small><strong></strong><span></span>
      <svg class="oc-seal" viewBox="0 0 88 88" aria-hidden="true">
        <g fill="none" stroke="currentColor">
          <circle cx="44" cy="44" r="41" stroke-width="2.5"/>
          <circle cx="44" cy="44" r="36.5" stroke-width="1.5" stroke-dasharray="2 2"/>
          <g stroke-width="2.1" stroke-linecap="round">
            ${Array.from({length:6},(_,i)=>`<path transform="translate(44 35) rotate(${i*60})" d="M0 0V-20M-5-16L0-11L5-16M-7-4L0-8L7-4"/>`).join("")}
          </g>
        </g>
        <text x="44" y="67" font-size="11" font-weight="bold" text-anchor="middle" fill="currentColor">DRY ICE</text>
      </svg>
    </div>
    <dl><dt>CPU temp</dt><dd></dd><dt>Dry ice</dt><dd></dd><dt>Needed</dt><dd></dd><dt>Est. hold</dt><dd></dd></dl>
    <div class="oc-issued"><span>Issued UTC</span><time></time></div>
    <div class="oc-actions"><details><summary>Signed text</summary>
      <a href="/.well-known/allowed-signers" download="allowed-signers">Save public key</a>
    </details></div>`;
  const get=selector=>view.querySelector(selector);
  get("small").textContent=host;
  get("strong").textContent=speed;
  get(".oc-head span").textContent=clock.replace("x","×")+" page clock";
  const values=[temp.replace(" C"," °C"),ice,needed,sec>=60?Math.floor(sec/60)+" min "+sec%60+" s":hold];
  view.querySelectorAll("dd").forEach((dd,i)=>dd.textContent=values[i]);
  get("time").dateTime=issued;
  get("time").textContent=issued.replace("T"," ").replace("Z","");
  save.insertAdjacentHTML("afterbegin",`<svg aria-hidden="true" width="15" height="16" viewBox="0 0 15 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M7.5 1v10m-4-4 4 4 4-4M1 11v4h13v-4"/></svg>`);
  get("summary").after(text);
  get(".oc-actions").append(save);
  slip.querySelector(".oc-copy").replaceChildren(view);
  slip.querySelector("[role=status]").className="oc-ready";
  slip.classList.add("oc-paper");
}
