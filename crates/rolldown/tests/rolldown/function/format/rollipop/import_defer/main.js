import defer * as dep from './dep.js';
import defer * as cjs from './cjs.cjs';
import defer * as unused from './unused.js';
import defer * as thenOnly from './then.js';
import defer * as touched from './touched.js';
import { log } from './log.js';
import { readDep } from './other.js';

const result = (globalThis.__rollipop_import_defer = {});

result.initial = [...log];
// A read of `then` evaluates nothing and is always absent.
result.then = thenOnly.then;
result.afterThen = [...log];
// A bare read is a side effect: it evaluates the module.
touched.value;
result.afterTouched = [...log];
result.value = dep.value;
result.call = dep.getValue();
result.afterValue = [...log];
// Every deferred import of a module gives one object.
result.sameObject = readDep() === dep;
result.keys = Object.keys(dep).sort();
result.has = 'value' in dep && !('missing' in dep);
result.tag = Object.prototype.toString.call(unused) === '[object Deferred Module]';
result.cjsBefore = [...log];
result.cjsAnswer = cjs.answer;
result.cjsDefaultAnswer = cjs.default.answer;
result.afterCjs = [...log];
result.dynamic = import.defer('./lazy.js').then((ns) => {
  const before = [...log];
  const lazyValue = ns.lazyValue;
  return { before, lazyValue, after: [...log] };
});
