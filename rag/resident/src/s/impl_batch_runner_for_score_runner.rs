use crate::f::batch_runner::BatchRunner;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::score_runner::ScoreRunner;
use crate::r::run_scoring::run_scoring;
use std::option::Option::None;
use std::result::Result;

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
