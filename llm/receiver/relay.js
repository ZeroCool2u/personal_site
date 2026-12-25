import {openBank, loadModel} from './store.js';
import {Speaker} from './speaker.js';

const panel=`
<section aria-label="Two-voice receiver" class="set">
  <header>
    <div class="brand">
      <svg width="34" height="22" viewBox="0 0 34 22" aria-hidden="true">
        <path stroke="currentColor" fill="none" stroke-width="2.8" d="M0 12H5L9 3L14 19L19 3L24 19L29 10H34"/>
      </svg>RELAY
    </div>
    <div class="vents"></div>
    <button class="auto" aria-pressed="false" title="Play replies automatically after sending"><i></i>Auto-play</button>
  </header>
  <div class="bezel">
    <div class="tube">
      <div class="scale"><span class="ch"></span><span class="medium"></span><span class="time"></span></div>
      <div class="plot"><canvas aria-hidden="true" width="1000" height="180"></canvas><b hidden></b></div>
      <div class="speech" role="status" aria-live="polite" aria-atomic="true"></div>
    </div>
  </div>
  <div class="console">
    <div class="modes">
      <div class="etched">Voice</div>
      <div role="group" aria-label="Choose a voice"><button class="record" aria-pressed="true">Recorded</button><button class="free" aria-pressed="false">Free</button></div>
    </div>
    <div class="tune">
      <button class="prev" aria-label="Previous recording" title="Previous recording">−</button>
      <div class="rim" title="Drag up or down to tune. Use arrow keys for one line at a time.">
        <div class="knob" role="slider" aria-label="Tune recording" aria-valuemin="1" aria-valuemax="132" aria-valuenow="5" tabindex="0"></div>
      </div>
      <button class="next" aria-label="Next recording" title="Next recording">+</button>
    </div>
    <button class="play"><i></i><span>Play</span></button>
  </div>
  <form>
    <label class="sr" for="signal">Message to the receiver</label>
    <input id="signal" maxlength="200" autocomplete="off" autocorrect="off" spellcheck="false" placeholder="Is anybody there?" enterkeyhint="send">
    <button class="send" type="submit">Send <span aria-hidden="true">→</span></button>
  </form>
  <div class="note"><span role="status"></span> <button type="button" class="other" hidden>Next signal →</button></div>
</section>
<div class="lower">
  <div class="samples" aria-label="Try a question" role="group">
    <button>Tell me a secret</button><button>Who are you?</button><button>Should we start?</button>
  </div>
  <details>
    <summary>Inside the receiver</summary>
    <p>Send and Next signal use the 121 recordings with the deep voice. The dial plays all 132 originals, including 11 calls that sound like a small radio. Free builds new calls from syllables of the deep voice.</p>
    <p>Try a question of six to nine words. The model reads up to 24 tokens. Its scores show which reply it prefers, even when it guesses wrong.</p>
    <p>Questions stay in this tab. Playing a recording requests that clip. Free downloads one 721 KB sound bank on first play, the same for every question.</p>
    <label class="range"><input type="checkbox" class="include-radio">Include the 11 radio calls in recorded replies</label>
    <p class="conditions"></p>
    <p class="meta">591,488 parameters · 512 tokens · Runs on this device.</p>
    <div class="choices"></div>
  </details>
</div>`;

const stateKeys=[
  ['LAMP',['OFF','ON','X']],['FOG',['CLEAR','LOW','HEAVY']],
  ['SOAP',['OFF','ON']],['CLK',['STOCK','WARM','HOT']]
];

