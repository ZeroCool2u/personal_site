// The server marks only the compact receiver. Standalone pages keep the dial.
for(const host of document.querySelectorAll('[data-relay]')) {
  if(host.shadowRoot) continue;
  const home=host.dataset.relay==='home';
  try {
    if(home) (await import('./home.js')).mountHome(host);
    else await (await import('./relay.js')).mountRelay(host);
  } catch {
    const link=document.createElement('a');
    link.href=home?'/relay':location.href;
    link.textContent=home?'Open the full receiver':'Reload the receiver';
    (host.shadowRoot||host).replaceChildren('The Relay could not load. ',link);
  }
}
