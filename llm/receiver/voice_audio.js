// The recording dial always plays a whole file. Free builds its own call
// from syllables. The fixed instrument is independent of the question.
import {reeds} from './reeds.js';
import {fetchVerified} from './store.js';

const clips=entry=>entry.clips.map(s=>Number(s.slice(1)));
const endMark=/^[.,!?:/\n]$/;

function score(tokens,ids){
  const phrases=[];
  let phrase=[];
  for(const [i,id] of ids.entries()){
    const entry=tokens[id];
    if(id>=27) phrase.push({i,id,entry});
    if(endMark.test(entry.token)||phrase.length===7||i===ids.length-1){
      if(phrase.length) phrases.push({words:phrase,end:endMark.test(entry.token)?entry.token:'.'});
      phrase=[];
    }
  }
  if(!phrases.length) return [];
  const notes=[];
  let previous=-1,close=-1,clause=0;
  // Common particles use several neighbouring vowels so "the … / the …"
  // has a recognisable sound without replaying the same onset twice.
  const alternatives={the:[20,9,3,14,12],is:[25,22,19,26,17],a:[12,21,10],in:[22,23,7],
                      has:[27,24,11],on:[0,4,1],it:[16,18,23],of:[0,1,15]};
  for(const {words,end} of phrases){
    const n=words.length, interrogative=end==='?', stop=end==='!';
    const seed=words.reduce((s,w)=>(s*31+w.id)>>>0,13+clause++);
    for(const [index,{i,entry}] of words.entries()){
      const slots=clips(entry);
      const last=index===n-1;
      const speed=1+(entry.pitch-1)*.42+(index/n-.5)*.025;
      const weak=/^(a|the|of|to|is|at|in|on|for|it|an|has|was|and)$/.test(entry.token);
      // A run has its own attack, a connected middle and a natural release.
      // Small words borrow time from their vowel. The pulse stays low.
      if(!last||n<=2||(n<=4&&slots.length>1)){
        const variants=alternatives[entry.token];
        let s=variants?variants[(seed+index)%variants.length]:slots[0];
        if(previous===s) s=(s+5)%32;
        const span=(n<=2?630:n<=4?560:432)+(weak?-78:2)+((seed>>>(index*3))%92);
        const stress=((seed>>>(index*3))%4)/25;
        const breakAfter=n>=4&&(index===1+(seed%2))&&((seed&4)||n>=6);
        notes.push({i,s,speed:speed*(1.035-stress*.55),span,level:weak ? .70+stress : .96+stress,
                    dip:breakAfter?37:0});
        previous=s;
      }
      if(!last&&slots.length>1&&n<=3){
        const s=slots[1]===previous?(previous+11)%32:slots[1];
        notes.push({i,s,speed:speed*.995,span:443,level:.93});
        previous=s;
      }
      if(last){
        const base=stop?44:interrogative?40:32;
        const count=base===32?8:4;
        let s=base+((seed+slots.at(-1))%count);
        if(s===close) s=base+((s-base+1)%count);
        notes.push({i,s,speed:speed*(stop?1.04:interrogative?1.02:.984),
                    level:1,gap:end===','?110:end==='/'?296:394});
        previous=-1;close=s;
      }
    }
  }
  return notes;
}

// Find the closest in-phase join in a single bass cycle. Use one offset
// for both ears. The two waveforms meet at the centre of a raised cosine.
function align(left,right,at,next,overlap,ms){
  let best=-Infinity,shift=0;
  for(let d=-Math.round(ms*12);d<=ms*12;d+=Math.max(1,Math.round(ms*.55))){
    let xy=0,xx=0;
    for(let k=0;k<overlap;k+=Math.max(1,Math.round(ms*.75))){
      const a=left[at+d+k]+right[at+d+k];
      const b=next[0][k]+next[1][k];
      xy+=a*b;
      xx+=a*a;
    }
    const fit=xy/Math.sqrt(xx+.001);
    if(fit>best){best=fit;shift=d;}
  }
  return at+shift;
}

