# Rollipop `import defer` — Design

> How this is realized in code lives in [implementation.md](./implementation.md).

## Summary

With `experimental.importDefer`, `format: 'rollipop'` keeps the deferred evaluation of
`import defer * as ns from './x'` and `import.defer('./x')`. It replaces the deprecated
`output.lazyImports` ([../rollipop-lazy-imports/design.md](../rollipop-lazy-imports/design.md)):
the source marks the imports to defer, instead of the bundler deciding for every import.

## Goals

- The first evaluation of the entry runs only the modules that it uses. A deferred module runs at
  the first access to its namespace, not when the importer runs.
- No change to builds without `import defer`, and no change to the scan, link or tree-shaking
  results of Rollipop builds beyond what the deferred scan already adds.
- Keep the fork code isolated from upstream's scope-hoisting implementation of `import defer`
  ([../import-defer/design.md](../import-defer/design.md)).

## Decisions

- **The runtime defers, not the link stage.** Each Rollipop module is already a factory that runs
  at its first `__rollipop_require__`. A deferred import only has to skip that call until the
  first access. Upstream's machinery (closure wrappers, `init_x`, lazy hosts, the whole-build
  fallback) exists because scope hoisting puts module bodies inline; none of it applies. The link
  stage therefore sees an eager import, and no upstream fallback reason (externals, chunks, TLA)
  is evaluated for Rollipop.
- **The deferred scan still applies.** A read of a deferred namespace evaluates the module, so a
  bare `ns.foo;` must survive tree shaking. The Rollipop branch merges the deferred statement
  flags exactly like upstream's keep path (`keep_deferral`).
- **Static reads skip the `Proxy`.** `ns.foo` becomes `__rollipop_require__(id).foo` (or `.i(id)`
  for CommonJS), the same code as an eager read plus a cache lookup. Only an escaping `ns`
  (`f(ns)`, `export { ns }`, `Object.keys(ns)`) and `ns.then` use the deferred namespace object.
- **One object per module and interop mode** (`__rollipop_require__.z`), so every deferred import
  and `import.defer()` of a module gives the same object, as the proposal requires.
- **Cycles read partial exports.** A deferred access to a module that is still evaluating reads
  its partial exports, as an eager Rollipop import does, instead of the proposal's `TypeError`.
  Rollipop's module system is CommonJS-like and React Native code relies on that.
- **Writes are build errors.** `ns.foo = 1` reports `ASSIGN_TO_IMPORT` at build time (the link
  stage sees an eager namespace). A deferred namespace would reject it at run time anyway.
- **`lazyImports` and `importDefer` are mutually exclusive** (`INVALID_OPTION`). Both rewrite the
  same import declarations, and `lazyImports` is going away.

## Known limits

- Dev mode turns `experimental.importDefer` off (upstream), so deferred imports are eager there.
- External modules stay eager: Rollipop has no runtime loader for them (`__rollipop_require__.e`).
- The deferred namespace object needs `Proxy` (Hermes supports it by default).
- No top-level `await` handling: Hermes has no top-level `await`.
