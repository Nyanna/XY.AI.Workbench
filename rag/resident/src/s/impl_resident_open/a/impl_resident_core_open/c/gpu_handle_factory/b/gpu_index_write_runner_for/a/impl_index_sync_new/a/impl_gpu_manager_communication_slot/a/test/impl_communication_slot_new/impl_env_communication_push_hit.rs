use crate::a::addr::Addr;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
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
