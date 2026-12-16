use crate::b::source_error_query::SourceErrorQuery::SlotRange;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use std::fmt;

impl Display for SourceErrorQuery {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            SlotRange { segment, start, end, slot_count } => {
                write!(
                    f,
                    "slot range {start}..{end} is outside segment {} with {slot_count} slots",
                    segment.0
                )
            }
        }
    }
}
