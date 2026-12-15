# Qualified-path cleanup — agent 04

Work in `/home/user/xyan/xy.ai.workbench/rag/resident`. Edit only the Rust files in this assignment. The paths below are relative to that directory. The numbers are line references from the report, not replacement offsets.

1. Read each file once with all its listed diagnostics together. Inspect the header imports, the qualified occurrences, and the scopes in which the short names would resolve. Do not design a general rewrite or apply replacements across the project.
2. Reuse an existing import if it denotes the same item. Otherwise add the shortest valid import in the file header and change only the relevant code occurrences. Use the original names, not aliases. For an associated item that cannot be imported directly, import its type and keep `Type::member`. Preserve `cfg` conditions when an import needs the same platform or feature guard as its uses.
3. A matching spelling is not proof of a collision: a binding inside a callback may not shadow the call outside it, and Rust has separate namespaces. If both different items must remain bound in the same namespace and scope, and the fix would require renaming a type or variant or splitting a module, leave that case untouched. Record both items and their scopes. Leave the `Cpu`/`Gpu` variant refactoring and any diagnostic already marked as a variant import conflict out of scope.
4. Do not edit `rust-check`, architecture settings, or other agents’ files. Do not use Git or Rustfmt. Keep code and new comments in English; add comments only when the code does not explain the reason. Keep module tests in `<level>/test/<name>.rs` and the existing `#[cfg(test)]` / `#[path = "test/<name>.rs"]` / `mod tests;` footer intact.

Return the changed files, the unresolved diagnostics with concrete reasons, and any verification performed. The coordinator runs `runTests` after all batches are complete. If it stops at the architecture gate because genuine conflicts remain, distinguish that from a test failure. The build directory is `.bin`; a compile-only check is `cargo check --offline --tests --target-dir .bin`.

## Assignment (26 files, 52 diagnostics)

### `src/q/impl_batch_runner_for_gpu_index_write_runner/impl_batch_runner_for_gpu_index_write_runner.rs`

- `ResidentTaskError::Index` — line(s) 293, 358, 360

### `src/q/impl_batch_runner_for_gpu_score_runner/impl_batch_runner_for_gpu_score_runner.rs`

- `RamData::ScoredHitResult` — line(s) 173, 231

### `src/q/impl_gpu_subengine_attach_index/a/impl_gpu_subengine_index_shared/a/impl_index_shared_new/a/test/impl_table_swap_new/impl_journal_take.rs`

- `std::mem::take` — line(s) 9

### `src/q/impl_gpu_subengine_attach_index/impl_gpu_subengine_attach_index.rs`

- `GpuError::IndexMemory` — line(s) 103

### `src/q/impl_gpu_subengine_build/impl_gpu_subengine_build.rs`

- `GpuError::Subengine` — line(s) 88

### `src/q/impl_resident_core_finish/a/task_result_fn/task_result_fn.rs`

- `RamData::ScoredHitResult` — line(s) 41, 62

### `src/q/impl_resident_core_finish/a/task_result_fn/test/task_result_fn/entry_refs_come_from_a_scored_hit_result.rs`

- `RamData::ScoredHitResult` — line(s) 24

### `src/q/impl_resident_core_finish/impl_resident_core_finish.rs`

- `ResidentError::Task` — line(s) 31, 39, 40

### `src/r/impl_batch_runner_for_encode_runner/b/impl_cpu_context_encode/c/impl_encoder_encode_async/a/impl_transformer_model_encode.rs`

- `candle_core::Result` — line(s) 31

### `src/r/impl_batch_runner_for_encode_runner/b/impl_cpu_context_encode/impl_cpu_context_encode.rs`

- `CpuError::Encoder` — line(s) 37, 38, 41, 44

### `src/r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_reconcile_iteration/impl_gpu_manager_reconcile_iteration.rs`

- `Placement::Placed` — line(s) 107

### `src/r/impl_resident_index_tree/c/impl_ingest_batches_finish.rs`

- `ResidentError::Task` — line(s) 30, 37

### `src/r/impl_resident_index_tree/c/impl_ingest_batches_push/impl_ingest_batches_push.rs`

- `ResidentError::Task` — line(s) 62

### `src/r/impl_resident_index_tree/impl_resident_index_tree.rs`

- `ResidentError::Index` — line(s) 54, 103

### `src/r/impl_resident_search/b/resolve_search_hits/resolve_search_hits.rs`

- `ResidentError::Index` — line(s) 32

### `src/s/impl_batch_runner_for_gpu_encode_runner/a/impl_transformer_model_forward_hidden.rs`

- `candle_core::Result` — line(s) 31

### `src/s/impl_batch_runner_for_gpu_encode_runner/a/order_after_candle.rs`

- `sys::CUevent_wait_flags` — line(s) 35

### `src/s/impl_batch_runner_for_gpu_encode_runner/a/ordered_rows.rs`

- `candle_core::Result` — line(s) 38

### `src/s/impl_batch_runner_for_gpu_encode_runner/a/pool_on_device.rs`

- `candle_core::Result` — line(s) 38

### `src/s/impl_batch_runner_for_gpu_encode_runner/a/test/impl_operation_node_materialize/similarity_scored_hits_become_a_ranked_report.rs`

- `RamData::ScoredHitResult` — line(s) 43

### `src/s/impl_batch_runner_for_gpu_encode_runner/impl_batch_runner_for_gpu_encode_runner.rs`

- `StepOutput::Device` — line(s) 275

### `src/s/impl_resident_open/a/impl_resident_core_open/a/impl_engine_builder_handle_with.rs`

- `SubengineSpec::HandleFactory` — line(s) 27

### `src/s/impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/a/test/to_lib_dtype/impl_tile_ops_for_cpu_ops.rs`

- `candle_core::DType` — line(s) 65

### `src/s/impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/a/to_lib_dtype.rs`

- `candle_core::DType` — line(s) 3, 5, 6, 7, 8, 9, 10

### `src/s/impl_resident_open/a/impl_resident_core_open/a/impl_model_registry_with_builtin/a/build_bert_encoder/a/build_encoder/b/impl_transformer_model_load/test/impl_transformer_model_load/encoding_is_deterministic_and_thread_safe.rs`

- `std::thread::scope` — line(s) 18

### `src/s/impl_resident_open/a/impl_resident_core_open/b/impl_engine_builder_start/impl_engine_builder_start.rs`

- `EngineError::Planner` — line(s) 114, 116, 158, 217
- `JobEngine::Plain` — line(s) 146, 194
- `SubengineSpec::HandleFactory` — line(s) 148
- `JobEngine::Handle` — line(s) 153, 195
- `EngineError::Subengine` — line(s) 199
