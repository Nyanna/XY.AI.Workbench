# Qualified-path cleanup — agent 03

Work in `/home/user/xyan/xy.ai.workbench/rag/resident`. Edit only the Rust files in this assignment. The paths below are relative to that directory. The numbers are line references from the report, not replacement offsets.

1. Read each file once with all its listed diagnostics together. Inspect the header imports, the qualified occurrences, and the scopes in which the short names would resolve. Do not design a general rewrite or apply replacements across the project.
2. Reuse an existing import if it denotes the same item. Otherwise add the shortest valid import in the file header and change only the relevant code occurrences. Use the original names, not aliases. For an associated item that cannot be imported directly, import its type and keep `Type::member`. Preserve `cfg` conditions when an import needs the same platform or feature guard as its uses.
3. A matching spelling is not proof of a collision: a binding inside a callback may not shadow the call outside it, and Rust has separate namespaces. If both different items must remain bound in the same namespace and scope, and the fix would require renaming a type or variant or splitting a module, leave that case untouched. Record both items and their scopes. Leave the `Cpu`/`Gpu` variant refactoring and any diagnostic already marked as a variant import conflict out of scope.
4. Do not edit `rust-check`, architecture settings, or other agents’ files. Do not use Git or Rustfmt. Keep code and new comments in English; add comments only when the code does not explain the reason. Keep module tests in `<level>/test/<name>.rs` and the existing `#[cfg(test)]` / `#[path = "test/<name>.rs"]` / `mod tests;` footer intact.

Return the changed files, the unresolved diagnostics with concrete reasons, and any verification performed. The coordinator runs `runTests` after all batches are complete. If it stops at the architecture gate because genuine conflicts remain, distinguish that from a test failure. The build directory is `.bin`; a compile-only check is `cargo check --offline --tests --target-dir .bin`.

## Assignment (28 files, 50 diagnostics)

### `src/i/impl_collector_chain_collect/a/impl_collector_chain_mismatch/a/test/impl_ram_data_shape/ram_data_shapes.rs`

- `RamData::ScoredHitResult` — line(s) 12

### `src/i/impl_collector_chain_collect/impl_collector_chain_collect.rs`

- `RamData::ScoredHitResult` — line(s) 65

### `src/i/impl_gpu_backend_gpu_new/a/impl_stream_owner_gpu_create.rs`

- `drv::stream::create` — line(s) 16

### `src/i/impl_gpu_backend_gpu_new/impl_gpu_backend_gpu_new.rs`

- `sys::CUmemPool_attribute` — line(s) 207

### `src/i/impl_gpu_kernels_run/a/impl_gpu_kernels_function.rs`

- `GpuKernelError::Kernel` — line(s) 37, 46

### `src/i/impl_gpu_kernels_run/impl_gpu_kernels_run.rs`

- `GpuKernelError::Lane` — line(s) 62

### `src/i/impl_index_for_entry_store/b/impl_entry_store_remove.rs`

- `SlotEntry::Live` — line(s) 32

### `src/i/impl_index_for_entry_store/impl_index_for_entry_store.rs`

- `SlotEntry::Live` — line(s) 55, 68, 90

### `src/i/impl_segment_writer_commit.rs`

- `WriteError::Event` — line(s) 30

### `src/i/impl_staging_ring_pinned/a/impl_gpu_backend_gpu_allocate_pinned/a/impl_pinned_buffer_allocate/impl_pinned_buffer_allocate.rs`

- `ptr::write_bytes` — line(s) 29

### `src/j/impl_expander_for_standard_expander/a/expand/expand.rs`

- `OperationKind::Pooling` — line(s) 144

### `src/j/impl_launcher_launch/a/impl_launcher_first_launch.rs`

- `LaunchError::WarmUp` — line(s) 41

### `src/j/impl_step_payload_abort/a/test/impl_task_abort/complete_and_abort_race.rs`

- `thread::scope` — line(s) 20

### `src/j/impl_subengine_core_kernel.rs`

- `SubengineError::Kernel` — line(s) 16

### `src/k/impl_segment_arena_place.rs`

- `SegmentArenaError::Allocator` — line(s) 38

### `src/l/impl_vram_manager_reserved/a/impl_vram_manager_reserve_all.rs`

- `GpuError::Budget` — line(s) 39, 41, 45

### `src/m/execute_embedding_batch/a/test/impl_write_result_valid_len/overflow_is_logged_exactly_once_per_state.rs`

- `thread::scope` — line(s) 18

### `src/m/impl_inner_state_index.rs`

- `GpuManagerError::Index` — line(s) 10

### `src/m/impl_inner_state_manifest_specs/a/impl_segment_spec_from_view/a/impl_segment_view_descriptor.rs`

- `SlotError::Addr` — line(s) 15

### `src/m/impl_inner_state_publish_manifest/impl_inner_state_publish_manifest.rs`

- `GpuManagerError::Manifest` — line(s) 30, 41

### `src/m/impl_inner_state_reserve/impl_inner_state_reserve.rs`

- `TargetPlacement::Unpublished` — line(s) 56

### `src/n/impl_inner_state_place/impl_inner_state_place.rs`

- `TargetPlacement::Unpublished` — line(s) 84
- `Placement::Placed` — line(s) 102

### `src/n/index_write_step/index_write_step.rs`

- `ResidentTaskError::Index` — line(s) 81, 85

### `src/n/test/cpu_scoring_calibration.rs`

- `DeviationOutcome::Measured` — line(s) 10
- `ValidityKind::Valid` — line(s) 13
- `TimeProbe::Time` — line(s) 20
- `std::env::temp_dir` — line(s) 25
- `fs::create_dir_all` — line(s) 27, 30
- `std::iter::once` — line(s) 29
- `fs::write` — line(s) 31
- `fs::remove_dir_all` — line(s) 98, 110

### `src/n/top_k_step.rs`

- `RamData::ScoredHitResult` — line(s) 49, 71, 72

### `src/o/impl_gpu_manager_ensure/c/load_aggregated/load_aggregated.rs`

- `std::thread::scope` — line(s) 63

### `src/o/impl_gpu_manager_ensure/impl_gpu_manager_ensure.rs`

- `Placement::Placed` — line(s) 98

### `src/q/impl_batch_runner_for_gpu_index_write_runner/a/write_embeddings_gpu.rs`

- `OutputError::PoolNorm` — line(s) 60
- `OutputError::Kernel` — line(s) 112, 117
- `OutputError::Lane` — line(s) 135
