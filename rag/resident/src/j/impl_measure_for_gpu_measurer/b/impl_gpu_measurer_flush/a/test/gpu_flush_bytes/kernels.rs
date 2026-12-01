use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_loader_gpu_measurer::MockLoaderGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::null_compiler::NullCompiler;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::i::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn kernels(launcher: &Arc<MockLauncherGpuMeasurer>) -> Arc<GpuKernels<8>> {
    let register = Arc::new(
        KernelRegister::new(
            DeviceHandle::Gpu(0),
            Arc::new(NullCompiler),
            Arc::new(MockLoaderGpuMeasurer),
            library_kernel_source(),
        ),
    );
    register_gpu_kernels(&register).unwrap();
    Arc::new(GpuKernels::<8>::new(register, launcher.clone()))
}
