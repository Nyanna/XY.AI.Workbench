use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::d::ram_data::RamData;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::t::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::t::index_write_step::index_write_step;
use crate::t::launch_index_write::launch_index_write;
use crate::t::op_error::op_error;
use crate::t::panic_reason::panic_reason;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::settle_index_write::settle_index_write;
use crate::t::step_input::step_input;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
impl BatchRunner<ResidentStep> for GpuIndexWriteRunner {
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let device = self.closer.device;
        let steps = std::mem::take(&mut batch.tasks);
        let spans = std::mem::take(&mut batch.spans);
        let mut launched = Vec::new();
        let mut launched_spans = Vec::new();
        for (mut step, span) in steps.into_iter().zip(spans) {
            let input = match step_input(&step.step.node.input) {
                Some(StepOutput::Device(input)) => input.clone(),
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
                                    OperationKind::IndexWrite,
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
                            OperationKind::IndexWrite,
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
            return Launch::Finished;
        }
        batch.tasks = launched;
        batch.spans = launched_spans;
        Launch::Pending
    }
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
                            OperationKind::IndexWrite,
                            "the write was not launched",
                        ),
                    )
                }
                (Some(pending), Err(e)) => {
                    self.memory.gpu.abandon_kernel_slots(pending.slots);
                    self.workspace.release(pending.input);
                    Err(op_error(device, OperationKind::IndexWrite, e.cause.clone()))
                }
                (Some(pending), Ok(())) => settle_index_write(self, pending),
            };
            finished.push((step, outcome));
        }
        if let Err(e) = self.sync.pass() {
            log::warn!("index {}: synchronization pass failed: {e}", self.store.id);
        }
        for (mut step, outcome) in finished {
            let hits = outcome
                .map(|entries| RamData::HitList(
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
}
#[cfg(test)]
#[path = "test/impl_batch_runner_for_gpu_index_write_runner.rs"]
mod tests;
