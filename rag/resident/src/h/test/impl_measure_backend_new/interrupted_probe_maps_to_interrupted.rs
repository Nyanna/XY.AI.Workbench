use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::g::measure_backend::MeasureBackend;
use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::backend_calibration_adapter::backendCalibrationAdapter;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::no_deviation::no_deviation;
use std::result::Result::Ok;
use std::time::Duration;

#[test]
fn interrupted_probe_maps_to_interrupted() {
    let script = ScriptCalibration::new(no_deviation(), Ok(TimeProbe::Interrupted));
    let error = backendCalibrationAdapter(&script)
        .time(&Combination::new(), &[], Duration::ZERO, Duration::ZERO)
        .unwrap_err();
    assert_eq!(error, ProbeError::Interrupted);
}
