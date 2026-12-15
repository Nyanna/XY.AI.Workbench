use crate::a::device_handle::DeviceHandle;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn rejects_empty_name() {
    let cfg = configSubengine("", CpuHandle);
    assert!(invalid_text(config_error(cfg)).contains("name"));
}
