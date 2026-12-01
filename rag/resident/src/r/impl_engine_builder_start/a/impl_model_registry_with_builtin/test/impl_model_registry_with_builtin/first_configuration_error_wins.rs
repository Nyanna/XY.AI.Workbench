use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_error_fn::config_error;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::invalid_text::invalid_text;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::own_caps::own_caps;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::shared_caps::shared_caps;

#[test]
fn first_configuration_error_wins() {
    let mut cfg = configSubengine("", DeviceHandle::Cpu);
    cfg.own_queue = QueueKind::Shared;
    cfg.lanes.push(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu));
    assert!(invalid_text(config_error(cfg)).contains("own queue"));
    let mut cfg = configSubengine("", DeviceHandle::Cpu);
    cfg.own_capabilities = shared_caps();
    cfg.shared_capabilities = own_caps();
    cfg.lanes.push(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu));
    assert!(invalid_text(config_error(cfg)).contains("shared"));
    let mut cfg = configSubengine("", DeviceHandle::Cpu);
    cfg.lanes.push(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu));
    assert!(invalid_text(config_error(cfg)).contains("twice"));
}
