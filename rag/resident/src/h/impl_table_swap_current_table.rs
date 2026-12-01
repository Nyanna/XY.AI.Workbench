use crate::d::published::Published;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

impl TableSwap {
    pub(crate) fn current_table(&self) -> Option<Arc<SegmentTable>> {
        lock(&self.state).table.clone()
    }
}
