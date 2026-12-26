// Optional paper view and local verification for the ten printed lines in a v1 receipt.
// All numbers, including the remaining time, belong to the instant of issue.
const paper=`
.cpu-print.oc-paper {
 --ink:#242b25;--green:#146452;--red:#a1331e;--rule:#918d7a;
 color:var(--ink);padding:1.55rem 1.65rem 1.7rem;
 background:repeating-linear-gradient(0deg,#58410905 0 1px,transparent 1px 3px),
 linear-gradient(98deg,#ede7d4,#fffdf0 25%,#f9f4e3 88%,#ede7d7);
 mask:linear-gradient(black,black) center/calc(100% + 1px) calc(100% - 10px) no-repeat,
 conic-gradient(from 135deg at 50% 0,black 90deg,transparent 0) top/10px 5px repeat-x,
 conic-gradient(from -45deg at 50% 100%,black 90deg,transparent 0) bottom/10px 5px repeat-x;
 font-variant-numeric:tabular-nums}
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
/* Keep the original paper and the visitor's copy inside the same tear-off edge. */
.oc-paper [hidden]{display:none!important}
.oc-paper .oc-head small{margin-right:5.2rem}
.oc-paper.oc-changed .oc-head :is(strong,svg){color:var(--red)}
.oc-paper .oc-result{
 --stamp:#605c4c;
 display:grid;grid-template-columns:auto 1fr;align-items:center;gap:3px .65rem;
 border-bottom:1px dashed var(--rule);padding:.85rem 0}
.oc-result[data-check=good]{--stamp:var(--green)}
.oc-result[data-check=bad]{--stamp:var(--red)}
.oc-paper .oc-result b{color:var(--stamp);font-size:.96rem;line-height:1.25}
.oc-paper .oc-result small{font-size:.76rem;line-height:1.35}
.oc-result::before{content:"…";display:grid;place-items:center;grid-row:1/3;
 color:var(--stamp);border:3px double;border-radius:50%;width:2rem;height:2rem;
 font:bold 1.25rem/1 var(--mono);transform:rotate(-9deg)}
.oc-result[data-check=good]::before{content:"✓"}
.oc-result[data-check=bad]::before{content:"×";font-size:1.6rem}
.oc-result[data-check=none]::before{content:"?"}
.oc-tools{display:flex;gap:.35rem;align-items:stretch;flex-wrap:wrap;margin:.8rem 0}
.oc-paper .oc-tools button{
 flex:auto;min-height:2.5rem;background:none;color:inherit;font:bold .79rem/1.2 var(--mono);
 border:1px solid var(--rule);padding:.4rem .5rem;touch-action:manipulation}
.oc-paper .oc-tools .oc-claim{color:var(--red);border-color:currentColor;background:#aa390809}
.oc-paper .oc-tools button:enabled:hover{border-color:var(--ink);background:var(--ink);color:#fff9e5}
.oc-paper .oc-tools .oc-claim:enabled:hover{background:var(--red);border-color:var(--red)}
.oc-paper .oc-tools button:disabled{color:#655f50;border-color:#b7af98;border-style:dashed;cursor:default}
.oc-paper .oc-editor{display:block;margin:0;color:var(--ink);padding:.8rem 0;border-bottom:3px double var(--ink);font-size:.8rem}
.oc-editor textarea{
 width:100%;max-width:100%;padding:.5rem .6rem;resize:vertical;display:block;
 background:#fffdf6;color:#242b25;border:1px solid var(--rule);border-radius:3px;
 margin:.45rem 0 0;white-space:pre-wrap;overflow-wrap:anywhere;font:1rem/1.35 var(--mono);
 height:clamp(10rem,44vh,22rem)}
.oc-editor textarea::selection{color:#fff;background:#125642}
.oc-paper .oc-actions{border-top:1px dashed var(--rule);padding-top:.8rem;display:flex;
 flex-wrap:wrap;gap:.55rem;justify-content:space-between;align-items:center}
.oc-paper .oc-actions a[download="overclock-receipt.txt"]{
 text-decoration:none;display:inline-flex;gap:.42rem;align-items:center;padding:.67rem .83rem;
 border-radius:.2rem;background:var(--ink);color:#fff9e5;font-weight:bold}
.oc-paper a[download="overclock-receipt.txt"]:hover{background:var(--green)}
.oc-paper .oc-actions small{font-size:.74rem;flex:1;min-width:8.4rem}
.oc-paper summary{padding:.7rem 0 .2rem;cursor:pointer;text-decoration:underline;text-underline-offset:.2em}
.oc-paper pre{padding:.72rem 0;border:0;border-block:1px dashed var(--rule);margin:.7rem 0 .85rem;
 font-size:.76rem;line-height:1.4;overflow:visible}
.oc-paper .oc-alt{font-size:.8rem}
.oc-paper .oc-alt p{margin:.75rem 0}
.oc-paper :focus-visible{outline:2px solid var(--green);outline-offset:2px}
@media(max-width:25rem){
 .cpu-print.oc-paper{padding:1.2rem 1rem 1.45rem;font-size:.79rem}
 .oc-paper dl{font-size:.76rem}
 .oc-paper #oc-title{letter-spacing:.04em;font-size:.77rem}
 .oc-paper .oc-head strong{font-size:2rem}
 .oc-paper .oc-seal{width:4.2rem}
 .oc-paper .oc-head small{margin-right:0;padding-bottom:.2rem}
 .oc-paper .oc-issued{font-size:.71rem}
 .oc-paper .oc-tools button{padding-inline:.35rem;font-size:.75rem}
}
@media(max-width:22rem){
 .oc-paper .oc-tools .oc-claim{flex-basis:100%}
 .oc-paper .oc-actions{gap:.4rem}
 .oc-paper .oc-actions a[download]{padding-inline:.55rem}
}
@media(forced-colors:active){
 .cpu-print.oc-paper{mask:none;border:2px solid CanvasText}
 .oc-paper a[download]{text-decoration:underline}
 .oc-paper .oc-tools button:disabled{color:GrayText}
}
`;

