use crate::a::estimator::Estimator;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::estimate::estimate;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::a::minimum::minimum;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn minimum_basic() {
    assert_eq!(minimum(&[]), None);
    assert_eq!(minimum(&[f64::NEG_INFINITY, 5.0, 2.0, f64::NAN]), Some(2.0));
    assert_eq!(estimate(&[5.0, 2.0, 9.0], Estimator::Minimum), Some(2.0));
    assert_eq!(estimate(&[5.0, 2.0, 9.0], Estimator::Median), Some(5.0));
}
