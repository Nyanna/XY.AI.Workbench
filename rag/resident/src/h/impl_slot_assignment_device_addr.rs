use crate::a::addr::Addr;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::result::Result::Ok;
use std::result::Result;

impl SlotAssignment {
    pub(crate) fn device_addr(&self, slot: SlotKernel) -> Result<Addr, SlotError> {
        Ok(Addr(self.addr_range(slot)?.start))
    }
}
