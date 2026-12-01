use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::entry_id::EntryId;
use crate::a::slot_kernel::SlotKernel;
use crate::e::slot_map::SlotMap;
use std::option::Option;

impl SlotMap {
    pub(crate) fn entry_of(&self, addr: Addr) -> Option<EntryId> {
        self.entry_of_slot(self.layout.slot_of(addr)?)
    }
}
