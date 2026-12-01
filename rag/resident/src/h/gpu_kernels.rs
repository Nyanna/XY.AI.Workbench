use crate::f::gpu_launcher::GpuLauncher;
use crate::g::kernel_register::KernelRegister;
use std::sync::Arc;
use std::sync::Mutex;

/// Launcher for embedding dimension `DIM`; one instance serves one doorbell and one lane.
pub(crate) struct GpuKernels<const DIM: usize> {
    pub(crate) register: Arc<KernelRegister>,
    pub(crate) launcher: Arc<dyn GpuLauncher>,
    pub(crate) launched: Mutex<u64>,
}

#[cfg(test)]
#[path = "test/gpu_kernels.rs"]
mod tests;