function pageState(host){
  const lamp=document.querySelector('.lamp-line .lamp,.latch .lamp');
  const ages=document.querySelector('.fog[data-ages]')?.dataset.ages;
  const mass=ages?ages.split(',').filter(Boolean).map(Number).filter(Number.isFinite)
    .reduce((s,n)=>s+10*Math.max(0,1-(Math.max(0,n)+performance.now())/1200000)**3,0):0;
  const clock=parseFloat(getComputedStyle(document.body).getPropertyValue('--clock'))||1;
  return {
    lamp:host.dataset.lamp??(!lamp||lamp.classList.contains('unknown')?'x':lamp.classList.contains('on')?'on':'off'),
    fog:host.dataset.fog??(mass>=10?'heavy':mass>0?'low':'clear'),
    soap:host.dataset.soap??([...document.querySelectorAll('button.mist-hold')].some(b=>/^(?:More soap|Soapy) \(/.test(b.textContent))?'on':'off'),
    clock:host.dataset.clock??(clock>=2.5?'hot':clock>1?'warm':'stock')
  };
}
function tokens(state){
  const raw=[state.lamp,state.fog,state.fog==='clear'?'off':state.soap,state.clock];
  return stateKeys.map(([key,allowed],i)=>{
    const value=String(raw[i]).toUpperCase();
    if(!allowed.includes(value)) throw Error('Bad page state '+key);
    return '<'+key+'_'+value+'>';
  });
}

function display(words){
  const s=words.join(' ').replace(/ ([.,!?:>])/g,'$1').replace(/< /g,'<').trim();
  return s.replace(/(^|[.!?]\s+)([a-z])/g,(_,p,c)=>p+c.toUpperCase());
}
function trace(canvas,levels,discrete=false){
  const ctx=canvas.getContext('2d');
  if(!ctx) return;
  const w=canvas.width,h=canvas.height;
  ctx.clearRect(0,0,w,h);
  ctx.lineWidth=1;
  for(let i=0;i<101;i++){
    const x=i*w/100;
    const len=i%10===0?19:i%5===0?12:6;
    ctx.strokeStyle=i%10===0?'#95c9aa9c':'#95c9aa69';
    ctx.beginPath();ctx.moveTo(x,0);ctx.lineTo(x,len);ctx.moveTo(x,h);ctx.lineTo(x,h-len);ctx.stroke();
  }
  const dx=w/levels.length;
  const color=ctx.createLinearGradient(0,0,w,0);
  color.addColorStop(0,'#68cbb3');color.addColorStop(.45,'#baffa6');color.addColorStop(1,'#6ee3c0');
  ctx.shadowColor='#3af69aab';ctx.shadowBlur=9;
  ctx.fillStyle=color;
  for(let i=0;i<levels.length;i++){
    const height=Math.max(2,levels[i]*134);
    ctx.fillRect(i*dx+1,(h-height)/2,Math.max(1,dx-(discrete?6:2)),height);
  }
  ctx.shadowBlur=0;
  ctx.fillStyle='#d5ffca99';ctx.fillRect(0,h/2-1,w,2);
}
function fromBuffer(buf){
  const data=buf.getChannelData(0);
  const samples=Array.from({length:180},(_,i)=>{
    let sum=0;
    for(let j=Math.floor(i*data.length/180);j<Math.floor((i+1)*data.length/180);j++) sum+=data[j]*data[j];
    return sum**.32;
  });
  const peak=Math.max(.0001,...samples);
  return samples.map(n=>n/peak);
}

export async function mountRelay(host,{readState=()=>pageState(host)}={}){
  const root=host.shadowRoot||host.attachShadow({mode:'open'});
  const $=q=>root.querySelector(q);
  const status=document.createElement('p');
  status.textContent='Tuning the receiver…';
  root.replaceChildren(status);
  const css=document.createElement('link');
  css.rel='stylesheet';
  css.href=new URL('relay.css',import.meta.url).href;
  const ready=new Promise((resolve,reject)=>{ css.onload=resolve;css.onerror=reject; });
  root.append(css);
  let bank;
  try{ [bank]=await Promise.all([openBank(),ready]); }
  catch{
    status.textContent='The receiver could not load. ';
    const retry=document.createElement('button');
    retry.textContent='Retry';
    retry.onclick=()=>mountRelay(host,{readState});
    status.append(retry);
    return;
  }
  const template=document.createElement('template');
  template.innerHTML=panel;
  status.replaceWith(template.content);
  const speaker=new Speaker(bank.voice);
  const events=new AbortController();
  const lineUp=$('.choices'), field=$('#signal'), dial=$('.knob'), mark=$('.plot b');
  const say=s=>{$('.note span').textContent=s;};
  const num=n=>String(n+1).padStart(3,'0');
  const reduced=matchMedia('(prefers-reduced-motion: reduce)');
  const n=bank.lines.length;
  const includeRadio=$('.include-radio');
  // Exactly these two annotated groups have almost no power below 120 Hz.
  // Keep all original scores, clips and their captions together.
  const radio=line=>line.register==='tinny_radio'||line.register==='hybrid_drop';
  let refreshRange=null;
  let cues=[],lit;
  // Derive cue spans only when the literal text matches, so contractions and
  // punctuation in signed captions never change during a fallback.
  function caption(text,ids){
    const speech=$('.speech');
    speech.textContent=text;
    const strip=document.createElement('span');
    const lower=text.toLowerCase();
    let pos=0;
    cues=[];
    for(const id of ids){
      const word=bank.words[id];
      const start=lower.indexOf(word,pos);
      if(start<0 || lower.slice(pos,start).trim()){cues=[];return;}
      const span=document.createElement('span');
      span.textContent=text.slice(start,start+word.length);
      strip.append(text.slice(pos,start),span);
      cues.push(span);
      pos=start+word.length;
    }
    strip.append(text.slice(pos));
    speech.replaceChildren(strip);
  }
  function light(span){
    if(span===lit) return;
    lit?.classList.remove('speaking');
    lit=span;
    lit?.classList.add('speaking');
  }
  let model,job=0,item,auto=false,playing=false,mode='record',channel=4,question='';
  function describe(state){
    $('.conditions').textContent='Lamp '+(state.lamp==='x'?'unknown':state.lamp)+' · Fog '+state.fog+
      ' · Soap '+(state.fog==='clear'?'off':state.soap)+' · Clock '+state.clock;
  }
  function stop(message=''){
    speaker.stop();
    light(null);
    playing=false;
    mark.hidden=true;
    $('.play').classList.remove('stop');
    $('.play span').textContent='Play';
    if(item) $('.medium').textContent=item.playedAs??item.audio?.kind??(item.line?'Recording':'Token probabilities');
    if(message) say(message);
  }
  function play(arm){
    if(!item) return;
    stop();
    playing=true;
    $('.play').classList.add('stop');
    $('.play span').textContent='Stop';
    $('.medium').textContent='Tuning…';
    let onset;
    speaker.play(item,arm||speaker.arm(),audio=>{
      onset=audio.onset;
      item.playedAs=audio.kind;
      $('.medium').textContent=audio.kind;
      $('.time').textContent=audio.buffer.duration.toFixed(2)+' s';
      if(audio.kind!=='Recording') trace($('canvas'),fromBuffer(audio.buffer));
      mark.hidden=reduced.matches;
      if(audio.kind==='Synth'||audio.kind==='Recording'){
        if($('.note span').textContent.includes('unavailable. Playing')) say('Playing again.');
      }
      if(audio.kind==='Oscillator') say((item.line?'Recording':'Sound bank')+' unavailable. Playing the local oscillator. Press Play to retry.');
      if(audio.kind==='Synth fallback') say('Recording unavailable. Playing its caption on the synth.');
    },(fraction,secs)=>{
      if(reduced.matches) {light(null);mark.hidden=true;return;}
      mark.style.left=fraction*100+'%';
      if(onset){
        let i=0;
        while(i+1<onset.length && onset[i+1]<=secs) i++;
        light(cues[i]);
      }
    },stop);
  }
  const other=$('.other');
  function forgetSignals(){
    refreshRange=null;
    other.hidden=true;
    other.onclick=null;
    lineUp.replaceChildren();
  }
  function busy(on){
    $('.send').disabled=on;
    other.disabled=on;
    $('.play').disabled=on;
    $('.set').setAttribute('aria-busy',String(on));
  }
  function switchTo(next){
    mode=next;
    $('.free').setAttribute('aria-pressed',String(next==='free'));
    $('.record').setAttribute('aria-pressed',String(next==='record'));
  }
  function tune(index,manual=true){
    ++job;
    stop();
    busy(false);
    switchTo('record');
    channel=(index%n+n)%n;
    const line=bank.lines[channel];
    item={line,ids:line.token_ids};
    dial.setAttribute('aria-valuenow',channel+1);
    dial.setAttribute('aria-valuetext','Recording '+(channel+1)+' of '+n);
    dial.style.setProperty('--angle',(-144+channel*288/(n-1))+'deg');
    $('.ch').textContent='CH '+num(channel)+' / '+n;
    $('.time').textContent=(line.frames/48000).toFixed(2)+' s';
    $('.medium').textContent='Recording';
    caption(line.meaning,line.token_ids);
    trace($('canvas'),Array.from(atob(line.wave),c=>c.charCodeAt(0)/255));
    if(manual){
      forgetSignals();
      say(radio(line)?'Radio call · Original recording.':'Turn the dial to browse. Send a question to let the model choose.');
    }
  }
  function recordedReplies(ranked,warning){
    // The first five may contain several radio calls. Filter the full
    // ranking before taking five. No substituted recording or probability.
    const rows=(includeRadio.checked?ranked:ranked.filter(r=>!radio(bank.lines[r.id]))).slice(0,5);
    tune(rows[0].id,false);
    suggestions(rows,true,warning);
    refreshRange=()=>recordedReplies(ranked,warning);
  }
  // A range change retunes the last answer without starting playback.
  includeRadio.onchange=()=>refreshRange?.();
  function suggestions(rows,recorded,warning=''){
    forgetSignals();
    const describeRank=k=>say('Signal '+(k+1)+' of '+rows.length+' · '+(rows[k].prob*100).toFixed(1)+'%'+warning);
    let index=0;
    const select=k=>{
      index=k;
      tune(rows[k].id,false);
      describeRank(k);
      if(auto) play();
    };
    if(recorded){
      describeRank(0);
      other.hidden=false;
      other.onclick=()=>select((index+1)%rows.length);
    }
    const label=document.createElement('p');
    label.textContent=recorded
      ? (includeRadio.checked?'Top five recordings.':'Top five deep recordings.')+' Scores are over all 132.'
      : 'First token candidates before sampling.';
    lineUp.append(label);
    for(const [i,r] of rows.entries()){
      const row=document.createElement(recorded?'button':'div');
      const percent=document.createElement('span');
      percent.textContent=(r.prob*100).toFixed(1)+'%';
      const text=recorded?num(r.id)+'  '+bank.lines[r.id].meaning:bank.words[r.id];
      row.append(document.createTextNode(text),percent);
      if(recorded) row.onclick=()=>select(i);
      lineUp.append(row);
    }
  }
  async function ask(q,voice=mode){
    const send=++job;
    stop();
    busy(true);
    switchTo(voice);
    forgetSignals();
    question=q.trim()||field.placeholder;
    const armed=auto?speaker.arm():null;
    say('Receiving…');
    try{
      const state=readState();
      if(!model) model=loadModel();
      const engine=await model;
      if(send!==job) return;
      const prefix=bank.encodePrompt(question,tokens(state));
      describe(state);
      const unknown=prefix.filter(x=>x===6).length;
      const warning=(unknown?' · '+unknown+' unknown':'')+(bank.tokenize(question,25).length>24?' · Cut at 24 tokens':'');
      if(voice==='record'){
        recordedReplies(engine.listen(prefix,n),warning);
      }else{
        const {ids,trace:steps}=engine.compose(prefix);
        if(!ids.length) throw Error('Empty');
        item={ids};
        caption(display(ids.map(i=>bank.words[i])),ids);
        $('.ch').textContent='FREE';
        $('.medium').textContent='Token probabilities';
        $('.time').textContent=ids.length+' tokens';
        trace($('canvas'),steps.map(row=>row[0].prob),true);
        suggestions(steps[0],false);
        say('Generated here'+warning+' · Turn the dial to return to recordings.');
      }
      busy(false);
      if(auto && armed && !document.hidden) play(armed);
    }catch(e){
      if(send!==job) return;
      if(e.message!=='Empty') model=null;
      busy(false);
      switchTo(item?.line?'record':'free');
      say(e.message==='Empty'?'No reply this time. Try again.':'Model unavailable. The dial still works.');
    }
  }

  $('.auto').onclick=()=>{
    auto=!auto;
    $('.auto').setAttribute('aria-pressed',String(auto));
    if(!auto) stop();
    else speaker.arm();
    say(auto?'Future replies will play aloud.':'Auto-play is off.');
  };
  $('.play').onclick=()=>playing?stop():play();
  $('.prev').onclick=()=>tune(channel-1);
  $('.next').onclick=()=>tune(channel+1);
  dial.onkeydown=e=>{
    const keys={ArrowUp:1,ArrowRight:1,ArrowDown:-1,ArrowLeft:-1,PageUp:10,PageDown:-10,Home:-channel,End:n-1-channel};
    if(!Object.hasOwn(keys,e.key)) return;
    e.preventDefault();
    tune(Math.min(n-1,Math.max(0,channel+keys[e.key])));
  };
  let drag=null;
  dial.onpointerdown=e=>{
    if(e.button!==0) return;
    dial.setPointerCapture(e.pointerId);
    dial.focus({preventScroll:true});
    drag=[e.clientX,e.clientY,channel,e.pointerId];
  };
  dial.onpointermove=e=>{
    if(!drag || drag[3]!==e.pointerId) return;
    const target=drag[2]+Math.round((e.clientX-drag[0]+drag[1]-e.clientY)/4);
    if((target%n+n)%n!==channel) tune(target);
  };
  dial.onlostpointercapture=()=>{drag=null;};
  $('.record').onclick=()=>{
    if(mode==='record') return;
    ask(field.value||question,'record');
  };
  $('.free').onclick=()=>ask(field.value||question,'free');
  $('form').onsubmit=e=>{e.preventDefault();ask(field.value);};
  for(const button of root.querySelectorAll('.samples button')){
    button.onclick=()=>{field.value=button.textContent;ask(field.value);};
  }
  const quiet=()=>{if(document.hidden){++job;busy(false);stop();switchTo(item?.line?'record':'free');}};
  document.addEventListener('visibilitychange',quiet,{signal:events.signal});
  window.addEventListener('pagehide',()=>{++job;busy(false);stop();},{signal:events.signal});
  $('details').ontoggle=()=>{if(!lineUp.childNodes.length) describe(readState());};
  tune(channel);
  describe(readState());
  return ()=>{++job;events.abort();speaker.close();root.replaceChildren();};
}
