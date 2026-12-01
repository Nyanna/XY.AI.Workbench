use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::note::note;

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
