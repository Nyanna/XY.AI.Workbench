use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option;
use std::sync::Arc;

impl GpuManager {
    pub(crate) fn entry_at_global_slot(&self, slot: u32) -> Option<EntryRef> {
        let (assignment, local) = {
            let state = lock(&self.inner.state);
            let record = state
                .records
                .iter()
                .find(|r| {
                    slot >= r.first_slot && slot - r.first_slot < r.view.slot_count()
                })?;
            (Arc::clone(&record.assignment), slot - record.first_slot)
        };
        assignment.lookup(SlotKernel(local))
    }
}
