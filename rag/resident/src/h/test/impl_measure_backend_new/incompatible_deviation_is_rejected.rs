use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::g::measure_backend::MeasureBackend;
use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::backend_calibration_adapter::backendCalibrationAdapter;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::no_time::no_time;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::validity_fn::validity;
use std::result::Result::Ok;

#[test]
fn incompatible_deviation_is_rejected() {
    let validity = validity(ValidityKind::NonFinite);
    let script = ScriptCalibration::new(
        Ok(DeviationOutcome::Incompatible {
            validity,
        }),
        no_time(),
    );
    let error = backendCalibrationAdapter(&script).deviation(&Combination::new(), &[]).unwrap_err();
    assert!(matches!(error, ProbeError::Rejected(_)));
}
