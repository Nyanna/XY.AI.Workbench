#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu::MockLoaderGpu;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use std::clone::Clone;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn fixture_on<const DIM: usize>(
    device: DeviceHandle,
    cc: Option<ComputeCapability>,
) -> FixtureGpu<DIM> {
    let compiler = Arc::new(CapturingCompiler {
        calls: AtomicUsize::new(0),
        requests: StdMutex::new(Vec::new()),
    });
    let register = Arc::new(
        KernelRegister::new(
            device,
            compiler.clone(),
            Arc::new(MockLoaderGpu { cc }),
            library_kernel_source(),
        ),
    );
    register_gpu_kernels(&register).unwrap();
    let launcher = Arc::new(MockLauncherGpu::default());
    FixtureGpu {
        kernels: GpuKernels::new(register, launcher.clone()),
        compiler,
        launcher,
    }
}
