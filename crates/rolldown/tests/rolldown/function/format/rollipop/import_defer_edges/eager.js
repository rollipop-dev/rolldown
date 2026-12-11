// Imports `shared.js` eagerly, so it runs when `eager.js` runs.
import { shared } from './shared.js';
import { log } from './log.js';

log.push('eager');
export const viaEager = shared;
