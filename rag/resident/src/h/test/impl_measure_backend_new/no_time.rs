use crate::a::time_probe::TimeProbe::Interrupted;
use crate::e::measure_error::MeasureError;
use crate::a::time_probe::TimeProbe;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn no_time() -> Result<TimeProbe, MeasureError> {
    Ok(Interrupted)
}
