use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_readback::MockReadback;

impl EnvCommunication {
    pub(crate) fn fail_readback(&self, addr: u64) {
        self.readback.failing.lock().unwrap().insert(addr);
    }
}
