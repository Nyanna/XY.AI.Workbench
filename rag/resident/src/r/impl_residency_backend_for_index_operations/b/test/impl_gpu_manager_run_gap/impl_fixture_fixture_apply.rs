#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;

impl FixtureFixture {
    /// Applies the pending updates like the Communication-Slot does.
    pub(crate) fn apply(&self) -> usize {
        let mut updates = self.manager.slot_updates();
        let directory = lock(self.services.residency());
        updates.apply(&directory).applied
    }
}
