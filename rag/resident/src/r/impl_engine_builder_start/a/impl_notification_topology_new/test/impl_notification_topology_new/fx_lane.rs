use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_lane::ResLane;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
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
