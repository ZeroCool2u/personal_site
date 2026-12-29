// Both receivers share just a set of zero-based station IDs for this tab.
// No question, order, times or playback decisions go into storage.
const key='relay.heard.121.v1';
const heard=new Set();
function restore(){
  try{
    const ids=JSON.parse(sessionStorage.getItem(key));
    if(Array.isArray(ids)&&ids.length<=121){
      for(const id of ids)if(Number.isInteger(id)&&id>=0&&id<121)heard.add(id);
    }
  }catch{} // A restricted tab can still remember this page.
}

export const channel=id=>'CH '+String(id+1).padStart(3,'0');
export function score(rows,k){
  return (k+1)+' of '+rows.length+' · '+(rows[k].prob*100).toFixed(1)+'%';
}
export function outside(n){
  return n?' · '+n+(n===1?' word':' words')+' outside its 512':'';
}

export function stations(root,pick,signal){
  const rack=root.querySelector('.presets');
  const dialCount=root.querySelector('.dial-count');
  const css=document.createElement('link');
  css.rel='stylesheet';
  css.href=new URL('stations.css',import.meta.url).href;
  root.prepend(css);
  rack.innerHTML=`<div class="preset-label"><b>What it nearly said</b>
    <span class="tally" role="status"></span></div>
    <div class="keys" role="group" aria-label="What it nearly said"></div>`;
  const tally=rack.querySelector('.tally'), keys=rack.querySelector('.keys');
  let rows=null, lit=null;
  function paint(){
    const count="You've heard "+heard.size+" of 121";
    if(tally.textContent!==count)tally.textContent=count;
    if(dialCount){
      dialCount.hidden=!!rows||!heard.size;
      if(dialCount.textContent!==count)dialCount.textContent=count;
    }
    rows?.forEach(({line},i)=>{
      const button=keys.children[i], known=heard.has(line.id);
      button.setAttribute('aria-pressed',String(line.id===lit));
      button.classList.toggle('heard',known);
      button.setAttribute('aria-label',channel(line.id)+', '+line.meaning+(known?' Heard.':''));
    });
  }
  function sync(){restore();paint()}
  sync();
  window.addEventListener('pageshow',sync,{signal});
  return {
    show(next){
      if(next===rows)return;
      rows=next;
      lit=null;
      rack.hidden=!rows;
      keys.replaceChildren();
      rows?.forEach(({line},i)=>{
        const button=document.createElement('button');
        button.type='button';
        const name=document.createElement('b'), caption=document.createElement('span');
        name.textContent=channel(line.id);
        caption.textContent=line.meaning;
        button.append(name,caption);
        button.onclick=()=>pick(i);
        keys.append(button);
      });
      paint();
    },
    // Only called from Speaker's onStart, after a verified clip starts.
    started(id){
      restore();
      const repeat=heard.has(id);
      if(!repeat){
        heard.add(id);
        try{sessionStorage.setItem(key,JSON.stringify([...heard].sort((a,b)=>a-b)))}catch{}
      }
      lit=id;
      paint();
      return repeat;
    }
  };
}
