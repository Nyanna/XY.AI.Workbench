use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::c::entry_ref_fn::entry_ref;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl InnerState {
    /// Newest published slot of the entry whose valid bit is set.
    pub(crate) fn find_valid_slot(&self, id: EntryId) -> Option<SlotRef> {
        let state = lock(&self.state);
        for record in state.records.iter().rev() {
            if let Some(slot) = record.assignment.slot_of_entry(entry_ref(id)) {
                if record.states.is_valid(slot) {
                    return Some(SlotRef {
                        segment: record.id,
                        slot,
                    });
                }
            }
        }
        None
    }
}
