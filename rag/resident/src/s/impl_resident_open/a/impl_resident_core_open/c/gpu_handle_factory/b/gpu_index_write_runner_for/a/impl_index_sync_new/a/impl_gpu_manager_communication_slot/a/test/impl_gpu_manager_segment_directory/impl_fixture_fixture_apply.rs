#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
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
