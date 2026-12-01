use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::update_queue::UpdateQueue;

impl GpuManager {
    pub(crate) fn pending_updates(&self) -> usize {
        self.inner.services.updates().depth()
    }
}
