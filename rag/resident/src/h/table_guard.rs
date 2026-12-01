use crate::a::reader_id::ReaderId;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

/// Holds one table version for a reader; reports its epoch on drop.
pub(crate) struct TableGuard<'a> {
    pub(crate) swap: &'a TableSwap,
    pub(crate) reader: ReaderId,
    pub(crate) table: Arc<SegmentTable>,
    pub(crate) root: u64,
}
