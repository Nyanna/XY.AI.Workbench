use crate::a::addr::Addr;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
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
