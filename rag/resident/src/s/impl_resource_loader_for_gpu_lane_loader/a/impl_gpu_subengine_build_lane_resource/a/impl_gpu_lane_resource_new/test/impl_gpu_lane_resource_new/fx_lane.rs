use crate::g::gpu_completion::GpuCompletion;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use crate::d::resource_registry::ResourceRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use std::option::Option;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct FxLane {
    pub(crate) res: Arc<ResLane>,
    pub(crate) registry: Arc<ResourceRegistry<ResLane>>,
    pub(crate) own: Arc<QLane>,
    pub(crate) shared: Arc<QLane>,
    pub(crate) runner: Arc<TestRunner>,
    pub(crate) wakes: Arc<AtomicUsize>,
    pub(crate) completion: Option<Arc<GpuCompletion>>,
}
