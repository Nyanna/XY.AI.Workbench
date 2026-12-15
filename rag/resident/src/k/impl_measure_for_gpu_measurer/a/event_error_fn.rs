use crate::e::measure_error::MeasureError;
use std::fmt::Display;
use std::string::ToString;

pub(crate) fn event_error(e: impl Display) -> MeasureError {
    Rig(e.to_string())
}
