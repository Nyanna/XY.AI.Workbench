use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel_enum::Kernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::sync::Arc;

pub(crate) fn gpuKernel(k: Kernel) -> Arc<GpuKernel> {
    match k {
        Kernel::Gpu(g) => g,
        Kernel::Library(_) | Kernel::Cpu(_) => panic!("expected gpu kernel"),
    }
}
