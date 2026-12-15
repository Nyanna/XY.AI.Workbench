use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::score_runner::ScoreRunner;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::similarity_step::similarity_step;
use crate::n::top_k_step::top_k_step;
use std::result::Result;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::similarity_step::similarity_step_with;
use std::sync::Arc;
use crate::n::cpu_scoring_calibration::CpuScoringCalibration;
use crate::a::launch::Launch::Finished;
use crate::a::operation_kind::OperationKind::TopK;
use log::warn;
use std::mem::take;
impl BatchRunner<ResidentStep> for ScoreRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {}
    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        run_scoring(self, batch, None)
    }
}
pub(crate) struct CalibratedScoreRunner {
    pub(crate) runner: ScoreRunner,
    pub(crate) calibration: Arc<CpuScoringCalibration>,
}
impl BatchRunner<ResidentStep> for CalibratedScoreRunner {
    fn activate(&self) -> Result<(), String> {
        if let Err(error) = self.calibration.activate() {
            warn!("CPU scorer activation failed: {error}");
        }
        Ok(())
    }
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {}
    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        run_scoring(&self.runner, batch, Some(&self.calibration))
    }
}
fn run_scoring(
    runner: &ScoreRunner,
    batch: &mut ExecBatch<ResidentStep>,
    calibration: Option<&CpuScoringCalibration>,
) -> Launch {
    let steps = take(&mut batch.tasks);
    runner
        .closer
        .run_each(
            steps,
            |step| match step.step.node.operation.kind() {
                TopK => top_k_step(step),
                _ => similarity_step_with(&runner.store, step, calibration),
            },
        );
    Finished
}
