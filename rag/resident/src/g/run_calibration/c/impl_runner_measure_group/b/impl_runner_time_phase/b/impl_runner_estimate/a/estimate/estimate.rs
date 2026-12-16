use crate::a::estimator::Estimator;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::a::median::median;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::a::minimum::minimum;
use crate::a::estimator::Estimator::Median;
use crate::a::estimator::Estimator::Minimum;
use std::option::Option;

pub(crate) fn estimate(samples: &[f64], estimator: Estimator) -> Option<f64> {
    match estimator {
        Median => median(samples),
        Minimum => minimum(samples),
    }
}

#[cfg(test)]
#[path = "test/estimate.rs"]
mod tests;
