use crate::d::addr_layout::AddrLayout;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::ops::Range;
use std::result::Result;

impl SlotAssignment {
    pub(crate) fn addr_range(&self, slot: SlotKernel) -> Result<Range<u64>, SlotError> {
        self.layout.slot_range(slot).ok_or_else(|| self.out_of_range(slot))
    }
}
