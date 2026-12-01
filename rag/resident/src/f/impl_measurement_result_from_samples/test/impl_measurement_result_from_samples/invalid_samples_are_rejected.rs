use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::measured_result::measuredResult;
use std::result::Result::Err;

#[test]
fn invalid_samples_are_rejected() {
    assert_eq!(
        MeasurementResult::from_samples(& [], & measuredResult(0.0)),
        Err(MeasureError::NoSamples)
    );
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert_eq!(
            MeasurementResult::from_samples(& [1.0, bad], & measuredResult(0.0)),
            Err(MeasureError::NoSamples)
        );
    }
}
