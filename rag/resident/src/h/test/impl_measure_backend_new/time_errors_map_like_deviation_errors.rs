use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::g::measure_backend::MeasureBackend;
use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
use crate::h::impl_measure_backend_new::tests::backend_calibration_adapter::backendCalibrationAdapter;
use crate::h::impl_measure_backend_new::tests::no_deviation::no_deviation;
use std::convert::Into;
use std::result::Result::Err;
use std::time::Duration;
use crate::e::measure_error::MeasureError::Capability;

#[test]
fn time_errors_map_like_deviation_errors() {
    let script = ScriptCalibration::new(
        no_deviation(),
        Err(Capability("no gpu".into())),
    );
    let error = backendCalibrationAdapter(&script)
        .time(&Combination::new(), &[], Duration::ZERO, Duration::ZERO)
        .unwrap_err();
    assert_eq!(error, ProbeError::Unavailable);
}
