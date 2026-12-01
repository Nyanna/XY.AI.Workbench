use crate::c::calibration_config::CalibrationConfig;
use crate::a::estimator::Estimator;
use crate::g::run_calibration::a::runner::Runner;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::estimate::estimate;
use std::option::Option;

impl<'a> Runner<'a> {
    pub(crate) fn estimate(&self, samples: &[f64]) -> Option<f64> {
        crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::estimate::estimate(samples, self.cfg.estimator)
            .filter(|v| v.is_finite() && *v >= 0.0)
    }
}
