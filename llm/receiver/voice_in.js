// Imported only on Speak. A confirmation authorises exactly one operation.
// A failed local decoder may OFFER a browser mic, never start it for you.
import {createSpeechInput,probeLocalCapability,describeSpeechError,detectSpeech} from './speech.js';

const instances=new Map();
async function machine(config){
  if(!config)return null;
  if(instances.has(config))return instances.get(config);
  const parsed=JSON.parse(config), assets={};
  const {createLocalStt,detectLocalStt}=await import('./local_stt.js');
  if(!detectLocalStt())return null;
  for(const kind of ['model','wasm']){
    const path=parsed[kind+'Url'],hash=parsed[kind+'Sha256'],bytes=parsed[kind+'Bytes'];
    if(!/^\/llm\/speech\/[a-zA-Z0-9._-]+$/.test(path)||!/^[a-f0-9]{64}$/.test(hash)||
       !path.includes(hash.slice(0,12))||!Number.isSafeInteger(bytes)||bytes<=0||bytes>25*1024*1024)return null;
    if(!path.endsWith(kind==='model'?'.mst1':'.wasm'))return null;
    assets[kind+'Url']=path;
    assets[kind+'Sha256']=hash;
    assets[kind+'Bytes']=bytes;
  }
  const pair={config,assets,model:createLocalStt(assets)};
  instances.set(config,pair);
  return pair;
}

function localOffer({config,assets,model}){
  const download=!model.isLoaded();
  const size=(Math.ceil((assets.modelBytes+assets.wasmBytes)/100000)/10).toFixed(1);
  return {
    model:true, download, canSwitch:download&&detectSpeech().supported,
    heading:'On-device speech',
    notice:download
      ? 'Load Moonshine Tiny ('+size+' MB) to recognize English here. The mic stays off until you start it.'
      : 'Speak one question in English. Audio stays on this device. The reply plays aloud.',
    action:download?'Load speech':'Start mic',
    create(hooks){
      let cancelled=false,complete=false,listening=false;
      const status=message=>hooks.onState('working',{message});
      return {
        stop(){model.stopListening()},
        dispose(){
          cancelled=true;
          // A cancelled download or in-progress inference should stop
          // using the network / CPU. Keep an idle loaded engine for reuse.
          if(!complete&&(download||!listening)){
            model.dispose();
            if(instances.get(config)?.model===model)instances.delete(config);
          }else model.cancel();
        },
        async start(){
          try{
            if(download){
              status('Loading Moonshine Tiny · '+size+' MB');
              await model.prepare(loaded=>{
                if(!cancelled)status('Loading Moonshine Tiny · '+Math.min(99,Math.floor(100*loaded/assets.modelBytes))+'%');
              });
              complete=true;
              if(!cancelled)hooks.onReady();
              return;
            }
            status('Waiting for the microphone…');
            const result=await model.listenOnce({
              onBeforeListen:hooks.onBeforeListen,
              onState(state){
                if(state==='transcribing'){
                  listening=false;
                  status('Transcribing on this device…');
                }
              },
              onLevel(value){
                if(!listening&&!cancelled){
                  listening=true;
                  hooks.onState('listening');
                }
                if(!cancelled)hooks.onLevel(value);
              },
            });
            complete=true;
            if(!cancelled)hooks.onFinal(result.text);
          }catch(error){
            if(cancelled)return;
            const code=error.code||'model-failed';
            hooks.onError(code,describeSpeechError(code));
          }
        },
      };
    },
  };
}

export async function chooseInput(browserOnly=false,config){
  if(!browserOnly){
    const model=await machine(config).catch(()=>null);
    if(model)return localOffer(model);
  }
  const info=await probeLocalCapability();
  if(!info.supported)return null;
  const local=info.mode==='local-ready';
  // No automatic browser language pack download of unknown size.
  const route=local?info:{...info,mode:'browser-service'};
  return {
    service:!local,
    heading:local?'Browser · on device':'Browser speech',
    notice:local
      ? 'Your browser can recognize English on this device. Speak once. The reply plays aloud.'
      : 'Your browser may send your voice to its speech service. Speak once. The reply plays aloud.',
    action:local?'Start mic':'Use browser mic',
    create:hooks=>createSpeechInput({...hooks,capability:route,
      privacyPolicy:local?'local-only':'prefer-local'}),
  };
}
