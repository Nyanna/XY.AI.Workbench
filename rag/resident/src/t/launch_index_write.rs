use crate::a::entry_id::EntryId;
use crate::a::normalization::Normalization;
use crate::a::operation_kind::OperationKind;
use crate::a::pooling::Pooling;
use crate::b::pool_norm::PoolNorm;
use crate::e::device_result::DeviceResult;
use crate::e::lane::Lane;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
use crate::o::kernel_slot::KernelSlot;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::driver_write_launcher::DriverWriteLauncher;
use crate::t::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::t::kernel_runs::kernel_runs;
use crate::t::narrow_rows::narrow_rows;
use crate::t::op_error::op_error;
use crate::t::pending_index_write::PendingIndexWrite;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::run_reservation::run_reservation;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::lib_tensor::LibTensor;
use crate::e::gpu_write_ticket::GpuWriteTicket;
/// Starts the kernel writes of an IndexWrite step whose rows are in the workspace: one slot per
/// write-plan entry is reserved in the VRAM index and written on `lane`. On failure the slots are
/// given up; the input region is released by the caller.
pub(crate) fn launch_index_write(
    runner: &GpuIndexWriteRunner,
    lane: &Lane,
    step: &ResidentStep,
    input: &DeviceResult,
) -> Result<PendingIndexWrite, ResidentTaskError> {
    let op = &step.step.node.operation;
    let device = runner.closer.device;
    let fail = |reason: String| op_error(device, OperationKind::IndexWrite, reason);
    if op.kind() != OperationKind::IndexWrite {
        return Err(
            op_error(device, op.kind(), "the index resource only runs IndexWrite"),
        );
    }
    let id = step.step.node.task_id;
    let request = runner
        .plans
        .take(id)
        .ok_or_else(|| fail(format!("no write plan for task {}", id.0)))?;
    if request.index != runner.store.id {
        return Err(
            ResidentTaskError::Contract(
                format!(
                    "the write plan targets index {}, the step writes index {}", request
                    .index, runner.store.id
                ),
            ),
        );
    }
    let dim = op.descriptor.params.dimension.unwrap_or(runner.dimension);
    let rows = runner
        .workspace
        .rows_of(input, dim)
        .map_err(ResidentTaskError::Contract)?;
    if rows != request.entries.len() {
        return Err(
            ResidentTaskError::Contract(
                format!("IndexWrite: {rows} rows for {} entries", request.entries.len()),
            ),
        );
    }
    let mut entries: Vec<EntryId> = Vec::with_capacity(rows);
    let mut metas: Vec<ChunkMeta> = Vec::with_capacity(rows);
    for (entry, meta) in &request.entries {
        let meta = ChunkMeta::decode(meta)
            .map_err(|e| {
                ResidentTaskError::Contract(
                    format!("entry {}: invalid meta: {e:?}", entry.0),
                )
            })?;
        entries.push(*entry);
        metas.push(meta);
    }
    let view = runner.workspace.wrap(input, dim).map_err(fail)?;
    let slots = runner
        .memory
        .gpu
        .reserve_kernel_slots(&entries)
        .map_err(|e| ResidentTaskError::Index(e.to_string()))?;
    match write_runs(runner, lane, &view, &slots, dim) {
        Ok(tickets) => {
            Ok(PendingIndexWrite {
                entries,
                metas,
                slots,
                input: input.handle,
                tickets,
            })
        }
        Err(reason) => {
            runner.memory.gpu.abandon_kernel_slots(slots);
            Err(fail(reason))
        }
    }
}
fn write_runs(
    runner: &GpuIndexWriteRunner,
    lane: &Lane,
    view: &LibTensor,
    slots: &[KernelSlot],
    dim: usize,
) -> Result<Vec<GpuWriteTicket>, String> {
    let norm = PoolNorm {
        pooling: Pooling::Mean,
        normalization: Normalization::None,
        dim,
    };
    let dtype = runner.store.index().dtype();
    let mut tickets = Vec::new();
    for run in kernel_runs(slots) {
        let rows = narrow_rows(view, run.clone())?;
        let target = run_reservation(&slots[run])
            .ok_or_else(|| "empty kernel run".to_string())?;
        let ticket = write_embeddings_gpu(
                &runner.kernels,
                &DriverWriteLauncher,
                lane,
                &rows,
                &norm,
                dtype,
                &target,
            )
            .map_err(|e| format!("write kernel: {e:?}"))?;
        tickets.push(ticket);
    }
    Ok(tickets)
}
