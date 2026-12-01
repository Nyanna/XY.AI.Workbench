use crate::a::epoch::Epoch;
use crate::b::mapping_change::MappingChange;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::c::table_swap_error::TableSwapError;
use crate::a::lock::lock;
use std::ops::FnMut;
use std::result::Result::Ok;
use std::result::Result;

impl TablePublisher {
    pub(crate) fn apply_with_mapping<F: FnMut(&mut SegmentTable)>(
        &self,
        f: F,
        mapping: MappingChange,
    ) -> Result<Epoch, TableSwapError> {
        let _serial = lock(&self.apply_lock);
        let epoch = self.publish_locked(f)?;
        lock(&self.pending).push_back((epoch, mapping));
        Ok(epoch)
    }
}
