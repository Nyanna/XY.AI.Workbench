use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option;

impl SlotAssignment {
    /// Slot that contains the device address, if any.
    pub(crate) fn slot_of(&self, addr: Addr) -> Option<SlotKernel> {
        self.layout.slot_of(addr)
    }
}
