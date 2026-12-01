use crate::f::entry_address::EntryAddress;
use crate::e::slot_assignment::SlotAssignment;
use std::sync::Arc;

impl EntryAddress {
    pub(crate) fn assignment(&self) -> &Arc<SlotAssignment> {
        &self.assignment
    }
}
