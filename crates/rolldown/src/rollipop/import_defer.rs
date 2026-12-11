// See internal-docs/rollipop-import-defer/implementation.md
use rolldown_common::{ImportRecordMeta, Module};

use crate::stages::scan_stage::NormalizedScanStageOutput;

use crate::utils::import_defer_fallback::keep_deferral;

pub const ROLLIPOP_DEFER_RUNTIME: &str = include_str!("../runtime/rollipop-runtime-defer.js");

/// Keeps the deferred imports of a Rollipop build in the runtime instead of in the link stage.
///
/// Each Rollipop module is a factory that runs at its first `__rollipop_require__`, so a deferred
/// import only has to skip that call until the first access. The link stage therefore sees an
/// eager import (no `DeferPhase`), and the finalizer reads `RollipopDeferPhase` instead.
///
/// The side effects of the deferred scan still apply: a read of a deferred namespace evaluates
/// the module, so tree shaking must keep the statement of such a read (`ns.foo;`).
pub fn keep_runtime_deferral(output: &mut NormalizedScanStageOutput) {
  keep_deferral(output);
  for module in output.module_table.modules.iter_mut().filter_map(Module::as_normal_mut) {
    for rec in module.ecma_view.import_records.iter_mut().filter(|rec| rec.is_defer_phase()) {
      rec.meta.remove(ImportRecordMeta::DeferPhase);
      rec.meta.insert(ImportRecordMeta::RollipopDeferPhase);
    }
  }
}

/// Whether any module of the build has a deferred import, so the output needs the deferred
/// namespace helper (`__rollipop_require__.z`).
pub fn has_deferred_imports<'a>(mut modules: impl Iterator<Item = &'a Module>) -> bool {
  modules.any(|module| {
    module.as_normal().is_some_and(|module| {
      module
        .import_records
        .iter()
        .any(|rec| rec.meta.contains(ImportRecordMeta::RollipopDeferPhase))
    })
  })
}
