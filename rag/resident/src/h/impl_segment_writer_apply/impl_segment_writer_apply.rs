use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::a::no_centroid::NO_CENTROID;
use crate::c::pending_slot::PendingSlot;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use log::warn;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::d::write_error::WriteError::NotReserved;
use std::sync::atomic::Ordering::Relaxed;

impl SegmentWriter {
    pub(crate) fn apply(&self, st: &mut WriterState, slot: SlotKernel) -> Result<(), WriteError> {
        let Some(p) = st.pending.get(&slot.0).copied() else {
            return Err(NotReserved { slot });
        };
        let idx = slot.0 as usize;
        let write_no = st.next_write_no;
        self.write_nos[idx].store(write_no, Relaxed);
        self.centroids[idx]
            .store(p.centroid.map_or(NO_CENTROID, |c| c.0), Relaxed);
        let old = self.assignment.slot_of_entry(p.entry);
        let result = self.publish(slot, p, old);
        if let Err(e) = result {
            self.write_nos[idx].store(0, Relaxed);
            self.centroids[idx].store(NO_CENTROID, Relaxed);
            return Err(e);
        }
        if let Some(old) = old {
            if let Err(e) = self.states.invalidate(old) {
                warn!("invalidate of replaced slot {} failed: {e}", old.0);
            }
        }
        st.next_write_no = write_no.saturating_add(1);
        st.pending.remove(&slot.0);
        Ok(())
    }
}
