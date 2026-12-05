use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_cpu::ResCpu;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct FxCpu {
    pub(crate) res: Arc<ResCpu>,
    pub(crate) registry: Arc<ResourceRegistry<ResCpu>>,
    pub(crate) own: Arc<QLane>,
    pub(crate) active: Arc<AtomicUsize>,
}