function draw(note,kit,ms){
  const [offset,length,stress,gain]=reeds.marks[note.s];
  const closing=note.gap!==undefined;
  const span=closing?length:Math.min(length,note.span*note.speed);
  const crop=closing?0:Math.min(52,(length-span)*.22);
  const n=Math.floor(span*ms/note.speed);
  const out=[new Float32Array(n),new Float32Array(n)];
  if(kit){
    for(let c=0;c<2;c++){
      const src=kit.getChannelData(c), dst=out[c];
      for(let j=0;j<n;j++){
        const p=(offset+crop)*ms+j*note.speed;
        const t=p|0;
        dst[j]=((1-(p-t))*src[t]+(p-t)*src[t+1])*gain;
      }
    }
  }else oscillator(out,note,ms,stress);
  return {out,n,release:Math.round(stress*ms/note.speed)};
}

function render(ctx,kit,notes,count){
  if(!notes.length) throw Error('No voiced tokens');
  const ms=ctx.sampleRate/1000;
  const onset=new Array(count);
  const capacity=Math.ceil(ms*(100+notes.reduce((v,n)=>v+(n.span||2250)+120,0)));
  const dst=[new Float32Array(capacity),new Float32Array(capacity)];
  let head=0,total=0,joined=false;
  for(const note of notes){
    const {out,n,release}=draw(note,kit,ms);
    const overlap=Math.round(ms*109);
    const start=joined?align(...dst,head-overlap,out,overlap,ms):head;
    const fade=joined?head-start:Math.round(ms*19);
    const fadeOut=Math.round(ms*(note.gap?45:note.dip?92:8));
    onset[note.i]??=(start+fade/2)/ctx.sampleRate;
    for(let j=0;j<n;j++){
      const w=j<fade ? .5-.5*Math.cos(Math.PI*j/fade) : 1;
      const level=note.level*w*Math.min(1,(n-1-j)/fadeOut);
      const index=start+j;
      for(let c=0;c<2;c++) dst[c][index]=(joined&&j<fade?1-w:1)*dst[c][index]+level*out[c][j];
    }
    total=Math.max(total,start+n);
    joined=note.gap===undefined&&!note.dip;
    head=note.gap?start+release+Math.round(ms*note.gap):start+n+Math.round(ms*(note.dip||0));
  }
  // Carry punctuation through the end of its syllable, never beyond the call.
  let next=(total-Math.round(ms*80))/ctx.sampleRate;
  for(let i=count-1;i>=0;i--){
    if(onset[i]===undefined) onset[i]=next;
    else next=onset[i];
  }
  const buffer=ctx.createBuffer(2,total,ctx.sampleRate);
  let peak=0,power=0;
  const bass=1-Math.exp(-2*Math.PI*172/ctx.sampleRate);
  const air=1-Math.exp(-2*Math.PI*4650/ctx.sampleRate);
  for(const samples of dst){
    // Restore the resonant middle of the call, particularly on small speakers.
    let low=0,top=0;
    for(let i=0;i<total;i++){
      low+=bass*(samples[i]-low);
      top+=air*(samples[i]-top);
      samples[i]=top-.216*low;
      peak=Math.max(peak,Math.abs(samples[i]));
      power+=samples[i]*samples[i];
    }
  }
  if(!(peak>0&&peak<10)) throw Error('Silent or invalid instrument');
  const trim=Math.min(.94/peak,.143/Math.sqrt(power/(2*total)));
  for(let c=0;c<2;c++){
    const dest=buffer.getChannelData(c);
    for(let j=0;j<total;j++) dest[j]=dst[c][j]*trim;
  }
  return {buffer,onset};
}

