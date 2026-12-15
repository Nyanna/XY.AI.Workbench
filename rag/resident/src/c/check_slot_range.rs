use crate::b::doc_source::DocSource;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use std::ops::Range;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::source_error_query::SourceErrorQuery::SlotRange;

/// Ok iff `range.start <= range.end <= src.slot_count(segment)`.
pub(crate) fn check_slot_range(
    src: &dyn DocSource,
    segment: SegmentId,
    range: Range<u32>,
) -> Result<(), SourceErrorQuery> {
    let slot_count = src.slot_count(segment);
    if range.start <= range.end && range.end <= slot_count {
        Ok(())
    } else {
        Err(SlotRange {
            segment,
            start: range.start,
            end: range.end,
            slot_count,
        })
    }
}
