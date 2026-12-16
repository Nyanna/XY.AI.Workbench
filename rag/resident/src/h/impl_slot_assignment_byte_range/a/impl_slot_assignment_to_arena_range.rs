use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::c::slot_error::SlotError::Addr as SlotErrorAddr;
use crate::a::addr::Addr;
use crate::b::region_handle::RegionHandle;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use std::ops::Range;
use std::result::Result::Ok;
use std::result::Result;

impl SlotAssignment {
    pub(crate) fn to_arena_range(&self, r: Range<u64>) -> Result<Range<u64>, SlotError> {
        let overflow = || SlotErrorAddr(Overflow);
        let origin = self.region.offset();
        let base = self.device_base.0;
        let start = r
            .start
            .checked_sub(base)
            .and_then(|d| origin.checked_add(d))
            .ok_or_else(overflow)?;
        let end = r
            .end
            .checked_sub(base)
            .and_then(|d| origin.checked_add(d))
            .ok_or_else(overflow)?;
        Ok(start..end)
    }
}
