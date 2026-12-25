// The recording dial always plays a whole file. Free builds its own call
// from syllables. The fixed instrument is independent of the question.
import {reeds} from './reeds.js';
import {fetchVerified} from './store.js';

const clips=entry=>entry.clips.map(s=>Number(s.slice(1)));
const endMark=/^[.,!?:/\n]$/;
const particles=/^(a|the|of|to|is|at|in|on|for|it|an|has|was|and|are|we|as|its|our)$/;
const link=/^(hear|heard|send|sending|searching|again|here|channel|signal|call|radio|receive|relay|echo|voice|sequence)$/;
const endings={
  question:[40,41,42,43,52,55,51,37],
  sharp:[44,45,46,47,48,49,50,54],
  low:[32,33,34,35,36,37,38,39,40,41,42,43,45,48,49,50,51,52,53,54,55],
  radio:[64,65,66,67,68,69],
};

// Use the entire sentence. Replaying a buffer preserves its performance.
// Only the recent release indices survive from one new answer to the next.
function score(tokens,ids,recent,register){
  const phrases=[];
  let phrase=[],seed=73;
  for(const [i,id] of ids.entries()){
    seed=Math.imul(seed^id,16777619)>>>0;
    const entry=tokens[id];
    if(id>=27) phrase.push({i,id,entry});
    if(endMark.test(entry.token)||phrase.length===7||i===ids.length-1){
      if(phrase.length) phrases.push({words:phrase,end:endMark.test(entry.token)?entry.token:'.'});
      phrase=[];
    }
  }
  const notes=[];
  const long=phrases.reduce((total,p)=>total+p.words.length,0)>=8;
  function draw(n){
    seed=(Math.imul(1664525,seed)+1013904223)>>>0;
    return Math.floor(n*seed/4294967296);
  }
  function release(pool){
    const choices=pool.filter(s=>!recent.includes(s));
    const s=choices[draw(choices.length)];
    recent.push(s);
    if(recent.length>4) recent.shift();
    return s;
  }
  // Words associated with the transmission can briefly speak from the other
  // side of the link. A second clause comes back in the full register.
  // A list of single beats shares a breath up to its last accent. Three
  // one-word calls otherwise take three full releases, drowning the pauses.
  for(let i=0;i<phrases.length;i++){
    let until=i;
    while(until<phrases.length&&until<i+7&&phrases[until].words.length===1) until++;
    if(until-i>=3){
      const group=phrases.splice(i,until-i-1);
      phrases.splice(i,0,{words:group.flatMap(p=>p.words),end:',',counting:true});
      i++;
    }
  }
  const aerial=phrases.findIndex(p=>p.words.some(w=>link.test(w.entry.token)));
  const radio=register ? (/radio|hybrid/.test(register)?0:-1)
    : aerial>=0 && (phrases.length===1 || draw(3)!==0) ? aerial : -1;
  const alternatives={the:[20,9,3,14,12],is:[25,22,19,26,17],a:[12,21,10],in:[22,23,7],
                      has:[27,24,11],on:[0,4,1],it:[16,18,23],of:[0,1,15]};
  let previous=-1;
  for(const [part,{words,end}] of phrases.entries()){
    const n=words.length,interrogative=end==='?',stop=end==='!';
    const group=part===radio || phrases[part].counting;
    const lift=group && register!=='tinny_radio' && (register==='hybrid_drop' || n>5);
    const flip=lift?Math.min(n-1,2+draw(2)):n;
    const used=[];
    const accent=n>2?1+draw(n-2):0;
    const hitch=n>=4&&draw(3)!==0?Math.max(1,accent-1):-1;
    for(const [index,{i,id,entry}] of words.entries()){
      const slots=clips(entry);
      const last=index===n-1;
      const thin=group&&index<flip;
      const weak=particles.test(entry.token);
      const strong=index===accent;
      const speed=(thin?1.055:1)+(entry.pitch-1)*.42+(draw(75)-37)*.001;
      // One-word replies after a sustained clause can land straight on
      // the consonant. Preserve the low attack when answering a roll call.
      const retort=n===1 && part>0 && phrases[part-1].words.length>=3 &&
                    !phrases[part-1].counting && !group && part-1!==radio;
      if(!last||n===1&&!retort||(n===2&&!thin&&slots.length>1)){
        const variants=alternatives[entry.token];
        let s=thin?56+((id+draw(5))%8):variants?variants[draw(variants.length)]:slots[0];
        if(thin){
          while(used.includes(s)) s=56+(s+3)%8;
          used.push(s);
        }else if(previous===s) s=(s+5)%32;
        const span=thin?190+draw(159)+(strong?65:0)
          : n<=2?635:strong?690:weak?(long?210:256)+draw(136):(long?358:385)+draw(212);
        const dip=lift&&index+1===flip?108+draw(107)
          :index===hitch?25+draw(105):0;
        notes.push({i,s,speed:speed*(strong ? .935 : weak ? 1.048 : 1),span,dip,thin,
                    level:strong?1.04:weak ? .56+draw(18)*.01 : .91+draw(14)*.01});
        previous=s;
      }
      if(!thin && !last && slots.length>1 && (n<3||strong&&n<=5)){
        const s=slots[1]===previous?(previous+11)%32:slots[1];
        notes.push({i,s,speed:speed*1.035,span:280+draw(126),level:.90});
        previous=s;
      }
      if(last){
        const pool=thin?endings.radio:stop?endings.sharp:interrogative?endings.question:endings.low;
        const s=release(pool);
        // Measure from the stress in the release, well inside the room
        // tail. Fade the next clause in before the preceding space goes dark.
        const gap=end===','?95+draw(105):end==='/'?178+draw(124):144+draw(121);
        notes.push({i,s,thin,speed:speed*(stop?1.06:interrogative?1.015:.974),level:1,gap,bend:((seed>>>9)%21-10)*.009});
        previous=-1;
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
      // Ease into or out of a held vowel without moving either cut.
      const curve=closing && !note.thin ? note.bend/n : 0;
      for(let j=0;j<n;j++){
        const p=(offset+crop)*ms+j*note.speed*(1+curve*(n-j));
        const t=p|0;
        dst[j]=((1-(p-t))*src[t]+(p-t)*src[t+1])*gain;
      }
    }
  }else{
    oscillator(out,note,ms,stress);
    if(note.thin){
      // Band-limit the local fallback too. A distant call must stay quieter
      // than the main voice even in the middle of a single sentence.
      const k=1-Math.exp(-2*Math.PI*340/(ms*1000));
      for(const channel of out){
        let low=0;
        for(let i=0;i<n;i++){
          low+=k*(channel[i]-low);
          channel[i]=(channel[i]-low)*.48;
        }
      }
    }
  }
  return {out,n,release:Math.round(stress*ms/note.speed)};
}

function render(ctx,kit,notes,count){
  if(!notes.length) throw Error('No voiced tokens');
  const ms=ctx.sampleRate/1000;
  const onset=new Array(count);
  const capacity=Math.ceil(ms*(650+notes.reduce((v,n)=>v+(n.span||2250)+120,0)));
  const dst=[new Float32Array(capacity),new Float32Array(capacity)];
  let head=0,total=0,joined=false;
  for(const note of notes){
    const {out,n,release}=draw(note,kit,ms);
    const overlap=Math.round(ms*(note.thin?48:93));
    const start=joined?align(...dst,head-overlap,out,overlap,ms):head;
    const fade=joined?head-start:Math.round(ms*19);
    const breath=[24,27,51,54].includes(note.s) ? .59 : 1;
    const fadeOut=Math.round(ms*(note.gap?45:note.dip?92:8));
    onset[note.i]??=(start+fade/2)/ctx.sampleRate;
    for(let j=0;j<n;j++){
      const w=j<fade ? .5-.5*Math.cos(Math.PI*j/fade) : 1;
      const level=note.level*breath*w*Math.min(1,(n-1-j)/fadeOut);
      const index=start+j;
      for(let c=0;c<2;c++) dst[c][index]=(joined&&j<fade?1-w:1)*dst[c][index]+level*out[c][j];
    }
    total=Math.max(total,start+n);
    joined=note.gap===undefined&&!note.dip;
    head=note.gap?start+release+Math.round(ms*note.gap):start+n+Math.round(ms*(note.dip||0));
  }
  // A little dark space before the attack and after the release. Only
  // diffuse mid harmonics cross the room. Keep the bass in the direct path.
  total+=Math.round(ms*166);
  for(let c=0;c<2;c++){
    const x=dst[c];
    let body=0,shadow=0;
    const pre=Math.round(ms*(c?47:64)),post=Math.round(ms*(c?117:94));
    for(let i=total-1;i>=0;i--){
      shadow+=.14*((x[i+pre]||0)-shadow);
      x[i]+=.097*shadow*Math.min(1,i/(ms*30));
    }
    for(let i=0;i<total;i++){
      body+=.1*((x[i-post]||0)-body);
      x[i]=(x[i]+.147*body)*Math.min(1,(total-i-1)/(ms*45));
    }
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
  // The joins over-represent sibilants. Tame the 4–8 kHz band while
  // preserving the air above it. The narrow-band voice has no such excess.
  const air=1-Math.exp(-2*Math.PI*8100/ctx.sampleRate);
  const omega=2*Math.PI*Math.min(5350/ctx.sampleRate,.38);
  const width=Math.sin(omega)/1.65;
  const norm=1/(1+width);
  const a1=-2*norm*Math.cos(omega), a2=(1-width)*norm;
  const thin=notes.every(n=>n.thin);
  // The narrow signal spreads out to the two receivers, then the
  // weight of the answer draws the image back toward the centre.
  const cross=thin ? -.125 : .027;
  for(let i=0;i<total;i++){
    const d=cross*(dst[0][i]-dst[1][i]);
    dst[0][i]-=d;
    dst[1][i]+=d;
  }
  for(const samples of dst){
    // Restore the resonant middle of the call, particularly on small speakers.
    let low=0,top=0,x1=0,x2=0,y1=0,y2=0;
    for(let i=0;i<total;i++){
      low+=bass*(samples[i]-low);
      top+=air*(samples[i]-top);
      const band=norm*width*(top-x2)-a1*y1-a2*y2;
      x2=x1;x1=top;y2=y1;y1=band;
      samples[i]=top-(thin ? .22 : .56)*band-.137*low;
      peak=Math.max(peak,Math.abs(samples[i]));
      power+=samples[i]*samples[i];
    }
  }
  if(!(peak>0&&peak<10)) throw Error('Silent or invalid instrument');
  const target=thin ? .046 : .141;
  const trim=Math.min(.94/peak,target/Math.sqrt(power/(2*total)));
  for(let c=0;c<2;c++){
    const dest=buffer.getChannelData(c);
    for(let j=0;j<total;j++) dest[j]=dst[c][j]*trim;
  }
  return {buffer,onset};
}

export class BoardVoice {
  constructor(map){this.tokens=map.tokens;this.recent=[]}
  async unlock(){
    if(!this.ctx) this.ctx=new (window.AudioContext||window.webkitAudioContext)();
    if(this.ctx.state!=='running') await this.ctx.resume();
  }
  async prepare(signal){
    if(this.kit) return;
    const bytes=await fetchVerified('../audio/'+reeds.file,reeds.sha256,signal);
    if(signal.aborted) return;
    const kit=await this.ctx.decodeAudioData(bytes);
    if(kit.numberOfChannels!==2||Math.abs(kit.duration-reeds.ms*.001)>.06) throw Error('Wrong instrument');
    if(!signal.aborted) this.kit=kit;
  }
  compose(ids,register){
    const notes=score(this.tokens,ids,this.recent,register);
    if(!notes.length) notes.push({i:0,s:46,speed:1,bend:0,level:.86,gap:200});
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
      const freq=(note.thin?3.5:1)*(a+b*(u-.5)+2.1*Math.sin(4.1*u+s)+1.6*Math.sin(t*26)+rough*25)*speed;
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
          const hz=(note.thin?1.5:1)*(start[j]*(1-mix)+end[j]*mix)*(1+.027*Math.sin(24*t)+c*.012);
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
