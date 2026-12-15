use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use std::boxed::Box;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn fixtureKernel() -> FixtureKernel {
    fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| Ok(())),
    )
}
