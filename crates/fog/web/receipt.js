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
.oc-paper .oc-head strong{display:block;width:fit-content;font-size:2.32rem;letter-spacing:-.07em;margin:.12rem 0}
.oc-paper .oc-seal{position:absolute;width:5rem;right:.15rem;bottom:0;transform:rotate(-11deg);color:var(--green)}
.oc-paper dl{margin:1rem 0 0;padding:.75rem 0;border-block:1px dashed var(--rule);
 display:grid;grid-template-columns:auto 1fr;gap:.45rem .45rem;font-size:.83rem}
.oc-paper dd{justify-self:end;margin:0;text-align:right;font-weight:650}
.oc-paper .oc-issued{display:flex;flex-wrap:wrap;gap:.25rem;justify-content:space-between;padding:.78rem 0;
 font-size:.76rem;border-bottom:3px double var(--ink)}
/* Keep the original paper and the visitor's copy inside the same tear-off edge. */
.oc-paper [hidden]{display:none!important}
.oc-paper .oc-head small{margin-right:5.2rem}
.oc-paper.oc-changed .oc-head svg,.oc-paper .oc-altered{color:var(--red)}
.oc-paper .oc-altered{outline:1px dashed currentColor;outline-offset:2px}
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
.oc-result[data-check=lf]::before{content:"LF";font-size:.8rem}
.oc-result[data-check=none]::before{content:"?"}
.oc-tools{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.4rem;margin:.7rem 0}
.oc-editor:not([hidden])~.oc-tools{grid-template-columns:1fr}
.oc-paper .oc-tools button{
 min-height:2.5rem;background:none;color:inherit;font:bold .79rem/1.2 var(--mono);
 border:1px solid var(--rule);padding:.4rem .5rem;touch-action:manipulation}
