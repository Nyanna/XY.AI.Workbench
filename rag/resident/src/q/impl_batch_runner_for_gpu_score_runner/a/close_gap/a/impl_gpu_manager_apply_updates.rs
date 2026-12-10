use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;

impl GpuManager {
    /// Applies the queued binds and unbinds to the residency directory, so that entries that were
    /// loaded or reloaded become visible with their stamp. Returns the number of applied updates.
    /// Only for gaps between kernel launches.
    pub(crate) fn apply_updates(&self) -> usize {
        let residency = lock(self.inner.services.residency());
        self.slot_updates().apply(&residency).applied
    }
}
