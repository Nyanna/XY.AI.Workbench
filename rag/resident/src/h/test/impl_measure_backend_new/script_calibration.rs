use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::a::time_probe::TimeProbe;
use std::option::Option;
use std::result::Result;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct ScriptCalibration {
    pub(crate) deviation: Mutex<Option<Result<DeviationOutcome, MeasureError>>>,
    pub(crate) time: Mutex<Option<Result<TimeProbe, MeasureError>>>,
    pub(crate) seen: Mutex<Vec<Vec<usize>>>,
}
