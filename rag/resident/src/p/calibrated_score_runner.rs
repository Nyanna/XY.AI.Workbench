use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::o::score_runner::ScoreRunner;
use std::sync::Arc;

pub(crate) struct CalibratedScoreRunner {
    pub(crate) runner: ScoreRunner,
    pub(crate) calibration: Arc<CpuScoringCalibration>,
}
