export function pageState(host){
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

const STATE_KEYS = [
  ['LAMP', ['OFF', 'ON', 'X']],
  ['FOG', ['CLEAR', 'LOW', 'HEAVY']],
  ['SOAP', ['OFF', 'ON']],
  ['CLK', ['STOCK', 'WARM', 'HOT']],
];

export function encodeStateTokens(state) {
  const raw = [state.lamp, state.fog, state.fog === 'clear' ? 'off' : state.soap, state.clock];
  return STATE_KEYS.map(([key, allowed], i) => {
    const value = String(raw[i]).toUpperCase();
    if (!allowed.includes(value)) throw Error('Bad page state ' + key);
    return '<' + key + '_' + value + '>';
  });
}
