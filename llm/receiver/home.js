import {createTalkController} from './talk_controller.js';
import {pageState} from './page.js';

const body=`
<section class="case" aria-label="Speak into the Void">
  <header>
    <h2><svg viewBox="0 0 34 22" width="28" height="20" aria-hidden="true">
      <circle cx="22" cy="11" r="9" fill="none" stroke="currentColor" stroke-width="3"/><path fill="currentColor" d="M0 9h4v4H0zm6-5h3v14H6zm5 6h10v2H11z"/>
    </svg>Speak into the Void</h2>
    <i></i><a class="full" href="/void">Open dial <span aria-hidden="true">→</span></a>
  </header>
  <form>
    <label class="sr" for="question">Message to the Void</label>
    <input id="question" type="text" autocomplete="off" autocapitalize="sentences" autocorrect="off" spellcheck="false" maxlength="200"
      placeholder="Is anybody there?" enterkeyhint="send" aria-describedby="hint">
    <button type="button" class="speak" aria-describedby="hint">
      <svg width="18" height="20" viewBox="0 0 18 20" aria-hidden="true" stroke="currentColor" fill="none" stroke-width="1.7" stroke-linecap="round">
        <rect x="6" y="1.5" width="6" height="11" rx="3"/><path d="M2.5 9a6.5 6.5 0 0 0 13 0M9 16v2.5M6 18.5h6"/>
      </svg><span>Speak</span>
    </button>
    <button class="send" type="submit">Send <span aria-hidden="true">→</span></button>
  </form>
  <div class="tube">
    <div class="meter" aria-hidden="true"><svg viewBox="0 0 116 42" preserveAspectRatio="none">
      <path class="trace"></path>
    </svg><i hidden></i></div>
    <div class="copy pending" role="status" aria-atomic="true"><div class="answer"></div><div class="detail"></div></div>
    <div class="copy caption" hidden role="status" aria-atomic="true"><div class="answer"></div><div class="detail"></div></div>
    <div class="actions">
      <button type="button" class="play" hidden>Play</button>
      <button type="button" class="other" hidden>Next</button>
    </div>
  </div>
  <div class="presets" hidden></div>
  <div class="gate" hidden role="group" aria-labelledby="route">
    <div class="prompt" role="status" aria-atomic="true"><b id="route"></b><span id="notice"></span></div>
    <div class="options"><button type="button" class="cancel">Cancel</button>
      <button type="button" class="browser" aria-label="Browser speech options" hidden>Browser</button>
      <button type="button" class="accept" aria-describedby="notice" hidden></button></div>
  </div>
  <span class="sr" id="hint">Type or speak a question. Send plays the reply aloud. Typing stays on this device.</span>
</section>`;

function wave(line) {
  // Until a real reply arrives the scope shows the idle carrier.
  const samples=line ? atob(line.wave) : null;
  let path='';
  for(let x=1;x<116;x+=2){
    const h=samples ? Math.max(.6,samples.charCodeAt(Math.floor(x*samples.length/116))*.076)
      : .8+Math.pow(Math.sin(x*.44),2)*(15*Math.exp(-((x-41)**2)/154)+9*Math.exp(-((x-68)**2)/246));
    path+='M'+x+' '+(21-h).toFixed(1)+'v'+(2*h).toFixed(1);
  }
  return path;
}

export function mountHome(host,{readState=()=>pageState(host)}={}){
  const root=host.attachShadow({mode:'open'});
  const css=document.createElement('link');
  css.rel='stylesheet';
  css.href=new URL('./home.css',import.meta.url).href;
  const template=document.createElement('template');
  template.innerHTML=body;
  // A stylesheet failure leaves the server's link to the full receiver.
  root.append(document.createElement('slot'));
  css.onload=()=>connect(root,template.content,readState,host.dataset.speech);
  root.append(css);
}

