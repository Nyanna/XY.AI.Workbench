use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::a::median::median;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn median_basic() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[f64::NAN, f64::INFINITY]), None);
    assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&[4.0, 1.0, f64::NAN, 3.0, 2.0]), Some(2.5));
}
