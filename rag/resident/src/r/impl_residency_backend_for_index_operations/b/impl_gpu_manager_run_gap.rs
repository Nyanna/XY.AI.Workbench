use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::segment_id::SegmentId;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::d::update_queue::UpdateQueue;
use crate::a::lock::lock;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::iter::Iterator;
use std::mem::take;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

impl GpuManager {
    /// Call once per gap, after the Communication-Slot completion.
    pub(crate) fn run_gap(&self) -> GapReportTypes {
        let inner = &*self.inner;
        let retired = take(&mut lock(&inner.state).retired_slots);
        let mut keep = Vec::new();
        let mut slots_hidden = 0;
        {
            let directory = lock(inner.services.residency());
            let updates = inner.services.updates();
            for (slot, id) in retired {
                if updates.contains(id) {
                    keep.push((slot, id));
                    continue;
                }
                if directory.get(id).map(|r| r.slot) == Some(slot) {
                    continue;
                }
                let states = lock(&inner.state)
                    .records
                    .iter()
                    .find(|r| r.id == slot.segment)
                    .map(|r| Arc::clone(&r.states));
                let Some(states) = states else {
                    continue;
                };
                match states.invalidate(slot.slot) {
                    Ok(()) => slots_hidden += 1,
                    Err(e) => {
                        warn!("gpu_manager: slot {} not hidden: {e}", slot.slot.0)
                    }
                }
            }
        }
        lock(&inner.state).retired_slots.extend(keep);
        GapReportTypes {
            slots_hidden,
            reclaimed: inner.reclaim_deferred(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_manager_run_gap.rs"]
mod tests;
