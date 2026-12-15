# Qualified-path cleanup — agent 01

Work in `/home/user/xyan/xy.ai.workbench/rag/resident`. Edit only the Rust files in this assignment. The paths below are relative to that directory. The numbers are line references from the report, not replacement offsets.

1. Read each file once with all its listed diagnostics together. Inspect the header imports, the qualified occurrences, and the scopes in which the short names would resolve. Do not design a general rewrite or apply replacements across the project.
2. Reuse an existing import if it denotes the same item. Otherwise add the shortest valid import in the file header and change only the relevant code occurrences. Use the original names, not aliases. For an associated item that cannot be imported directly, import its type and keep `Type::member`. Preserve `cfg` conditions when an import needs the same platform or feature guard as its uses.
3. A matching spelling is not proof of a collision: a binding inside a callback may not shadow the call outside it, and Rust has separate namespaces. If both different items must remain bound in the same namespace and scope, and the fix would require renaming a type or variant or splitting a module, leave that case untouched. Record both items and their scopes. Leave the `Cpu`/`Gpu` variant refactoring and any diagnostic already marked as a variant import conflict out of scope.
4. Do not edit `rust-check`, architecture settings, or other agents’ files. Do not use Git or Rustfmt. Keep code and new comments in English; add comments only when the code does not explain the reason. Keep module tests in `<level>/test/<name>.rs` and the existing `#[cfg(test)]` / `#[path = "test/<name>.rs"]` / `mod tests;` footer intact.

Return the changed files, the unresolved diagnostics with concrete reasons, and any verification performed. The coordinator runs `runTests` after all batches are complete. If it stops at the architecture gate because genuine conflicts remain, distinguish that from a test failure. The build directory is `.bin`; a compile-only check is `cargo check --offline --tests --target-dir .bin`.

## Assignment (27 files, 49 diagnostics)

### `src/a/advice_error.rs`

- `io::Error` — line(s) 12

### `src/a/lower_priority_background_pool.rs`

- `log::warn` — line(s) 3

### `src/a/test/resident_error/io_error_exposes_its_source.rs`

- `io::Error` — line(s) 14

### `src/a/tokenizer.rs`

- `tokenizers::Tokenizer` — line(s) 3

### `src/b/from_lib_dtype.rs`

- `candle_core::DType` — line(s) 8, 10, 11, 12, 13, 14, 15

### `src/b/impl_gpu_event_backend_for_cu_event_cuda.rs`

- `drv::event::query` — line(s) 17
- `sys::CUresult` — line(s) 19
- `drv::event::synchronize` — line(s) 26

### `src/b/impl_gpu_event_backend_for_cu_event_gpu.rs`

- `drv::event::query` — line(s) 17
- `sys::CUresult` — line(s) 19
- `drv::event::synchronize` — line(s) 26

### `src/b/impl_stream_owner_cuda_record.rs`

- `sys::CUevent_flags` — line(s) 18
- `drv::event::record` — line(s) 24

### `src/b/impl_stream_owner_cuda_synchronize.rs`

- `drv::stream::synchronize` — line(s) 11

### `src/b/impl_stream_owner_gpu_synchronize.rs`

- `drv::stream::synchronize` — line(s) 11

### `src/b/visit_tree/visit_tree.rs`

- `path::absolute` — line(s) 34

### `src/c/impl_advice_target_for_mmap_advisor/a/impl_mmap_advisor_advise_cold.rs`

- `libc::c_int` — line(s) 13
- `libc::_SC_PAGESIZE` — line(s) 14
- `libc::sysconf` — line(s) 14
- `io::Error` — line(s) 16, 24
- `libc::c_void` — line(s) 22
- `libc::madvise` — line(s) 22

### `src/c/impl_cpu_score_kernel_for_builtin_kernel/a/row_score/b/dot_with/dot_with.rs`

- `Isa::Avx2Fma` — line(s) 11

### `src/c/impl_cpu_score_kernel_for_builtin_kernel/a/row_score/b/sq_dist_with/sq_dist_with.rs`

- `Isa::Avx2Fma` — line(s) 11

### `src/c/impl_deserialize_for_raw_header.rs`

- `fmt::Result` — line(s) 27

### `src/c/impl_stream_backend_for_copy_stream_backend.rs`

- `sys::CUevent_flags` — line(s) 24

### `src/c/test/walk_tree/impl_temp_tree_write.rs`

- `fs::write` — line(s) 9

### `src/c/test/walk_tree/symlinks_are_opt_in_and_directory_cycles_are_skipped.rs`

- `std::os::unix::fs::symlink` — line(s) 16, 17

### `src/d/impl_batch_compute_for_cpu_batch_compute.rs`

- `BatchKernel::Add` — line(s) 38
- `BatchKernel::Mul` — line(s) 41

### `src/d/impl_module_loader_for_driver_loader_driver.rs`

- `sys::CUresult` — line(s) 59

### `src/d/impl_tokenizer_shared_from_descriptor/a/impl_tokenizer_from_descriptor/a/impl_tokenizer_from_file.rs`

- `tokenizers::Tokenizer` — line(s) 32

### `src/d/impl_write_pointer_region_new/a/test/impl_write_state_new/only_one_caller_wins_the_log_slot.rs`

- `thread::scope` — line(s) 11

### `src/d/impl_write_state_claim_group/test/impl_write_state_claim_group/run_threads.rs`

- `thread::scope` — line(s) 15

### `src/e/check_entry_owner.rs`

- `ResidentError::Index` — line(s) 25, 28

### `src/e/gpu_dtype.rs`

- `crate::c::scoring_fn::scoring` — line(s) 37
- `crate::c::operands::operands` — line(s) 38

### `src/e/impl_background_pool_shutdown.rs`

- `thread::current` — line(s) 13

### `src/e/impl_lazy_index_file_loaded/a/impl_lazy_index_file_open/b/impl_lazy_index_file_load_backing/impl_lazy_index_file_load_backing.rs`

- `memmap2::Mmap` — line(s) 30
- `AccessKind::Mmap` — line(s) 47
