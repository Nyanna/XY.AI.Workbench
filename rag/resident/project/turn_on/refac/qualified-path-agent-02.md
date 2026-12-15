# Qualified-path cleanup — agent 02

Work in `/home/user/xyan/xy.ai.workbench/rag/resident`. Edit only the Rust files in this assignment. The paths below are relative to that directory. The numbers are line references from the report, not replacement offsets.

1. Read each file once with all its listed diagnostics together. Inspect the header imports, the qualified occurrences, and the scopes in which the short names would resolve. Do not design a general rewrite or apply replacements across the project.
2. Reuse an existing import if it denotes the same item. Otherwise add the shortest valid import in the file header and change only the relevant code occurrences. Use the original names, not aliases. For an associated item that cannot be imported directly, import its type and keep `Type::member`. Preserve `cfg` conditions when an import needs the same platform or feature guard as its uses.
3. A matching spelling is not proof of a collision: a binding inside a callback may not shadow the call outside it, and Rust has separate namespaces. If both different items must remain bound in the same namespace and scope, and the fix would require renaming a type or variant or splitting a module, leave that case untouched. Record both items and their scopes. Leave the `Cpu`/`Gpu` variant refactoring and any diagnostic already marked as a variant import conflict out of scope.
4. Do not edit `rust-check`, architecture settings, or other agents’ files. Do not use Git or Rustfmt. Keep code and new comments in English; add comments only when the code does not explain the reason. Keep module tests in `<level>/test/<name>.rs` and the existing `#[cfg(test)]` / `#[path = "test/<name>.rs"]` / `mod tests;` footer intact.

Return the changed files, the unresolved diagnostics with concrete reasons, and any verification performed. The coordinator runs `runTests` after all batches are complete. If it stops at the architecture gate because genuine conflicts remain, distinguish that from a test failure. The build directory is `.bin`; a compile-only check is `cargo check --offline --tests --target-dir .bin`.

## Assignment (27 files, 48 diagnostics)

### `src/f/encode_and_batch/encode_and_batch.rs`

- `TextEncodingError::Batch` — line(s) 27

### `src/f/impl_background_pool_new/a/lower_priority_background.rs`

- `libc::SYS_gettid` — line(s) 6
- `libc::id_t` — line(s) 6
- `libc::syscall` — line(s) 6
- `libc::PRIO_PROCESS` — line(s) 7
- `libc::setpriority` — line(s) 7
- `log::warn` — line(s) 10

### `src/f/impl_doorbell_wait/impl_doorbell_wait.rs`

- `DoorbellError::Event` — line(s) 12

### `src/f/impl_slot_assignment_variable.rs`

- `SlotError::Addr` — line(s) 30

### `src/f/save_record/save_record.rs`

- `std::io::Result` — line(s) 52

### `src/f/score_range/a/tile_scorer.rs`

- `std::error::Error` — line(s) 11

### `src/g/impl_gpu_backend_backend_for_cuda_backend/a/impl_cuda_backend_describe/a/impl_cuda_backend_attribute.rs`

- `sys::CUdevice_attribute` — line(s) 17

### `src/g/impl_gpu_backend_backend_for_cuda_backend/a/impl_cuda_backend_describe/impl_cuda_backend_describe.rs`

- `sys::CUdevice_attribute` — line(s) 23, 27, 36

### `src/g/impl_gpu_backend_backend_for_cuda_backend/a/impl_stream_owner_cuda_create.rs`

- `sys::CUstream_flags` — line(s) 39

### `src/g/impl_gpu_backend_backend_for_cuda_backend/impl_gpu_backend_backend_for_cuda_backend.rs`

- `ptr::write_bytes` — line(s) 123

### `src/g/impl_load_manager_touch_segment/test/impl_load_manager_touch_segment/concurrent_loading_creates_no_double_state.rs`

- `std::thread::scope` — line(s) 16

### `src/g/impl_load_manager_touch_segment/test/impl_load_manager_touch_segment/manager_survives_concurrent_mixed_use.rs`

- `std::thread::scope` — line(s) 14

### `src/g/task_planner.rs`

- `std::error::Error` — line(s) 9

### `src/h/impl_entry_store_meta.rs`

- `SlotEntry::Live` — line(s) 15

### `src/h/impl_entry_store_upsert_with/a/impl_entry_store_kept_meta.rs`

- `SlotEntry::Live` — line(s) 17

### `src/h/impl_entry_store_upsert_with/impl_entry_store_upsert_with.rs`

- `SlotEntry::Live` — line(s) 57

### `src/h/impl_index_manager_activate/impl_index_manager_activate.rs`

- `RoleManager::Done` — line(s) 32, 47
- `RoleManager::Waiter` — line(s) 33, 48
- `RoleManager::Initializer` — line(s) 37, 49

### `src/h/impl_index_store_save/b/impl_index_saver_save/a/impl_index_saver_save_with/a/impl_index_saver_persist/impl_index_saver_persist.rs`

- `io::Result` — line(s) 69

### `src/h/impl_index_store_save/b/impl_index_saver_save/a/impl_index_saver_save_with/impl_index_saver_save_with.rs`

- `io::Result` — line(s) 28

### `src/h/impl_index_store_save/b/impl_index_saver_save/impl_index_saver_save.rs`

- `io::Result` — line(s) 16

### `src/h/impl_kernel_register_request/b/impl_kernel_register_get/impl_kernel_register_get.rs`

- `RoleKernel::Wait` — line(s) 57, 66
- `RoleKernel::Lead` — line(s) 61, 67

### `src/h/impl_scope_resolver_for_centroid_resolver.rs`

- `ResolveError::Index` — line(s) 51, 59

### `src/h/impl_scope_resolver_for_subtree_resolver.rs`

- `ResolveError::Index` — line(s) 38

### `src/h/impl_slot_assignment_byte_range/a/impl_slot_assignment_to_arena_range.rs`

- `SlotError::Addr` — line(s) 13

### `src/h/impl_snapshot_source_for_store_source/c/impl_entry_store_export/impl_entry_store_export.rs`

- `SlotEntry::Live` — line(s) 44

### `src/h/resource_calibration.rs`

- `CalibrationStatus::Cached` — line(s) 47
- `CalibrationStatus::StaleModel` — line(s) 49
- `CalibrationStatus::Measured` — line(s) 107

### `src/h/test/resource_calibration.rs`

- `std::env::temp_dir` — line(s) 10
- `fs::remove_dir_all` — line(s) 46, 61, 73
