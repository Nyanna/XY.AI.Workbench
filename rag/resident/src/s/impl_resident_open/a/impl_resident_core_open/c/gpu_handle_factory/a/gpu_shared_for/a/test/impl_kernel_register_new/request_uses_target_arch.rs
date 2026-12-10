use crate::a::arch_level::ArchLevel;
use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_kernel_fn::gpuKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn request_uses_target_arch() {
    let f = fixture_withKernel(
        DeviceHandle::Gpu(0),
        Some(ComputeCapability::new(8, 6)),
        Box::new(ok_image),
        Box::new(|_, _| Ok(())),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let k = gpuKernel(f.reg.request("scale", DType::F32, Variant::default()).unwrap());
    assert_eq!(k.key.arch, ArchLevel::Sm86);
}
