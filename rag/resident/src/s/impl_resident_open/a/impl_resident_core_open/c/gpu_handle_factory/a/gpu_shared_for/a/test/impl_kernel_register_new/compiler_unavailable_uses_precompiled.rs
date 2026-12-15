use crate::a::arch_level::ArchLevel;
use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::pre::PRE;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_kernel_fn::gpuKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::compiler_error::CompilerError::Unavailable;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn compiler_unavailable_uses_precompiled() {
    let f = fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(|_| Err(Unavailable("no nvrtc".into()))),
        Box::new(|img, _| {
            assert_eq!(img.kind, CodeKind::Cubin);
            assert_eq!(img.bytes, vec![9, 9]);
            Ok(())
        }),
    );
    let mut with = sourceKernel("pre");
    with.precompiled = Some(PRE);
    f.reg.register_source(with).unwrap();
    f.reg.register_source(sourceKernel("bare")).unwrap();
    let k = gpuKernel(f.reg.get(&keyKernel("pre")).unwrap());
    assert_eq!(k.image_kind, CodeKind::Cubin);
    assert_eq!(
        f.reg.get(& keyKernel("bare")).unwrap_err(), KernelError::ModuleLoadError("no nvrtc"
        .into())
    );
}
