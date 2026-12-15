use crate::a::addr::Addr;
use crate::f::batch_runner::BatchRunner;
use crate::a::centroid_id::CentroidId;
use crate::g::chain_input::ChainInput;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::e::device_result::DeviceResult;
use crate::a::driver_write_launcher::DriverWriteLauncher;
use crate::b::embedding_write::EmbeddingWrite;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::g::index_store::IndexStore;
use crate::n::index_sync::IndexSync;
use crate::b::index_write_request::IndexWriteRequest;
use crate::g::kernel_register::KernelRegister;
use crate::h::kernel_slot::KernelSlot;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::lib_tensor::LibTensor;
use crate::a::meta_error::MetaError;
use crate::a::normalization::Normalization;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::d::output_error::OutputError;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::h::planned_operation::PlannedOperation;
use crate::b::pool_norm::PoolNorm;
use crate::a::pooling::Pooling;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::a::slot_kernel::SlotKernel;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::n::index_write_step::index_write_step::index_write_step;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::h::step_input::step_input;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Fn;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::pooling::Pooling::Mean;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Device;
use std::mem::take;

impl BatchRunner<ResidentStep> for GpuIndexWriteRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<ResidentStep>,
        result: Result<(), EventError>,
    ) {
        let device = self.closer.device;
        let mut finished = Vec::with_capacity(batch.tasks.len());
        for step in batch.tasks {
            let pending = lock(&self.pending).remove(&step.step.node.task_id);
            let outcome = match (pending, &result) {
                (None, _) => {
                    Err(
                        op_error(
                            device,
                            IndexWrite,
                            "the write was not launched",
                        ),
                    )
                }
                (Some(pending), Err(e)) => {
                    self.memory.gpu.abandon_kernel_slots(pending.slots);
                    self.workspace.release(pending.input);
                    Err(op_error(device, IndexWrite, e.cause.clone()))
                }
                (Some(pending), Ok(())) => settle_index_write(self, pending),
            };
            finished.push((step, outcome));
        }
        if let Err(e) = self.sync.pass() {
            warn!("index {}: synchronization pass failed: {e}", self.store.id);
        }
        for (mut step, outcome) in finished {
            let hits = outcome
                .map(|entries| HitList(
                    entries.into_iter().map(|id| (id, 0.0)).collect(),
                ));
            self.closer.close(&mut step, hits);
        }
    }

    fn discard(&self, batch: &ExecBatch<ResidentStep>) {
        for step in &batch.tasks {
            if let Some(pending) = lock(&self.pending).remove(&step.step.node.task_id) {
                self.memory.gpu.abandon_kernel_slots(pending.slots);
                drop(pending.tickets);
                self.workspace.release(pending.input);
            }
        }
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let device = self.closer.device;
        let steps = take(&mut batch.tasks);
        let spans = take(&mut batch.spans);
        let mut launched = Vec::new();
        let mut launched_spans = Vec::new();
        for (mut step, span) in steps.into_iter().zip(spans) {
            let input = match step_input(&step.step.node.input) {
                Some(Device(input)) => input.clone(),
                _ => {
                    let outcome = catch_unwind(
                            AssertUnwindSafe(|| {
                                index_write_step(
                                    &self.store,
                                    &self.plans,
                                    self.dimension,
                                    &step,
                                )
                            }),
                        )
                        .unwrap_or_else(|payload| {
                            Err(
                                op_error(
                                    device,
                                    IndexWrite,
                                    panic_reason(payload.as_ref()),
                                ),
                            )
                        });
                    self.closer.close(&mut step, outcome);
                    continue;
                }
            };
            let started = catch_unwind(
                    AssertUnwindSafe(|| launch_index_write(self, lane, &step, &input)),
                )
                .unwrap_or_else(|payload| {
                    Err(
                        op_error(
                            device,
                            IndexWrite,
                            panic_reason(payload.as_ref()),
                        ),
                    )
                });
            match started {
                Ok(pending) => {
                    lock(&self.pending).insert(step.step.node.task_id, pending);
                    launched.push(step);
                    launched_spans.push(span);
                }
                Err(error) => {
                    self.workspace.release(input.handle);
                    self.closer.close(&mut step, Err(error));
                }
            }
        }
        if launched.is_empty() {
            return Finished;
        }
        batch.tasks = launched;
        batch.spans = launched_spans;
        Pending
    }
}

/// Maximal ranges of consecutive slots whose device addresses follow each other, so that one
/// kernel launch can write each range.
fn kernel_runs(slots: &[KernelSlot]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, slot) in slots.iter().enumerate() {
        let follows = i > 0 && {
            let previous = &slots[i - 1].placement.reservation;
            let len = previous.target.end - previous.target.start;
            previous.addr.0 + len == slot.placement.reservation.addr.0
        };
        match runs.last_mut() {
            Some(run) if follows => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    runs
}

/// Starts the kernel writes of an IndexWrite step whose rows are in the workspace: one slot per
/// write-plan entry is reserved in the VRAM index and written on `lane`. On failure the slots are
/// given up; the input region is released by the caller.
fn launch_index_write(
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

/// View of the rows `rows` of a `[n, dim]` tensor; shares the storage.
fn narrow_rows(tensor: &LibTensor, rows: Range<usize>) -> Result<LibTensor, String> {
    let view = tensor
        .tensor
        .narrow(0, rows.start, rows.end - rows.start)
        .map_err(|e| e.to_string())?;
    Ok(LibTensor { tensor: view, borrowed: tensor.borrowed })
}

/// Write target spanning a run of address-consecutive kernel slots; `None` for an empty run.
fn run_reservation(run: &[KernelSlot]) -> Option<Reservation> {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return None;
    };
    let first = &first.placement.reservation;
    Some(Reservation {
        slot: first.slot,
        entry: first.entry,
        tokens: run.len() as u32,
        centroid: None,
        addr: first.addr,
        target: first.target.start..last.placement.reservation.target.end,
        writer_id: first.writer_id,
    })
}

/// Completes the kernel writes of an IndexWrite whose event completed: the slots become valid
/// and published, the writes are announced for synchronization into the index store and the
/// input region is released. Returns the written entries in write-plan order.
fn settle_index_write(
    runner: &GpuIndexWriteRunner,
    pending: PendingIndexWrite,
) -> Result<Vec<EntryId>, ResidentTaskError> {
    let PendingIndexWrite { entries, metas, slots, input, tickets } = pending;
    let outcome = match tickets.last() {
        None => Ok(entries),
        Some(ticket) => {
            let settled = runner.memory.ops.settle_kernel_slots(slots, &ticket.event);
            let mut writes = Vec::with_capacity(settled.len());
            let mut failures = Vec::new();
            for ((entry, settled), meta) in settled.into_iter().zip(metas) {
                match settled {
                    Ok(write) => writes.push((write, meta)),
                    Err(e) => failures.push(format!("entry {}: {e}", entry.0)),
                }
            }
            match runner.sync.announce(writes) {
                Err(e) => Err(ResidentTaskError::Index(e)),
                Ok(()) if failures.is_empty() => Ok(entries),
                Ok(()) => Err(ResidentTaskError::Index(failures.join("; "))),
            }
        }
    };
    drop(tickets);
    runner.workspace.release(input);
    outcome
}

fn write_runs(
    runner: &GpuIndexWriteRunner,
    lane: &Lane,
    view: &LibTensor,
    slots: &[KernelSlot],
    dim: usize,
) -> Result<Vec<GpuWriteTicket>, String> {
    let norm = PoolNorm {
        pooling: Mean,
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
