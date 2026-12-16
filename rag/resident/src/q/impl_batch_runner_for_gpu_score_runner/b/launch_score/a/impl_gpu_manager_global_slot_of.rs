use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;

impl GpuManager {
    pub(crate) fn global_slot_of(&self, id: EntryId) -> Option<u32> {
        let slot = self.slot_of(id)?;
        let state = lock(&self.inner.state);
        let record = state.records.iter().find(|r| r.id == slot.segment)?;
        record.first_slot.checked_add(slot.slot.0)
    }
}