.oc-paper .oc-tools .oc-nudge{color:var(--red);border-color:currentColor;background:#aa390809}
.oc-paper .oc-tools button:enabled:hover{border-color:var(--ink);background:var(--ink);color:#fff9e5}
.oc-paper .oc-tools .oc-nudge:enabled:hover{background:var(--red);border-color:var(--red)}
.oc-paper .oc-tools button:disabled{color:#655f50;border-color:#b7af98;border-style:dashed;cursor:default}
.oc-paper .oc-editor{display:block;margin:0;color:var(--ink);padding:.8rem 0;border-bottom:3px double var(--ink);font-size:.8rem}
.oc-editor textarea{
 width:100%;max-width:100%;padding:.5rem .6rem;resize:vertical;display:block;
 background:#fffdf6;color:#242b25;border:1px solid var(--rule);border-radius:3px;
 margin:.45rem 0 0;white-space:pre-wrap;overflow-wrap:anywhere;font:1rem/1.35 var(--mono);
 height:clamp(9rem,42vh,22rem);height:clamp(9rem,92dvh - 27rem,22rem)}
.oc-endings{display:block;font-size:.75rem;margin-top:.38rem}
.oc-editor textarea::selection{color:#fff;background:#125642}
.oc-paper .oc-actions{border-top:1px dashed var(--rule);padding-top:.8rem;display:flex;
 flex-wrap:wrap;gap:.35rem;justify-content:space-between;align-items:center}
.oc-paper .oc-actions a[download="overclock-receipt.txt"]{
 font-size:.8rem;text-decoration:none;display:inline-flex;gap:.42rem;align-items:center;padding:.67rem .83rem;
 border-radius:.2rem;background:var(--ink);color:#fff9e5;font-weight:bold}
.oc-paper a[download="overclock-receipt.txt"]:hover{background:var(--green)}
.oc-paper .oc-edited{font-weight:bold;font-size:.79rem;text-underline-offset:.2em;color:var(--red);padding:.6rem 0}
.oc-paper .oc-alt code{background:none;padding:0;font:inherit;font-weight:bold;color:var(--ink)}
.oc-paper summary{padding:.6rem 0;cursor:pointer;text-decoration:underline;text-underline-offset:.2em}
.oc-paper pre{padding:.72rem 0;border:0;border-block:1px dashed var(--rule);margin:.7rem 0 .85rem;
 font-size:.76rem;line-height:1.4;overflow:visible}
.oc-paper .oc-alt{font-size:.8rem;border-bottom:1px dashed var(--rule)}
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

// A textarea folds CRLF and bare CR to LF. Show each CR the clipboard
// actually supplied as a single visible character. The signed copy keeps
// the original byte. Both strings have the same selection offsets.
const showCR=s=>s.replaceAll("\r","␍");
function editCopy(input,read,update){
  input.addEventListener("paste",event=>{
    const pasted=event.clipboardData?.getData("text/plain");
    if(!pasted || !event.cancelable || !(pasted.includes("\r")||read().includes("\r")))return;
    event.preventDefault();
    const start=input.selectionStart,end=input.selectionEnd;
    const copy=read();
    input.setRangeText(showCR(pasted),start,end,"end");
    update(copy.slice(0,start)+pasted+copy.slice(end));
  });
  input.addEventListener("input",()=>{
    const old=read(), shown=showCR(old), text=input.value;
    if(!old.includes("\r")){update(text);return}
    // Keep CRs outside the edited range, including in a mixed-ending paste.
    // A literal ␍ typed into an ordinary line stays a literal glyph.
    let start=0,tail=0;
    while(start<text.length && shown[start]===text[start])start++;
    while(tail<Math.min(text.length,old.length)-start &&
      shown[old.length-1-tail]===text[text.length-1-tail])tail++;
    update(old.slice(0,start)+text.slice(start,text.length-tail)+old.slice(old.length-tail));
  });
}

function checkCopy(slip,get,original,armor){
  const ink=get(".oc-result"), label=ink.querySelector("b"), why=ink.querySelector("small");
  const face=get(".oc-face"), editor=get(".oc-editor"), input=get("textarea");
  const edit=get(".oc-edit"), claim=get(".oc-claim"), restore=get(".oc-restore");
  const nudge=get(".oc-nudge"), edited=get(".oc-edited");
  const speed=get(".oc-head strong"), speedAtIssue=speed.textContent;
  const temp=get(".oc-face dd"), tempAtIssue=temp.textContent;
  // Stay within a single decimal digit, including when the tenths place is zero.
  const tenth=tempAtIssue.replace(/\d(?= °C$)/,d=>{
    const step=d==="0"||tempAtIssue==="-0.1 °C"?1:-1;
    return String(Number(d)+step);
  });
  const nudged=original.replace(/^temp: -?\d+\.\d C$/m,"temp: "+tenth.replace("°C","C"));
  const raised=original.replace(/^speed: [^\n]+$/m,"speed: 8.50 GHz");
  const job=new AbortController();
  let revision=0, draft=original;
  const timeout=setTimeout(()=>job.abort(),8000);
  function dropLink(){
    if(edited.hasAttribute("href"))URL.revokeObjectURL(edited.href);
    edited.removeAttribute("href");
    edited.hidden=true;
  }
  slip.addEventListener("close",()=>{++revision;job.abort();dropLink()},{once:true});
  const ready=checker(armor,job.signal).finally(()=>clearTimeout(timeout));

  function stamp(state,title,description){
    ink.dataset.check=state;
    label.textContent=title;
    why.textContent=description;
  }
  async function check(copy){
    const turn=++revision, changed=copy!==original;
    draft=copy;
    dropLink();
    if(changed){
      // Same text bytes as the local check, followed by the original armor.
      // Do not append even a single LF if the visitor removed the last one.
      edited.href=URL.createObjectURL(new Blob([copy,armor],{type:"text/plain;charset=utf-8"}));
      edited.hidden=false;
    }
    slip.classList.toggle("oc-changed",changed);
    get(".oc-seal text").textContent=changed?"COPY":"DRY ICE";
    speed.textContent=copy===raised?"8.50 GHz":speedAtIssue;
    speed.classList.toggle("oc-altered",copy===raised && changed);
    temp.textContent=copy===nudged?tenth:tempAtIssue;
    temp.classList.toggle("oc-altered",copy===nudged && changed);
    restore.disabled=!changed&&editor.hidden;
    restore.textContent=editor.hidden?"Restore":changed?"Restore original":"Done";
    claim.disabled=nudge.disabled=changed;
    get(".oc-endings").textContent=copy.includes("\r")
      ?"␍ marks each carriage return included in the check."
      :"Pasting can turn Windows line endings (CRLF) into LF.";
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
      if(valid && !editor.hidden && !copy.includes("\r")){
        stamp("lf","Matches here with LF","Use ssh-keygen to check the file itself.");
      }else if(valid){
        stamp("good","Signature matches","Checked in your browser with the site’s key.");
      }else if(copy.includes("\r")){
        stamp("bad","Signature invalid","This copy has carriage returns. The slip uses LF only.");
      }else{
        stamp("bad","Signature invalid",changed?"The signed text has changed.":"This text does not match the signature.");
      }
    }catch{
      if(turn===revision&&slip.open)stamp("none","Couldn’t check here","Save and check with ssh-keygen.");
    }
  }
  function writing(on){
    face.hidden=on;
    editor.hidden=!on;
    edit.hidden=claim.hidden=on;
    nudge.hidden=on||nudged===original;
  }
  input.value=original;
  editCopy(input,()=>draft,check);
  nudge.textContent="Try "+tenth;
  let last=edit;
  function change(button,copy){
    last=button;
    input.value=copy;
    check(copy);
    restore.focus({preventScroll:true});
  }
  nudge.onclick=()=>change(nudge,nudged);
  claim.onclick=()=>change(claim,raised);
  edit.onclick=()=>{
    last=edit;
    writing(true);
    check(draft);
    input.focus();
    const at=input.value.indexOf("\ntemp: ")+7+tempAtIssue.indexOf(".")+1;
    input.setSelectionRange(at,at+1);
    if(input.clientHeight>220)input.scrollTop=0;
  };
  restore.onclick=()=>{
    input.value=original;
    writing(false);
    check(original);
    last.focus({preventScroll:true});
  };
  writing(false);
  check(original);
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
        autocapitalize="off" aria-label="Edit the ten signed lines" aria-describedby="oc-endings"></textarea>
      <span class="oc-endings" id="oc-endings"></span>
    </label>
    <details class="oc-alt"><summary>Check the file with ssh-keygen</summary>
      <p>Save a slip and <a href="/.well-known/allowed-signers" download="allowed-signers">the public key</a> in the same folder. For the edited copy, change the first line to <code>file=overclock-edited.txt</code>.</p>
      <pre class="oc-command"></pre>
      <b>Original slip</b>
    </details>
    <div class="oc-result" role="status" aria-atomic="true"><b></b><small></small></div>
    <div class="oc-tools">
      <button type="button" class="oc-nudge"></button>
      <button type="button" class="oc-claim">Claim 8.50 GHz</button>
      <button type="button" class="oc-edit">Edit text</button>
      <button type="button" class="oc-restore" disabled>Restore</button>
    </div>
    <div class="oc-actions"><a class="oc-edited" download="overclock-edited.txt" hidden>Save edited copy</a></div>`;
  const get=selector=>view.querySelector(selector);
  get("small").textContent=host;
  get("strong").textContent=speed;
  get(".oc-head span").textContent=clock.replace("x","×")+" page clock";
  const values=[temp.replace(" C"," °C"),ice,needed,sec>=60?Math.floor(sec/60)+" min "+sec%60+" s":hold];
  view.querySelectorAll("dd").forEach((dd,i)=>dd.textContent=values[i]);
  get("time").dateTime=issued;
  get("time").textContent=issued.replace("T"," ").replace("Z","");
  save.insertAdjacentHTML("afterbegin",`<svg aria-hidden="true" width="15" height="16" viewBox="0 0 15 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M7.5 1v10m-4-4 4 4 4-4M1 11v4h13v-4"/></svg>`);
  // Split at the byte boundary even when an edit adds lines or removes the final LF.
  const size=new TextEncoder().encode(armor).length;
  get(".oc-command").textContent=`file=overclock-receipt.txt
tail -c ${size} "$file" > receipt.sig
n=$(wc -c < "$file")
dd if="$file" bs=1 count=$((n - ${size})) |
  ssh-keygen -Y verify -f allowed-signers -I overclock@theolinnemann.com -n overclock-receipt -s receipt.sig`;
  get(".oc-alt").append(text);
  save.lastChild.textContent="Save original";
  get(".oc-actions").prepend(save);
  slip.querySelector(".oc-copy").replaceChildren(view);
  status.hidden=true;
  slip.classList.add("oc-paper");
  checkCopy(slip,get,original,armor);
}