// The one SSHSIG format issued by receipt.rs. Read the authorized Ed25519
// key independently. The key enclosed in the receipt cannot authorize itself.
const signer="/.well-known/allowed-signers";
const u32=n=>String.fromCharCode(n>>>24,n>>>16&255,n>>>8&255,n&255);
const field=s=>u32(s.length)+s;
const bytes=s=>Uint8Array.from(s,c=>c.charCodeAt(0));

async function checker(armor,signal){
  const subtle=globalThis.crypto?.subtle;
  if(!subtle)throw Error();
  const res=await fetch(signer,{signal,credentials:"omit",redirect:"error",cache:"no-cache"});
  if(res.status!==200)throw Error();
  // Accept only this site's v1 signer record, including its namespace.
  const match=/^overclock@theolinnemann\.com namespaces="overclock-receipt" ssh-ed25519 ([A-Za-z0-9+/]{68})\n?$/.exec(await res.text());
  if(!match)throw Error();
  const blob=atob(match[1]), type=field("ssh-ed25519");
  if(!blob.startsWith(type+u32(32))||blob.length!==51)throw Error();
  const key=await subtle.importKey("raw",bytes(blob.slice(-32)),"Ed25519",false,["verify"]);
  const encoded=/^-----BEGIN SSH SIGNATURE-----\n([A-Za-z0-9+/=\n]+)\n-----END SSH SIGNATURE-----\n$/.exec(armor);
  if(!encoded)throw Error();
  const packet=atob(encoded[1]);
  const context=field("overclock-receipt")+field("")+field("sha512");
  const header="SSHSIG"+u32(1)+field(blob)+context+u32(type.length+4+64)+type+u32(64);
  // Check every field, including the embedded public key, and reject trailing data.
  if(packet.length!==header.length+64||!packet.startsWith(header))return null;
  const signature=bytes(packet.slice(header.length));
  const prefix=bytes("SSHSIG"+context+u32(64));
  return async copy=>{
    const digest=await subtle.digest("SHA-512",new TextEncoder().encode(copy));
    const message=new Uint8Array(prefix.length+64);
    message.set(prefix);
    message.set(new Uint8Array(digest),prefix.length);
    return subtle.verify("Ed25519",key,signature,message);
  };
}

