use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::measured_result::measuredResult;

#[test]
fn zero_median_does_not_divide_by_zero() {
    let r = MeasurementResult::from_samples(&[0.0, 0.0, 0.0], &measuredResult(0.0)).unwrap();
    assert_eq!(r.stability, Stability::Stable);
    let r = MeasurementResult::from_samples(&[0.0, 0.0, 5.0], &measuredResult(0.0)).unwrap();
    assert_eq!(r.robust_time_ns, 0.0);
    assert_eq!(r.rel_uncertainty, 0.0);
}
