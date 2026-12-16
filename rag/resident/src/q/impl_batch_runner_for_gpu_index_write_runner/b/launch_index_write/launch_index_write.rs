use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::device_class::DeviceClass;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::h::kernel_slot::KernelSlot;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::a::meta_error::MetaError;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::h::planned_operation::PlannedOperation;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::c::op_error::op_error;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::write_runs::write_runs;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::b::resident_task_error::ResidentTaskError::Index as ResidentTaskErrorIndex;
use std::cmp::PartialEq;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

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
    let fail = |reason: String| op_error(device, IndexWrite, reason);
    if op.kind() != IndexWrite {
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
            Contract(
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
        .map_err(Contract)?;
    if rows != request.entries.len() {
        return Err(
            Contract(
                format!("IndexWrite: {rows} rows for {} entries", request.entries.len()),
            ),
        );
    }
    let mut entries: Vec<EntryId> = Vec::with_capacity(rows);
    let mut metas: Vec<ChunkMeta> = Vec::with_capacity(rows);
    for (entry, meta) in &request.entries {
        let meta = ChunkMeta::decode(meta)
            .map_err(|e| {
                Contract(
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
        .map_err(|e| ResidentTaskErrorIndex(e.to_string()))?;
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
