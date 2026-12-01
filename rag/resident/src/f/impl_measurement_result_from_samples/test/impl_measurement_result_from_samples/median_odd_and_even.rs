use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::measured_result::measuredResult;

#[test]
fn median_odd_and_even() {
    let odd = MeasurementResult::from_samples(&[3.0, 1.0, 2.0], &measuredResult(0.5)).unwrap();
    assert_eq!(odd.robust_time_ns, 2.0);
    let even = MeasurementResult::from_samples(&[4.0, 1.0, 2.0, 3.0], &measuredResult(0.5))
        .unwrap();
    assert_eq!(even.robust_time_ns, 2.5);
    assert_eq!(even.samples, 4);
}
