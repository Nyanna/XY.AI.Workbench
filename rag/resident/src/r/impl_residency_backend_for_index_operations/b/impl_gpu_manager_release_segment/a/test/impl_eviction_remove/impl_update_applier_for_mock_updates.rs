use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::note::note;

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
