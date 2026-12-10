#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_cpu::ResCpu;
use crate::d::resource_registry::ResourceRegistry;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct FxCpu {
    pub(crate) res: Arc<ResCpu>,
    pub(crate) registry: Arc<ResourceRegistry<ResCpu>>,
    pub(crate) own: Arc<QLane>,
    pub(crate) active: Arc<AtomicUsize>,
}
