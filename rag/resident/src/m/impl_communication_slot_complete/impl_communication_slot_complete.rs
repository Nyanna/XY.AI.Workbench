use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::m::impl_communication_slot_complete::a::log_target_communication_slot::LOG_TARGETCommunicationSlot;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use crate::a::lock::lock;
use log::warn;
use std::clone::Clone;
use std::mem::drop;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl CommunicationSlot {
    /// Full completion: attempt against the batch epoch; on stale mapping repeat under the
    /// Structure-Lock.
    pub(crate) fn complete(&mut self, batch: &Manifest) -> Result<SlotOutput, CompletionError> {
        match self.try_complete(batch) {
            Err(CompletionError::StaleMapping) => {}
            other => return other,
        }
        warn!(target : LOG_TARGETCommunicationSlot, "stale Mapping");
        let index = self.index.clone().ok_or(CompletionError::NoIndexAttached)?;
        let mapping = Arc::clone(&self.mapping);
        let updates = Arc::clone(&self.updates);
        let residency = Arc::clone(&self.residency);
        let structure = mapping.lock_structure();
        let mut updates_guard = lock(&updates);
        let residency_guard = lock(&residency);
        let snap = mapping.snapshot();
        let mut out = self
            .run_pass(batch, &snap, &*index, &mut *updates_guard, &residency_guard);
        drop(residency_guard);
        drop(updates_guard);
        drop(structure);
        out.report.reclaimed = mapping.reclaim_deferred();
        out.report.retried_after_stale_mapping = true;
        Ok(out)
    }
}
