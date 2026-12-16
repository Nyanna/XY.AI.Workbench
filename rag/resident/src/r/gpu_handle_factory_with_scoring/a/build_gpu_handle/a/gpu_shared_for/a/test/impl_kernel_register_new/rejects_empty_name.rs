use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::a::device_handle::DeviceHandle::Cpu;

#[test]
fn rejects_empty_name() {
    let cfg = configSubengine("", Cpu);
    assert!(invalid_text(config_error(cfg)).contains("name"));
}
