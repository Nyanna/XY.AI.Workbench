use crate::a::lane_set_error::LaneSetError;

impl std::fmt::Display for LaneSetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LaneSetError::NoLanes => write!(f, "no lanes given"),
            LaneSetError::InvalidLimit => write!(f, "invalid batch limit"),
            LaneSetError::Spawn(cause) => write!(f, "spawn failed: {cause}"),
        }
    }
}
