use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::load_failure::LoadFailure::PtxRejected;
use std::boxed::Box;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn cubin_fallback_failure_is_load_error_and_not_cached() {
    let f = fixture_withKernel(
        Gpu(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| Err(PtxRejected("no".into()))),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let e = f.reg.get(&keyKernel("scale")).unwrap_err();
    assert!(matches!(e, KernelError::ModuleLoadError(_)));
    assert_eq!(f.reg.len(), 0);
    let _ = f.reg.get(&keyKernel("scale"));
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 4);
}
