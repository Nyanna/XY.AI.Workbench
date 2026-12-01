use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::measured_result::measuredResult;

#[test]
fn spread_follows_the_mad_rule() {
    let r = MeasurementResult::from_samples(&[10.0, 10.0, 10.0, 10.0], &measuredResult(0.0))
        .unwrap();
    assert_eq!(r.stability, Stability::Stable);
    assert_eq!(r.rel_uncertainty, 0.0);
    let r = MeasurementResult::from_samples(
        &[10.0, 11.0, 10.0, 9.0, 10.0],
        &measuredResult(0.0),
        )
        .unwrap();
    assert_eq!(r.stability, Stability::Stable);
    let r = MeasurementResult::from_samples(
        &[8.0, 9.0, 10.0, 11.0, 12.0],
        &measuredResult(0.0),
        )
        .unwrap();
    assert_eq!(r.stability, Stability::Unstable);
    let spread = 1.4826 / 10.0;
    assert!((r.rel_uncertainty - spread / 5.0f64.sqrt()).abs() < 1e-12);
}
