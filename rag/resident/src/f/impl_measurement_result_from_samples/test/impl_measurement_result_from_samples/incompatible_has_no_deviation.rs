use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::incompatible_result::incompatibleResult;
use std::option::Option::None;

#[test]
fn incompatible_has_no_deviation() {
    let r = MeasurementResult::from_samples(&[1.0, 1.0], &incompatibleResult()).unwrap();
    assert_eq!(r.deviation, None);
    assert_eq!(r.validity.kind, ValidityKind::ExceedsMax);
}
