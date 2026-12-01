use crate::a::device_handle::DeviceHandle;
use crate::a::queue_kind::QueueKind;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_error_fn::config_error;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::invalid_text::invalid_text;

#[test]
fn rejects_shared_and_mismatching_own_queue() {
    let mut cfg = configSubengine("x", DeviceHandle::Cpu);
    cfg.own_queue = QueueKind::Shared;
    assert!(invalid_text(config_error(cfg)).contains("own queue"));
    let mut cfg = configSubengine("x", DeviceHandle::Cpu);
    cfg.own_queue = QueueKind::Gpu;
    assert!(matches!(config_error(cfg), SubengineError::InvalidConfig(_)));
    let mut cfg = configSubengine("x", DeviceHandle::Gpu(0));
    cfg.own_queue = QueueKind::Cpu;
    assert!(matches!(config_error(cfg), SubengineError::InvalidConfig(_)));
}
