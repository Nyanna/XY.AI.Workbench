use crate::f::batch_runner::BatchRunner;
use crate::p::calibrated_score_runner::CalibratedScoreRunner;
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
use log::warn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl BatchRunner<ResidentStep> for CalibratedScoreRunner {
    fn activate(&self) -> Result<(), String> {
        if let Err(error) = self.calibration.activate() {
            log::warn!("CPU scorer activation failed: {error}");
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
