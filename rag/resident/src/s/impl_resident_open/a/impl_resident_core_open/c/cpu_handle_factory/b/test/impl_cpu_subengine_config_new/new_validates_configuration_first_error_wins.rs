use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::e::model_registry::ModelRegistry;
use crate::a::name::Name;
use crate::h::queue_registrations::QueueRegistrations;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::deps::deps;
use crate::c::fp16::fp16;
use crate::c::int8::int8;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::registry_cpu::registryCpu;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::String;

#[test]
fn new_validates_configuration_first_error_wins() {
    let models = registryCpu();
    let mut cfg = configCpu();
    cfg.name = String::new();
    assert!(
        matches!(CpuSubengine::new(cfg, deps(models.clone()).0),
        Err(CpuError::InvalidConfig(_)))
    );
    let mut cfg = configCpu();
    cfg.extra_capabilities.add(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16());
    assert!(
        matches!(CpuSubengine::new(cfg, deps(models.clone()).0),
        Err(CpuError::Subengine(SubengineError::InvalidConfig(_))))
    );
    let mut cfg = configCpu();
    cfg.shared_capabilities = Some(
        CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::int8::int8()),
    );
    assert!(
        matches!(CpuSubengine::new(cfg, deps(models).0),
        Err(CpuError::Subengine(SubengineError::InvalidConfig(_))))
    );
}
