use crate::b::map_error::MapError::DuplicateId;
use crate::b::map_error::MapError::EmptySegment;
use crate::b::map_error::MapError::EpochOverflow;
use crate::b::map_error::MapError::Overlap;
use crate::b::map_error::MapError::RangeOverflow;
use crate::b::map_error::MapError::StaleMapping;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use std::fmt;

impl Display for MapError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            EmptySegment => write!(f, "empty segment range"),
            DuplicateId(id) => write!(f, "duplicate segment id {}", id.0),
            Overlap { with } => {
                write!(f, "segment overlaps segment {}", with.0)
            }
            RangeOverflow => write!(f, "segment range overflows u64"),
            EpochOverflow => write!(f, "epoch overflow"),
            StaleMapping { .. } => write!(f, "stale Mapping"),
        }
    }
}
