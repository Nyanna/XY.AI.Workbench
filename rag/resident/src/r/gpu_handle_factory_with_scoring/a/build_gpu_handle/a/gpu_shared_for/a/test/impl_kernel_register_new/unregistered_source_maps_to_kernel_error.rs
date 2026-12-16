use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu::MockLoaderGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[test]
fn unregistered_source_maps_to_kernel_error() {
    let compiler = Arc::new(CapturingCompiler {
        calls: AtomicUsize::new(0),
        requests: StdMutex::new(Vec::new()),
    });
    let register = Arc::new(
        KernelRegister::new(
            Gpu(0),
            compiler.clone(),
            Arc::new(MockLoaderGpu {
                cc: Some(ComputeCapability::new(7, 5)),
            }),
            library_kernel_source(),
        ),
    );
    let launcher = Arc::new(MockLauncherGpu::default());
    let kernels = GpuKernels::<8>::new(register, launcher.clone());
    let mut lane = laneGpu();
    let err = kernels
        .fused_max_sim(&mut lane, DTypeD::F32, &params(0, 2), 0)
        .unwrap_err();
    assert_eq!(
        err, GpuKernelError::Kernel(KernelError::UnknownKernel("fused_maxsim"
        .to_string()))
    );
    assert_eq!(kernels.launched(), 0);
    assert!(launcher.calls.lock().unwrap().is_empty());
}
