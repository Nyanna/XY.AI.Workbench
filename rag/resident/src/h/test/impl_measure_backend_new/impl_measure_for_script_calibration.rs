use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use crate::a::time_probe::TimeProbe;
use std::clone::Clone;
use std::result::Result;

impl Measure for ScriptCalibration {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        self.seen.lock().unwrap().push(combo.seq_lens.clone());
        self.deviation.lock().unwrap().take().expect("scripted once")
    }

    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError> {
        self.seen.lock().unwrap().push(combo.seq_lens.clone());
        self.time.lock().unwrap().take().expect("scripted once")
    }
}
