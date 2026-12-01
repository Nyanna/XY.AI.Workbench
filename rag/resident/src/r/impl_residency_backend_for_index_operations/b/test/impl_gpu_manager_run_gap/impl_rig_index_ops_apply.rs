#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::residency_directory::ResidencyDirectory;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;

impl RigIndexOps {
    pub(crate) fn apply(&self) -> usize {
        let mut updates = self.gpu.slot_updates();
        let directory = lock(self.services.residency());
        updates.apply(&directory).applied
    }
}
