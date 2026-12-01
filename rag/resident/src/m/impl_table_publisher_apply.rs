use crate::a::epoch::Epoch;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::c::table_swap_error::TableSwapError;
use crate::a::lock::lock;
use std::ops::FnMut;
use std::result::Result;

impl TablePublisher {
    pub(crate) fn apply<F: FnMut(&mut SegmentTable)>(
        &self,
        f: F,
    ) -> Result<Epoch, TableSwapError> {
        let _serial = lock(&self.apply_lock);
        self.publish_locked(f)
    }
}
