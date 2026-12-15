use crate::b::event_error::EventError;
use crate::c::lane_error::LaneError;
use std::fmt;
use crate::c::lane_error::LaneError::NoStreamBackend;
use crate::c::lane_error::LaneError::Record;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for LaneError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoStreamBackend => write!(f, "lane has no stream backend"),
            Record(e) => write!(f, "failed to record event: {e}"),
        }
    }
}
