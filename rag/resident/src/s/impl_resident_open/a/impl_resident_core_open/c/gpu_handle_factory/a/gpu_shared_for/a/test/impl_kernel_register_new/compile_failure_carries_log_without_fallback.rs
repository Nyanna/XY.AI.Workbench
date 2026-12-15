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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_kernel::MockLoaderKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use crate::a::compiler_error::CompilerError::Failed;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn compile_failure_carries_log_without_fallback() {
    let f = fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(|_| Err(Failed {
            log: "syntax".into(),
        })),
        Box::new(|_, _| Ok(())),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    assert_eq!(
        f.reg.get(& keyKernel("scale")).unwrap_err(), KernelError::CompileError { log :
        "syntax".into() }
    );
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 1);
    assert_eq!(f.loader.calls.load(Ordering::SeqCst), 0);
}
