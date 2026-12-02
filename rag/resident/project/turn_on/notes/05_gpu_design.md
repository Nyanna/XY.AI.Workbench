# 05 GPU executor – design note

Status: analysis revised after review; open points at the end. Device smoke test (5a) is green on the
target machine (`src/t/test/gpu_shared_for/`): device 0 is CC 7.5 / `sm_75`, e5 loads through
`request_model`/`load_model` onto CUDA and runs a forward pass, a JIT kernel (nvcc via `CUDA_HOME`, loaded by
`DriverLoaderDriver`, built through the real `KernelRegister`) runs on a lane stream.

Fixed by review:

- The GPU sub-engine scores on the GPU. Similarity on the CPU is the CPU sub-engine's business only.
- The GPU computes in the precision the task requests, resolved through the calibrated precision profiles
  (Pareto front of time vs. deviation).

## Findings

| # | Finding | Location |
|---|---------|----------|
| G1 | Candle weights are not placed in the `VramManager` weights arena (`VarBuilder::from_mmaped_safetensors` on `Device::new_cuda(0)`); `vram().weights_used()` stays 0 after `load_model`. 5a proves residency via `TransformerModel::device()`, `Device::is_cuda()` and a forward pass. | `r/…/impl_transformer_model_load.rs` |
| G2 | The GPU encoder opens ordinal 0 (`open_gpu`). Fine for the single 1660 SUPER. | same |
| G3 | `TransformerModel::encode` returns host floats (`to_vec1`); `Encoder::encode_async` ignores the lane. A forward that hands back the device tensor (`LibTensor`) is the one missing piece of the device path. | `l/impl_cpu_context_encode/c/impl_encoder_encode_async/…` |
| G4 | Device path exists: `wrap_device_memory`/`wrap_region` turn arena memory (`DeviceBlock`: Candle device + base address) into Candle tensors; `write_embeddings_gpu` launches the JIT write kernel (dtype conversion, optional L2) on a lane into a `Reservation` from `GpuManager`/`SegmentWriter` and returns a `GpuWriteTicket` with the lane event. | `k/impl_gpu_backend_gpu_wrap_tensor/a/wrap_region/`, `i/write_embeddings_gpu/`, `m/impl_inner_state_place/d/impl_inner_state_reserve/` |
| G5 | Mirror scoring exists: `GpuManager::ensure` → publish → `sync_to_vram(lane)` writes the segment table; `GpuKernels::run`/`dense_dot` (`KernelParams`: slot ring, segment table, queries, output, completion counter) scores slots × queries into `out`. Used by `GpuMeasurer` (calibration) and real-device tests; not yet by a `BatchRunner`. | `i/register_gpu_kernels/`, `n/impl_gpu_manager_sync_to_vram/`, `i/impl_gpu_kernels_run/`, `j/impl_measure_for_gpu_measurer/` |
| G6 | Precision machinery exists: `CalibrationStore::resolve` (fingerprint per sub-engine/model, `MissingPolicy::{ExplicitCalibrate, MostPreciseValid}`, background recalibration) → `derive_profiles` (`pareto_front` over time/deviation, merge threshold) → `PrecisionProfile { position 0..1, config: axis → value, e.g. operands → fp16 }` → `ProfileSelector::select(wish, profiles)`. GPU path choice: `Fp16FirstPolicy` (`PathPolicy`) picks the dtype from capabilities and `req.capabilities` (fp32-only demand). | `h/impl_calibration_store_resolve/`, `d/impl_profile_selector_select/`, `g/impl_path_policy_for_fp16_first_policy.rs` |
| G7 | Wiring gaps for precision: nothing constructs `CalibrationStore` in production; `EmbeddingTask.precision` is not read by `expand_embedding`; `ResidentTask` carries no precision wish; the encoder dtype comes from `ModelDescriptor::compute_dtypes.gpu` (F32 for e5) and not from a selected profile. | `j/impl_expander_for_standard_expander/a/expand/expand.rs`, `t/resident_task.rs` |
| G8 | No production code built `GpuShared`/`KernelRegister`/`GpuDeviceManager`; added `t::gpu_shared_for`. | `t/gpu_shared_for.rs` |
| G9 | `ArenaCapacities::default()` is all zero, `DEFAULT_HEADROOM` = 512 MiB; the GPU handle has to set capacities (IndexSegments, Workspace, MappedHost for the ring). Candle weights/activations are outside this budget. | `b/arena_capacities.rs` |

