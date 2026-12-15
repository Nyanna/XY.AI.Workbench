use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::g::measure_backend::MeasureBackend;
use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::h::impl_measure_backend_new::tests::backend_calibration_adapter::backendCalibrationAdapter;
use crate::h::impl_measure_backend_new::tests::no_time::no_time;
use crate::h::impl_measure_backend_new::tests::validity_fn::validity;
use std::ops::Deref;
use std::result::Result::Ok;
use crate::a::validity_kind::ValidityKind::Valid;
use crate::c::deviation_outcome::DeviationOutcome::Measured;

#[test]
fn measured_deviation_is_passed_through_with_the_sequence_lengths() {
    let script = ScriptCalibration::new(
        Ok(Measured {
            deviation: 0.25,
            validity: validity(Valid),
        }),
        no_time(),
    );
    let value = backendCalibrationAdapter(&script).deviation(&Combination::new(), &[16, 64]).unwrap();
    assert_eq!(value, 0.25);
    assert_eq!(* script.seen.lock().unwrap(), vec![vec![16, 64]]);
}