function connect(root,fragment,readState,speechConfig){
  const $=q=>root.querySelector(q);
  root.querySelector('slot').replaceWith(fragment);
  const field=$('#question'), speak=$('.speak'), play=$('.play'), other=$('.other');
  const panel=$('.case'), gate=$('.gate'), accept=$('.accept'), cancel=$('.cancel');
  const mark=$('.meter i');
  const reduced=matchMedia('(prefers-reduced-motion: reduce)');
  // Carry the site's own link (including clock and edition), never a query.
  const link=document.querySelector('.site-nav a[href="/void"],.site-nav a[href^="/void?"]');
  if(link)$('.full').href=link.href;
  let oldLine, oldState, ctrl, ui, presets;
  // Only our own microphone gives us levels. Never request a second
  // stream to animate the browser speech service.
  let lastLevel=0;
  function level(value){
    if(reduced.matches||oldState!=='listening'||performance.now()-lastLevel<40)return;
    lastLevel=performance.now();
    panel.style.setProperty('--level',Math.min(1,Math.sqrt(value*5)).toFixed(2));
  }
  const write=(el,text)=>{if(el.textContent!==text)el.textContent=text};
  function view(v){
    const {note,speechState:state,busy,playing,item,offer}=v;
    const asking=['checking','ready','starting'].includes(state);
    const mic=state==='listening'||state==='finishing';
    const hasAnswer=item&&!busy&&state==='idle';
    const line=hasAnswer?item.line:null;
    const switchPane=asking===gate.hidden;
    const focus=root.activeElement;
    if(field.value!==v.inputText)field.value=v.inputText;
    presets?.show(item?v.ranked:null);
    $('.presets').hidden=!line;
    gate.hidden=!asking;
    $('form').hidden=$('.tube').hidden=asking;
    if(asking){
      panel.dataset.state='asking';
      write($('#route'),offer?.heading||'Speak into the Void');
      write($('#notice'),note);
      accept.hidden=state!=='ready';
      $('.browser').hidden=state!=='ready'||!offer?.canSwitch;
      write(accept,offer?.action||'Start mic');
      if(switchPane||(focus===accept||focus===$('.browser'))&&accept.hidden)cancel.focus({preventScroll:true});
    }
    if(!asking){
      panel.dataset.state=mic?'listening':busy?'waiting':playing?'playing':line?'reply':'idle';
      write($('.speak span'),mic?(state==='listening'?'Done':'Cancel'):'Speak');
      $('.send').disabled=mic;
      play.hidden=!(hasAnswer||busy||state==='listening');
      write(play,mic?'Cancel':playing||busy?'Stop':'Play');
      other.hidden=!(hasAnswer||busy);
      other.disabled=busy;
      $('.pending').hidden=!!line;
      $('.caption').hidden=!line;
      if(line!==oldLine){
        $('.trace').setAttribute('d',wave(line));oldLine=line;
        $('.caption').scrollTop=0;
      }
      if(!playing || reduced.matches)mark.hidden=true;
      const caption=mic?note:line?.meaning||note||'Will the Void speak back?';
      const info=mic?'Type to cancel.':line?
        [note,ui.channel(line.id)+(item.repeat?' · heard before':''),ui.score(v.ranked,v.rankIndex)+ui.outside(v.unknown)].filter(Boolean).join(' · ')
        :busy?'Using the local model.':note?'':'Typing stays here. Replies play aloud.';
      const box=line?$('.caption'):$('.pending');
      write(box.querySelector('.answer'),caption);
      write(box.querySelector('.detail'),info);
      if(switchPane||focus===play&&play.hidden||focus===other&&other.hidden){
        speak.focus({preventScroll:true});
      }
    }
    if(oldState==='listening'&&state!==oldState)panel.style.removeProperty('--level');
    oldState=state;
  }
  ctrl=createTalkController({
    openBank:async()=>{
      const [store,voice,stationUI]=await Promise.all([import('./store.js'),import('./speaker.js'),import('./stations.js')]);
      ui=stationUI;
      presets??=ui.stations(root,i=>ctrl.pick(i));
      const bank=await store.openBank();
      return {...bank,Speaker:voice.Speaker};
    },
    loadModel:async()=>(await import('./store.js')).loadModel(),
    createSpeaker:({voice,Speaker},ctx)=>{
      const speaker=new Speaker(voice);
      if(ctx)speaker.bank.ctx=ctx;
      return speaker;
    },
    readState,speechConfig,onView:view,onLevel:level,
    onRecording:id=>presets.started(id),
    onPlaybackFrame:fraction=>{
      mark.hidden=reduced.matches;
      if(!mark.hidden)mark.style.left=(100*fraction)+'%';
    }
  });
  $('form').onsubmit=e=>{e.preventDefault();if(!$('.send').disabled)ctrl.submit(field.value)};
  field.oninput=()=>ctrl.setInput(field.value);
  speak.onclick=()=>ctrl.toggleSpeak();
  $('.browser').onclick=()=>ctrl.preferBrowser();
  accept.onclick=()=>ctrl.confirm();
  cancel.onclick=()=>{ctrl.cancelSpeak();field.focus({preventScroll:true})};
  play.onclick=()=>oldState==='idle'?ctrl.togglePlay():ctrl.cancelSpeak();
  other.onclick=()=>ctrl.nextSignal();
  window.addEventListener('keydown',e=>{
    if(e.key==='Escape'&&(root.activeElement||oldState!=='idle')){
      ctrl.cancelSpeak();
      if(root.activeElement)speak.focus({preventScroll:true});
      e.preventDefault();
    }
  });
}
