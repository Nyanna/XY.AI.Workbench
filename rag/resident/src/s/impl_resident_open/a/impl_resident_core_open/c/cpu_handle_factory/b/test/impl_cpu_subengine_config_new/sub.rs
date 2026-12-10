use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::registry_cpu::registryCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::sub_with::sub_with;
use std::sync::Arc;

pub(crate) fn sub() -> Arc<CpuSubengine> {
    sub_with(configCpu(), registryCpu())
}
