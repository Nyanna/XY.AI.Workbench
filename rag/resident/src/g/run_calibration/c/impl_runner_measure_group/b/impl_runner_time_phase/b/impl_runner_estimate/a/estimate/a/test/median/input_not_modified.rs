use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::impl_runner_estimate::a::estimate::a::median::median;

#[test]
fn input_not_modified() {
    let s = vec![3.0, 1.0, 2.0];
    let _ = median(&s);
    assert_eq!(s, vec![3.0, 1.0, 2.0]);
}
