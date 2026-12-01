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
use std::ops::Deref;
use std::result::Result::Ok;
use std::time::Duration;

#[test]
fn time_is_converted_from_nanoseconds() {
    let script = ScriptCalibration::new(no_deviation(), Ok(TimeProbe::Time(2_500.0)));
    let t = backendCalibrationAdapter(&script)
        .time(
            &Combination::new(),
            &[8],
            Duration::from_millis(10),
            Duration::from_millis(5),
        )
        .unwrap();
    assert_eq!(t, Duration::from_nanos(2_500));
    assert_eq!(* script.seen.lock().unwrap(), vec![vec![8]]);
}
