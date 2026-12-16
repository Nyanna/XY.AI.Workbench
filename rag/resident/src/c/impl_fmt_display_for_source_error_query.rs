use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use std::fmt;

impl fmt::Display for SourceErrorQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceErrorQuery::SlotRange { segment, start, end, slot_count } => {
                write!(
                    f,
                    "slot range {start}..{end} is outside segment {} with {slot_count} slots",
                    segment.0
                )
            }
        }
    }
}
