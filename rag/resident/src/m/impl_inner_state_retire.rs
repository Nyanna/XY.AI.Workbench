use crate::a::entry_id::EntryId;
use crate::l::inner_state::InnerState;
use crate::b::slot_ref::SlotRef;
use crate::j::state_state::StateState;
use crate::a::lock::lock;

impl InnerState {
    pub(crate) fn retire(&self, slot: SlotRef, id: EntryId) {
        lock(&self.state).retired_slots.push((slot, id));
    }
}