## 1. Encoder forward on the GPU lane

`register_model` → `request_model` (never blocks: `Ready | Started | Loading | Backoff | Unavailable`) →
`load_model` runs the ticket → `LoadedEncoder` with `TransformerModel` on Candle CUDA. Today the forward copies to
the host. Device variant: forward returns the hidden tensor, mean pooling with the attention mask in Candle on the
device, then either

- target index: `write_embeddings_gpu` into a mirror slot reserved by `GpuManager` (L2 in the write kernel), or
- no target: write into a workspace region and emit `StepOutput::Device(DeviceResult)`; `DeviceToRam` reads the
  region.
  Candle runs on its own stream in the same primary context; before the write kernel on the lane stream the Candle
  stream must be ordered (event on Candle stream + wait on lane, or synchronize the Candle stream).

## 2. Scoring a query against the VRAM mirror

End-to-end pieces exist (G5): residency via `GpuManager::ensure` (+ publish), segment table via `sync_to_vram`,
query into a device buffer, slot ring = resident global slots, `dense_dot` on the lane, scores read back in
`collect`, slot → entry via `entry_at_global_slot`, TopK on the scores, `stale` from pending updates/stamps. The
`CommunicationSlot` hit-queue path (`run_pass`/`resolve_hits`) is the variant for kernel-pushed hits and is not
needed for dense scoring of all resident slots.

## 3. Attaching an index and keeping the mirror in sync

Concept: the RAM index is primary, VRAM holds a mirror; the manager applies updates in the gaps between kernel
batches; stamps keep both in sync.

`IndexManager::attach(Arc<dyn Index>)` accepts the `EntryStore` of `IndexStore` unchanged;
`GpuSubengine::attach_index` (needs reserved arenas) builds `GpuManager` + `IndexOperations`; `IndexSpec.dtype`
must equal `Index::dtype()`.

Writing: `GpuManager::write_back(&[MirrorItem { id, vector, meta, placed }])` writes into the RAM index through the
manager's `IndexWriter` (new stamp) and, if `placed` names the VRAM slot already filled by the write kernel, queues
the bind of that slot with exactly this stamp; otherwise it records the known stamp. Writes that bypass the manager
raise the index's `StampObserver`; `signal_pending` reports it, `reconcile_iteration` reloads changed and unbinds
removed entries; `run_gap` hides retired slots and reclaims segments.

## 4. launch / collect

`build_lane_resource` → `worker_lanes` lanes with own streams; `run` returns `Pending` → `park` records the lane
event, stores the batch under a process-unique tag, `GpuCompletion::submit` registers the stream callback →
`WorkerLoop::process_results` polls and passes each `FinishedLane` through the handles' routers → the GPU router
calls `LaneResource::on_finished` for owned tags → `runner.collect(lane, batch, event_result)`.

## Decisions

- Precision: the caller passes a wish in \[0, 1] per task. The GPU runner selects the closest calibrated profile
  (`ProfileSelector::select`) and computes in that profile's configuration (e.g. `operands` → fp16/fp32).
- Calibration: blocking at start (`MissingPolicy::ExplicitCalibrate` → `request_calibration` → wait), persisted
  by `CalibrationStore`; later starts reuse the record while the fingerprint matches.
- Similarity/TopK of the GPU sub-engine run on the GPU over the mirror (section 2).
- IndexWrite goes into the index: `GpuManager::write_back` with the slot written by `write_embeddings_gpu`; the
  index keeps RAM and VRAM in sync (section 3).

## Plan for 5c/5d

- Device forward returning the hidden tensor, mean pooling on the device, `write_embeddings_gpu` into a slot
  reserved by `GpuManager` (target index) or into a workspace region (`StepOutput::Device`).
- IndexWrite: `write_back` with `placed = Some(slot)`.
- Similarity: `ensure` + publish + `sync_to_vram`, `dense_dot` over the resident slots, scores → entries, TopK.
- Precision wish carried in the resident task payload; dtype from the selected profile.
