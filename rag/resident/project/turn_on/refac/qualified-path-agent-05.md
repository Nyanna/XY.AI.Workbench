# Qualified-path cleanup — agent 05

Work in `/home/user/xyan/xy.ai.workbench/rag/resident`. Edit only the Rust files in this assignment. The paths below are relative to that directory. The numbers are line references from the report, not replacement offsets.

1. Read each file once with all its listed diagnostics together. Inspect the header imports, the qualified occurrences, and the scopes in which the short names would resolve. Do not design a general rewrite or apply replacements across the project.
2. Reuse an existing import if it denotes the same item. Otherwise add the shortest valid import in the file header and change only the relevant code occurrences. Use the original names, not aliases. For an associated item that cannot be imported directly, import its type and keep `Type::member`. Preserve `cfg` conditions when an import needs the same platform or feature guard as its uses.
3. A matching spelling is not proof of a collision: a binding inside a callback may not shadow the call outside it, and Rust has separate namespaces. If both different items must remain bound in the same namespace and scope, and the fix would require renaming a type or variant or splitting a module, leave that case untouched. Record both items and their scopes. Leave the `Cpu`/`Gpu` variant refactoring and any diagnostic already marked as a variant import conflict out of scope.
4. Do not edit `rust-check`, architecture settings, or other agents’ files. Do not use Git or Rustfmt. Keep code and new comments in English; add comments only when the code does not explain the reason. Keep module tests in `<level>/test/<name>.rs` and the existing `#[cfg(test)]` / `#[path = "test/<name>.rs"]` / `mod tests;` footer intact.

Return the changed files, the unresolved diagnostics with concrete reasons, and any verification performed. The coordinator runs `runTests` after all batches are complete. If it stops at the architecture gate because genuine conflicts remain, distinguish that from a test failure. The build directory is `.bin`; a compile-only check is `cargo check --offline --tests --target-dir .bin`.

## Assignment (31 files, 42 diagnostics)

### `src/s/impl_resident_open/a/impl_resident_core_open/b/impl_index_store_open/a/impl_index_store_header_for/a/impl_tokenizer_fingerprint_from_loaded/a/test/impl_tokenizer_fingerprint_new/decoder_is_deterministic_and_parallel.rs`

- `std::thread::scope` — line(s) 22

### `src/s/impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/impl_cpu_subengine_new/a/impl_cpu_kernel_register_with_builtin/a/impl_isa_detect.rs`

- `std::is_x86_feature_detected` — line(s) 9, 10
- `Isa::Avx2Fma` — line(s) 12

### `src/s/impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/impl_cpu_subengine_new/impl_cpu_subengine_new.rs`

- `CpuError::Subengine` — line(s) 91

### `src/s/impl_resident_open/a/impl_resident_core_open/c/cpu_handle_factory/b/test/impl_cpu_subengine_config_new/new_builds_a_cpu_core_and_loads_nothing.rs`

- `crate::c::fp32::fp32` — line(s) 42, 43

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/impl_nvcc_compiler_nvcc_discover/test/impl_nvcc_compiler_nvcc_discover/parallel_compiles_of_one_file_name_do_not_clash.rs`

- `std::thread::scope` — line(s) 23

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/impl_gpu_event_backend_for_driver_event.rs`

- `drv::event::query` — line(s) 17
- `sys::CUresult` — line(s) 19
- `drv::event::synchronize` — line(s) 26

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/impl_module_loader_for_driver_loader_gpu.rs`

- `sys::CUresult` — line(s) 60

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/impl_stream_backend_for_driver_stream.rs`

- `sys::CUevent_flags` — line(s) 24

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/index_segments_are_owned_per_index_and_replaced_by_region.rs`

- `ResourceKind::Index` — line(s) 36

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/precision_resolution.rs`

- `crate::c::int8::int8` — line(s) 34

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/precision_selects_the_document_dtype.rs`

- `crate::c::fp16::fp16` — line(s) 24

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/a/gpu_shared_for/a/test/impl_kernel_register_new/settle_gpu.rs`

- `Wait::Event` — line(s) 23

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/b/gpu_index_write_runner_for/a/impl_index_sync_new/a/impl_gpu_manager_communication_slot/a/test/impl_gpu_manager_segment_directory/concurrent_calls_place_an_entry_once.rs`

- `std::thread::scope` — line(s) 21

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/b/gpu_index_write_runner_for/a/impl_index_sync_new/a/impl_gpu_manager_communication_slot/a/test/impl_gpu_manager_segment_directory/the_structure_lock_blocks_structure_changes.rs`

- `std::thread::scope` — line(s) 20

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/b/gpu_index_write_runner_for/a/register_write_kernel/test/register_write_kernel/gpu_incompatible_dtype_comes_first.rs`

- `candle_core::DType` — line(s) 28

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/b/gpu_index_write_runner_for/a/register_write_kernel/test/register_write_kernel/gpu_result_must_be_f32_n_by_dim.rs`

- `candle_core::DType` — line(s) 26, 27, 28, 29, 30

### `src/s/impl_resident_open/a/impl_resident_core_open/c/gpu_handle_factory/gpu_handle_factory.rs`

- `ResourceKind::Index` — line(s) 181

### `src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs`

- `ResidentError::Engine` — line(s) 171

### `src/s/impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/a_scored_hit_result_keeps_its_counts_and_stale_flags.rs`

- `RamData::ScoredHitResult` — line(s) 35, 37

### `src/s/impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/embed_and_search_run_on_the_gpu.rs`

- `RamData::ScoredHitResult` — line(s) 113

### `src/s/impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/scored_hits_of.rs`

- `RamData::ScoredHitResult` — line(s) 14

### `src/s/impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/shutdown_cancels_a_synchronized_gpu_batch.rs`

- `thread::scope` — line(s) 100

### `src/s/impl_resource_loader_for_gpu_lane_loader/a/test/impl_gpu_subengine_load_model/top_k_on_the_gpu_scorer_keeps_the_flags.rs`

- `RamData::ScoredHitResult` — line(s) 57, 68

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/a/impl_gpu_lane_resource_new/test/impl_gpu_lane_resource_new/gpu_shutdown_waits_before_abandoning_claims.rs`

- `thread::scope` — line(s) 32

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/a/impl_gpu_lane_resource_new/test/impl_gpu_lane_resource_new/shutdown_finishes_only_the_current_cpu_batch.rs`

- `thread::scope` — line(s) 78

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/test/impl_gpu_subengine_build_lane_resource/activation_is_idempotent_and_serialized.rs`

- `thread::scope` — line(s) 14

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/test/impl_gpu_subengine_build_lane_resource/concurrent_calls_reserve_every_arena_exactly_once.rs`

- `thread::scope` — line(s) 13

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/test/impl_gpu_subengine_build_lane_resource/concurrent_calls_see_a_failure_and_a_later_retry_succeeds.rs`

- `thread::scope` — line(s) 19

### `src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/test/impl_gpu_subengine_build_lane_resource/concurrent_sets_get_disjoint_extents.rs`

- `thread::scope` — line(s) 25

### `tests/turn_on_cpu.rs`

- `fs::write` — line(s) 65

### `tests/turn_on_support/test_tree.rs`

- `fs::write` — line(s) 58
