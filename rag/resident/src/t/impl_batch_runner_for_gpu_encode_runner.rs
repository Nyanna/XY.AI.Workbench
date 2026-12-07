use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::t::embedding_outcome::embedding_outcome;
use crate::t::gpu_encode_runner::GpuEncodeRunner;
use crate::t::launch_encode::launch_encode;
use crate::t::op_error::op_error;
use crate::t::panic_reason::panic_reason;
use crate::t::pooled_rows::pooled_rows;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::time::Instant;
use std::vec::Vec;
impl BatchRunner<ResidentStep> for GpuEncodeRunner {
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let Some(seed) = batch.tasks.first() else {
            return Launch::Finished;
        };
        if seed.step.node.operation.kind() != OperationKind::Embedding {
            let steps = std::mem::take(&mut batch.tasks);
            let workspace = self.workspace.as_deref();
            self.closer
                .run_each_output(
                    steps,
                    |step| device_rows_step(step, self.dimension, workspace),
                );
            return Launch::Finished;
        }
        let key = seed.step.node.task_id;
        let view: &ExecBatch<ResidentStep> = batch;
        let launched = catch_unwind(AssertUnwindSafe(|| launch_encode(self, lane, view)))
            .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())));
        match launched {
            Ok(pending) => {
                lock(&self.pending).insert(key, pending);
                Launch::Pending
            }
            Err(reason) => {
                let error = op_error(
                    self.closer.device,
                    OperationKind::Embedding,
                    reason,
                );
                for mut step in std::mem::take(&mut batch.tasks) {
                    self.closer.close(&mut step, Err(error.clone()));
                }
                Launch::Finished
            }
        }
    }
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<ResidentStep>,
        result: Result<(), EventError>,
    ) {
        let ExecBatch { tasks, spans, .. } = batch;
        let Some(key) = tasks.first().map(|step| step.step.node.task_id) else {
            return;
        };
        let device = self.closer.device;
        let workspace = self.workspace.as_deref();
        let fail = |reason: String| op_error(device, OperationKind::Embedding, reason);
        let release = |staged: &StagedOutputs| {
            if let Some(workspace) = workspace {
                for handle in staged.regions.iter().flatten() {
                    workspace.release(*handle);
                }
            }
        };
        let pending = lock(&self.pending).remove(&key);
        let outcomes: Vec<Result<StepOutput, ResidentTaskError>> = match (
            pending,
            result,
        ) {
            (None, _) => {
                tasks
                    .iter()
                    .map(|_| Err(fail("the batch was not launched".into())))
                    .collect()
            }
            (Some(pending), Err(e)) => {
                release(&pending.staged);
                pending.lease.release(Instant::now());
                tasks.iter().map(|_| Err(fail(e.cause.clone()))).collect()
            }
            (Some(pending), Ok(())) => {
                let total = spans.iter().map(|span| span.rows).sum();
                let dim = pending.lease.handle.encoder.pool_norm.dim;
                let rows = if pending.staged.regions.iter().any(Option::is_none) {
                    catch_unwind(AssertUnwindSafe(|| pooled_rows(&pending, total)))
                        .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())))
                } else {
                    Ok(Vec::new())
                };
                let PendingEncode { lease, staged, .. } = pending;
                lease.release(Instant::now());
                let missing = fail("row was not encoded".into());
                tasks
                    .iter()
                    .zip(&spans)
                    .zip(staged.regions)
                    .map(|((step, span), region)| match (region, workspace) {
                        (Some(handle), Some(workspace)) => {
                            device_embedding_outcome(
                                step,
                                *span,
                                handle,
                                dim,
                                device,
                                workspace,
                            )
                        }
                        (Some(_), None) => {
                            Err(fail("a staged output has no workspace".into()))
                        }
                        (None, _) => {
                            match &rows {
                                Ok(rows) => {
                                    embedding_outcome(step, *span, rows, dim, device, &missing)
                                        .map(StepOutput::Ram)
                                }
                                Err(reason) => Err(fail(reason.clone())),
                            }
                        }
                    })
                    .collect()
            }
        };
        for (mut step, outcome) in tasks.into_iter().zip(outcomes) {
            self.closer.close_output(&mut step, outcome);
        }
    }
    fn discard(&self, batch: &ExecBatch<ResidentStep>) {
        let Some(key) = batch.tasks.first().map(|step| step.step.node.task_id) else {
            return
        };
        if let Some(pending) = lock(&self.pending).remove(&key) {
            if let Some(workspace) = self.workspace.as_deref() {
                for handle in pending.staged.regions.iter().flatten() {
                    workspace.release(*handle);
                }
            }
            pending.lease.release(Instant::now());
        }
    }
}
#[cfg(test)]
#[path = "test/impl_batch_runner_for_gpu_encode_runner.rs"]
mod tests;
use crate::f::step_output::StepOutput;
use crate::t::device_embedding_outcome::device_embedding_outcome;
use crate::t::device_rows_step::device_rows_step;
use crate::t::pending_encode::PendingEncode;
use crate::t::staged_outputs::StagedOutputs;
use std::option::Option;
