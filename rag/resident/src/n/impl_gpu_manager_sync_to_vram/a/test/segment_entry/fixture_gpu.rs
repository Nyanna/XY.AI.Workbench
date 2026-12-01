#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::capturing_compiler::CapturingCompiler;
use crate::h::gpu_kernels::GpuKernels;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_launcher_gpu::MockLauncherGpu;
use std::sync::Arc;

pub(crate) struct FixtureGpu<const DIM: usize> {
    pub(crate) kernels: GpuKernels<DIM>,
    pub(crate) compiler: Arc<CapturingCompiler>,
    pub(crate) launcher: Arc<MockLauncherGpu>,
}
