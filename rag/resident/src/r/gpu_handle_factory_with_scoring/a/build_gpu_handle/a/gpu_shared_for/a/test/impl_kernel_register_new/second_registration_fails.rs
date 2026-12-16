use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::a::compute_capability::ComputeCapability;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu::MockLoaderGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_score_runner_for::a::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn second_registration_fails() {
    let f = fixtureGpu::<8>();
    let register = Arc::new(
        KernelRegister::new(
            Gpu(0),
            f.compiler.clone(),
            Arc::new(MockLoaderGpu {
                cc: Some(ComputeCapability::new(7, 5)),
            }),
            library_kernel_source(),
        ),
    );
    register_gpu_kernels(&register).unwrap();
    assert!(
        matches!(register_gpu_kernels(& register), Err(KernelError::Unavailable(_)))
    );
    assert_eq!(register.len(), 0);
}
