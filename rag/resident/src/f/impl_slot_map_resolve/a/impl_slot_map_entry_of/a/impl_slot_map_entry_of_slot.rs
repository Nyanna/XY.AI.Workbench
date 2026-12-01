use crate::a::entry_id::EntryId;
use crate::a::slot_kernel::SlotKernel;
use crate::e::slot_map::SlotMap;
use std::option::Option;

impl SlotMap {
    pub(crate) fn entry_of_slot(&self, slot: SlotKernel) -> Option<EntryId> {
        self.ids.get(slot.0 as usize).copied()
    }
}
