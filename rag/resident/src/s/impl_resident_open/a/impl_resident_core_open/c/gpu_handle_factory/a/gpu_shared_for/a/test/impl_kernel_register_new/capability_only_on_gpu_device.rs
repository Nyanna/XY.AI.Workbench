use crate::a::arch_level::ArchLevel;
use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::g::kernel_register::KernelRegister;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use std::boxed::Box;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn capability_only_on_gpu_device() {
    let f = fixtureKernel();
    assert_eq!(f.reg.capability(), Some(ComputeCapability::new(7, 5)));
    assert_eq!(f.reg.target_arch(), Some(ArchLevel::Sm75));
    assert_eq!(f.reg.device(), DeviceHandle::GpuHandle(0));
    let cpu = fixture_withKernel(
        CpuHandle,
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| Ok(())),
    );
    assert_eq!(cpu.reg.capability(), None);
    assert_eq!(cpu.reg.target_arch(), None);
}
