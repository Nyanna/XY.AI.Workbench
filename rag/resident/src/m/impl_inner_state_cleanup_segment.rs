use crate::a::entry_id::EntryId;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl InnerState {
    /// Removes the record and the residency of its entries; returns the cleared entries.
    pub(crate) fn cleanup_segment(&self, id: SegmentId) -> Vec<EntryId> {
        let cleared: Vec<EntryId> = {
            let directory = lock(self.services.residency());
            let ids: Vec<EntryId> = directory
                .iter()
                .into_iter()
                .filter(|(_, resident)| resident.slot.segment == id)
                .map(|(entry, _)| entry)
                .collect();
            for entry in &ids {
                directory.remove(*entry);
            }
            ids
        };
        let mut state = lock(&self.state);
        state.records.retain(|r| r.id != id);
        state.table_version += 1;
        state.retired_slots.retain(|(slot, _)| slot.segment != id);
        for entry in &cleared {
            state.in_flight.remove(entry);
        }
        cleared
    }
}
