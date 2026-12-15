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
use std::ops::Deref;
use std::result::Result::Ok;
use std::time::Duration;
use crate::a::time_probe::TimeProbe::Time;

#[test]
fn time_is_converted_from_nanoseconds() {
    let script = ScriptCalibration::new(no_deviation(), Ok(Time(2_500.0)));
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
