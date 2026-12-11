use oxc::ast::builder::AstBuilder;
use oxc_traverse::traverse_mut;
use rolldown_common::OutputFormat;
use rolldown_ecmascript::EcmaAst;
use rolldown_utils::index_vec_ext::IndexVecExt;
use rolldown_utils::rayon::ParallelIterator as _;
use rustc_hash::FxHashSet;
use tracing::debug_span;

use crate::{
  chunk_graph::ChunkGraph,
  module_finalizers::rollipop::{RollipopAstFinalizer, RollipopAstFinalizerContext},
  rollipop::export_reads::{ExportReadsMap, PinnedReExportsMap, compute_export_reads},
  type_alias::{IndexEcmaAst, IndexModuleRenderOutput},
  utils::render_ecma_module::render_normal_module,
};

use super::GenerateStage;

impl GenerateStage<'_> {
  /// Finalizes and prints the modules of Rollipop output. Like `finalize_modules`, each AST is
  /// freed as soon as it is printed.
  #[tracing::instrument(level = "debug", skip_all)]
  pub(super) fn finalize_rollipop_modules(
    &self,
    chunk_graph: &ChunkGraph,
    mut ast_table: IndexEcmaAst,
  ) -> IndexModuleRenderOutput {
    debug_assert!(matches!(self.options.format, OutputFormat::Rollipop));

    let printed = debug_span!("finalize_rollipop_modules").in_scope(|| {
      let link_output = &*self.link_output;
      let options = self.options;
      // Modules matched by `lazyImports.exclude` are always imported eagerly.
      let lazy_import_excluded = options
        .lazy_imports
        .as_ref()
        .filter(|lazy| {
          !lazy.exclude.is_empty() && crate::rollipop::is_lazy_imports_enabled(options)
        })
        .map(|lazy| {
          let cwd = options.cwd.to_string_lossy();
          link_output
            .module_table
            .modules
            .iter()
            .filter_map(|module| module.as_normal())
            .filter(|module| lazy.is_excluded(module.id.as_str(), &cwd))
            .map(|module| module.idx)
            .collect::<FxHashSet<_>>()
        })
        .unwrap_or_default();
      let lazy_import_excluded = &lazy_import_excluded;
      // Re-export getters that are read decide whether re-exported imports can be lazy.
      let (lazy_export_reads, lazy_pinned_re_exports) =
        if crate::rollipop::is_lazy_imports_enabled(options) {
          compute_export_reads(link_output)
        } else {
          (ExportReadsMap::default(), PinnedReExportsMap::default())
        };
      let lazy_export_reads = &lazy_export_reads;
      let lazy_pinned_re_exports = &lazy_pinned_re_exports;
      ast_table
        .par_iter_mut_enumerated()
        .filter(|(idx, _ast)| {
          link_output.module_table[*idx].as_normal().is_some_and(|m| {
            // The Rollipop renderer also prints a runtime retained by chunk planning.
            m.idx == link_output.runtime.id() || link_output.metas[m.idx].is_included
          })
        })
        .filter_map(|(idx, ast_slot)| {
          chunk_graph.module_to_chunk[idx]?;
          let mut ast = ast_slot.take()?;
          let module = link_output.module_table[idx].as_normal().unwrap();
          let unique_index = idx.raw() as usize;
          // SAFETY: The finalizer creates replacement nodes with the program allocator.
          unsafe { ast.program_cell_mut() }.with_mut(|fields| {
            let scoping = EcmaAst::make_semantic(fields.program).into_scoping();
            let mut finalizer = RollipopAstFinalizer::new(
              AstBuilder::new(fields.allocator),
              RollipopAstFinalizerContext {
                link_output,
                options,
                module,
                unique_index,
                lazy_import_excluded,
                lazy_export_reads,
                lazy_pinned_re_exports,
              },
            );
            traverse_mut(&mut finalizer, fields.allocator, fields.program, scoping, ());
          });
          // Rollipop wraps every module in a factory function, so module bodies get one indent.
          Some((idx, render_normal_module(module, options, &mut ast, 1)))
        })
        .collect::<Vec<_>>()
    });

    let mut printed_modules: IndexModuleRenderOutput = ast_table.iter().map(|_| None).collect();
    for (idx, render) in printed {
      printed_modules[idx] = Some(render);
    }
    printed_modules
  }
}
