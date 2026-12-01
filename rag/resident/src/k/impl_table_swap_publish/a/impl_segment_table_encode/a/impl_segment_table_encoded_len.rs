use crate::b::region_handle::RegionHandle;
use crate::a::segment_bytes_table::SEGMENT_BYTESTable;
use crate::c::segment_table::SegmentTable;
use crate::a::table_header_bytes::TABLE_HEADER_BYTES;

impl SegmentTable {
    pub(crate) fn encoded_len(&self) -> usize {
        TABLE_HEADER_BYTES + SEGMENT_BYTESTable * self.segments.len()
    }
}
