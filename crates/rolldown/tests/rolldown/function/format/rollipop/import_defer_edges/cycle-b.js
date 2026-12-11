import { a } from './cycle-a.js';
import { log } from './log.js';

log.push('b:' + a);
export const b = 'b';
