use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::d::ram_data::RamData;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::launch_score::launch_score;
use crate::t::op_error::op_error;
use crate::t::panic_reason::panic_reason;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::score_launch::ScoreLaunch;
use crate::t::settle_score::settle_score;
use crate::t::top_k_step::top_k_step;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
impl BatchRunner<ResidentStep> for GpuScoreRunner {
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let device = self.closer.device;
        let steps = std::mem::take(&mut batch.tasks);
        let spans = std::mem::take(&mut batch.spans);
        let mut launched = Vec::new();
        let mut launched_spans = Vec::new();
        for (mut step, span) in steps.into_iter().zip(spans) {
            let kind = step.step.node.operation.kind();
            let outcome = match kind {
                OperationKind::TopK => {
                    catch_unwind(AssertUnwindSafe(|| top_k_step(&step)))
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        })
                }
                OperationKind::Similarity => {
                    let started = catch_unwind(
                            AssertUnwindSafe(|| launch_score(self, lane, &step)),
                        )
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        });
                    match started {
                        Ok(ScoreLaunch::InFlight(pending)) => {
                            lock(&self.pending).insert(step.step.node.task_id, pending);
                            launched.push(step);
                            launched_spans.push(span);
                            continue;
                        }
                        Ok(ScoreLaunch::Settled(result)) => {
                            Ok(RamData::ScoredHitResult(result))
                        }
                        Err(error) => Err(error),
                    }
                }
                other => {
                    Err(
                        op_error(
                            device,
                            other,
                            "the scorer resource runs Similarity and TopK only",
                        ),
                    )
                }
            };
            self.closer.close(&mut step, outcome);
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
        let mut completed = 0;
        let mut finished = Vec::with_capacity(batch.tasks.len());
        for step in batch.tasks {
            let pending = lock(&self.pending).remove(&step.step.node.task_id);
            let outcome = match (pending, &result) {
                (None, _) => {
                    Err(
                        op_error(
                            device,
                            OperationKind::Similarity,
                            "the scoring was not launched",
                        ),
                    )
                }
                (Some(pending), Err(e)) => {
                    completed += 1;
                    self.workspace.release(pending.region);
                    Err(op_error(device, OperationKind::Similarity, e.cause.clone()))
                }
                (Some(pending), Ok(())) => {
                    completed += 1;
                    let settled = catch_unwind(
                            AssertUnwindSafe(|| settle_score(self, &pending)),
                        )
                        .unwrap_or_else(|payload| {
                            Err(
                                op_error(
                                    device,
                                    OperationKind::Similarity,
                                    panic_reason(payload.as_ref()),
                                ),
                            )
                        });
                    self.workspace.release(pending.region);
                    settled
                }
            };
            finished.push((step, outcome));
        }
        if completed > 0 {
            let mut in_flight = lock(&self.in_flight);
            *in_flight = in_flight.saturating_sub(completed);
            if *in_flight == 0 {
                close_gap(self);
            }
        }
        for (mut step, outcome) in finished {
            self.closer.close(&mut step, outcome.map(RamData::ScoredHitResult));
        }
    }
    fn discard(&self, batch: &ExecBatch<ResidentStep>) {
        let mut completed = 0;
        for step in &batch.tasks {
            if let Some(pending) = lock(&self.pending).remove(&step.step.node.task_id) {
                self.workspace.release(pending.region);
                completed += 1;
            }
        }
        let mut in_flight = lock(&self.in_flight);
        *in_flight = in_flight.saturating_sub(completed);
        if *in_flight == 0 {
            close_gap(self);
        }
    }
}
#[cfg(test)]
#[path = "test/impl_batch_runner_for_gpu_score_runner.rs"]
mod tests;
use crate::t::close_gap::close_gap;
