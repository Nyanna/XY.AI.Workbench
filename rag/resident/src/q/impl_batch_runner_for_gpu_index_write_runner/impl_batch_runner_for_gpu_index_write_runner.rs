use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::n::index_sync::IndexSync;
use crate::h::kernel_slot::KernelSlot;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::h::planned_operation::PlannedOperation;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::n::step_closer::StepCloser;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::n::index_write_step::index_write_step::index_write_step;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::launch_index_write::launch_index_write;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::d::settle_index_write::settle_index_write::settle_index_write;
use crate::h::step_input::step_input;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Device;
use log::warn;
use std::clone::Clone;
use std::convert::AsRef;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::mem::take as mem_take;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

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
        let steps = mem_take(&mut batch.tasks);
        let spans = mem_take(&mut batch.spans);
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
