use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_error_fn::config_error;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::invalid_text::invalid_text;

#[test]
fn rejects_foreign_and_duplicate_lanes() {
    let mut cfg = configSubengine("x", DeviceHandle::Cpu);
    cfg.lanes.push(LaneConfig::preset(LaneKind::Update, DeviceHandle::Gpu(0)));
    assert!(invalid_text(config_error(cfg)).contains("configured for device"));
    let mut cfg = configSubengine("x", DeviceHandle::Cpu);
    cfg.lanes.push(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu));
    assert!(invalid_text(config_error(cfg)).contains("twice"));
}
