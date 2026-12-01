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
use std::ops::Deref;
use std::result::Result::Ok;

#[test]
fn measured_deviation_is_passed_through_with_the_sequence_lengths() {
    let script = ScriptCalibration::new(
        Ok(DeviationOutcome::Measured {
            deviation: 0.25,
            validity: validity(ValidityKind::Valid),
        }),
        no_time(),
    );
    let value = backendCalibrationAdapter(&script).deviation(&Combination::new(), &[16, 64]).unwrap();
    assert_eq!(value, 0.25);
    assert_eq!(* script.seen.lock().unwrap(), vec![vec![16, 64]]);
}
