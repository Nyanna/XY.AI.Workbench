use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::a::median_of_sorted_statistics::median_of_sortedStatistics;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::a::sorted_valid::sorted_valid;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn median(samples: &[f64]) -> Option<f64> {
    let v = sorted_valid(samples);
    if v.is_empty() {
        None
    } else {
        Some(median_of_sortedStatistics(&v))
    }
}

#[cfg(test)]
#[path = "test/median.rs"]
mod tests;