export class BoardVoice {
  constructor(map){this.tokens=map.tokens}
  async unlock(){
    if(!this.ctx) this.ctx=new (window.AudioContext||window.webkitAudioContext)();
    if(this.ctx.state!=='running') await this.ctx.resume();
  }
  async prepare(signal){
    if(this.kit) return;
    const bytes=await fetchVerified('../audio/'+reeds.file,reeds.sha256,signal);
    if(signal.aborted) return;
    const kit=await this.ctx.decodeAudioData(bytes);
    // The digest already identifies this instrument. Allow end padding
    // or trimming of the final guard, but never read across a missing cut.
    const [start,length]=reeds.marks.at(-1);
    if(kit.numberOfChannels!==2 || kit.length < Math.ceil((start+length)*kit.sampleRate/1000)+1)
      throw Error('Incomplete instrument');
    if(!signal.aborted) this.kit=kit;
  }
  compose(ids){
    const notes=score(this.tokens,ids);
    if(!notes.length) notes.push({i:0,s:46,speed:1,level:.86,gap:200});
    return render(this.ctx,this.kit,notes,ids.length);
  }
}

// A failed request, disabled AAC or an offline receiver still has a voice.
// Two imperfectly coupled throats excite moving vowel resonances. No PCM,
// speech API, remote synthesis, random seeds from the visitor or timing data.
function oscillator(out,note,ms,stress){
  const {s,speed}=note;
  const rad=2*Math.PI/(1000*ms);
  const n=out[0].length;
  const air=s>=24&&s<=29;
  const table=[[247,528,1510],[362,667,1230],[418,887,1320],[504,670,1507],
               [340,1190,1830],[398,803,1640],[560,975,1930],[463,1105,2020]];
  const start=table[(s*5+3)%8], end=table[(s*7+4)%8];
  const core=note.gap?Math.floor(ms*stress/speed):n;
  let seed;
  function noise(){
    seed=(Math.imul(seed,1664525)+1013904223)>>>0;
    return seed/2147483648-1;
  }
  for(let c=0;c<2;c++){
    const dst=out[c];
    seed=1709+s*115;
    let ph=.17*c, rough=0, breath=0,slow=0;
    const poles=[69,92,154].map(hz=>({r:Math.exp(-hz*rad*.5),k:0,x:0,y:0}));
    const a=40+(s%5)*1.35, b=(s%7)-3;
    const tap=Math.round(ms*(c?73:57));
    const length=Math.round(ms*(c?126:113));
    for(let i=0;i<n;i++){
      const pos=i/core,t=i/(1000*ms);
      const u=Math.min(1,pos);
      rough+=.003*(noise()-rough);
      const freq=(a+b*(u-.5)+2.1*Math.sin(4.1*u+s)+1.6*Math.sin(t*26)+rough*25)*speed;
      ph+=rad*freq*(c?1.003:1);
      if(ph>=Math.PI*2) ph-=Math.PI*2;
      const pulse=ph<.25?1-ph*4:0;
      const hiss=noise();
      breath+=.22*(hiss-breath);
      slow+=.05*(breath-slow);
      const rasp=(air?1:.32)*Math.max(0,1-4*u);
      const shape=Math.min(1,Math.max(0,(1-u)*12),u*(s%3?15:5));
      const drive=(pulse+.036*(hiss+breath)+.18*rasp*breath)*.168;
      let x=.139*Math.sin(ph)+.072*Math.sin(2*ph+.8)+.047*Math.sin(3*ph+.6);
      for(let j=0;j<3;j++){
        const pole=poles[j];
        if(!(i&63)){
          const mix=.5-.5*Math.cos(Math.PI*u);
          const hz=(start[j]*(1-mix)+end[j]*mix)*(1+.027*Math.sin(24*t)+c*.012);
          pole.k=2*pole.r*Math.cos(rad*hz);
        }
        const v=pole.k*pole.x-pole.r*pole.r*pole.y+drive;
        x+=(v-pole.y)*(j===0 ? .043 : j===1 ? .050 : .044);
        pole.y=pole.x;
        pole.x=v;
      }
      x+=.20*slow+(.074+rasp*.57)*(breath-slow);
      const room=(dst[i-tap]||0)*.32+(dst[i-length]||0)*.22;
      const swell=.73+.20*Math.sin(t*(14+s%7)+s)+.07*Math.cos(t*44);
      dst[i]=.77*Math.tanh(1.72*shape*x*swell+room*(u===1?1.62:1.05));
    }
  }
}
