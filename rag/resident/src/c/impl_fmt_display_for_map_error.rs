use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use std::fmt;

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::EmptySegment => write!(f, "empty segment range"),
            MapError::DuplicateId(id) => write!(f, "duplicate segment id {}", id.0),
            MapError::Overlap { with } => {
                write!(f, "segment overlaps segment {}", with.0)
            }
            MapError::RangeOverflow => write!(f, "segment range overflows u64"),
            MapError::EpochOverflow => write!(f, "epoch overflow"),
            MapError::StaleMapping { .. } => write!(f, "stale Mapping"),
        }
    }
}
