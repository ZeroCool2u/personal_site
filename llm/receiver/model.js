// Independent browser reference for the plain 4x128 TLM2 checkpoint.
// One KV cache per visit. Classifier and decoder share the final normalized state.
const D=128, F=240, H=32, MAX=64, V=512, C=121;
const f=Math.fround, vec=n=>new Float32Array(n);
const check=(ok)=>{ if(!ok) throw Error('Invalid Relay weight file'); };
function parse(bytes) {
  check(bytes.byteLength===610164);
  const r=new DataView(bytes);
  check(r.getUint32(0)===0x544c4d32 && r.getUint16(4,true)===D && r.getUint16(6,true)===F &&
        r.getUint16(8,true)===4 && r.getUint16(10,true)===4 && r.getUint32(12)===0x00010203);
  let p=16;
  const read=()=>{ const x=r.getFloat32(p,true); p+=4; check(Number.isFinite(x)); return x; };
  const norm=()=>Float32Array.from({length:D},read);
  function matrix(rows,cols) {
    const w=vec(rows*cols);
    for(let j=0;j<rows;j++){
      const scale=read();
      check(scale>0 && Number.isFinite(f(scale*127)));
      for(let i=0;i<cols;i++){
        const n=r.getInt8(p++);
        check(n!==-128);
        w[j*cols+i]=n*scale;
      }
    }
    return w;
  }
  const embedding=matrix(V,D);
  const layers=Array.from({length:4},()=>({
    n:norm(), q:matrix(D,D), k:matrix(D,D), v:matrix(D,D), o:matrix(D,D),
    m:norm(), up:matrix(F,D), down:matrix(D,F), keys:vec(MAX*D), values:vec(MAX*D)
  }));
  const end=norm(), selector=matrix(C,D);
  check(p===bytes.byteLength);
  return {embedding,layers,end,selector};
}
function mul(w,x,out) {
  for(let j=0,p=0;j<out.length;j++){
    let s=0;
    for(let i=0;i<x.length;i++) s=f(s+f(x[i]*w[p++]));
    out[j]=s;
  }
}
function normalize(x,g,out){
  let ss=0;
  for(let i=0;i<D;i++) ss=f(ss+f(x[i]*x[i]));
  const inv=f(1/f(Math.sqrt(f(ss/D+1e-5))));
  for(let i=0;i<D;i++) out[i]=f(x[i]*inv)*g[i];
}
function rotate(x,offset,pos) {
  for(let i=0;i<H/2;i++){
    const t=f(pos/f(10000**(2*i/H))), a=f(Math.cos(t)), b=f(Math.sin(t));
    for(let j=offset+i;j<offset+D;j+=H){
      const u=x[j], v=x[j+H/2];
      x[j]=f(u*a)-f(v*b);
      x[j+H/2]=f(v*a)+f(u*b);
    }
  }
}
function ranked(logits,valid=()=>true){
  const rows=[];
  for(let i=0;i<logits.length;i++) if(valid(i)) rows.push({id:i,logit:logits[i]});
  rows.sort((a,b)=>b.logit-a.logit);
  const z=rows.reduce((s,r)=>s+Math.exp(r.logit-rows[0].logit),0);
  for(const r of rows) r.prob=Math.exp(r.logit-rows[0].logit)/z;
  return rows;
}
export function createEngine(bytes){
  const {embedding,layers,end,selector}=parse(bytes);
  const x=vec(D),u=vec(D),q=vec(D),a=vec(D),out=vec(D),up=vec(F),s=vec(MAX),pick=vec(C),lm=vec(V);
  function step(id,t){
    check(Number.isInteger(id) && id>=0 && id<V && t<MAX);
    x.set(embedding.subarray(id*D,(id+1)*D));
    for(const l of layers){
      normalize(x,l.n,u);
      mul(l.q,u,q);
      mul(l.k,u,l.keys.subarray(t*D,(t+1)*D));
      mul(l.v,u,l.values.subarray(t*D,(t+1)*D));
      rotate(q,0,t);
      rotate(l.keys,t*D,t);
      a.fill(0);
      for(let h=0;h<D;h+=H){
        let max=-Infinity;
        for(let j=0;j<=t;j++){
          let z=0;
          for(let k=h;k<h+H;k++) z=f(z+f(q[k]*l.keys[j*D+k]));
          s[j]=z*f(1/Math.sqrt(H));
          max=Math.max(max,s[j]);
        }
        let sum=0;
        for(let j=0;j<=t;j++) sum=f(sum+(s[j]=f(Math.exp(f(s[j]-max)))));
        for(let j=0;j<=t;j++){
          const p=f(s[j]*f(1/sum));
          for(let k=h;k<h+H;k++) a[k]+=f(p*l.values[j*D+k]);
        }
      }
      mul(l.o,a,out);
      for(let i=0;i<D;i++) x[i]+=out[i];
      normalize(x,l.m,u);
      mul(l.up,u,up);
      for(let i=0;i<F;i++){
        const v=up[i], z=f(.7978846*f(v+f(f(f(.044715*v)*v)*v)));
        up[i]=.5*v*f(1+f(Math.tanh(z)));
      }
      mul(l.down,up,out);
      for(let i=0;i<D;i++) x[i]+=out[i];
    }
    normalize(x,end,out);
  }
  function start(prefix){
    check(prefix.length<=31 && prefix.at(-1)===5 && prefix[0]===1);
    prefix.forEach(step);
  }
  return {
    listen(prefix,limit=5){
      start(prefix);
      mul(selector,out,pick);
      return ranked(pick).slice(0,limit);
    },
    compose(prefix,random=Math.random){
      start(prefix);
      const ids=[], trace=[];
      for(let t=prefix.length;t<MAX;t++){
        mul(embedding,out,lm);
        const choices=ranked(lm,i=>i===2 || (i>=7 && i<16) || i>=27).slice(0,8);
        const weights=choices.map(w=>Math.exp((w.logit-choices[0].logit)/.72));
        let dart=random()*weights.reduce((s,n)=>s+n,0);
        let id=choices[0].id;
        for(let i=0;i<choices.length;i++) if((dart-=weights[i])<=0){ id=choices[i].id;break; }
        if(id===2) break;
        ids.push(id);
        trace.push(choices.slice(0,5));
        step(id,t);
      }
      return {ids,trace};
    }
  };
}
