#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::h::gpu_kernels::GpuKernels;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use std::sync::Arc;

pub(crate) struct FixtureGpu<const DIM: usize> {
    pub(crate) kernels: GpuKernels<DIM>,
    pub(crate) compiler: Arc<CapturingCompiler>,
    pub(crate) launcher: Arc<MockLauncherGpu>,
}