function checkCopy(slip,get,original,armor){
  const ink=get(".oc-result"), label=ink.querySelector("b"), why=ink.querySelector("small");
  const face=get(".oc-face"), editor=get(".oc-editor"), input=get("textarea");
  const edit=get(".oc-edit"), claim=get(".oc-claim"), restore=get(".oc-restore");
  const speed=get(".oc-head strong"), speedAtIssue=speed.textContent;
  // The printed summary can show the original or this one change. Arbitrary
  // edits stay in the text view, never interpolated into the printed facts.
  const raised=original.replace(/^speed: [^\n]+$/m,"speed: 8.50 GHz");
  const job=new AbortController();
  let revision=0;
  const timeout=setTimeout(()=>job.abort(),8000);
  slip.addEventListener("close",()=>{++revision;job.abort()},{once:true});
  const ready=checker(armor,job.signal).finally(()=>clearTimeout(timeout));

  function stamp(state,title,description){
    ink.dataset.check=state;
    label.textContent=title;
    why.textContent=description;
  }
  async function check(){
    const turn=++revision, copy=input.value;
    const changed=copy!==original;
    slip.classList.toggle("oc-changed",changed);
    get(".oc-seal text").textContent=changed?"COPY":"DRY ICE";
    speed.textContent=copy===raised?"8.50 GHz":speedAtIssue;
    restore.disabled=!changed&&editor.hidden;
    claim.disabled=changed;
    stamp("pending","Checking signature…","Checking in this tab.");
    try{
      const verify=await ready;
      if(turn!==revision||!slip.open)return;
      if(!verify){
        stamp("bad","Signature invalid","Signature or signing key does not match.");
        return;
      }
      const valid=await verify(copy);
      if(turn!==revision||!slip.open)return;
      if(valid)stamp("good","Signature valid","Checked here with the site’s key.");
      else stamp("bad","Signature invalid",changed?"The signed text has changed.":"This text does not match the signature.");
    }catch{
      if(turn===revision&&slip.open)stamp("none","Couldn’t check here","Save and check with ssh-keygen.");
    }
  }
  function writing(on){
    face.hidden=on;
    editor.hidden=!on;
    edit.hidden=claim.hidden=on;
    restore.textContent=on?"Restore original":"Restore";
  }
  input.value=original;
  input.addEventListener("input",check);
  claim.onclick=()=>{
    input.value=raised;
    check();
    restore.focus({preventScroll:true});
  };
  edit.onclick=()=>{
    writing(true);
    restore.disabled=false;
    input.focus();
    const start=input.value.indexOf("\nspeed: ")+8;
    input.setSelectionRange(start,start+4);
    if(input.clientHeight>220)input.scrollTop=0;
  };
  restore.onclick=()=>{
    const focus=editor.hidden?claim:edit;
    input.value=original;
    writing(false);
    check();
    focus.focus({preventScroll:true});
  };
  check();
}

export function printReceipt(slip,text,save) {
  const status=slip.querySelector("[role=status]");
  const raw=text.textContent;
  const cut=raw.indexOf("-----BEGIN SSH SIGNATURE-----\n");
  const original=raw.slice(0,cut), armor=raw.slice(cut);
  const lines=original.split("\n");
  const fields=["site","issued","clock","speed","temp","ice","needed","hold","key"];
  if(cut<0||lines.length!==11||lines[10]!==""||
     fields.some((name,i)=>!lines[i+1].startsWith(name+": "))){
    status.textContent="Couldn’t check here. Unexpected receipt format.";
    return;
  }
  const [site,issued,clock,speed,temp,ice,needed,hold]=
    fields.map((name,i)=>lines[i+1].slice(name.length+2));
  let host;
  try{host=new URL(site).host}catch{
    status.textContent="Couldn’t check here. Unexpected site address.";
    return;
  }
  const sec=parseInt(hold,10);
  const view=document.createElement("div");
  view.innerHTML=`
    <style>${paper}</style>
    <div class="oc-face">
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
    </div>
    <label class="oc-editor" hidden>Edit a character. Changes stay here.
      <textarea rows="10" spellcheck="false" autocomplete="off" autocorrect="off"
        autocapitalize="off" aria-label="Edit the ten signed lines"></textarea>
    </label>
    <div class="oc-result" role="status" aria-atomic="true"><b></b><small></small></div>
    <div class="oc-tools">
      <button type="button" class="oc-claim">Claim 8.50 GHz</button>
      <button type="button" class="oc-edit">Edit text</button>
      <button type="button" class="oc-restore" disabled>Restore</button>
    </div>
    <div class="oc-actions"><small>Save keeps the original.</small></div>
    <details class="oc-alt"><summary>Signed text &amp; independent check</summary>
      <p>Save the original and <a href="/.well-known/allowed-signers" download="allowed-signers">save the public Ed25519 key</a> in the same folder. Run these commands there to check the saved file.</p>
      <pre>sed -n '11,$p' overclock-receipt.txt &gt; receipt.sig
head -n 10 overclock-receipt.txt | ssh-keygen -Y verify -f allowed-signers -I overclock@theolinnemann.com -n overclock-receipt -s receipt.sig</pre>
    </details>`;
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
  status.hidden=true;
  slip.classList.add("oc-paper");
  checkCopy(slip,get,original,armor);
}
