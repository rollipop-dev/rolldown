import assert from 'node:assert';

await import('./dist/main.js');

const result = globalThis.__rollipop_import_defer;
// `log.js` is an eager import; no deferred module ran yet.
assert.deepStrictEqual(result.initial, []);
assert.strictEqual(result.then, undefined);
assert.deepStrictEqual(result.afterThen, []);
assert.deepStrictEqual(result.afterTouched, ['touched']);
assert.strictEqual(result.value, 1);
assert.strictEqual(result.call, 1);
assert.deepStrictEqual(result.afterValue, ['touched', 'dep']);
assert.strictEqual(result.sameObject, true);
assert.deepStrictEqual(result.keys, ['getValue', 'value']);
assert.strictEqual(result.has, true);
// The tag of an unread deferred namespace does not evaluate it.
assert.strictEqual(result.tag, true);
assert.deepStrictEqual(result.cjsBefore, ['touched', 'dep']);
assert.strictEqual(result.cjsAnswer, 42);
assert.strictEqual(result.cjsDefaultAnswer, 42);
assert.deepStrictEqual(result.afterCjs, ['touched', 'dep', 'cjs']);

const dynamic = await result.dynamic;
assert.deepStrictEqual(dynamic.before, ['touched', 'dep', 'cjs']);
assert.strictEqual(dynamic.lazyValue, 'lazy');
assert.deepStrictEqual(dynamic.after, ['touched', 'dep', 'cjs', 'lazy']);
// Never read, so never evaluated.
assert.ok(!dynamic.after.includes('unused'));
assert.ok(!dynamic.after.includes('then'));
