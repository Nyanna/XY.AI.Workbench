use crate::f::active_calibration::ActiveCalibration;
use crate::f::batch_runner::BatchRunner;
use crate::e::calibration_record::CalibrationRecord;
use crate::g::chain_input::ChainInput;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::a::fingerprint::Fingerprint;
use crate::h::gpu_score_calibration::GpuScoreCalibration;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::e::pending_score::PendingScore;
use crate::h::planned_operation::PlannedOperation;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resource_calibration::ResourceCalibration;
use crate::a::row_span::RowSpan;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::close_gap::close_gap::close_gap;
use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::launch_score::launch_score;
use crate::a::lock::lock;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::settle_score::settle_score::settle_score;
use crate::n::top_k_step::top_k_step;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::operation_kind::OperationKind::TopK;
use crate::d::ram_data::RamData::ScoredHitResult as RamDataScoredHitResult;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::InFlight;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::score_launch::ScoreLaunch::Settled;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl BatchRunner<ResidentStep> for GpuScoreRunner {
    fn activate(&self) -> Result<(), String> {
        if let Some(calibration) = &self.calibration {
            if self.store.index().dtype() != DTypeD::F16 {
                return Ok(());
            }
            if let Err(error) = calibration.cache.activate(&calibration.measure) {
                warn!("{:?} scorer activation failed: {error}", self.closer.device);
            }
        }
        Ok(())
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
                            Similarity,
                            "the scoring was not launched",
                        ),
                    )
                }
                (Some(pending), Err(e)) => {
                    completed += 1;
                    self.workspace.release(pending.region);
                    Err(op_error(device, Similarity, e.cause.clone()))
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
                                    Similarity,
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
            self.closer.close(&mut step, outcome.map(RamDataScoredHitResult));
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

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let device = self.closer.device;
        let steps = take(&mut batch.tasks);
        let spans = take(&mut batch.spans);
        let mut launched = Vec::new();
        let mut launched_spans = Vec::new();
        for (mut step, span) in steps.into_iter().zip(spans) {
            let kind = step.step.node.operation.kind();
            let outcome = match kind {
                TopK => {
                    catch_unwind(AssertUnwindSafe(|| top_k_step(&step)))
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        })
                }
                Similarity => {
                    let started = catch_unwind(
                            AssertUnwindSafe(|| launch_score(self, lane, &step)),
                        )
                        .unwrap_or_else(|payload| {
                            Err(op_error(device, kind, panic_reason(payload.as_ref())))
                        });
                    match started {
                        Ok(InFlight(pending)) => {
                            lock(&self.pending).insert(step.step.node.task_id, pending);
                            launched.push(step);
                            launched_spans.push(span);
                            continue;
                        }
                        Ok(Settled(result)) => {
                            Ok(RamDataScoredHitResult(result))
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
            return Finished;
        }
        batch.tasks = launched;
        batch.spans = launched_spans;
        Pending
    }
}
