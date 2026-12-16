use crate::a::completion_error::CompletionError::NoIndexAttached;
use crate::a::completion_error::CompletionError::StaleMapping;
use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::d::residency_directory::ResidencyDirectory;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl CommunicationSlot {
    /// Single attempt against the batch epoch; `Err(StaleMapping)` without any side effect.
    pub(crate) fn try_complete(
        &mut self,
        batch: &Manifest,
    ) -> Result<SlotOutput, CompletionError> {
        let index = self.index.clone().ok_or(NoIndexAttached)?;
        let mapping = Arc::clone(&self.mapping);
        let updates = Arc::clone(&self.updates);
        let residency = Arc::clone(&self.residency);
        let mut updates_guard = lock(&updates);
        let residency_guard = lock(&residency);
        let snap = mapping.snapshot();
        if snap.current.generation() != batch.generation() {
            return Err(StaleMapping);
        }
        Ok(self.run_pass(batch, &snap, &*index, &mut *updates_guard, &residency_guard))
    }
}
