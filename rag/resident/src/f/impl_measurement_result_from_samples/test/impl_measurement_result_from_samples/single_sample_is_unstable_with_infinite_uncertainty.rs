use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::measured_result::measuredResult;
use std::option::Option::Some;

#[test]
fn single_sample_is_unstable_with_infinite_uncertainty() {
    let r = MeasurementResult::from_samples(&[5.0], &measuredResult(0.1)).unwrap();
    assert_eq!(r.stability, Stability::Unstable);
    assert_eq!(r.rel_uncertainty, f64::INFINITY);
    assert_eq!(r.robust_time_ns, 5.0);
    assert_eq!(r.deviation, Some(0.1));
}
