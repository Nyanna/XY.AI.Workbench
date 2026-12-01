use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::deps::deps;
use std::sync::Arc;

pub(crate) fn sub_with(cfg: CpuSubengineConfig, models: Arc<ModelRegistry>) -> Arc<CpuSubengine> {
    CpuSubengine::new(cfg, deps(models).0).unwrap()
}
