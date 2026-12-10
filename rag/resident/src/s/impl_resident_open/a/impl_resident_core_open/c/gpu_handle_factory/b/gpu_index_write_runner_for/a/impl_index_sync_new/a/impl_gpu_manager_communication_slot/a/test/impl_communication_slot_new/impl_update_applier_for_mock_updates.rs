use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::note::note;

impl UpdateApplier for MockUpdates {
    fn apply(&mut self, _residency: &ResidencyDirectory) -> UpdateOutcome {
        note(&self.log, "apply");
        let applied = self.pending.len();
        self.pending.clear();
        UpdateOutcome { applied }
    }

    fn depth(&self) -> usize {
        self.pending.len()
    }

    fn is_pending(&self, entry: EntryId) -> bool {
        self.pending.contains(&entry)
    }
}
