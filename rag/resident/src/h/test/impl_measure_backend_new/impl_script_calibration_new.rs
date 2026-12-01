use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
use std::option::Option::Some;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl ScriptCalibration {
    pub(crate) fn new(
        deviation: Result<DeviationOutcome, MeasureError>,
        time: Result<TimeProbe, MeasureError>,
    ) -> Arc<ScriptCalibration> {
        Arc::new(ScriptCalibration {
            deviation: Mutex::new(Some(deviation)),
            time: Mutex::new(Some(time)),
            seen: Mutex::new(Vec::new()),
        })
    }
}
