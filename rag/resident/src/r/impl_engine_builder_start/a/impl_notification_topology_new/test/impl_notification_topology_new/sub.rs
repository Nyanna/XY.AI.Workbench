use crate::j::cpu_subengine::CpuSubengine;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::registry_cpu::registryCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub_with::sub_with;
use std::sync::Arc;

pub(crate) fn sub() -> Arc<CpuSubengine> {
    sub_with(configCpu(), registryCpu())
}
