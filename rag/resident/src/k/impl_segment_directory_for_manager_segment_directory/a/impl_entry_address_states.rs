use crate::f::entry_address::EntryAddress;
use crate::a::slot_states::SlotStates;
use std::sync::Arc;

impl EntryAddress {
    pub(crate) fn states(&self) -> &Arc<SlotStates> {
        &self.states
    }
}
