use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum Kernel {
    Gpu(Arc<GpuKernel>),
    Library(LibKernelEntry),
    Cpu(Arc<dyn CpuScoreKernel>),
}
