use crate::b::event_error::EventError;
use crate::c::lane_error::LaneError;
use std::fmt;

impl fmt::Display for LaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LaneError::NoStreamBackend => write!(f, "lane has no stream backend"),
            LaneError::Record(e) => write!(f, "failed to record event: {e}"),
        }
    }
}
