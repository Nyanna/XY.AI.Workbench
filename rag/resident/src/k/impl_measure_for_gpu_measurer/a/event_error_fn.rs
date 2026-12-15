use crate::e::measure_error::MeasureError;
use std::string::ToString;
use crate::e::measure_error::MeasureError::Rig;
use std::fmt::Display;

pub(crate) fn event_error(e: impl Display) -> MeasureError {
    Rig(e.to_string())
}
