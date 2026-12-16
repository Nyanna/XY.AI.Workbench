use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::a::load_failure::LoadFailure;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::boxed::Box;
use std::option::Option::Some;
use std::result::Result::Ok;

pub(crate) fn fixtureKernel() -> FixtureKernel {
    fixture_withKernel(
        Gpu(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| Ok(())),
    )
}
