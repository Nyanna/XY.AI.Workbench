#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu::MockLoaderGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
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
            DeviceHandle::Gpu(0),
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
        .fused_max_sim(&mut lane, DType::F32, &params(0, 2), 0)
        .unwrap_err();
    assert_eq!(
        err, GpuKernelError::Kernel(KernelError::UnknownKernel("fused_maxsim"
        .to_string()))
    );
    assert_eq!(kernels.launched(), 0);
    assert!(launcher.calls.lock().unwrap().is_empty());
}
