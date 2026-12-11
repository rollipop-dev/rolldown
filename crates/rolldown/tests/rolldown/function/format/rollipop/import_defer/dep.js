import { log } from './log.js';

log.push('dep');
export const value = 1;
export function getValue() {
  return value;
}
