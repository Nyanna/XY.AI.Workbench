use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu_measurer::MockLoaderGpuMeasurer;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::null_compiler::NullCompiler;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_score_runner_for::a::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn kernels(launcher: &Arc<MockLauncherGpuMeasurer>) -> Arc<GpuKernels<8>> {
    let register = Arc::new(
        KernelRegister::new(
            Gpu(0),
            Arc::new(NullCompiler),
            Arc::new(MockLoaderGpuMeasurer),
            library_kernel_source(),
        ),
    );
    register_gpu_kernels(&register).unwrap();
    Arc::new(GpuKernels::<8>::new(register, launcher.clone()))
}
