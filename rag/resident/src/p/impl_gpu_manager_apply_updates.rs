use crate::a::lock::lock;
use crate::e::update_applier::UpdateApplier;
use crate::k::gpu_services::GpuServices;
use crate::m::gpu_manager::GpuManager;

impl GpuManager {
    /// Applies the queued binds and unbinds to the residency directory, so that entries that were
    /// loaded or reloaded become visible with their stamp. Returns the number of applied updates.
    /// Only for gaps between kernel launches.
    pub(crate) fn apply_updates(&self) -> usize {
        let residency = lock(self.inner.services.residency());
        self.slot_updates().apply(&residency).applied
    }
}
