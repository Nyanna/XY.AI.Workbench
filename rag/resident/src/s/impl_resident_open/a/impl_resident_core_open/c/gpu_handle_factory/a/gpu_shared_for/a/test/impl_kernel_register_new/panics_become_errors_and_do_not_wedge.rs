use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::kernel_error::KernelError::CompileError;
use crate::a::kernel_error::KernelError::ModuleLoadError;

#[test]
fn panics_become_errors_and_do_not_wedge() {
    let f = fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(|_| panic!("compiler exploded")),
        Box::new(|_, _| panic!("loader exploded")),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    match f.reg.get(&keyKernel("scale")).unwrap_err() {
        CompileError { log } => assert!(log.contains("compiler exploded")),
        e => panic!("unexpected {e:?}"),
    }
    assert!(f.reg.get(& keyKernel("scale")).is_err());
    let g = fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| panic!("loader exploded")),
    );
    g.reg.register_source(sourceKernel("scale")).unwrap();
    match g.reg.get(&keyKernel("scale")).unwrap_err() {
        ModuleLoadError(t) => assert!(t.contains("loader exploded")),
        e => panic!("unexpected {e:?}"),
    }
}
