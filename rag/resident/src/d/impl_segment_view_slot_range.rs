use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::convert::From;
use std::ops::Range;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::slot_error::SlotError::SlotOutOfRange;

impl SegmentView {
    /// Byte range of a slot relative to the region start.
    pub(crate) fn slot_range(&self, slot: SlotKernel) -> Result<Range<u64>, SlotError> {
        if slot.0 >= self.slot_count {
            return Err(SlotOutOfRange {
                slot: slot.0,
                count: self.slot_count,
            });
        }
        let stride = u64::from(self.slot_bytes);
        let start = u64::from(slot.0) * stride;
        Ok(start..start + stride)
    }
}
