use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::name::Name;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::c::int8_vnni::int8_vnni;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::c::operands::operands;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
use crate::c::scoring_fn::scoring;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn rejects_capabilities_beyond_the_reference() {
    let mut cfg = configSubengine("x", CpuHandle);
    cfg.own_capabilities = own_caps().with(operands(), "fp128");
    assert!(invalid_text(config_error(cfg)).contains("reference"));
    let mut cfg = configSubengine("x", GpuHandle(0));
    cfg.own_capabilities = own_caps().with(scoring(), int8_vnni());
    assert!(invalid_text(config_error(cfg)).contains("reference"));
}
