import defer * as shared from './shared.js';
import defer * as throws from './throws.js';
import { log } from './log.js';
import { target } from './reexport.js';
import { readB } from './cycle-a.js';

const result = (globalThis.__rollipop_import_defer_edges = {});

result.initial = [...log];
// An eager importer runs the deferred target too; the deferred read then sees its exports.
result.viaEager = require('./eager.js').viaEager;
result.afterEager = [...log];
result.shared = shared.shared;
result.afterShared = [...log];
// A re-exported deferred namespace stays deferred.
result.beforeTarget = [...log];
result.targetName = target.name;
result.afterTarget = [...log];
// `cycle-b.js` reads `a` from the evaluated `cycle-a.js`.
result.b = readB();
result.afterCycle = [...log];
const errors = [];
for (let i = 0; i < 2; i++) {
  try {
    throws.value;
  } catch (error) {
    errors.push(error.message);
  }
}
result.errors = errors;
result.throwsRan = log.filter((entry) => entry === 'throws').length;
