use crate::h::queue_registrations::QueueRegistrations;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_with::rig_with;
use std::sync::Arc;

pub(crate) fn rigSubengine(cfg: SubengineConfig) -> RigSubengine {
    rig_with(cfg, Arc::new(QueueRegistrations::new()))
}
