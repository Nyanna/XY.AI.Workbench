use crate::a::addr::Addr;
use crate::b::descriptor::Descriptor;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::c::slot_error::SlotError::Addr as SlotErrorAddr;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentView {
    pub(crate) fn descriptor(&self, device_base: Addr) -> Result<Descriptor, SlotError> {
        device_base
            .0
            .checked_add(self.total_bytes())
            .ok_or(SlotErrorAddr(Overflow))?;
        Ok(Descriptor {
            start: device_base,
            slot_count: self.slot_count,
            stride: self.slot_bytes,
        })
    }
}
