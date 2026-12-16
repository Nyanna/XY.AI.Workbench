use crate::a::lane_set_error::LaneSetError;
use crate::a::lane_set_error::LaneSetError::InvalidLimit;
use crate::a::lane_set_error::LaneSetError::NoLanes;
use crate::a::lane_set_error::LaneSetError::Spawn;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for LaneSetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoLanes => write!(f, "no lanes given"),
            InvalidLimit => write!(f, "invalid batch limit"),
            Spawn(cause) => write!(f, "spawn failed: {cause}"),
        }
    }
}
