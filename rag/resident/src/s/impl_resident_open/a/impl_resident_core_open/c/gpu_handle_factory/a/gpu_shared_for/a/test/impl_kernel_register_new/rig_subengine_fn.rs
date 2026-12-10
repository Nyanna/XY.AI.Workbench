use crate::h::queue_registrations::QueueRegistrations;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::d::subengine_config::SubengineConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_with::rig_with;
use std::sync::Arc;

pub(crate) fn rigSubengine(cfg: SubengineConfig) -> RigSubengine {
    rig_with(cfg, Arc::new(QueueRegistrations::new()))
}
