import assert from 'node:assert';

await import('./dist/main.js');

const result = globalThis.__rollipop_import_defer_edges;
assert.deepStrictEqual(result.initial, ['a']);
assert.strictEqual(result.viaEager, 'shared');
assert.deepStrictEqual(result.afterEager, ['a', 'shared', 'eager']);
assert.strictEqual(result.shared, 'shared');
assert.deepStrictEqual(result.afterShared, ['a', 'shared', 'eager']);
assert.deepStrictEqual(result.beforeTarget, ['a', 'shared', 'eager']);
assert.strictEqual(result.targetName, 'target');
assert.deepStrictEqual(result.afterTarget, ['a', 'shared', 'eager', 'target']);
assert.strictEqual(result.b, 'b');
assert.deepStrictEqual(result.afterCycle, ['a', 'shared', 'eager', 'target', 'b:a']);
// A failed evaluation throws its error at every access, and runs once.
assert.deepStrictEqual(result.errors, ['boom', 'boom']);
assert.strictEqual(result.throwsRan, 1);
