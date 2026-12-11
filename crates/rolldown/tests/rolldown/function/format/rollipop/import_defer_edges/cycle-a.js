import defer * as b from './cycle-b.js';
import { log } from './log.js';

log.push('a');
export const a = 'a';
export function readB() {
  return b.b;
}
