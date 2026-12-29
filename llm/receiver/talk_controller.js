// Home version of Neon's talk controller. One question or mic session
// owns the receiver at a time. A late completion cannot take it back.
import {encodeStateTokens} from './page.js';

export function createTalkController({
  openBank, loadModel, createSpeaker, readState, onView, onPlaybackFrame, onRecording,
  speechConfig, onLevel, loadSpeech=()=>import('./voice_in.js'),
  win=globalThis, doc=globalThis.document,
}) {
  let bankPromise = null;
  let modelPromise = null;
  let speaker = null;
  let sharedCtx = null;

  function armAudioSync() {
    // Synchronously create + resume AudioContext inside the initiating user gesture,
    // even before `openBank()` has fetched `voice_map.json` on a lazy-mounted home page.
    let timer;
    const blocked = new Promise((_, reject) => {
      timer = setTimeout(() => reject(Error('Audio blocked')), 5000);
    });
    const work = Promise.race([
      (async () => {
        if (speaker) return speaker.arm();
        const AC = win?.AudioContext || win?.webkitAudioContext;
        if (!AC) throw Error('Audio unavailable');
        if (!sharedCtx) sharedCtx = new AC();
        if (sharedCtx.state !== 'running') await sharedCtx.resume();
      })(),
      blocked,
    ]).finally(() => clearTimeout(timer));
    work.catch(() => {});
    return work;
  }

  const events=new AbortController();
  let job=0, dead=false, item=null, ranked=[], rankIndex=0, unknown=0;
  let busy=false, playing=false, note='', inputText='', draft='';
  let mic=null, offer=null, speechState='idle', timer;
  function emit(){
    if(!dead) onView({busy,playing,note,inputText,item,ranked,rankIndex,unknown,speechState,offer});
  }

  function ensureBank() {
    if (!bankPromise) {
      bankPromise = Promise.resolve(openBank()).then(b => {
        if (!speaker) speaker=createSpeaker(b,sharedCtx);
        return b;
      }).catch(err => {
        bankPromise = null;
        throw err;
      });
    }
    return bankPromise;
  }

  function ensureModel() {
    if (!modelPromise) {
      modelPromise = Promise.resolve(loadModel()).catch(err => {
        modelPromise = null;
        throw err;
      });
    }
    return modelPromise;
  }

  function release(){
    clearTimeout(timer);
    const old=mic;
    mic=null;
    old?.dispose();
    offer=null;
    speechState='idle';
  }
  function interrupt(){
    ++job;
    if(speechState!=='idle')inputText=draft;
    release();
    speaker?.stop();
    busy=playing=false;
  }
  function reset(message=''){
    interrupt();note=message;emit();
  }
  function play(armed){
    if(!item || !speaker || dead || doc.hidden)return;
    const seq=job;
    playing=true;
    emit();
    speaker.play(item,armed||speaker.arm(),audio=>{
      if(seq!==job)return;
      item.playedAs=audio.kind;
      if(audio.kind==='Recording')item.repeat=onRecording?.(item.line.id);
      note=audio.kind==='Recording'?'':audio.kind+' · Play to retry';
      emit();
    },fraction=>{
      if(seq===job)onPlaybackFrame(fraction);
    },err=>{
      if(seq!==job)return;
      playing=false;
      if(err)note='Sound blocked. Tap Play.';
      emit();
    });
  }
  function selectRanked(index,armed){
    if(!ranked.length || dead || doc.hidden)return;
    interrupt();
    rankIndex=(index%ranked.length+ranked.length)%ranked.length;
    const {line}=ranked[rankIndex];
    item={line,ids:line.token_ids,text:line.meaning};
    note='';
    play(armed);
  }
  async function submit(text=inputText){
    if(dead || doc.hidden)return;
    interrupt();
    const seq=job;
    const armed=armAudioSync();
    inputText=String(text).trim().slice(0,200);
    const question=inputText||'Is anybody there?';
    item=null;ranked=[];busy=true;note='Finding a reply…';emit();
    try{
      const state=readState();
      const [book,engine]=await Promise.all([ensureBank(),ensureModel()]);
      if(dead || seq!==job || doc.hidden)return;
      const prefix=book.encodePrompt(question,encodeStateTokens(state));
      unknown=prefix.filter(id=>id===6).length;
      ranked=engine.listen(prefix,5).map(r=>({...r,line:book.lines[r.id]}));
      selectRanked(0,armed);
    }catch{
      if(seq===job)reset('Model unavailable. Try Send again.');
    }
  }
  // Nothing related to speech is even imported until a visitor asks.
  // The offer is single-use. No second service inherits mic consent.
  async function prepare(browserOnly=false, failed=false){
    interrupt();
    const seq=job;
    draft=inputText;
    speechState='checking';
    note='Checking speech options…';emit();timeout(12000,seq);
    try{
      const mod=await loadSpeech();
      if(seq!==job)return;
      const choice=await mod.chooseInput(browserOnly,speechConfig);
      if(seq!==job || doc.hidden)return;
      if(!choice){reset('Speech is unavailable. You can still type.');return;}
      clearTimeout(timer);
      offer=choice;
      speechState='ready';
      note=failed?'Local speech failed. '+choice.notice:choice.notice;
      emit();
    }catch{
      if(seq===job)reset('Speech could not load. You can still type.');
    }
  }
  function timeout(ms,seq){
    clearTimeout(timer);
    timer=setTimeout(()=>{
      if(seq!==job)return;
      if(offer?.download)prepare(true,true);
      else reset('Speech timed out. Try again or type.');
    },ms);
  }
  async function start(){
    if(speechState!=='ready'||doc.hidden||dead)return;
    const seq=++job;
    const choice=offer;
    const valid=()=>seq===job&&!dead&&!doc.hidden;
    const fail=(code,message)=>{
      if(!valid())return;
      if(choice.model && !['not-allowed','audio-capture','no-speech','aborted'].includes(code)){
        prepare(true,true);
      } else reset(message||'Could not listen. Try typing.');
    };
    // Unlock on the confirmation tap. Resume again after the mic gives
    // back the audio session, even if a decoder suspended the context.
    if(!choice.download)armAudioSync();
    note=choice.download?'Preparing download…':'Starting speech…';
    speechState='starting';emit();timeout(choice.download?120000:30000,seq);
    try{
      mic=choice.create({
        onLevel(value){ if(valid())onLevel?.(value); },
        onReady(){ if(valid())prepare(); },
        onBeforeListen(){ if(valid())speaker?.stop(); },
        onState(state,detail={}){
          if(!valid())return;
          if(state==='listening'){
            speechState='listening';
            note='Listening…';timeout(30000,seq);
          }else if(state==='needs-consent'){
            prepare(true);return;
          }else if(state==='idle'){
            if(detail.cancelled){reset();return;}
            speechState='finishing';note='Finishing…';
          }else{
            speechState='starting';note=detail.message||'Preparing speech…';
          }
          emit();
        },
        onInterim(text){
          if(valid()){inputText=String(text).slice(0,200);emit();}
        },
        onFinal(text){
          if(!valid())return;
          if(!text.trim()){reset('No speech heard. Try again.');return;}
          submit(text);
        },
        onError:fail,
      });
      const result=await mic.start({allowBrowserService:choice.service===true});
      if(valid() && result?.started===false)fail(result.reason);
    }catch{fail('start-failed','Microphone unavailable. You can still type.');}
  }
  function toggleSpeak(){
    if(dead)return;
    if(speechState==='idle')return prepare();
    if(speechState==='listening'){
      speechState='finishing';note='Finishing…';emit();timeout(15000,job);
      try{mic.stop();}catch{reset('Try again or type.');}
    }else reset();
  }
  function setInput(text){
    if(speechState!=='idle'||busy||playing)interrupt();
    inputText=text;
    note='';item=null;ranked=[];
    emit();
  }
  function togglePlay(){
    if(playing||busy)reset();
    else if(item){note='';play();}
  }
  function hide(){if(doc.hidden)reset();}
  doc.addEventListener('visibilitychange',hide,{signal:events.signal});
  win.addEventListener('pagehide',()=>reset(),{signal:events.signal});
  emit();
  return {
    submit,toggleSpeak,setInput,togglePlay,confirm:start,
    pick:index=>selectRanked(index),
    nextSignal:()=>selectRanked(rankIndex+1),
    cancelSpeak:()=>reset(),preferBrowser:()=>prepare(true),
    dispose(){
      dead=true;interrupt();events.abort();
      if(speaker)speaker.close();
      else sharedCtx?.close?.().catch(()=>{});
    },
  };
}
