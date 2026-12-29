// Stereo playback. Each request or manual Play unlocks its own reply during the gesture.
import {BoardVoice} from './voice_audio.js';
import {fetchVerified} from './store.js';

// Web Audio alone can be treated as ambient on iPhone. Ask for media
// playback only for the actual reply. The session is shared by this page,
// including its effects and microphone, so leave other explicit owners alone.
function playbackSession(){
  try{
    const session=navigator.audioSession;
    const prior=session?.type;
    if(prior!=='auto' && prior!=='ambient') return;
    session.type='playback';
    return ()=>{
      try{if(session.type==='playback') session.type=prior;}catch{}
    };
  }catch{/* Optional API. Keep ordinary Web Audio usable. */}
}

export class Speaker {
  constructor(map){
    this.bank=new BoardVoice(map);
    this.run=0;
  }
  arm(){
    // Caller invokes synchronously in the user's click, including on iOS.
    let timer;
    const blocked=new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("Audio blocked")),5000);});
    const work=Promise.race([this.bank.unlock(),blocked]).finally(()=>clearTimeout(timer));
    work.catch(()=>{});
    return work;
  }
  stop(){
    this.run++;
    this.abort?.abort();
    clearTimeout(this.timer);
    cancelAnimationFrame(this.frame);
    if(this.source){
      this.source.onended=null;
      try{this.source.stop();}catch{/* start() may have failed. */}
      this.source.disconnect();
      this.level?.disconnect();
      this.source=null;
    }
    this.release?.();
    this.release=null;
  }
  discardContext(){
    const ctx=this.bank.ctx;
    this.bank.ctx=null;
    this.bank.kit=null;
    ctx?.close().catch(()=>{});
  }
  async play(item,unlocked,onStart,onFrame,onEnd){
    this.stop();
    const run=this.run;
    const retry=()=>{
      if(run!==this.run) return;
      this.stop();
      this.discardContext();
      onEnd('Sound unavailable. Tap Play to retry.');
    };
    try{
      await unlocked;
      if(run!==this.run) return;
      const ctx=this.bank.ctx;
      if(ctx.state!=='running') throw Error('Sound unavailable');
      let audio=item.audio;
      if(!audio && item.line){
        const abort=this.abort=new AbortController();
        const timer=this.timer=setTimeout(()=>abort.abort(),7000);
        try{
          const bytes=await fetchVerified('../audio/'+item.line.media,item.line.sha256,abort.signal);
          if(run!==this.run) return;
          const buffer=await ctx.decodeAudioData(bytes);
          // Already hash-checked. Some decoders retain AAC padding.
          if(buffer.numberOfChannels!==2 || buffer.duration<item.line.frames/48000-.15)
            throw Error('Wrong clip');
          audio={buffer,kind:'Recording'};
        }catch{
          if(run!==this.run) return;
        }finally{clearTimeout(timer)}
      }
      if(run!==this.run) return;
      if(!audio){
        if(!item.line&&!this.bank.kit){
          const abort=this.abort=new AbortController();
          const timer=this.timer=setTimeout(()=>abort.abort(),5200);
          try{await this.bank.prepare(abort.signal)}
          catch{/* A local oscillator can speak with no external audio. */}
          finally{clearTimeout(timer)}
        }
        if(run!==this.run) return;
        audio={...this.bank.compose(item.ids),kind:!this.bank.kit?'Oscillator':item.line?'Synth fallback':'Synth'};
      }
      if(document.hidden || ctx.state!=='running') throw Error('Paused');
      // A transient failure should retry the real instrument on the next play.
      if(audio.kind==='Synth'||audio.kind==='Recording') item.audio=audio;
      const src=this.source=ctx.createBufferSource();
      const level=this.level=ctx.createGain();
      level.gain.value=audio.kind==='Recording' ? .79 : .78;
      src.buffer=audio.buffer;
      src.connect(level).connect(ctx.destination);
      this.release=playbackSession();
      const start=ctx.currentTime;
      src.onended=()=>{
        if(run!==this.run) return;
        this.stop();
        onEnd();
      };
      src.start(start);
      // A context can still report running after an interruption even
      // though its clock has stopped. Let the next tap open a fresh one.
      let last=start;
      const check=()=>{
        if(run!==this.run) return;
        const now=ctx.currentTime;
        if(now<=last){retry();return;}
        last=now;
        this.timer=setTimeout(check,1800);
      };
      this.timer=setTimeout(check,1800);
      onStart(audio);
      const tick=()=>{
        if(run!==this.run) return;
        const secs=Math.max(0,ctx.currentTime-start);
        onFrame(Math.min(1,secs/audio.buffer.duration),secs);
        this.frame=requestAnimationFrame(tick);
      };
      tick();
    }catch{retry();}
  }
  close(){
    this.stop();
    this.discardContext();
  }
}
