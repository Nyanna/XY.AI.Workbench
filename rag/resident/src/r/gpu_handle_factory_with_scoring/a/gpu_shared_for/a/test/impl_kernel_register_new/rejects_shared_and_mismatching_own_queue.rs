use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;

#[test]
fn rejects_shared_and_mismatching_own_queue() {
    let mut cfg = configSubengine("x", CpuHandle);
    cfg.own_queue = Shared;
    assert!(invalid_text(config_error(cfg)).contains("own queue"));
    let mut cfg = configSubengine("x", CpuHandle);
    cfg.own_queue = Gpu;
    assert!(matches!(config_error(cfg), SubengineError::InvalidConfig(_)));
    let mut cfg = configSubengine("x", GpuHandle(0));
    cfg.own_queue = Cpu;
    assert!(matches!(config_error(cfg), SubengineError::InvalidConfig(_)));
}
