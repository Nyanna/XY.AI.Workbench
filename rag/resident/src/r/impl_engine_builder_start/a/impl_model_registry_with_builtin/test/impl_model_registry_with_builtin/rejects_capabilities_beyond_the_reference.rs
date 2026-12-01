use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::name::Name;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_error_fn::config_error;
use crate::c::int8_vnni::int8_vnni;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::invalid_text::invalid_text;
use crate::c::operands::operands;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::own_caps::own_caps;
use crate::c::scoring_fn::scoring;

#[test]
fn rejects_capabilities_beyond_the_reference() {
    let mut cfg = configSubengine("x", DeviceHandle::Cpu);
    cfg.own_capabilities = own_caps().with(crate::c::operands::operands(), "fp128");
    assert!(invalid_text(config_error(cfg)).contains("reference"));
    let mut cfg = configSubengine("x", DeviceHandle::Gpu(0));
    cfg.own_capabilities = own_caps().with(crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni());
    assert!(invalid_text(config_error(cfg)).contains("reference"));
}
