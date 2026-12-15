use crate::a::dispersion::Dispersion;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion;
use crate::a::dispersion::Dispersion::TrimmedRange;

#[test]
fn trimmed_range_drops_slowest_fifth() {
    let s = [10.0, 11.0, 12.0, 10.0, 1000.0];
    // n=5 -> drop 1 -> kept [10,10,11,12], median 10.5, range 2
    let d = dispersion(&s, TrimmedRange);
    assert!((d - 2.0 / 10.5).abs() < 1e-12);
    // n=4 -> nothing dropped
    let d4 = dispersion(&[1.0, 2.0, 3.0, 5.0], TrimmedRange);
    assert!((d4 - 4.0 / 2.5).abs() < 1e-12);
}
