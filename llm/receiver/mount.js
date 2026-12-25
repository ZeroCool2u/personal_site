import {mountRelay} from './relay.js';

for(const host of document.querySelectorAll('[data-relay]')) {
  if(!host.shadowRoot) mountRelay(host);
}
