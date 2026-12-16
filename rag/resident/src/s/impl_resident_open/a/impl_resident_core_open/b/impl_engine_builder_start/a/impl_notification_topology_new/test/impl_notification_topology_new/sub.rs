use crate::j::cpu_subengine::CpuSubengine;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::registry_cpu::registryCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub_with::sub_with;
use std::sync::Arc;

pub(crate) fn sub() -> Arc<CpuSubengine> {
    sub_with(configCpu(), registryCpu())
}
