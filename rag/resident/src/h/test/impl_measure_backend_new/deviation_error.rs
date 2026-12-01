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
use crate::h::impl_measure_backend_new::tests::no_time::no_time;
use std::result::Result::Err;

pub(crate) fn deviation_error(error: MeasureError) -> ProbeError {
    let script = ScriptCalibration::new(Err(error), no_time());
    backendCalibrationAdapter(&script).deviation(&Combination::new(), &[]).unwrap_err()
}
