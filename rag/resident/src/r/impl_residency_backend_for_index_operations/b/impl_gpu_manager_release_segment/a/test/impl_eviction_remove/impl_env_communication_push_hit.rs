use crate::a::addr::Addr;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::b::push_error::PushError;

impl EnvCommunication {
    pub(crate) fn push_hit(&mut self, addr: u64, score: f32) {
        let hit = KernelHit {
            addr: Addr(addr),
            score,
        };
        assert!(self.hits.push(hit).is_ok());
    }
}
