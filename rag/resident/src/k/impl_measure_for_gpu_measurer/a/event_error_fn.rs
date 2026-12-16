use crate::e::measure_error::MeasureError;
use std::string::ToString;

pub(crate) fn event_error(e: impl std::fmt::Display) -> MeasureError {
    MeasureError::Rig(e.to_string())
}
