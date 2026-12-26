import {digest} from './bundle.js';
import {makeInputs} from './inputs.mjs';
import {createWasmEngine} from './model.js';

export async function fetchVerified(name,hash,signal){
  const response=await fetch(new URL(name,import.meta.url),{signal,credentials:'omit',referrerPolicy:'no-referrer'});
  if(!response.ok) throw Error('Missing '+name);
  const bytes=await response.arrayBuffer();
  const actual=new Uint8Array(await crypto.subtle.digest('SHA-256',bytes));
  if(Array.from(actual,x=>x.toString(16).padStart(2,'0')).join('')!==hash)
    throw Error('Mismatched '+name);
  return bytes;
}

export async function openBank(){
  const read=async name=>JSON.parse(new TextDecoder().decode(await fetchVerified(name,digest[name])));
  const [vocab,aliases,lines,voice]=await Promise.all(
    ['vocab.json','oov_map.json','utterances.json','voice_map.json'].map(read)
  );
  const inputs=makeInputs(vocab,aliases);
  inputs.validateVoices(lines,voice);
  if(lines.utterances.some(r=>r.media!==r.file.replace(/\.wav$/,'.m4a'))) throw Error('Audio order');
  return {lines:lines.utterances,voice,words:vocab.tokens,...inputs};
}

// Keep the model download independent of the dial.
export async function loadModel(){
  const [wasm,weights]=await Promise.all(['tlm3_wasm.wasm','relay.tlm3'].map(name=>fetchVerified(name,digest[name])));
  const engine=await createWasmEngine(wasm,weights,{boundedBracketRetry:true});
  if(engine.info.nLines!==121)throw Error('Wrong selector');
  return engine;
}
