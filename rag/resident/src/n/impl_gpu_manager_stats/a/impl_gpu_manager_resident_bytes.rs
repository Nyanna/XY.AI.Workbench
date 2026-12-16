use crate::a::tier_eviction::TierEviction::Vram;
use crate::i::eviction::Eviction;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;

impl GpuManager {
    /// Live bytes of the eviction view.
    pub(crate) fn resident_bytes(&self) -> u64 {
        self.inner.services.eviction().bytes(Vram)
    }
}
