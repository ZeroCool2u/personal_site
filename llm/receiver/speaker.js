// A public recording is one whole utterance. Missing audio uses the same
// caption through the original 32-slot formant synthesizer.
import {BoardVoice} from './voice_audio.js';
import {fetchVerified} from './store.js';

function render(ctx, bank, ids){
  let cursor=0, end=0;
  const parts=[], onset=[];
  for(const id of ids){
    const token=bank.voiceMap.tokens[id];
    const rate=token.pitch || 1;
    onset.push(cursor);
    for(const slot of token.clips){
      const data=bank.synthBuffers.get(slot).getChannelData(0);
      const length=Math.floor(data.length/rate);
      parts.push({data,rate,length,cursor});
      end=Math.max(end,cursor+length);
      cursor+=Math.round(length*.78);
    }
    cursor+=Math.floor(ctx.sampleRate*(token.pause_ms??55)/1000);
  }
  if(!parts.length) throw Error('No voiced tokens');
  const buffer=ctx.createBuffer(1,end+Math.round(.19*ctx.sampleRate),ctx.sampleRate);
  const dest=buffer.getChannelData(0);
  for(const {data,rate,length,cursor} of parts){
    for(let j=0;j<length;j++){
      const p=j*rate, k=p|0, a=p-k;
      dest[j+cursor]+=((1-a)*data[k]+a*(data[k+1]||0))*.68;
    }
  }
  // Two short wall returns. Deterministic across plays, no continuous hum.
  for(let i=0;i<dest.length;i++){
    dest[i]=Math.tanh(dest[i]+.24*(dest[i-Math.round(ctx.sampleRate*.071)]||0)
      +.12*(dest[i-Math.round(ctx.sampleRate*.113)]||0));
  }
  return {buffer,onset:onset.map(v=>v/ctx.sampleRate)};
}

export class Speaker {
  constructor(map){
    this.bank=new BoardVoice(map);
    this.run=0;
  }
  arm(){
    // Caller invokes synchronously in the user's click, including on iOS.
    const work=this.bank.unlock();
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
      this.source.stop();
      this.source.disconnect();
      this.level.disconnect();
      this.source=null;
    }
  }
  async play(item,unlocked,onStart,onFrame,onEnd){
    this.stop();
    const run=this.run;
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
          if(buffer.numberOfChannels!==2 || Math.abs(buffer.duration-item.line.frames/48000)>.06)
            throw Error('Wrong clip');
          audio={buffer,kind:'Recording'};
        }catch{
          if(run!==this.run) return;
        }finally{clearTimeout(timer)}
      }
      if(run!==this.run) return;
      if(!audio) audio={...render(ctx,this.bank,item.ids),kind:item.line?'Synth fallback':'Synth'};
      if(document.hidden || ctx.state!=='running') throw Error('Paused');
      item.audio=audio;
      const src=this.source=ctx.createBufferSource();
      const level=this.level=ctx.createGain();
      level.gain.value=audio.kind==='Recording' ? .79 : .78;
      src.buffer=audio.buffer;
      src.connect(level).connect(ctx.destination);
      const start=ctx.currentTime;
      src.onended=()=>{
        if(run!==this.run) return;
        this.stop();
        onEnd();
      };
      src.start(start);
      onStart(audio);
      const tick=()=>{
        if(run!==this.run) return;
        const secs=Math.max(0,ctx.currentTime-start);
        onFrame(Math.min(1,secs/audio.buffer.duration),secs);
        this.frame=requestAnimationFrame(tick);
      };
      tick();
    }catch{
      if(run===this.run){this.stop();onEnd('Sound unavailable. Tap Play to retry.')}
    }
  }
  close(){
    this.stop();
    this.bank.ctx?.close().catch(()=>{});
  }
}
