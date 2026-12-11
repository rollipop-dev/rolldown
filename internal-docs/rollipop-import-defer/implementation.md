# Rollipop `import defer` — Implementation

> The rationale lives in [design.md](./design.md).

## Data flow

1. **Scan.** Upstream's scanner sets `ImportRecordMeta::DeferPhase` and saves the deferred
   statement flags (`EcmaView::import_defer_scan`) when `experimental.importDefer` is on.
2. **Support decision.** `apply_import_defer_support`
   (`crates/rolldown/src/utils/import_defer_fallback.rs`) returns early for Rollipop and calls
   `keep_runtime_deferral` (`crates/rolldown/src/rollipop/import_defer.rs`): it merges the saved
   flags (`keep_deferral`) and swaps `DeferPhase` for `ImportRecordMeta::RollipopDeferPhase`. From
   here on, the link stage treats the record as an eager import.
3. **Finalize.** `RollipopAstFinalizer` (`crates/rolldown/src/module_finalizers/rollipop.rs`):
   - `import defer * as ns from './x'` declares `var import_x_.._deferred =
     __rollipop_require__.z(id[, mode])` once per importee (`create_deferred_namespace_binding`)
     and binds `ns` to it. No eager `__rollipop_require__(id)` is emitted for the record.
   - A named member read of `ns` (`ns.foo`, `ns["foo"]`, not `then`, not a write) becomes the
     eager namespace expression (`__rollipop_require__(id)` or `.i(id[, mode])`); everything else
     keeps the deferred object.
   - `import.defer('./x')` becomes `Promise.resolve().then(() => __rollipop_require__.z(id[, mode]))`
     (`rewrite_dynamic_import`).
4. **Render.** `render_rollipop` appends `rollipop-runtime-defer.js` to the runtime only when some
   module has a `RollipopDeferPhase` record (`has_deferred_imports`).

## Runtime

`__rollipop_require__.z(id, mode)` (`crates/rolldown/src/runtime/rollipop-runtime-defer.js`)
caches one `Proxy` per `mode:id`. `mode` is omitted for ESM targets, `0`/`1` for Babel/Node
interop of a CommonJS target, the same encoding as the lazy holder. Every trap with a string key
other than `then` calls `load()`, which requires the module (or its interop namespace) and keeps
the result once the module finished loading. `set` and `defineProperty` return `false`, so a write
throws in strict code.

## Options

- `output.lazyImports` is deprecated. `verify_raw_options`
  (`crates/rolldown/src/utils/prepare_build_context.rs`) errors with
  `InvalidOptionType::LazyImportsWithImportDefer` when both are set.

## Tests

- `crates/rolldown/tests/rolldown/function/format/rollipop/import_defer`: evaluation timing, bare
  read side effect, `then`, identity across importers, keys/`in`/tag traps, CommonJS interop,
  unread targets, `import.defer()`; minified and `profilerNames` variants.
- `.../import_defer_edges`: an eager importer of a deferred target, a re-exported deferred
  namespace, a cycle, and a throwing module.
- `.../import_defer_with_lazy_imports`: the option guard.
