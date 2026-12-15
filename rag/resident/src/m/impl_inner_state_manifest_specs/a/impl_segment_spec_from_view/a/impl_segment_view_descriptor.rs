use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::b::descriptor::Descriptor;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;

impl SegmentView {
    pub(crate) fn descriptor(&self, device_base: Addr) -> Result<Descriptor, SlotError> {
        device_base
            .0
            .checked_add(self.total_bytes())
            .ok_or(SlotError::Addr(Overflow))?;
        Ok(Descriptor {
            start: device_base,
            slot_count: self.slot_count,
            stride: self.slot_bytes,
        })
    }
}
